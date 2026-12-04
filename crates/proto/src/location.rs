use crate::ErrorLocation;

use std::fmt::{Display, Formatter, Result as FormatResult};

impl From<error_location::ErrorLocation> for ErrorLocation {
    fn from(location: error_location::ErrorLocation) -> Self {
        Self {
            file: location.file.to_owned(),
            line: location.line,
            column: location.column,
        }
    }
}

/// Same `[file:line:column]` form as `error_location::ErrorLocation`.
impl Display for ErrorLocation {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        write!(formatter, "[{}:{}:{}]", self.file, self.line, self.column)
    }
}
