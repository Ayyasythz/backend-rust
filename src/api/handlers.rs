use std::sync::Arc;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use crate::api::request::user_request::CreateUserRequest;
use crate::application::user_service::UserService;
use crate::domain::entities::{User, UserId};
use crate::error::AppError;

#[utoipa::path(
    get,
    path = "/users/{id}",
    responses(
        (status = 200, description = "User found", body = User),
        (status = 404, description = "User not found"),
        (status = 500, description = "Internal error")
    ),
    params(
        ("id" = i32, Path, description = "User database id")
    )
)]
pub async fn get_user_handler(
    State(service) : State<Arc<UserService>>,
    Path(id) : Path<i32>
) -> Result<Json<User>, AppError>{
    let user = service.get_user(UserId(id)).await?;
    Ok(Json(user))
}

#[utoipa::path(
    post,
    path = "/users",
    request_body = CreateUserRequest,
    responses(
        (status = 201, description = "User created successfully", body = User),
        (status = 400, description = "Invalid input data"),
        (status = 409, description = "User with this email already exists"),
        (status = 500, description = "Internal server error")
    ),
    tag = "user-api"
)]
pub async fn create_user_handler(
    State(service) : State<Arc<UserService>>,
    Json(payload) : Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<User>), AppError>{
    let user = service.create_user(payload.username, payload.email).await?;

    Ok((StatusCode::CREATED, Json(user)))
}

pub async fn get_all_users_handler(
    State(service) : State<Arc<UserService>>,
) -> Result<Json<Vec<User>>, AppError>{
    let users = service.get_all_users().await?;

    Ok(Json(users))
}