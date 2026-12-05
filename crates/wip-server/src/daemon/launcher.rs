use crate::{WipServerError, WipServerResult, daemon::ServerPaths};

use wip_constants::{NEW_PROCESS_GROUP, POLL_INTERVAL, SERVE_SUBCOMMAND, START_TIMEOUT};

use std::{
    fs::{self, OpenOptions},
    os::unix::{net::UnixStream, process::CommandExt},
    process::{Child, Command, Stdio},
    thread,
    time::Instant,
};

/// Connects the proxy to the server, starting the server first if none is listening.
#[derive(Debug)]
pub(crate) struct Launcher {
    paths: ServerPaths,
}

impl Launcher {
    /// Builds a launcher for the server at `paths`.
    pub(crate) const fn new(paths: ServerPaths) -> Self {
        Self { paths }
    }

    /// Connects to the server's socket. If no server is listening, starts one in the background
    /// and waits up to [`START_TIMEOUT`] for it to accept the connection.
    pub(crate) fn connect_or_start(&self) -> WipServerResult<UnixStream> {
        let socket = self.paths.socket();
        match UnixStream::connect(socket) {
            Ok(stream) => {
                tracing::debug!(socket = %socket.display(), "connected to the running server");
                return Ok(stream);
            }
            Err(e) => {
                tracing::debug!(socket = %socket.display(), error = %e, "no server is listening");
            }
        }

        let mut child = self.start_server()?;
        let deadline = Instant::now().checked_add(START_TIMEOUT).ok_or_else(|| {
            WipServerError::startup(format!(
                "failed to compute the server start deadline {} ms from now",
                START_TIMEOUT.as_millis()
            ))
        })?;

        loop {
            let connect_error = match UnixStream::connect(socket) {
                Ok(stream) => {
                    tracing::debug!(socket = %socket.display(), "connected to the new server");
                    return Ok(stream);
                }
                Err(e) => e,
            };

            let exited = child.try_wait().map_err(|e| {
                WipServerError::startup(format!(
                    "failed to check whether the new server is still running: {e}"
                ))
            })?;
            if let Some(status) = exited {
                return Err(WipServerError::startup(format!(
                    "failed to start the server: it exited with {status}; see {}",
                    self.paths.log().display()
                )));
            }

            if Instant::now() >= deadline {
                return Err(WipServerError::startup(format!(
                    "failed to connect to the new server at {} within {} ms: {connect_error}; \
                     see {}",
                    socket.display(),
                    START_TIMEOUT.as_millis(),
                    self.paths.log().display()
                )));
            }
            thread::sleep(POLL_INTERVAL);
        }
    }

    /// Starts `wip-server serve` in a process group of its own, detached from the proxy's stdio,
    /// with its stderr appended to the log. It keeps running after the proxy exits.
    fn start_server(&self) -> WipServerResult<Child> {
        let log_path = self.paths.log();
        if let Some(log_dir) = log_path.parent() {
            fs::create_dir_all(log_dir).map_err(|e| {
                WipServerError::io(format!(
                    "failed to create the server log folder {}: {e}",
                    log_dir.display()
                ))
            })?;
        }
        let log = OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_path)
            .map_err(|e| {
                WipServerError::io(format!(
                    "failed to open the server log {}: {e}",
                    log_path.display()
                ))
            })?;

        tracing::info!(exe = %self.paths.exe().display(), "starting the server");
        Command::new(self.paths.exe())
            .arg(SERVE_SUBCOMMAND)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(log)
            .process_group(NEW_PROCESS_GROUP)
            .spawn()
            .map_err(|e| {
                WipServerError::startup(format!(
                    "failed to start {} {SERVE_SUBCOMMAND}: {e}",
                    self.paths.exe().display()
                ))
            })
    }
}
