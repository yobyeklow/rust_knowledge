use axum::{
    Router,
    routing::{get,post},
    middleware
};
use tower_http::trace::TraceLayer;
use crate::{handlers, Db,auth};

pub fn create_routes(db: Db) -> Router {
    let public_routes = Router::new()
            .route("/", get(handlers::root))
            .route("/login", post(handlers::login))
            .route("/signup", post(handlers::signup))
            .route("/refresh", post(handlers::refresh));
    let protected_routes = Router::new()
            .route("/users", get(handlers::get_users))
            .route("/users/{id}", get(handlers::get_user).delete(handlers::delete_user))
            .layer(middleware::from_fn(auth::auth_middleware));
    public_routes.merge(protected_routes).with_state(db).layer(TraceLayer::new_for_http())
}
