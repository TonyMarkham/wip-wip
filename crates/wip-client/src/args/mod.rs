//! The command line of `wip-client`.

pub(crate) mod cli_args;
pub(crate) mod command;

// ---------------------------------------------------------------------------------------------- //

pub(crate) use crate::args::{cli_args::CliArgs, command::Command};
