use crate::{
    error::{Error, Result},
    ssh::known_hosts_check::KnownHostsCheck,
    wsl_config::WslConfig,
};

use russh::{
    ChannelMsg, ChannelStream, Disconnect,
    client::{self, Handle, Msg},
    keys::{PrivateKeyWithHashAlg, load_secret_key},
};
use std::{path::PathBuf, sync::Arc};

/// WSL2 forwards ports bound in the distro to localhost on Windows. IPv4 is
/// used because that forwarding does not cover every IPv6 setup.
const SSH_HOST: &str = "127.0.0.1";

/// Extended data type code for stderr (RFC 4254, section 5.2).
const STDERR_EXTENDED_DATA: u32 = 1;

/// OpenSSH's per-user known hosts file, relative to the home directory.
const KNOWN_HOSTS: &str = ".ssh/known_hosts";

/// A logged-in SSH session to the distro's default user.
pub(crate) struct SshSession {
    handle: Handle<KnownHostsCheck>,
    target: String,
}

impl SshSession {
    /// Connects to the distro's sshd, checks its host key against
    /// `~/.ssh/known_hosts`, and logs in with the configured key.
    pub(crate) async fn connect(config: &WslConfig) -> Result<Self> {
        let port = config.port.get();
        let target = format!("{}@{SSH_HOST}:{port}", config.user);
        let known_hosts = known_hosts_path()?;

        let key = load_secret_key(&config.key, None).map_err(|e| {
            Error::ssh(format!(
                "loading ssh key {} failed: {e}",
                config.key.display()
            ))
        })?;

        let check = KnownHostsCheck::new(SSH_HOST, port, known_hosts.clone());
        let mut handle = client::connect(Arc::new(client::Config::default()), (SSH_HOST, port), check)
            .await
            .map_err(|e| match e {
                russh::Error::UnknownKey => Error::ssh(format!(
                    "host key of {target} is not trusted by {}; run `ssh -p {port} {} {SSH_HOST}` once to record it",
                    known_hosts.display(),
                    config.user,
                )),
                other => Error::ssh(format!(
                    "connecting to {target} failed: {other}; is sshd running in the distro?"
                )),
            })?;

        let hash = handle
            .best_supported_rsa_hash()
            .await
            .map_err(|e| {
                Error::ssh(format!(
                    "negotiating the key hash with {target} failed: {e}"
                ))
            })?
            .flatten();
        let auth = handle
            .authenticate_publickey(
                &config.user,
                PrivateKeyWithHashAlg::new(Arc::new(key), hash),
            )
            .await
            .map_err(|e| Error::ssh(format!("logging in to {target} failed: {e}")))?;
        if !auth.success() {
            return Err(Error::ssh(format!(
                "{target} rejected the key {}; is its public key in the user's authorized_keys?",
                config.key.display()
            )));
        }

        Ok(Self { handle, target })
    }

    /// Runs `command` and returns its stdout.
    pub(crate) async fn exec(&self, command: &str) -> Result<String> {
        self.exec_with_input(command, &[]).await
    }

    /// Runs `command` with `input` as its stdin and returns its stdout.
    ///
    /// Fails if the command exits with a non-zero status.
    pub(crate) async fn exec_with_input(&self, command: &str, input: &[u8]) -> Result<String> {
        let target = &self.target;
        let mut channel = self
            .handle
            .channel_open_session()
            .await
            .map_err(|e| Error::remote(format!("opening a session on {target} failed: {e}")))?;
        channel
            .exec(true, command)
            .await
            .map_err(|e| Error::remote(format!("running `{command}` on {target} failed: {e}")))?;
        if !input.is_empty() {
            channel.data(input).await.map_err(|e| {
                Error::remote(format!(
                    "sending input to `{command}` on {target} failed: {e}"
                ))
            })?;
        }
        channel.eof().await.map_err(|e| {
            Error::remote(format!(
                "closing the input of `{command}` on {target} failed: {e}"
            ))
        })?;

        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let mut exit_status = None;
        while let Some(message) = channel.wait().await {
            match message {
                ChannelMsg::Data { data } => stdout.extend_from_slice(&data),
                ChannelMsg::ExtendedData {
                    data,
                    ext: STDERR_EXTENDED_DATA,
                } => stderr.extend_from_slice(&data),
                ChannelMsg::ExitStatus {
                    exit_status: status,
                } => exit_status = Some(status),
                _ => {}
            }
        }

        match exit_status {
            Some(0) => Ok(String::from_utf8_lossy(&stdout).into_owned()),
            Some(status) => Err(Error::remote(format!(
                "`{command}` on {target} exited with status {status}: {}",
                String::from_utf8_lossy(&stderr).trim()
            ))),
            None => Err(Error::remote(format!(
                "`{command}` on {target} ended without an exit status"
            ))),
        }
    }

    /// Opens a stream to the Unix socket at `path` in the distro, through
    /// sshd's streamlocal forwarding.
    pub(crate) async fn open_socket(&self, path: &str) -> Result<ChannelStream<Msg>> {
        let channel = self
            .handle
            .channel_open_direct_streamlocal(path)
            .await
            .map_err(|e| {
                Error::remote(format!(
                    "opening socket {path} on {} failed: {e}",
                    self.target
                ))
            })?;
        Ok(channel.into_stream())
    }

    /// Ends the session.
    pub(crate) async fn close(self) -> Result<()> {
        self.handle
            .disconnect(Disconnect::ByApplication, "", "")
            .await
            .map_err(|e| Error::ssh(format!("disconnecting from {} failed: {e}", self.target)))
    }
}

fn known_hosts_path() -> Result<PathBuf> {
    std::env::home_dir()
        .map(|home| home.join(KNOWN_HOSTS))
        .ok_or_else(|| Error::ssh("finding the home directory for known_hosts failed"))
}
