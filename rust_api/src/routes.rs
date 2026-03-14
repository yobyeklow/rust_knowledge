use axum::{
    Router,
    routing::{get,post}
};

use crate::{handlers, Db};

pub fn create_routes(db: Db) -> Router {
    Router::new()
        .route("/", get(handlers::root))
        .route("/users", get(handlers::get_users).post(handlers::create_user))
        .route("/users/{id}", get(handlers::get_user).delete(handlers::delete_user))
        .route("/signup", post(handlers::signup))
        .route("/login", post(handlers::login))
        .with_state(db)
}
