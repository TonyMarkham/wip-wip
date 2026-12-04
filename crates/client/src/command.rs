use crate::{
    ClientError, ClientResult, list_branches::list_branches, server_connection::ServerConnection,
};

use common::RepoUrl;

use clap::Subcommand;
use std::io::Write as _;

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
        }
        Ok(())
    }
}
