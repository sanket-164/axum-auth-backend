use crate::AppState;
use crate::handler::{auth::auth_handler, users::user_handler};
use crate::middleware::auth;
use axum::{self, Extension, Router, middleware, response::IntoResponse};
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use crate::error::HttpError;

pub async fn hello_world() -> Result<&'static str, HttpError> {
    Ok("Hello, World!")
}

pub fn create_router(app_state: Arc<AppState>) -> Router {
    let api_routes = Router::new()
        .route("/", axum::routing::get(hello_world))
        .nest("/auth", auth_handler())
        .nest(
            "/users", 
            user_handler().layer(middleware::from_fn(auth)))
            .layer(TraceLayer::new_for_http())
            .layer(Extension(app_state));

    Router::new().nest("/api", api_routes)
}
