use jsonwebtoken::{DecodingKey, EncodingKey};

#[derive(Clone)]
pub struct JwtConfig {
    pub issuer: Option<String>,
    pub ttl: u64,
    pub long_ttl: u64,
    pub refresh_token_ttl: u64,
    pub blacklisted_token_graceful: u64,
    pub verify_expiration: bool,
    pub keys: Keys,
}

impl JwtConfig {
    pub fn new() -> JwtConfig {
        // TODO: Add JWT_VERSION as we have in rails atm
        let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
        // TODO: add default fallback value
        let ttl = std::env::var("JWT_TTL")
            .expect("JWT_TTL must be set")
            .parse::<u64>()
            .expect("Incorrect JWT_TTL value");
        // TODO: add default fallback value
        let long_ttl = std::env::var("JWT_LONG_TTL")
            .expect("JWT_LONG_TTL must be set")
            .parse::<u64>()
            .expect("Incorrect JWT_LONG_TTL value");
        // TODO: add default fallback value
        let refresh_token_ttl = std::env::var("REFRESH_TOKEN_TTL")
            .expect("REFRESH_TOKEN_TTL must be set")
            .parse::<u64>()
            .expect("Incorrect REFRESH_TOKEN_TTL value");
        let verify_expiration = std::env::var("VERIFY_EXPIRATION")
            .is_ok_and(|val| matches!(val.to_lowercase().as_str(), "true" | "1" | "yes" | "on"));
        let issuer = std::env::var("ISSUER").ok();

        let blacklisted_token_graceful = std::env::var("BLACKLISTED_TOKEN_GRACEFUL")
            .ok()
            .and_then(|s| s.parse().ok())
            .filter(|&val| val <= 300) // Max 5 minutes
            .unwrap_or(60);

        JwtConfig {
            issuer,
            ttl,
            long_ttl,
            refresh_token_ttl,
            verify_expiration,
            blacklisted_token_graceful,
            keys: Keys::new(secret.as_bytes()),
        }
    }
}

impl Default for JwtConfig {
    fn default() -> Self {
        let secret = "Dummy secret";
        let issuer = "Dummy issuer".to_string();

        Self {
            issuer: Some(issuer),
            ttl: 900,
            long_ttl: 86400,
            refresh_token_ttl: 604800,
            verify_expiration: true,
            blacklisted_token_graceful: 0,
            keys: Keys::new(secret.as_bytes()),
        }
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
