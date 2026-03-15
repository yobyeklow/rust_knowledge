use serde::{Serialize, Deserialize};
use sqlx::FromRow;
#[derive(Serialize, Clone,FromRow)]
pub struct User {
    pub name: String,
    pub id: i32,
    pub email:String
}

#[derive(Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

#[derive(Serialize)]
pub struct RefreshResponse {
    pub access_token: String,
    pub token_type: String,
}
#[derive(Serialize,Deserialize)]
pub struct SignupRequest{
    pub email:String,
    pub name:String,
    pub password:String,
}
#[derive(Serialize,Deserialize)]
pub struct LoginRequest{
    pub email:String,
    pub password:String,
}
#[derive(Serialize)]
pub struct AuthResponse{
    pub access_token:String,
    pub refresh_token: String,
    pub token_type: String,
}
