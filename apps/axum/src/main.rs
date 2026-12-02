//! axum JSON REST API.
//!
//! Demonstrates the idiomatic axum shape: `Router` + typed handlers +
//! `State` for shared dependencies + a single `AppError` that maps the
//! `domain::error::Error` onto HTTP status codes.

use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use domain::model::{CreateTodo, Todo, UpdateTodo};
use domain::repository::TodoRepository;
use domain::MemoryTodoRepository;
use serde_json::json;
use uuid::Uuid;

type SharedRepo = Arc<dyn TodoRepository>;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "axum_app=info,tower_http=info".into()),
        )
        .init();

    let repo: SharedRepo = Arc::new(MemoryTodoRepository::new());

    let app = Router::new()
        .route("/health", get(health))
        .route("/todos", get(list).post(create))
        .route("/todos/{id}", get(get_one).put(update).delete(remove))
        .with_state(repo);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001")
        .await
        .expect("failed to bind address");

    tracing::info!("axum todos API listening on http://127.0.0.1:3001");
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

/// Maps the framework-agnostic `domain::Error` onto an HTTP response.
///
/// Each app owns this mapping so `core` never depends on a web framework —
/// this is the key design decision that lets one domain crate back every
/// frontend in the kit.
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
