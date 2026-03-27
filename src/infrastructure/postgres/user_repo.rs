use crate::domain::entities::{User, UserId};
use crate::domain::repositories::UserRepository;
use crate::error::AppError;
use sqlx::{query_as, PgPool};

pub struct PostgresUserRepository {
    pool: PgPool,
}

impl PostgresUserRepository {
pub fn new(pool: PgPool) -> Self {
    Self { pool }
}
}
#[async_trait::async_trait]
impl UserRepository for PostgresUserRepository {
    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, AppError> {
        let row = query_as!(
            User,
            r#"SELECT id as "id: UserId", username, email FROM public.users WHERE id = $1"#,
            id.0
        ).fetch_optional(&self.pool).await?;
        Ok(row)
    }

    async fn save(&self, user: User) -> Result<User, AppError> {
        let row = sqlx::query_as!(
            User,
            r#"INSERT INTO users (username, email) VALUES ($1, $2) RETURNING *"#,
            user.username,
            user.email
        )
            .fetch_one(&self.pool)
            .await?;

        Ok(row)
    }

    async fn find_all(&self) -> Result<Vec<User>, AppError> {
        let rows = query_as!(
            User,
            r#"SELECT id as "id: UserId", username, email FROM public.users"#
        ).fetch_all(&self.pool).await?;
        
        Ok(rows)
    }
}