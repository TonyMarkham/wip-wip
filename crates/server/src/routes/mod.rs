//! What the server answers: [`router()`] maps each path to its handler, one
//! file per endpoint, beside the helpers only handlers use (checking a
//! request's login, converting between git-ops and proto types).

mod fetch;
mod get_branches;
mod health;
mod login_only_for_https;
pub(crate) mod proto_convert;
mod router;

pub(crate) use crate::routes::{
    fetch::fetch, get_branches::get_branches, health::health,
    login_only_for_https::login_only_for_https, router::router,
};
