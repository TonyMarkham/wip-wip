use crate::{
    WipServerError, WipServerResult,
    daemon::{Connection, ServerPaths},
};

use wip_constants::{CONNECTION_THREAD_NAME, SERVER_VERSION, STICKY_BIT};

use std::{
    fs,
    os::unix::{
        fs::PermissionsExt,
        net::{UnixListener, UnixStream},
    },
    thread,
};

/// The server: listens on its Unix socket and serves each connection on a thread of its own.
#[derive(Debug)]
pub(crate) struct Server {
    listener: UnixListener,
}

impl Server {
    /// Binds the server's socket.
    ///
    /// A socket file left behind by a server that is no longer running is removed first. If a
    /// server is still listening on it, this fails instead.
    pub(crate) fn bind(paths: &ServerPaths) -> WipServerResult<Self> {
        let socket = paths.socket();
        if let Some(socket_dir) = socket.parent() {
            fs::create_dir_all(socket_dir).map_err(|e| {
                WipServerError::io(format!(
                    "failed to create the socket folder {}: {e}",
                    socket_dir.display()
                ))
            })?;
        }
        let exists = socket.try_exists().map_err(|e| {
            WipServerError::io(format!(
                "failed to check whether {} exists: {e}",
                socket.display()
            ))
        })?;
        if exists {
            if UnixStream::connect(socket).is_ok() {
                return Err(WipServerError::startup(format!(
                    "failed to start the server: another server is already listening on {}",
                    socket.display()
                )));
            }
            tracing::info!(socket = %socket.display(), "removing a stale socket");
            fs::remove_file(socket).map_err(|e| {
                WipServerError::io(format!(
                    "failed to remove the stale socket {}: {e}",
                    socket.display()
                ))
            })?;
        }

        let listener = UnixListener::bind(socket)
            .map_err(|e| WipServerError::io(format!("failed to bind {}: {e}", socket.display())))?;
        let mut permissions = fs::metadata(socket)
            .map_err(|e| {
                WipServerError::io(format!(
                    "failed to read the mode of {}: {e}",
                    socket.display()
                ))
            })?
            .permissions();
        permissions.set_mode(permissions.mode() | STICKY_BIT);
        fs::set_permissions(socket, permissions).map_err(|e| {
            WipServerError::io(format!(
                "failed to set the sticky bit on {}: {e}",
                socket.display()
            ))
        })?;
        tracing::info!(socket = %socket.display(), version = SERVER_VERSION, "listening");
        Ok(Self { listener })
    }

    /// Accepts connections forever, serving each on a thread of its own.
    pub(crate) fn run(self) -> ! {
        loop {
            let stream = match self.listener.accept() {
                Ok((stream, _)) => stream,
                Err(e) => {
                    tracing::error!(error = %e, "failed to accept a connection");
                    continue;
                }
            };

            tracing::debug!("accepted a connection");
            let spawned = thread::Builder::new()
                .name(CONNECTION_THREAD_NAME.to_owned())
                .spawn(move || {
                    if let Err(e) = Connection::new(stream).serve() {
                        tracing::error!(error = %e, "connection failed");
                    }
                });
            if let Err(e) = spawned {
                tracing::error!(error = %e, "failed to start a {CONNECTION_THREAD_NAME} thread");
            }
        }
    }
}
