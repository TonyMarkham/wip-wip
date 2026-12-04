use crate::{get_branches::get_branches, health::health};

use common::{GET_BRANCHES_PATH, HEALTH_PATH};

use axum::{
    Router,
    routing::{get, post},
};

/// Every route the server answers.
pub(crate) fn router() -> Router {
    Router::new()
        .route(HEALTH_PATH, get(health))
        .route(GET_BRANCHES_PATH, post(get_branches))
}
