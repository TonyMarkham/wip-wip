//! Conversions between git-ops' types and the wire format.
//!
//! Plain functions, not `From` impls: the server owns neither side, so the
//! orphan rule forbids those. The wire types are written `proto::…` in
//! full, because several share a name with a git-ops type.

use git_ops::{
    Branch, CredentialsNeeded, FetchSummary, Login, RefChange, RefUpdate, RemoteOutcome,
};

use std::path::PathBuf;

/// The login a request carried, for git-ops to offer the remote.
#[must_use]
pub(crate) fn login(wire: proto::Login) -> Login {
    Login::new(wire.username, wire.password)
}

/// What `POST /get-branches` answers with, when the git work didn't fail.
#[must_use]
pub(crate) fn get_branches_outcome(
    outcome: RemoteOutcome<Vec<Branch>>,
) -> proto::GetBranchesOutcome {
    match outcome {
        RemoteOutcome::Done(branches) => proto::GetBranchesOutcome::Branches(proto::Branches {
            branches: branches.into_iter().map(branch).collect(),
        }),
        RemoteOutcome::CredentialsNeeded(needed) => {
            proto::GetBranchesOutcome::CredentialsNeeded(credentials_needed(needed))
        }
    }
}

/// What `POST /fetch` answers with, when the git work didn't fail.
#[must_use]
pub(crate) fn fetch_outcome(outcome: RemoteOutcome<FetchSummary>) -> proto::FetchOutcome {
    match outcome {
        RemoteOutcome::Done(summary) => proto::FetchOutcome::Summary(proto::FetchSummary {
            updates: summary.updates.into_iter().map(ref_update).collect(),
        }),
        RemoteOutcome::CredentialsNeeded(needed) => {
            proto::FetchOutcome::CredentialsNeeded(credentials_needed(needed))
        }
    }
}

fn branch(branch: Branch) -> proto::Branch {
    proto::Branch {
        name: branch.name.into_string(),
        commit: branch.commit.to_string(),
    }
}

/// The wire has an optional ID on each side where git-ops has one variant
/// per kind of change.
fn ref_update(update: RefUpdate) -> proto::RefUpdate {
    let (old, new) = match update.change {
        RefChange::Created { new } => (None, Some(new)),
        RefChange::Moved { old, new } => (Some(old), Some(new)),
        RefChange::Deleted { old } => (Some(old), None),
    };
    proto::RefUpdate {
        name: update.name.into_string(),
        old: old.map(|id| id.to_string()),
        new: new.map(|id| id.to_string()),
    }
}

/// The wire splits each case into a reason and an optional agent location.
/// The reason is never `Unspecified`: that is only what an unset wire field
/// decodes to.
fn credentials_needed(needed: CredentialsNeeded) -> proto::CredentialsNeeded {
    let (reason, agent): (proto::CredentialsReason, Option<PathBuf>) = match needed {
        CredentialsNeeded::NoLogin => (proto::CredentialsReason::NoLogin, None),
        CredentialsNeeded::SentLoginRefused => (proto::CredentialsReason::SentLoginRefused, None),
        CredentialsNeeded::SavedLoginRefused => (proto::CredentialsReason::SavedLoginRefused, None),
        CredentialsNeeded::NoSshAgent { agent } => (proto::CredentialsReason::NoSshAgent, agent),
        CredentialsNeeded::SshAgentEmpty { agent } => {
            (proto::CredentialsReason::SshAgentEmpty, Some(agent))
        }
        CredentialsNeeded::SshKeysRefused { agent } => {
            (proto::CredentialsReason::SshKeysRefused, Some(agent))
        }
        CredentialsNeeded::SshAgentUnreadable { agent } => {
            (proto::CredentialsReason::SshAgentUnreadable, Some(agent))
        }
    };
    proto::CredentialsNeeded {
        reason: reason.into(),
        ssh_agent: agent.map(|path| path.display().to_string()),
    }
}
