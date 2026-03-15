use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};
use std::env;
use time::OffsetDateTime;
use uuid::Uuid;
#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub sub: i32,
    pub exp: usize,
}

pub fn generate_access_token(user_id: i32) -> Result<String,jsonwebtoken::errors::Error> {
    let expiration = OffsetDateTime::now_utc().unix_timestamp() as usize + 900;
    let claims = Claims {
        sub: user_id,
        exp: expiration,
    };
    let secret = env::var("SECRET_KEY").expect("SECRET_KEY must be set");
    Ok(encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_ref()),
    )?)
}
pub fn generate_refresh_token()->String{
    Uuid::new_v4().to_string()
}
