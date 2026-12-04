use crate::Login;

use std::fmt::{Debug, Formatter, Result as FormatResult};

/// Shows the user name and leaves the password out, so a logged request
/// never leaks it.
impl Debug for Login {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        formatter
            .debug_struct("Login")
            .field("username", &self.username)
            .finish_non_exhaustive()
    }
}
