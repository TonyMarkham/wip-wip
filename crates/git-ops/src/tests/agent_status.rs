use crate::credentials::agent::AgentStatus;

use std::io::{self, Cursor, Read, Write};

/// What the client sends: length 1, then `SSH_AGENTC_REQUEST_IDENTITIES` (11).
const REQUEST: [u8; 5] = [0, 0, 0, 1, 11];
/// `SSH_AGENT_IDENTITIES_ANSWER`.
const IDENTITIES_ANSWER: u8 = 12;
/// `SSH_AGENT_FAILURE`.
const FAILURE: u8 = 5;

/// An agent that plays back a fixed answer and records what it was sent.
struct FakeAgent {
    answer: Cursor<Vec<u8>>,
    sent: Vec<u8>,
}

impl FakeAgent {
    fn answering(answer: Vec<u8>) -> Self {
        Self {
            answer: Cursor::new(answer),
            sent: Vec::new(),
        }
    }
}

impl Read for FakeAgent {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.answer.read(buffer)
    }
}

impl Write for FakeAgent {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.sent.write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// An identities answer for `count` keys, without the keys themselves: the
/// status never reads past the count.
fn identities_answer(count: u32) -> Vec<u8> {
    let mut answer = vec![0, 0, 0, 0, IDENTITIES_ANSWER];
    answer.extend_from_slice(&count.to_be_bytes());
    answer
}

#[test]
fn given_an_agent_with_keys_when_asked_then_it_has_keys_and_got_the_identities_request() {
    // given
    let mut agent = FakeAgent::answering(identities_answer(2));

    // when
    let status = AgentStatus::ask(&mut agent);

    // then
    assert_eq!(status, AgentStatus::HasKeys);
    assert_eq!(agent.sent, REQUEST);
}

#[test]
fn given_an_empty_agent_when_asked_then_it_has_no_keys() {
    // given
    let mut agent = FakeAgent::answering(identities_answer(0));

    // when
    let status = AgentStatus::ask(&mut agent);

    // then
    assert_eq!(status, AgentStatus::NoKeys);
}

#[test]
fn given_an_agent_answering_failure_when_asked_then_it_is_unreadable() {
    // given
    let mut agent = FakeAgent::answering(vec![0, 0, 0, 1, FAILURE]);

    // when
    let status = AgentStatus::ask(&mut agent);

    // then
    assert_eq!(status, AgentStatus::Unreadable);
}

#[test]
fn given_an_answer_cut_short_when_asked_then_it_is_unreadable() {
    // given
    let mut agent = FakeAgent::answering(vec![0, 0, 0, 5, IDENTITIES_ANSWER, 0]);

    // when
    let status = AgentStatus::ask(&mut agent);

    // then
    assert_eq!(status, AgentStatus::Unreadable);
}
