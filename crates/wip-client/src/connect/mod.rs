//! The `connect` subcommand: list the distros to connect to, or install the server into one,
//! start it and check its health.

pub(crate) mod connect_command;
pub(crate) mod health_check;
pub(crate) mod health_report;
pub(crate) mod server_binary;

// ---------------------------------------------------------------------------------------------- //

pub(crate) use crate::connect::{
    connect_command::ConnectCommand, health_check::HealthCheck, health_report::HealthReport,
    server_binary::ServerBinary,
};
