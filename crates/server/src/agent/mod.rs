//! The SSH agent, asked directly after a failed SSH sign-in. libgit2 reports
//! every agent problem the same way ("error authenticating"), so this is how
//! the server tells "no agent" from "no keys" from "keys refused".

mod agent_status;
mod ssh_agent;

pub(crate) use crate::agent::{agent_status::AgentStatus, ssh_agent::SshAgent};
