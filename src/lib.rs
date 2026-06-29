// src/lib.rs
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::env;

// Esto le avisa a Rust que use Tokio internamente para los tipos asíncronos
use tokio as _;

pub type DbPool = PgPool;

pub async fn establecer_conexion() -> Result<DbPool, sqlx::Error> {
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:1234@localhost:5432/tienda_web".to_string());

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    Ok(pool)
}