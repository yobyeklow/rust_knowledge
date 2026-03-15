use axum::{
    extract::{State, Json, Path},
    response::IntoResponse,
    http::StatusCode,
};
use serde_json::json;
use crate::{models::{CreateUser,User,SignupRequest,LoginRequest,AuthResponse,RefreshRequest,RefreshResponse}, Db};
use crate::auth::{hash_password, verify_password, generate_access_token,generate_refresh_token};
use sqlx::query_as;
use time::{OffsetDateTime, Duration,PrimitiveDateTime};


pub async fn root() -> impl IntoResponse {
    "Hello from Rust App Server"
}

pub async fn get_users(State(db): State<Db>) -> Result<impl IntoResponse, (StatusCode, String)> {
    let users = query_as::<_, User>("SELECT id, name FROM users")
            .fetch_all(&db)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(users))
}

pub async fn get_user(
    Path(id): Path<i32>,
    State(db): State<Db>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let user = query_as::<_, User>(
        "SELECT id, name FROM users WHERE id = $1",
    )
    .bind(&id)
    .fetch_optional(&db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    match user {
        Some(user) => Ok(Json(user)),
        None => Err((StatusCode::NOT_FOUND, format!("User with id {} not found", id))),
    }
}

pub async fn delete_user(
    Path(id):Path<i32>,
    State(db):State<Db>
) -> Result<impl IntoResponse, (StatusCode,String)>{
    let user = sqlx::query!(
        "DELETE FROM users WHERE id = $1 ",id
    ).execute(&db).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR,e.to_string()))?;

    if user.rows_affected() == 0 {
            Err((StatusCode::NOT_FOUND, format!("User with id {} not found", id)))
    } else {
        Ok(Json(json!({"message":"user deleted"})))
    }
}

pub async fn signup(State(db):State<Db>, Json(payload):Json<SignupRequest>)->Result<impl IntoResponse,(StatusCode,String)>{
    let hashed = hash_password(&payload.password).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let user = query_as::<_,User>(
        "INSERT INTO users (name,email,password_hash) VALUES ($1,$2,$3) RETURNING id,name,email"
    )
    .bind(&payload.name).bind(&payload.email).bind(hashed)
    .fetch_one(&db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((StatusCode::CREATED, Json(user)))
}

pub async fn login(State(db):State<Db>,Json(payload):Json<LoginRequest>)->Result<impl IntoResponse, (StatusCode,String)>{
    let record = sqlx::query!(
        "SELECT id, password_hash FROM users WHERE email = $1",payload.email
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let user = match record {
           Some(r) => r,
           None => return Err((StatusCode::UNAUTHORIZED, "Invalid email".to_string())),
    };

    if !verify_password(&payload.password,&user.password_hash){
        return Err((StatusCode::UNAUTHORIZED, "Invalid password".to_string()));
    }

    let access_token = generate_access_token(user.id)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let refresh_token = generate_refresh_token();
    let expires_at = OffsetDateTime::now_utc() + Duration::days(7);
    let expires_at_converted = PrimitiveDateTime::new(expires_at.date(), expires_at.time());

    sqlx::query!(
        "INSERT INTO refresh_token (user_id, token, expires_at) VALUES ($1, $2, $3)",
        user.id,
        refresh_token,
        expires_at_converted
    )
    .execute(&db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(
        AuthResponse{
            access_token:access_token,
            refresh_token:refresh_token,
            token_type: "Bearer".to_string(),
        }
    ))
}
pub async fn refresh(
    State(db): State<Db>,
    Json(payload): Json<RefreshRequest>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let record = sqlx::query!(
        "SELECT user_id, expires_at FROM refresh_token WHERE token = $1",
        payload.refresh_token
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let token_data = match record {
        Some(r) => r,
        None => return Err((StatusCode::UNAUTHORIZED, "Invalid refresh token".to_string())),
    };
    let now = OffsetDateTime::now_utc();
    let primitive_dt = PrimitiveDateTime::new(now.date(), now.time());
    if token_data.expires_at < primitive_dt {
        return Err((StatusCode::UNAUTHORIZED, "Refresh token expired".to_string()));
    }


    let new_access_token = generate_access_token(token_data.user_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(RefreshResponse {
        access_token: new_access_token,
        token_type: "Bearer".to_string(),
    }))
}
