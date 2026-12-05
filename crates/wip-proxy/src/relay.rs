use crate::{WipProxyError, WipProxyResult};

// ---------------------------------------------------------------------------------------------- //

use std::{
    io::{self, ErrorKind, Read, Write},
    net::Shutdown,
    os::unix::net::UnixStream,
    thread,
};

/// The size of the buffer each copy direction reads into, in bytes.
const BUFFER_LEN: usize = 16 * 1024;

/// The name of the thread that copies stdin to the socket, shown in panics and debuggers.
const UPSTREAM_THREAD_NAME: &str = "wip-proxy-stdin";

/// Copies raw bytes between this process's stdio and a connected Unix socket, without
/// interpreting them.
///
/// Bytes read from stdin are written to the socket, and bytes read from the socket are written to
/// stdout and flushed at once, so the client on the other side of `wsl.exe` sees them without
/// delay.
#[derive(Debug)]
pub struct Relay {
    socket: UnixStream,
}

impl Relay {
    /// Builds a relay for an already connected `socket`.
    pub const fn new(socket: UnixStream) -> Self {
        Self { socket }
    }

    /// Copies bytes in both directions until the socket closes.
    ///
    /// When stdin ends, the socket's write half is shut down so the server sees the end of the
    /// stream; the relay then keeps copying the server's remaining bytes to stdout until the server
    /// closes the socket.
    ///
    /// # Errors
    ///
    /// Returns [`WipProxyError::Io`] when reading or writing stdio or the socket fails, and
    /// [`WipProxyError::Thread`] when the stdin thread cannot be started or panics.
    pub fn run(self) -> WipProxyResult<()> {
        let mut socket_writer = self.socket.try_clone().map_err(|e| {
            WipProxyError::io(format!("failed to clone the server socket handle: {e}"))
        })?;

        let upstream = thread::Builder::new()
            .name(UPSTREAM_THREAD_NAME.to_owned())
            .spawn(move || copy_stdin_to_socket(&mut socket_writer))
            .map_err(|e| {
                WipProxyError::thread(format!(
                    "failed to start the {UPSTREAM_THREAD_NAME} thread: {e}"
                ))
            })?;

        let downstream = copy_socket_to_stdout(&self.socket);
        tracing::debug!("server closed the socket");

        // The server closes the socket only after it has read the end of stdin, so the stdin thread
        // has normally finished. If it has not (the server closed first), it is blocked reading
        // stdin, and the process exits without waiting for it.
        if !upstream.is_finished() {
            return downstream;
        }
        let upstream = upstream.join().map_err(|_| {
            WipProxyError::thread(format!(
                "failed to join the {UPSTREAM_THREAD_NAME} thread: it panicked"
            ))
        })?;

        match (downstream, upstream) {
            (Err(downstream), Err(upstream)) => {
                tracing::error!(error = %upstream, "copying stdin to the server socket failed");
                Err(downstream)
            }
            (Err(e), Ok(())) | (Ok(()), Err(e)) => Err(e),
            (Ok(()), Ok(())) => Ok(()),
        }
    }
}

/// Copies stdin to the socket until stdin ends, then shuts down the socket's write half.
fn copy_stdin_to_socket(socket: &mut UnixStream) -> WipProxyResult<()> {
    let mut stdin = io::stdin().lock();
    let mut buffer = [0_u8; BUFFER_LEN];
    loop {
        let read = match stdin.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(WipProxyError::io(format!("failed to read stdin: {e}"))),
        };
        socket.write_all(&buffer[..read]).map_err(|e| {
            WipProxyError::io(format!(
                "failed to write {read} bytes to the server socket: {e}"
            ))
        })?;
    }

    tracing::debug!("stdin ended; shutting down the socket's write half");
    socket.shutdown(Shutdown::Write).map_err(|e| {
        WipProxyError::io(format!(
            "failed to shut down the server socket's write half: {e}"
        ))
    })
}

/// Copies the socket to stdout until the server closes the socket, flushing after every read.
fn copy_socket_to_stdout(mut socket: &UnixStream) -> WipProxyResult<()> {
    let mut stdout = io::stdout().lock();
    let mut buffer = [0_u8; BUFFER_LEN];
    loop {
        let read = match socket.read(&mut buffer) {
            Ok(0) => return Ok(()),
            Ok(read) => read,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => {
                return Err(WipProxyError::io(format!(
                    "failed to read the server socket: {e}"
                )));
            }
        };
        stdout.write_all(&buffer[..read]).map_err(|e| {
            WipProxyError::io(format!("failed to write {read} bytes to stdout: {e}"))
        })?;
        // Stdout is line buffered, and frames are binary, so flush every chunk.
        stdout
            .flush()
            .map_err(|e| WipProxyError::io(format!("failed to flush stdout: {e}")))?;
    }
}
