use serde::{Serialize, Deserialize};
use sqlx::FromRow;
#[derive(Serialize, Deserialize, Clone,FromRow)]
pub struct User {
    pub name: String,
    pub id: i32,
    pub email:String
}
#[derive(Deserialize)]
pub struct CreateUser {
    pub name: String,
}
#[derive(Serialize,Deserialize)]
pub struct RefreshToken{
    pub id:i32,
    pub user_id:i32,
    pub token: String,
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
    pub access_token:String
}
