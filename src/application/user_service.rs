use std::sync::Arc;
use crate::domain::entities::{User, UserId};
use crate::domain::repositories::UserRepository;
use crate::error::AppError;

pub struct UserService {
    repo: Arc<dyn UserRepository>
}


impl UserService {
    pub fn new(repo: Arc<dyn UserRepository>) -> Self {
        Self { repo }
    }

    pub async fn get_user(&self, id: UserId) -> Result<User, AppError>{
        self.repo.find_by_id(id)
            .await?
            .ok_or(AppError::UserNotFound)
    }

    pub async fn create_user(&self, username: String, email: String) -> Result<User, AppError> {
        if email.ends_with("@forbidden.com"){
            return Err(AppError::ValidationError("Email domain not  allowed".into()))
        }

        let new_user = User{
            id: UserId(0),
            username,
            email,
        };
        self.repo.save(new_user).await
    }
    
    pub async fn get_all_users(&self) -> Result<Vec<User>, AppError> {
        self.repo.find_all().await
    }
}