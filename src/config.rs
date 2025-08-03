use jsonwebtoken::{DecodingKey, EncodingKey};

#[derive(Clone)]
pub struct JwtConfig {
    pub issuer: Option<String>,
    pub ttl: u64,
    pub long_ttl: u64,
    pub refresh_token_ttl: u64,
    pub keys: Keys,
}

impl JwtConfig {
    pub fn new() -> JwtConfig {
        let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
        let ttl = std::env::var("JWT_TTL")
            .expect("JWT_TTL must be set")
            .parse::<u64>()
            .expect("Incorrect JWT_TTL value");
        let long_ttl = std::env::var("JWT_LONG_TTL")
            .expect("JWT_LONG_TTL must be set")
            .parse::<u64>()
            .expect("Incorrect JWT_LONG_TTL value");
        let refresh_token_ttl = std::env::var("REFRESH_TOKEN_TTL")
            .expect("REFRESH_TOKEN_TTL must be set")
            .parse::<u64>()
            .expect("Incorrect REFRESH_TOKEN_TTL value");
        let issuer = std::env::var("ISSUER").ok();

        JwtConfig {
            issuer,
            ttl,
            long_ttl,
            refresh_token_ttl,
            keys: Keys::new(secret.as_bytes()),
        }
    }
}

impl Default for JwtConfig {
    fn default() -> Self {
        let secret = "Default secret";

        Self {
            issuer: None,
            ttl: 900,
            long_ttl: 86400,
            refresh_token_ttl: 604800,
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
