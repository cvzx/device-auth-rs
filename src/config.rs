use config::{Config, ConfigError, Environment, File};
use jsonwebtoken::{DecodingKey, EncodingKey};
use secrecy::{ExposeSecret, SecretBox};

#[derive(Debug, serde::Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, serde::Deserialize)]
pub struct DatabaseConfig {
    pub url: SecretBox<String>,
    pub max_connections: u32,
    pub min_connections: u32,
    pub connect_timeout_seconds: u64,
}

#[derive(Debug, serde::Deserialize)]
pub struct RedisConfig {
    pub url: SecretBox<String>,
    pub pool_size: usize,
    pub wait_timeout_seconds: u64,
    pub create_timeout_seconds: u64,
}

#[derive(Debug, serde::Deserialize)]
pub struct JwtConfig {
    /// Optional issuer claim for JWT validation (typically env/domain)
    pub issuer: Option<String>,

    /// Time-to-live for standard access tokens in seconds
    /// Used for regular API requests
    pub ttl: u64,

    /// Time-to-live for long-lived access tokens in seconds
    pub long_ttl: u64,

    /// Time-to-live for refresh tokens in seconds
    /// Used to obtain new access tokens without re-authentication
    pub refresh_token_ttl: u64,

    /// Grace period in seconds for accepting blacklisted tokens
    /// Helps handle race conditions during token revocation
    pub blacklisted_token_graceful: u64,

    /// Whether to validate token expiration times
    /// Should only be false in development/testing
    pub verify_expiration: bool,

    pub version: u64,

    pub secret: SecretBox<String>,

    /// Encoding and decoding keys derived from JWT_SECRET
    #[serde(skip)]
    pub keys: Keys,
}

#[derive(Debug, serde::Deserialize)]
pub struct Settings {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub jwt: JwtConfig,
}

impl Settings {
    pub fn new() -> Result<Self, ConfigError> {
        let run_mode = std::env::var("RUN_MODE").unwrap_or_else(|_| "development".into());

        Self::with_mode(&run_mode)
    }

    pub fn with_mode(run_mode: &str) -> Result<Settings, ConfigError> {
        let mut settings = Config::builder()
            .add_source(File::with_name("config/default"))
            .add_source(File::with_name(&format!("config/{run_mode}")).required(false))
            .add_source(
                Environment::with_prefix("APP")
                    .prefix_separator("_")
                    .separator("__"),
            )
            .build()?
            .try_deserialize::<Settings>()?;

        let secret = format!(
            "{}-{}",
            settings.jwt.secret.expose_secret(),
            settings.jwt.version
        );
        settings.jwt.keys = Keys::new(secret.as_bytes());

        Ok(settings)
    }
}

#[derive(Clone)]
pub struct Keys {
    pub encoding: EncodingKey,
    pub decoding: DecodingKey,
}

impl Keys {
    fn new(secret: &[u8]) -> Self {
        Self {
            encoding: EncodingKey::from_secret(secret),
            decoding: DecodingKey::from_secret(secret),
        }
    }
}

impl std::fmt::Debug for Keys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Keys { [REDACTED] }")
    }
}

impl Default for Keys {
    fn default() -> Self {
        Self::new(b"")
    }
}
