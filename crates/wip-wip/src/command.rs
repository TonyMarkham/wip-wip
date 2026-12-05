use crate::{
    config::Config, distro_name::DistroName, error::Result, server_manager::ServerManager,
    ssh::SshSession,
};

use clap::Subcommand;

/// What to do.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Install wip-wip-server in a WSL distro, start it if needed, and print
    /// its health.
    Wsl {
        /// Name of the WSL distro, as `wsl --list` shows it.
        distro: DistroName,
    },
}

impl Command {
    /// Runs the command.
    pub(crate) async fn run(&self, config: &Config) -> Result<()> {
        match self {
            Self::Wsl { distro } => {
                let session = SshSession::connect(&config.wsl).await?;
                let health = ServerManager::new(&session, &config.server)
                    .await?
                    .ensure_running()
                    .await?;
                println!("{distro}: wip-wip-server {health}");
                session.close().await
            }
        }
    }
}
