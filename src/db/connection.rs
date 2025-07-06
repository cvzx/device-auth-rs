use sqlx::{postgres::PgPoolOptions, PgPool};
use std::{env, time::Duration};

use super::DatabaseResult;

pub async fn create_pg_pool() -> DatabaseResult<PgPool> {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(40)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&database_url)
        .await?;

    Ok(pool)
}

pub async fn create_redis_pool() -> DatabaseResult<deadpool_redis::Pool> {
    use deadpool_redis::{Config, Runtime};

    let redis_url = env::var("REDIS_URL").expect("REDIS_URL must be set");

    Ok(Config::from_url(redis_url).create_pool(Some(Runtime::Tokio1))?)
}
