use crate::{DistroName, WipTransportResult, wsl_command::WslCommand};

// ---------------------------------------------------------------------------------------------- //

use std::slice;

/// Lists the installed distros.
const LIST_FLAG: &str = "--list";

/// Prints only the distro names, one per line, with no header and no default marker.
const QUIET_FLAG: &str = "--quiet";

/// The WSL distros installed for the current Windows user, in the order `wsl.exe --list` prints
/// them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InstalledDistros {
    names: Vec<DistroName>,
}

impl InstalledDistros {
    /// Asks `wsl.exe --list --quiet` for the installed distros. Its output is UTF-16LE, which is
    /// decoded here.
    ///
    /// # Errors
    ///
    /// Returns [`WipTransportError::Io`](crate::WipTransportError::Io) when `wsl.exe` cannot be
    /// run, [`WipTransportError::Command`](crate::WipTransportError::Command) when it fails (it
    /// does when no distro is installed), [`WipTransportError::Decode`](crate::WipTransportError::Decode)
    /// when its output is not UTF-16LE, and
    /// [`WipTransportError::InvalidDistroName`](crate::WipTransportError::InvalidDistroName) when
    /// a listed name is not valid.
    pub fn query() -> WipTransportResult<Self> {
        let output = WslCommand::wsl()
            .arg(LIST_FLAG)
            .arg(QUIET_FLAG)
            .run_for_utf16()?;
        let names = output
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::parse)
            .collect::<WipTransportResult<Vec<DistroName>>>()?;
        Ok(Self { names })
    }

    /// Whether `name` is an installed distro. Names are compared exactly.
    pub fn contains(&self, name: &DistroName) -> bool {
        self.names.contains(name)
    }

    /// Whether no distro is installed.
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// The installed distros' names.
    pub fn iter(&self) -> slice::Iter<'_, DistroName> {
        self.names.iter()
    }
}

impl<'a> IntoIterator for &'a InstalledDistros {
    type Item = &'a DistroName;
    type IntoIter = slice::Iter<'a, DistroName>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
