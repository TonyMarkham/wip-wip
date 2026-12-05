use crate::{
    error::{Error, Result},
    health::Health,
    remote_paths::{BINARY_NAME, RemotePaths},
    server_config::ServerConfig,
    ssh::SshSession,
};

use wip_wip_socket::HttpClient;

use http::Request;
use http_body_util::Full;
use std::{path::Path, time::Duration};

/// The version this client expects: package version plus the git short hash
/// from `build.rs`, built the same way as the server's.
pub(crate) const EXPECTED_VERSION: &str =
    concat!(env!("CARGO_PKG_VERSION"), "+", env!("WIP_WIP_GIT_HASH"));

const HEALTH_PATH: &str = "/health";
const HOME_COMMAND: &str = "printf %s \"$HOME\"";

/// How long one health check may take before the server counts as unhealthy.
const HEALTH_TIMEOUT: Duration = Duration::from_secs(5);
/// Health checks after starting the server, `STARTUP_POLL_INTERVAL` apart.
const STARTUP_ATTEMPTS: u32 = 50;
const STARTUP_POLL_INTERVAL: Duration = Duration::from_millis(100);
/// Checks for the old server to exit after SIGTERM, `STOP_POLL_SECONDS` apart.
const STOP_ATTEMPTS: u32 = 50;
const STOP_POLL_SECONDS: &str = "0.1";

/// Installs, replaces and starts the server in the distro.
pub(crate) struct ServerManager<'a> {
    session: &'a SshSession,
    local_binary: &'a Path,
    paths: RemotePaths,
}

impl<'a> ServerManager<'a> {
    /// Finds the user's home directory in the distro.
    pub(crate) async fn new(session: &'a SshSession, config: &'a ServerConfig) -> Result<Self> {
        let home = session.exec(HOME_COMMAND).await?;
        Ok(Self {
            session,
            local_binary: &config.binary,
            paths: RemotePaths::under_home(&home)?,
        })
    }

    /// Returns the health of a running server with the expected version,
    /// replacing or starting the server first if there is none.
    pub(crate) async fn ensure_running(&self) -> Result<Health> {
        let running = match self.query_health().await {
            Some(health) if health.version == EXPECTED_VERSION => return Ok(health),
            running => running,
        };
        self.stop(running.as_ref()).await?;
        self.upload().await?;
        self.start().await?;
        self.wait_until_healthy().await
    }

    async fn query_health(&self) -> Option<Health> {
        match tokio::time::timeout(HEALTH_TIMEOUT, self.fetch_health()).await {
            Ok(Ok(health)) => Some(health),
            Ok(Err(error)) => {
                tracing::debug!(%error, "no healthy server");
                None
            }
            Err(_elapsed) => {
                tracing::debug!(timeout = ?HEALTH_TIMEOUT, "health check timed out");
                None
            }
        }
    }

    async fn fetch_health(&self) -> Result<Health> {
        let stream = self.session.open_socket(&self.paths.socket).await?;
        let mut client = HttpClient::connect(stream)
            .await
            .map_err(|e| Error::health(e.to_string()))?;
        let request = Request::get(HEALTH_PATH)
            .body(Full::default())
            .map_err(|e| Error::health(format!("building GET {HEALTH_PATH} failed: {e}")))?;
        let response = client
            .send(request)
            .await
            .map_err(|e| Error::health(e.to_string()))?;
        if !response.status().is_success() {
            return Err(Error::health(format!(
                "GET {HEALTH_PATH} returned {}",
                response.status()
            )));
        }
        serde_json::from_slice(response.body()).map_err(|e| {
            Error::health(format!(
                "parsing the GET {HEALTH_PATH} response failed: {e}"
            ))
        })
    }

