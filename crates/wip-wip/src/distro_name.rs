use crate::error::{Error, Result};

use std::{fmt, str::FromStr};

/// The name of a WSL distro, never empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DistroName(String);

impl FromStr for DistroName {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let name = s.trim();
        if name.is_empty() {
            return Err(Error::argument("distro name is empty"));
        }
        Ok(Self(name.to_owned()))
    }
}

impl fmt::Display for DistroName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
