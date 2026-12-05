use crate::{DistroName, WipTransportError, WipTransportResult};

// ---------------------------------------------------------------------------------------------- //

use std::process::{Child, Command, Output, Stdio};

/// The WSL launcher, found on `PATH`.
const WSL_EXE: &str = "wsl.exe";

/// Selects the distro a command runs in.
const DISTRIBUTION_FLAG: &str = "--distribution";

/// Sets the working directory the command starts in.
const CD_FLAG: &str = "--cd";

/// The working directory every distro command starts in: the user's home. `wsl.exe` expands `~`
/// itself, so relative paths given to distro commands are relative to the home folder.
const HOME_DIR: &str = "~";

/// Runs the program directly, without a shell, so arguments reach it unchanged.
const EXEC_FLAG: &str = "--exec";

/// The environment variable that makes `wsl.exe` write its own output as UTF-8 instead of
/// UTF-16. It is removed so `wsl.exe --list` always writes UTF-16.
const WSL_UTF8_VAR: &str = "WSL_UTF8";

/// The byte order mark that may start UTF-16 text. It is not part of the text.
const BYTE_ORDER_MARK: char = '\u{feff}';

/// The exit code with which `test` answers yes.
const TEST_TRUE_CODE: i32 = 0;

/// The exit code with which `test` answers no.
const TEST_FALSE_CODE: i32 = 1;

/// One `wsl.exe` invocation, built up and then run once.
#[derive(Debug)]
pub(crate) struct WslCommand {
    command: Command,
    /// The command line, for error messages.
    description: String,
}

impl WslCommand {
    /// `wsl.exe` with no arguments yet, for commands about WSL itself, such as `--list`.
    pub(crate) fn wsl() -> Self {
        let mut command = Command::new(WSL_EXE);
        command.env_remove(WSL_UTF8_VAR);
        Self {
            command,
            description: WSL_EXE.to_owned(),
        }
    }

    /// `wsl.exe` running `program` directly, without a shell, in `distro`, starting in the
    /// user's home folder.
    pub(crate) fn in_distro(distro: &DistroName, program: &str) -> Self {
        Self::wsl()
            .arg(DISTRIBUTION_FLAG)
            .arg(distro.as_str())
            .arg(CD_FLAG)
            .arg(HOME_DIR)
            .arg(EXEC_FLAG)
            .arg(program)
    }

    /// Adds one argument.
    #[must_use]
    pub(crate) fn arg(mut self, arg: &str) -> Self {
        self.command.arg(arg);
        self.description.push(' ');
        self.description.push_str(arg);
        self
    }

    /// Runs a `wsl.exe` command whose stdout is written by `wsl.exe` itself, which writes
    /// UTF-16LE, and returns that output decoded.
    pub(crate) fn run_for_utf16(self) -> WipTransportResult<String> {
        let (description, output) = self.run_to_success()?;
        decode_utf16le(&output.stdout).ok_or_else(|| {
            WipTransportError::decode(format!(
                "failed to decode the output of `{description}`: it is not valid UTF-16LE text \
                 ({} bytes)",
                output.stdout.len()
            ))
        })
    }

    /// Runs a program in a distro and returns its stdout, which Linux programs write as UTF-8,
    /// with surrounding whitespace removed.
    pub(crate) fn run_for_utf8(self) -> WipTransportResult<String> {
        let (description, output) = self.run_to_success()?;
        String::from_utf8(output.stdout)
            .map(|stdout| stdout.trim().to_owned())
            .map_err(|e| {
                WipTransportError::decode(format!(
                    "failed to decode the UTF-8 output of `{description}`: {e}"
                ))
            })
    }

    /// Runs `test` in a distro and returns its answer: exit code 0 is yes, 1 is no. Any other
    /// exit, including `wsl.exe` itself failing, is an error.
    pub(crate) fn run_test(self) -> WipTransportResult<bool> {
        let (description, output) = self.run()?;
        match output.status.code() {
            Some(TEST_TRUE_CODE) => Ok(true),
            Some(TEST_FALSE_CODE) => Ok(false),
            _ => Err(failure(&description, &output)),
        }
    }

    /// Starts the command with its stdin and stdout piped to this process, and its stderr shared
    /// with this process so the remote side's errors reach the user.
    pub(crate) fn spawn_piped(mut self) -> WipTransportResult<Child> {
        tracing::debug!(command = %self.description, "spawning");
        self.command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| {
                WipTransportError::io(format!("failed to start `{}`: {e}", self.description))
            })
    }

    /// Runs the command to completion, failing unless it exits successfully.
    fn run_to_success(self) -> WipTransportResult<(String, Output)> {
        let (description, output) = self.run()?;
        if !output.status.success() {
            return Err(failure(&description, &output));
        }
        Ok((description, output))
    }

    /// Runs the command to completion with no stdin, capturing stdout and stderr.
    fn run(mut self) -> WipTransportResult<(String, Output)> {
        tracing::debug!(command = %self.description, "running");
        let output = self
            .command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| {
                WipTransportError::io(format!("failed to run `{}`: {e}", self.description))
            })?;
        Ok((self.description, output))
    }
}

/// The error for a command that exited with a failure, holding its exit status and stderr.
fn failure(description: &str, output: &Output) -> WipTransportError {
    let stderr = decode_stderr(&output.stderr);
    WipTransportError::command(format!(
        "failed to run `{description}`: it exited with {}: {}",
        output.status,
        stderr.trim()
    ))
}

/// Decodes UTF-16LE bytes, dropping a leading byte order mark. Returns `None` when the bytes are
/// not valid UTF-16LE: an odd number of bytes, or an unpaired surrogate.
fn decode_utf16le(bytes: &[u8]) -> Option<String> {
    let (units, remainder) = bytes.as_chunks::<{ size_of::<u16>() }>();
    if !remainder.is_empty() {
        return None;
    }
    let mut text = char::decode_utf16(units.iter().copied().map(u16::from_le_bytes))
        .collect::<Result<String, _>>()
        .ok()?;
    if text.starts_with(BYTE_ORDER_MARK) {
        text.drain(..BYTE_ORDER_MARK.len_utf8());
    }
    Some(text)
}

/// Decodes a command's stderr for an error message. Messages from `wsl.exe` itself are UTF-16LE,
/// and messages from Linux programs are UTF-8; UTF-16 text in these messages is mostly ASCII, so
/// it has zero bytes, which UTF-8 text does not. Invalid sequences are replaced, since the text is
/// only shown to the user.
fn decode_stderr(bytes: &[u8]) -> String {
    if bytes.contains(&0)
        && let Some(text) = decode_utf16le(bytes)
    {
        return text;
    }
    String::from_utf8_lossy(bytes).into_owned()
}
