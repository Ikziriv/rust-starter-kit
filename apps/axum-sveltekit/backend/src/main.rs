//! axum JSON API that backs the SvelteKit frontend.
//!
//! Routes are mounted under `/api` so the Vite dev server can proxy `/api/*`
//! here (see `../frontend/vite.config.js`). CORS is also enabled so the
//! frontend can hit this server directly if you prefer that over a proxy.

use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::{Method, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use domain::model::{CreateTodo, Todo, UpdateTodo};
use domain::repository::TodoRepository;
use domain::MemoryTodoRepository;
use serde_json::json;
use tower_http::cors::{Any, CorsLayer};
use uuid::Uuid;

type SharedRepo = Arc<dyn TodoRepository>;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "sveltekit_backend=info,tower_http=info".into()),
        )
        .init();

    let repo: SharedRepo = Arc::new(MemoryTodoRepository::new());

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers(Any);

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/todos", get(list).post(create))
        .route("/api/todos/{id}", get(get_one).put(update).delete(remove))
        .layer(cors)
        .with_state(repo);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:4000")
        .await
        .expect("failed to bind address");

    tracing::info!("sveltekit backend listening on http://127.0.0.1:4000");
    axum::serve(listener, app).await.expect("server error");
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok" }))
}

async fn list(State(repo): State<SharedRepo>) -> Result<Json<Vec<Todo>>, AppError> {
    Ok(Json(repo.list()?))
}

async fn create(
    State(repo): State<SharedRepo>,
    Json(input): Json<CreateTodo>,
) -> Result<(StatusCode, Json<Todo>), AppError> {
    Ok((StatusCode::CREATED, Json(repo.create(input)?)))
}

async fn get_one(
    State(repo): State<SharedRepo>,
    Path(id): Path<Uuid>,
) -> Result<Json<Todo>, AppError> {
    Ok(Json(repo.get(id)?))
}

async fn update(
    State(repo): State<SharedRepo>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateTodo>,
) -> Result<Json<Todo>, AppError> {
    Ok(Json(repo.update(id, input)?))
}

async fn remove(
    State(repo): State<SharedRepo>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    if repo.delete(id)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError(domain::Error::NotFound))
    }
}

struct AppError(domain::Error);

impl From<domain::Error> for AppError {
    fn from(e: domain::Error) -> Self {
        Self(e)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self.0 {
            domain::Error::NotFound => (StatusCode::NOT_FOUND, "not found"),
            domain::Error::InvalidTitle => {
                (StatusCode::UNPROCESSABLE_ENTITY, "title must not be empty")
            }
            domain::Error::Storage(m) => (StatusCode::INTERNAL_SERVER_ERROR, m.as_str()),
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}
