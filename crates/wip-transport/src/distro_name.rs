use crate::{WipTransportError, WipTransportResult};

// ---------------------------------------------------------------------------------------------- //

use std::{fmt, str::FromStr};

/// The name of a WSL distro, as `wsl.exe --list` prints it and `wsl.exe --distribution` takes it.
///
/// A valid name is not empty, has no leading or trailing whitespace and has no control
/// characters. It is not necessarily an installed distro: check that with
/// [`InstalledDistros::contains`](crate::InstalledDistros::contains).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DistroName(String);

impl DistroName {
    /// The name as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for DistroName {
    type Error = WipTransportError;

    /// # Errors
    ///
    /// Returns [`WipTransportError::InvalidDistroName`] when `name` is empty, has leading or
    /// trailing whitespace, or has a control character.
    fn try_from(name: String) -> WipTransportResult<Self> {
        if name.is_empty() {
            return Err(WipTransportError::invalid_distro_name(
                "a distro name must not be empty".to_owned(),
            ));
        }
        if name.trim() != name {
            return Err(WipTransportError::invalid_distro_name(format!(
                "distro name {name:?} must not have leading or trailing whitespace"
            )));
        }
        if name.chars().any(char::is_control) {
            return Err(WipTransportError::invalid_distro_name(format!(
                "distro name {name:?} must not have control characters"
            )));
        }
        Ok(Self(name))
    }
}

impl FromStr for DistroName {
    type Err = WipTransportError;

    fn from_str(name: &str) -> WipTransportResult<Self> {
        Self::try_from(name.to_owned())
    }
}

impl AsRef<str> for DistroName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DistroName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
