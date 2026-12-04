//! What the client can ask the server for: [`Command`] is the subcommand
//! the user typed, and runs it. A command that may need a login has a file
//! of its own here, beside it.

mod command;
mod fetch;
mod list_branches;

pub(crate) use crate::commands::command::Command;
