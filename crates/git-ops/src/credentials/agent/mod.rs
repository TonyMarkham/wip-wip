//! The SSH agent, asked directly after a failed SSH sign-in. libgit2 reports
//! every agent problem the same way ("error authenticating"), so this is how
//! sign-in tells "no agent" from "no keys" from "keys refused".
//!
//! This speaks the SSH agent protocol, not git. It lives in this crate only
//! because sign-in is its one user; it can move out if anything else needs
//! it.

mod agent_status;
mod ssh_agent;

pub(crate) use crate::credentials::agent::{agent_status::AgentStatus, ssh_agent::SshAgent};