    /// Stops the old server, if any, and removes its socket and pid file.
    ///
    /// A server that answers is stopped only if its pid matches the pid
    /// file. One that does not answer is stopped only if the pid file's
    /// process is still a wip-wip-server, since the pid may have been reused.
    async fn stop(&self, running: Option<&Health>) -> Result<()> {
        let recorded = self.recorded_pid().await?;
        let pid = match (running, recorded) {
            (Some(health), Some(recorded)) if health.pid == recorded => Some(recorded),
            (Some(health), recorded) => {
                let recorded =
                    recorded.map_or_else(|| "no pid".to_owned(), |pid| format!("pid {pid}"));
                return Err(Error::remote(format!(
                    "the running server reports pid {} but {} holds {recorded}; not stopping it",
                    health.pid, self.paths.pid_file
                )));
            }
            (None, recorded) => recorded,
        };

        if let Some(pid) = pid {
            self.session.exec(&stop_script(pid)).await.map_err(|e| {
                Error::remote(format!("stopping the old server (pid {pid}) failed: {e}"))
            })?;
        }
        self.session
            .exec(&format!(
                "rm -f {} {}",
                shell_quote(&self.paths.socket),
                shell_quote(&self.paths.pid_file)
            ))
            .await?;
        Ok(())
    }

    async fn recorded_pid(&self) -> Result<Option<u32>> {
        let pid_file = &self.paths.pid_file;
        let contents = self
            .session
            .exec(&format!(
                "cat {} 2>/dev/null || true",
                shell_quote(pid_file)
            ))
            .await?;
        let contents = contents.trim();
        if contents.is_empty() {
            return Ok(None);
        }
        contents.parse().map(Some).map_err(|e| {
            Error::remote(format!(
                "pid file {pid_file} holds {contents:?}, not a pid: {e}"
            ))
        })
    }

    async fn upload(&self) -> Result<()> {
        let binary = tokio::fs::read(self.local_binary).await.map_err(|e| {
            Error::upload(format!(
                "reading {} failed: {e}; build it as described in DEV-win.md",
                self.local_binary.display()
            ))
        })?;
        let dir = shell_quote(&self.paths.dir);
        let temporary = shell_quote(&format!("{}.tmp", self.paths.binary));
        let installed = shell_quote(&self.paths.binary);
        let command = format!(
            "mkdir -p {dir} && chmod 700 {dir} && cat > {temporary} && chmod 755 {temporary} && mv -f {temporary} {installed}"
        );
        self.session
            .exec_with_input(&command, &binary)
            .await
            .map_err(|e| {
                Error::upload(format!(
                    "uploading {} failed: {e}",
                    self.local_binary.display()
                ))
            })?;
        Ok(())
    }

    async fn start(&self) -> Result<()> {
        // The channel closes only once no process holds its stdout or stderr.
        // So only setsid, with all three standard streams redirected, runs in
        // the background: backgrounding `cd ... && setsid ...` instead leaves
        // a shell holding the channel's streams for as long as the server
        // runs. setsid detaches the server from the SSH session.
        let command = format!(
            "cd {} || exit 1; setsid {} --socket {} --pid-file {} </dev/null >>{} 2>&1 &",
            shell_quote(&self.paths.dir),
            shell_quote(&self.paths.binary),
            shell_quote(&self.paths.socket),
            shell_quote(&self.paths.pid_file),
            shell_quote(&self.paths.log_file),
        );
        self.session.exec(&command).await?;
        Ok(())
    }

    async fn wait_until_healthy(&self) -> Result<Health> {
        let mut last_version = None;
        for _ in 0..STARTUP_ATTEMPTS {
            if let Some(health) = self.query_health().await {
                if health.version == EXPECTED_VERSION {
                    return Ok(health);
                }
                last_version = Some(health.version);
            }
            tokio::time::sleep(STARTUP_POLL_INTERVAL).await;
        }

        let log = &self.paths.log_file;
        Err(match last_version {
            Some(version) => Error::health(format!(
                "the uploaded server reports version {version}, expected {EXPECTED_VERSION}; build the client and the server from the same commit"
            )),
            None => Error::health(format!(
                "the server did not answer after {STARTUP_ATTEMPTS} attempts; see {log} in the distro"
            )),
        })
    }
}

/// Sends SIGTERM to `pid` if it is a wip-wip-server, then waits for it to
/// exit. Exits non-zero if it is still running afterwards.
fn stop_script(pid: u32) -> String {
    format!(
        "if [ \"$(cat /proc/{pid}/comm 2>/dev/null)\" = {BINARY_NAME} ]; then \
         kill {pid} && \
         for _ in $(seq {STOP_ATTEMPTS}); do kill -0 {pid} 2>/dev/null || exit 0; sleep {STOP_POLL_SECONDS}; done; \
         exit 1; \
         fi"
    )
}

/// Quotes `value` as one POSIX shell word.
pub(crate) fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', r"'\''"))
}
