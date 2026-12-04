use std::fmt::{Debug, Formatter, Result as FormatResult};

/// A user name and a password or token, offered to an HTTPS remote.
///
/// `Debug` leaves the password out, so a logged value never leaks it. Not
/// `Clone` or `PartialEq`: a secret is moved, never copied or compared.
pub struct Login {
    username: String,
    password: String,
}

impl Login {
    /// A login for `username`, with `password` or a token.
    #[must_use]
    pub fn new(username: impl Into<String>, password: impl Into<String>) -> Self {
        Self {
            username: username.into(),
            password: password.into(),
        }
    }

    /// The user name.
    #[must_use]
    pub fn username(&self) -> &str {
        &self.username
    }

    /// The password or token. Only this crate reads it, to sign in.
    #[must_use]
    pub(crate) fn password(&self) -> &str {
        &self.password
    }
}

impl Debug for Login {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        formatter
            .debug_struct("Login")
            .field("username", &self.username)
            .finish_non_exhaustive()
    }
}
