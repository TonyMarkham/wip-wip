use interprocess::local_socket::{
    tokio::{Listener, Stream},
    traits::tokio::Listener as _,
};
use std::{io, time::Duration};

/// How long to wait before accepting again after an error that isn't about
/// a single connection, so a lasting failure doesn't spin the CPU. axum's own
/// TCP listener waits the same time.
const ACCEPT_RETRY_DELAY: Duration = Duration::from_secs(1);

/// A local socket listener that `axum::serve` accepts.
///
/// axum only implements its `Listener` trait for TCP and for tokio's Unix
/// listener. This wrapper implements it for `interprocess`'s tokio listener,
/// which is a named pipe on Windows and a Unix domain socket elsewhere.
#[derive(Debug)]
pub struct LocalSocketListener {
    inner: Listener,
}

impl From<Listener> for LocalSocketListener {
    fn from(inner: Listener) -> Self {
        Self { inner }
    }
}

impl axum::serve::Listener for LocalSocketListener {
    type Io = Stream;
    /// Local sockets have no peer address.
    type Addr = ();

    /// axum's trait can't return an error here, so this keeps accepting
    /// until a connection arrives, logging each failure.
    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        loop {
            match self.inner.accept().await {
                Ok(stream) => return (stream, ()),
                Err(e) if is_connection_error(&e) => {
                    tracing::debug!(error = %e, "a local socket connection failed before it was accepted");
                }
                Err(e) => {
                    tracing::error!(error = %e, "accepting a local socket connection failed");
                    tokio::time::sleep(ACCEPT_RETRY_DELAY).await;
                }
            }
        }
    }

    fn local_addr(&self) -> io::Result<Self::Addr> {
        Ok(())
    }
}

/// Errors that only concern the one connection being accepted. The listener
/// can try again at once.
fn is_connection_error(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        io::ErrorKind::ConnectionRefused
            | io::ErrorKind::ConnectionAborted
            | io::ErrorKind::ConnectionReset
    )
}
