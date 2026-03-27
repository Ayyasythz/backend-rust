mod error;
mod domain;
mod application;
mod infrastructure;
mod api;

use std::sync::Arc;
use sqlx::PgPool;
use crate::application::user_service::UserService;
use crate::infrastructure::postgres::user_repo::PostgresUserRepository;

#[tokio::main]
async fn  main() {
    dotenvy::dotenv().ok();
    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPool::connect(&db_url).await.expect("Failed to connect to Postgres");
    let user_repo = Arc::new(PostgresUserRepository::new(pool));

    let user_service = Arc::new(UserService::new(user_repo));

    let app = api::routes::create_router(user_service);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("🚀 Server running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
