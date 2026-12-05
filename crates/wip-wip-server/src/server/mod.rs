//! The server: arguments, health endpoint, pid file and serving loop.

mod args;
mod error;
mod health;
mod health_status;
mod pid_file;
mod serve;

pub(crate) use crate::server::{
    args::Args,
    health::{VERSION, get_health},
    health_status::HealthStatus,
    serve::run,
};
