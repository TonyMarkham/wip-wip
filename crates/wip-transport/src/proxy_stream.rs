use crate::{WipTransportError, WipTransportResult};

// ---------------------------------------------------------------------------------------------- //

use std::{
    io::{self, Read, Write},
    process::{Child, ChildStdin, ChildStdout},
};

/// The stdin and stdout of the `wsl.exe` child process running the server's `proxy` subcommand,
/// as one byte stream: writes go to its stdin, reads come from its stdout.
///
/// This is the only channel to the server; no TCP port is opened. Call [`ProxyStream::finish`]
/// when done, so the proxy sees the end of its stdin and exits.
#[derive(Debug)]
pub struct ProxyStream {
    child: Child,
    stdin: ChildStdin,
    stdout: ChildStdout,
}

impl ProxyStream {
    /// Takes the piped stdin and stdout of `child`. If either is missing, the child is killed.
    pub(crate) fn new(mut child: Child) -> WipTransportResult<Self> {
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            if let Err(e) = child.kill() {
                tracing::error!(error = %e, "failed to kill the proxy process");
            }
            return Err(WipTransportError::io(
                "failed to connect to the proxy process: its stdin or stdout is not piped"
                    .to_owned(),
            ));
        };
        Ok(Self {
            child,
            stdin,
            stdout,
        })
    }

    /// Closes the proxy's stdin, so it ends its connection to the server and exits, then waits
    /// for it.
    ///
    /// # Errors
    ///
    /// Returns [`WipTransportError::Io`] when waiting fails, and [`WipTransportError::Command`]
    /// when the proxy exits with a failure.
    pub fn finish(self) -> WipTransportResult<()> {
        let Self {
            mut child,
            stdin,
            stdout,
        } = self;
        drop(stdin);
        let status = child.wait().map_err(|e| {
            WipTransportError::io(format!("failed to wait for the proxy process: {e}"))
        })?;
        drop(stdout);
        if !status.success() {
            return Err(WipTransportError::command(format!(
                "failed to close the proxy: it exited with {status}"
            )));
        }
        Ok(())
    }
}

impl Read for ProxyStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.stdout.read(buf)
    }
}

impl Write for ProxyStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.stdin.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stdin.flush()
    }
}
