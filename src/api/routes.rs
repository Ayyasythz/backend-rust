use std::sync::Arc;
use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use crate::api::ApiDoc;
use crate::api::handlers::{create_user_handler, get_all_users_handler, get_user_handler};
use crate::application::user_service::UserService;

pub fn create_router(service: Arc<UserService>) -> Router{
    Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .route("/users", get(get_all_users_handler))
        .route("/users", post(create_user_handler))
        .route("/users/{id}", get(get_user_handler))
        .with_state(service)
}