use std::io::{self, Read, Write};

// From the SSH agent protocol, draft-miller-ssh-agent, sections "Protocol
// Messages" (framing) and "Message numbers".
/// `SSH_AGENTC_REQUEST_IDENTITIES`: asks the agent to list its keys.
const REQUEST_IDENTITIES: u8 = 11;
/// `SSH_AGENT_IDENTITIES_ANSWER`: the agent's list of keys.
const IDENTITIES_ANSWER: u8 = 12;
/// A message is its length as a big-endian u32, then its bytes. This one is
/// a single byte: the message number.
const REQUEST: [u8; 5] = [0, 0, 0, 1, REQUEST_IDENTITIES];

/// What the SSH agent said when asked which keys it holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AgentStatus {
    /// Nothing answered where the agent should be.
    Unreachable,
    /// The agent holds no keys.
    NoKeys,
    /// The agent holds at least one key.
    HasKeys,
    /// Something answered, but not with a list of keys.
    Unreadable,
}

impl AgentStatus {
    /// Asks the agent on the other end of `stream` how many keys it holds.
    /// Reads only the start of the answer, never the keys themselves.
    pub(crate) fn ask(stream: &mut (impl Read + Write)) -> Self {
        match key_count(stream) {
            Ok(0) => Self::NoKeys,
            Ok(_) => Self::HasKeys,
            Err(e) => {
                tracing::debug!(error = %e, "the SSH agent didn't list its keys");
                Self::Unreadable
            }
        }
    }
}

/// Sends `REQUEST` and reads the key count from the answer.
fn key_count(stream: &mut (impl Read + Write)) -> io::Result<u32> {
    stream.write_all(&REQUEST)?;
    stream.flush()?;
    // The length comes first. A failure answer is one byte long, so the
    // message number must be checked before reading the count after it.
    let mut length = [0; 4];
    stream.read_exact(&mut length)?;
    let mut number = [0; 1];
    stream.read_exact(&mut number)?;
    let [number] = number;
    if number != IDENTITIES_ANSWER {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("the agent answered message {number}, not {IDENTITIES_ANSWER}"),
        ));
    }
    let mut count = [0; 4];
    stream.read_exact(&mut count)?;
    Ok(u32::from_be_bytes(count))
}
