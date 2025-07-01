use sqlx::{postgres::PgPoolOptions, PgPool};
use std::env;

use super::DatabaseResult;

pub async fn create_pool() -> DatabaseResult<PgPool> {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    Ok(pool)
}
