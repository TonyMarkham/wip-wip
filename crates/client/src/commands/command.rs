use crate::{
    ClientError, ClientResult,
    commands::{fetch::fetch, list_branches::list_branches},
    server_connection::ServerConnection,
};

use common::RepoUrl;

use clap::Subcommand;
use std::{io::Write as _, path::PathBuf};

/// The remote `fetch` uses when none is named, as `git fetch` does.
const DEFAULT_REMOTE: &str = "origin";
/// Stands for the side of a ref update that has no object.
const NO_OBJECT: &str = "(none)";

/// What to ask the server.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Shows that the server is running, and its process ID.
    Health,
    /// Lists the branches a repository has right now. The server reads them
    /// over SSH with your SSH agent's key, or over HTTPS with git's
    /// credential helper, as the URL's form says. When an HTTPS remote needs
    /// a login nobody saved, asks you for one.
    Git {
        /// Address of the repository, such as `git@github.com:owner/repo.git`
        /// or `https://github.com/owner/repo.git`
        url: RepoUrl,
    },
    /// Fetches a remote into a local repository, as `git fetch` does, and
    /// prints each ref that changed as `old new name`. The remote's URL and
    /// refspecs come from the repository's config. When an HTTPS remote
    /// needs a login nobody saved, asks you for one.
    Fetch {
        /// Path of the repository: its working folder or a bare repository
        repo: PathBuf,
        /// Name of the repository's remote to fetch from
        #[arg(long, default_value = DEFAULT_REMOTE)]
        remote: String,
    },
}

impl Command {
    /// Sends this command's request and prints the reply.
    pub(crate) async fn execute(self) -> ClientResult<()> {
        let mut server = ServerConnection::connect_or_spawn().await?;
        match self {
            Self::Health => {
                let health = server.health().await?;
                let mut stdout = std::io::stdout().lock();
                writeln!(stdout, "server: running, pid {}", health.pid)
                    .map_err(|e| ClientError::output(format!("failed to write to stdout: {e}")))?;
                if let Some(message) = health.message {
                    writeln!(stdout, "message: {message}").map_err(|e| {
                        ClientError::output(format!("failed to write to stdout: {e}"))
                    })?;
                }
            }
            Self::Git { url } => {
                let branches = list_branches(&mut server, &url).await?;
                let mut stdout = std::io::stdout().lock();
                for branch in branches {
                    writeln!(stdout, "{} {}", branch.commit, branch.name).map_err(|e| {
                        ClientError::output(format!("failed to write to stdout: {e}"))
                    })?;
                }
            }
            Self::Fetch { repo, remote } => {
                let summary = fetch(&mut server, &repo, &remote).await?;
                let mut stdout = std::io::stdout().lock();
                if summary.updates.is_empty() {
                    writeln!(stdout, "already up to date").map_err(|e| {
                        ClientError::output(format!("failed to write to stdout: {e}"))
                    })?;
                }
                for update in summary.updates {
                    let old = update.old.as_deref().unwrap_or(NO_OBJECT);
                    let new = update.new.as_deref().unwrap_or(NO_OBJECT);
                    writeln!(stdout, "{old} {new} {}", update.name).map_err(|e| {
                        ClientError::output(format!("failed to write to stdout: {e}"))
                    })?;
                }
            }
        }
        Ok(())
    }
}
