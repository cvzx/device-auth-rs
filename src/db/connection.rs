use deadpool_redis::{Config, PoolConfig, Runtime, Timeouts};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::{env, time::Duration};

use super::DatabaseResult;

pub async fn create_pg_pool() -> DatabaseResult<PgPool> {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(50)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&database_url)
        .await?;

    Ok(pool)
}

pub async fn create_redis_pool() -> DatabaseResult<deadpool_redis::Pool> {
    let redis_url = env::var("REDIS_URL").expect("REDIS_URL must be set");

    let mut config = Config::from_url(redis_url);

    let pool_config = PoolConfig {
        max_size: 150,

        timeouts: Timeouts {
            wait: Some(Duration::from_secs(5)),
            create: Some(Duration::from_secs(5)),
            ..Default::default()
        },

        ..Default::default()
    };

    config.pool = Some(pool_config);

    Ok(config.create_pool(Some(Runtime::Tokio1))?)
}
