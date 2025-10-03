use deadpool_redis::{Runtime, Timeouts};
use secrecy::ExposeSecret;
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::time::Duration;

use crate::config;

use super::DatabaseResult;

pub async fn create_pg_pool(config: &config::DatabaseConfig) -> DatabaseResult<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(config.max_connections)
        .min_connections(config.min_connections)
        .acquire_timeout(Duration::from_secs(config.connect_timeout_seconds))
        .connect(config.url.expose_secret())
        .await?;

    Ok(pool)
}

pub async fn create_redis_pool(
    config: &config::RedisConfig,
) -> DatabaseResult<deadpool_redis::Pool> {
    let mut deadpool_config = deadpool_redis::Config::from_url(config.url.expose_secret());

    let pool_config = deadpool_redis::PoolConfig {
        max_size: config.pool_size,

        timeouts: Timeouts {
            wait: Some(Duration::from_secs(config.wait_timeout_seconds)),
            create: Some(Duration::from_secs(config.create_timeout_seconds)),
            ..Default::default()
        },

        ..Default::default()
    };

    deadpool_config.pool = Some(pool_config);

    Ok(deadpool_config.create_pool(Some(Runtime::Tokio1))?)
}
