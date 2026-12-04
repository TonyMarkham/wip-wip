use std::fmt::{Display, Formatter, Result as FormatResult};

/// Shows a `git2::Error` on one line, with its class and code.
///
/// git2's own `Display` keeps the trailing newline of the message the
/// remote sent, which breaks the error onto two lines.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Git2Message<'a>(pub(crate) &'a git2::Error);

impl Display for Git2Message<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        let Self(error) = self;
        write!(
            formatter,
            "{} (class {:?}, code {:?})",
            error.message().trim_end(),
            error.class(),
            error.code()
        )
    }
}
