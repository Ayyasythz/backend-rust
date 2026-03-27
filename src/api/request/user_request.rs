use utoipa::ToSchema;

#[derive(serde::Deserialize, ToSchema)]
pub struct CreateUserRequest {
    #[schema(example = "rustacean_88")]
    pub username: String,
    #[schema(example = "crab@rust-lang.org")]
    pub email: String,
}