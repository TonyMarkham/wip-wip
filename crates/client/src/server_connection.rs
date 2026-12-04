use crate::{ClientError, ClientResult};

use axum_interprocess::LocalSocketClient;
use common::{
    FETCH_PATH, GET_BRANCHES_PATH, HEALTH_PATH, PROTOBUF_CONTENT_TYPE, RepoUrl, SERVER_BINARY,
};
use proto::{
    ErrorResponse, FetchRequest, FetchResponse, GetBranchesRequest, GetBranchesResponse,
    HealthResponse, Login,
};

use bytes::Bytes;
use http_body_util::Full;
use hyper::{Method, Request, header::CONTENT_TYPE};
use interprocess::local_socket::{Name, tokio::Stream, traits::tokio::Stream as _};
use prost::Message;
use std::{
    io,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

/// How long a server this client started gets to begin accepting
/// connections.
const SPAWN_TIMEOUT: Duration = Duration::from_secs(5);
/// Pause between connection attempts while that server starts.
const CONNECT_RETRY_DELAY: Duration = Duration::from_millis(50);

// The server runs in the background where nobody sees a prompt, so a
// credential helper must answer "nothing saved" at once instead of asking.
// The server then answers CredentialsNeeded and this client asks you.
/// Git Credential Manager's switch for sign-in windows and prompts (GCM's
/// "Environment variables" docs).
const GCM_INTERACTIVE_VARIABLE: &str = "GCM_INTERACTIVE";
/// Turns them off.
const GCM_INTERACTIVE_NEVER: &str = "never";
/// git's switch for asking on the terminal (`git help git`).
const GIT_TERMINAL_PROMPT_VARIABLE: &str = "GIT_TERMINAL_PROMPT";
/// Turns it off.
const GIT_TERMINAL_PROMPT_OFF: &str = "0";
/// Lists the variables WSL passes on to Windows programs, so that the
/// Windows GCM, used as WSL's helper, sees `GCM_INTERACTIVE` too.
#[cfg(unix)]
const WSLENV_VARIABLE: &str = "WSLENV";
/// Separates the names in `WSLENV`.
#[cfg(unix)]
const WSLENV_SEPARATOR: &str = ":";
/// Starts a `WSLENV` entry's flags, as in `PATH/l`.
#[cfg(unix)]
const WSLENV_FLAGS_SEPARATOR: char = '/';

/// An HTTP connection to the user's server, over the local socket.
#[derive(Debug)]
pub(crate) struct ServerConnection {
    client: LocalSocketClient,
}

impl ServerConnection {
    /// Connects to the running server, or starts one and waits for it.
    pub(crate) async fn connect_or_spawn() -> ClientResult<Self> {
        let name = common::socket_name().map_err(|e| {
            ClientError::connect(format!("failed to name the server's socket: {e}"))
        })?;
        let stream = connect_or_spawn(name).await?;
        let client = LocalSocketClient::handshake(stream).await.map_err(|e| {
            ClientError::connect(format!("failed to start http with the server: {e}"))
        })?;
        Ok(Self { client })
    }

    /// `GET /health`.
    pub(crate) async fn health(&mut self) -> ClientResult<HealthResponse> {
        let request = Request::builder()
            .method(Method::GET)
            .uri(HEALTH_PATH)
            .body(Full::new(Bytes::new()))
            .map_err(|e| {
                ClientError::request(format!("failed to build the {HEALTH_PATH} request: {e}"))
            })?;
        self.call(request).await
    }

    /// `POST /get-branches` for the repository at `url`, signing in to an
    /// HTTPS remote with `login` when given.
    pub(crate) async fn get_branches(
        &mut self,
        url: &RepoUrl,
        login: Option<Login>,
    ) -> ClientResult<GetBranchesResponse> {
        let body = GetBranchesRequest {
            url: url.as_str().to_owned(),
            login,
        };
        self.post(GET_BRANCHES_PATH, &body).await
    }

    /// `POST /fetch` from the remote called `remote` into the repository at
    /// `repo_path`, which must be absolute, signing in to an HTTPS remote
    /// with `login` when given.
    pub(crate) async fn fetch(
        &mut self,
        repo_path: &str,
        remote: &str,
        login: Option<Login>,
    ) -> ClientResult<FetchResponse> {
        let body = FetchRequest {
            repo_path: repo_path.to_owned(),
            remote: remote.to_owned(),
            login,
        };
        self.post(FETCH_PATH, &body).await
    }

    /// Sends `body` to `path` as a protobuf `POST`, and decodes the reply as
    /// [`ServerConnection::call`] does.
    async fn post<T: Message + Default>(
        &mut self,
        path: &str,
        body: &impl Message,
    ) -> ClientResult<T> {
        let request = Request::builder()
            .method(Method::POST)
            .uri(path)
            .header(CONTENT_TYPE, PROTOBUF_CONTENT_TYPE)
            .body(Full::new(Bytes::from(body.encode_to_vec())))
            .map_err(|e| {
                ClientError::request(format!("failed to build the {path} request: {e}"))
            })?;
        self.call(request).await
    }

    /// Sends `request` and decodes the reply: a `T` on success, otherwise
    /// the server's `ErrorResponse`, returned as [`ClientError::Server`].
    async fn call<T: Message + Default>(
        &mut self,
        request: Request<Full<Bytes>>,
    ) -> ClientResult<T> {
        let path = request.uri().path().to_owned();
        let response = self
            .client
            .send(request)
            .await
            .map_err(|e| ClientError::request(format!("the {path} request failed: {e}")))?;
        let status = response.status();
        if status.is_success() {
            T::decode(response.into_body())
                .map_err(|e| ClientError::decode(format!("failed to decode the {path} reply: {e}")))
        } else {
            let reply = ErrorResponse::decode(response.into_body()).map_err(|e| {
                ClientError::decode(format!(
                    "failed to decode the {path} error reply ({status}): {e}"
                ))
            })?;
            let server_location = reply
                .location
                .map(|location| location.to_string())
                .unwrap_or_default();
            Err(ClientError::server(format!(
                "server answered {status} to {path}: {} {server_location}",
                reply.message
            )))
        }
    }
}

/// Connects to the server on `name`, starting the server when nothing
/// answers.
async fn connect_or_spawn(name: Name<'static>) -> ClientResult<Stream> {
    match Stream::connect(name.clone()).await {
        Ok(stream) => return Ok(stream),
        // A server is there but refuses us (for example, one running as
        // admin). Starting another one won't help.
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            return Err(ClientError::connect(format!(
                "the server refused the connection: {e}"
            )));
        }
        Err(e) => tracing::debug!(error = %e, "no server answered, starting one"),
    }

    spawn_server()?;

    let deadline = Instant::now() + SPAWN_TIMEOUT;
    loop {
        match Stream::connect(name.clone()).await {
            Ok(stream) => return Ok(stream),
            Err(e) if Instant::now() >= deadline => {
                return Err(ClientError::connect(format!(
                    "the server didn't start accepting connections within {SPAWN_TIMEOUT:?}: {e}"
                )));
            }
            Err(e) => {
                tracing::trace!(error = %e, "the server isn't accepting connections yet");
                tokio::time::sleep(CONNECT_RETRY_DELAY).await;
            }
        }
    }
}

