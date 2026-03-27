use crate::domain::entities::{User, UserId};
use crate::error::AppError;

#[async_trait::async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_by_id(&self, id:UserId) -> Result<Option<User>, AppError>;
    async fn save(&self, user: User) -> Result<User, AppError>;
    async fn find_all(&self) -> Result<Vec<User>, AppError>;
}