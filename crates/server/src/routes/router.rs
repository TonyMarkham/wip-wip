use crate::routes::{fetch, get_branches, health};

use common::{FETCH_PATH, GET_BRANCHES_PATH, HEALTH_PATH};

use axum::{
    Router,
    routing::{get, post},
};

/// Every route the server answers.
pub(crate) fn router() -> Router {
    Router::new()
        .route(HEALTH_PATH, get(health))
        .route(GET_BRANCHES_PATH, post(get_branches))
        .route(FETCH_PATH, post(fetch))
}