/// Starts the server binary that sits next to this client, detached from
/// the terminal.
fn spawn_server() -> ClientResult<()> {
    let exe = std::env::current_exe()
        .map_err(|e| ClientError::spawn(format!("failed to find the client's own path: {e}")))?
        .with_file_name(format!("{SERVER_BINARY}{}", std::env::consts::EXE_SUFFIX));
    let mut command = Command::new(&exe);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .env(GCM_INTERACTIVE_VARIABLE, GCM_INTERACTIVE_NEVER)
        .env(GIT_TERMINAL_PROMPT_VARIABLE, GIT_TERMINAL_PROMPT_OFF);
    #[cfg(unix)]
    command.env(WSLENV_VARIABLE, wslenv_with_gcm());
    common::spawn_detached(&mut command)
        .map_err(|e| ClientError::spawn(format!("failed to start {}: {e}", exe.display())))
}

/// This client's `WSLENV`, with `GCM_INTERACTIVE` added when it isn't
/// already there. Outside WSL nothing reads it.
#[cfg(unix)]
fn wslenv_with_gcm() -> std::ffi::OsString {
    let mut wslenv = std::env::var_os(WSLENV_VARIABLE).unwrap_or_default();
    let listed = wslenv
        .to_string_lossy()
        .split(WSLENV_SEPARATOR)
        .any(|entry| entry.split(WSLENV_FLAGS_SEPARATOR).next() == Some(GCM_INTERACTIVE_VARIABLE));
    if !listed {
        if !wslenv.is_empty() {
            wslenv.push(WSLENV_SEPARATOR);
        }
        wslenv.push(GCM_INTERACTIVE_VARIABLE);
    }
    wslenv
}
