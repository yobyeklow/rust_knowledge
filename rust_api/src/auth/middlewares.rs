use axum::{
    body::Body,
    extract::Request,
    http::{header, StatusCode},
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};
use crate::auth::jwt::Claims;
use std::env;
pub async fn auth_middleware(mut req: Request<Body>, next: Next) -> Result<Response, StatusCode>{
    let auth_header = req.headers().get(header::AUTHORIZATION).and_then(|h| h.to_str().ok()).ok_or(StatusCode::UNAUTHORIZED)?;

    if !auth_header.starts_with("Bearer "){
        return Err(StatusCode::UNAUTHORIZED);
    }

    let token = &auth_header[7..];
    let secret = env::var("SECRET_KEY").expect("SECRET_KEY must be set");

    let token_data =decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::new(Algorithm::HS256),
    ).map_err(|_| StatusCode::UNAUTHORIZED)?;

    //Save user_id to request extensions
    req.extensions_mut().insert(token_data.claims.sub);

    Ok(next.run(req).await)
}
