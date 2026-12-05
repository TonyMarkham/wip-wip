use crate::{Error, Result};

use axum::serve::Listener;
use std::{io, path::Path, time::Duration};
use tokio::net::{UnixListener, UnixStream, unix::SocketAddr};

/// Pause after a failed accept, so a persistent error such as running out of
/// file descriptors does not spin the loop. Same delay as axum's TCP listener.
const ACCEPT_RETRY_DELAY: Duration = Duration::from_secs(1);

/// A Unix socket listener that `axum::serve` can accept connections from.
#[derive(Debug)]
pub struct UnixSocketListener {
    inner: UnixListener,
}

impl UnixSocketListener {
    /// Binds a new listener at `path`.
    ///
    /// Must be called from inside a tokio runtime.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Bind`] when the socket cannot be bound, for example
    /// because `path` already exists.
    pub fn bind(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        UnixListener::bind(path).map(Self::from).map_err(|e| {
            Error::bind(format!(
                "binding unix socket {} failed: {e}",
                path.display()
            ))
        })
    }
}

impl From<UnixListener> for UnixSocketListener {
    fn from(inner: UnixListener) -> Self {
        Self { inner }
    }
}

impl Listener for UnixSocketListener {
    type Io = UnixStream;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        loop {
            match self.inner.accept().await {
                Ok(connection) => return connection,
                Err(error) => {
                    tracing::error!(%error, "accepting a unix socket connection failed");
                    tokio::time::sleep(ACCEPT_RETRY_DELAY).await;
                }
            }
        }
    }

    fn local_addr(&self) -> io::Result<Self::Addr> {
        self.inner.local_addr()
    }
}
