use sqlx::{postgres::PgPoolOptions, PgPool};
use std::{env, time::Duration};

use super::DatabaseResult;

pub async fn create_pool() -> DatabaseResult<PgPool> {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(100)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&database_url)
        .await?;

    Ok(pool)
}
