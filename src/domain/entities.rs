use utoipa::ToSchema;
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, sqlx::Type, ToSchema)]
#[schema(value_type = i32)]
#[sqlx(transparent)]
pub struct UserId(pub i32);

impl From<i32> for UserId {
    fn from(value: i32) -> Self {
        Self(value)
    }
}
#[derive(serde::Serialize, ToSchema)]
pub struct User{
    pub id: UserId,
    pub username: String,
    pub email: String,
}