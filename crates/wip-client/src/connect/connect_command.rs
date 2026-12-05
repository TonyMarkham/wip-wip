use crate::{
    WipClientError, WipClientResult,
    connect::{HealthCheck, HealthReport, ServerBinary},
};

// ---------------------------------------------------------------------------------------------- //

use wip_transport::{Distro, DistroName, InstalledDistros};

use std::io::{self, Write};

/// The name this binary is run as, used in the command lines it prints.
const BIN_NAME: &str = env!("CARGO_BIN_NAME");

/// The subcommand whose command lines are printed. It must match
/// [`Command::Connect`](crate::args::Command::Connect).
const CONNECT_SUBCOMMAND: &str = "connect";

/// Prints the machine hardware name.
const UNAME: &str = "uname";

/// Makes `uname` print only the machine hardware name, such as `x86_64` or `aarch64`.
const UNAME_MACHINE_FLAG: &str = "-m";

/// The only architecture the server is built for (`x86_64-unknown-linux-musl`), as `uname -m`
/// prints it.
const SUPPORTED_ARCH: &str = "x86_64";

/// The `connect` subcommand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConnectCommand {
    distro: Option<DistroName>,
}

impl ConnectCommand {
    /// Builds the subcommand for `distro`, or for listing the distros when it is `None`.
    pub(crate) const fn new(distro: Option<DistroName>) -> Self {
        Self { distro }
    }

    /// Without a distro, prints one `wip-client connect <DISTRO>` line per installed distro. With
    /// one, connects to it and prints the result of /health.
    pub(crate) fn run(self) -> WipClientResult<()> {
        let installed = InstalledDistros::query().map_err(|e| {
            WipClientError::transport(format!("failed to list the installed WSL distros: {e}"))
        })?;

        let mut stdout = io::stdout().lock();
        match self.distro {
            None => {
                for name in &installed {
                    writeln!(stdout, "{BIN_NAME} {CONNECT_SUBCOMMAND} {name}").map_err(|e| {
                        WipClientError::output(format!(
                            "failed to write the connect command for {name}: {e}"
                        ))
                    })?;
                }
            }
            Some(name) => {
                let report = connect(&installed, name)?;
                writeln!(stdout, "{report}").map_err(|e| {
                    WipClientError::output(format!("failed to write the /health result: {e}"))
                })?;
            }
        }
        stdout
            .flush()
            .map_err(|e| WipClientError::output(format!("failed to flush stdout: {e}")))
    }
}

/// Installs the server into the distro called `name` if needed, starts it through its proxy, and
/// calls /health.
fn connect(installed: &InstalledDistros, name: DistroName) -> WipClientResult<HealthReport> {
    if !installed.contains(&name) {
        let names = installed
            .iter()
            .map(DistroName::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        return Err(WipClientError::unknown_distro(format!(
            "failed to connect to {name}: it is not an installed WSL distro (installed: {names})"
        )));
    }
    let distro = Distro::new(name);

    check_arch(&distro)?;

    let binary = ServerBinary::locate()?;
    let install_path = binary.install_path();
    let is_installed = distro.is_executable(&install_path).map_err(|e| {
        WipClientError::transport(format!(
            "failed to check for {install_path} in {}: {e}",
            distro.name()
        ))
    })?;
    if is_installed {
        tracing::info!(distro = %distro.name(), path = %install_path, "server already installed");
    } else {
        tracing::info!(distro = %distro.name(), path = %install_path, "installing the server");
        distro
            .copy_file_in(binary.path(), &install_path)
            .map_err(|e| {
                WipClientError::transport(format!(
                    "failed to install {} into {} at {install_path}: {e}",
                    binary.path().display(),
                    distro.name()
                ))
            })?;
    }

    let stream = distro.spawn_proxy(&install_path).map_err(|e| {
        WipClientError::transport(format!(
            "failed to start the proxy {install_path} in {}: {e}",
            distro.name()
        ))
    })?;
    HealthCheck::new(stream).run()
}

/// Fails unless the distro's architecture is [`SUPPORTED_ARCH`].
fn check_arch(distro: &Distro) -> WipClientResult<()> {
    let arch = distro.run(UNAME, &[UNAME_MACHINE_FLAG]).map_err(|e| {
        WipClientError::transport(format!(
            "failed to read the architecture of {}: {e}",
            distro.name()
        ))
    })?;
    if arch != SUPPORTED_ARCH {
        return Err(WipClientError::unsupported_arch(format!(
            "failed to connect to {}: its architecture is {arch}, and only {SUPPORTED_ARCH} \
             distros are supported",
            distro.name()
        )));
    }
    Ok(())
}
