use crate::domain::entities;
use utoipa::OpenApi;
pub mod handlers;
pub mod routes;
pub mod request;

use self::request::CreateUserRequest;
#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::get_user_handler,
        handlers::create_user_handler
    ),
    components(
        schemas(entities::User, entities::UserId, CreateUserRequest)
    ),
    tags(
        (name = "user-api", description = "User management endpoints")
    )
)]
pub struct ApiDoc;