//! Server-rendered HTML CRUD with axum + askama.
//!
//! Classic "server-side templates" style: the server returns full HTML pages,
//! forms POST back to the server, and responses are 302 redirects. No client
//! JavaScript is required.

use std::sync::Arc;

use askama::Template;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Router,
};
use domain::model::{CreateTodo, Todo, UpdateTodo};
use domain::repository::TodoRepository;
use domain::MemoryTodoRepository;
use serde::Deserialize;
use uuid::Uuid;

type SharedRepo = Arc<dyn TodoRepository>;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "askama_app=info".into()),
        )
        .init();

    let repo: SharedRepo = Arc::new(MemoryTodoRepository::new());

    let app = Router::new()
        .route("/", get(index))
        .route("/todos/new", get(new_form))
        .route("/todos", post(create))
        .route("/todos/{id}", get(show).post(update))
        .route("/todos/{id}/edit", get(edit_form))
        .route("/todos/{id}/toggle", post(toggle))
        .route("/todos/{id}/delete", post(delete))
        .fallback(not_found)
        .with_state(repo);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3002")
        .await
        .expect("failed to bind address");

    tracing::info!("askama todos app listening on http://127.0.0.1:3002");
    axum::serve(listener, app).await.expect("server error");
}

// ---- Templates -----------------------------------------------------------

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    todos: Vec<Todo>,
}

#[derive(Template)]
#[template(path = "new.html")]
struct NewTemplate;

#[derive(Template)]
#[template(path = "show.html")]
struct ShowTemplate {
    todo: Todo,
    description: String,
}

#[derive(Template)]
#[template(path = "edit.html")]
struct EditTemplate {
    todo: Todo,
    description: String,
}

fn description_of(todo: &Todo) -> String {
    todo.description.clone().unwrap_or_default()
}

// ---- Handlers ------------------------------------------------------------

async fn index(State(repo): State<SharedRepo>) -> Result<Html<String>, AppError> {
    let todos = repo.list()?;
    render(IndexTemplate { todos })
}

async fn new_form() -> Html<String> {
    render_unchecked(NewTemplate)
}

async fn create(
    State(repo): State<SharedRepo>,
    Form(form): Form<TodoForm>,
) -> Result<Redirect, AppError> {
    let input = CreateTodo {
        title: form.title,
        description: optional(form.description),
    };
    repo.create(input)?;
    Ok(Redirect::to("/"))
}

async fn show(
    State(repo): State<SharedRepo>,
    Path(id): Path<Uuid>,
) -> Result<Html<String>, AppError> {
    let todo = repo.get(id)?;
    let description = description_of(&todo);
    render(ShowTemplate { todo, description })
}

async fn edit_form(
    State(repo): State<SharedRepo>,
    Path(id): Path<Uuid>,
) -> Result<Html<String>, AppError> {
    let todo = repo.get(id)?;
    let description = description_of(&todo);
    render(EditTemplate { todo, description })
}

async fn update(
    State(repo): State<SharedRepo>,
    Path(id): Path<Uuid>,
    Form(form): Form<TodoForm>,
) -> Result<Redirect, AppError> {
    repo.update(
        id,
        UpdateTodo {
            title: Some(form.title),
            description: optional(form.description),
            completed: None,
        },
    )?;
    Ok(Redirect::to(&format!("/todos/{id}")))
}

async fn toggle(
    State(repo): State<SharedRepo>,
    Path(id): Path<Uuid>,
) -> Result<Redirect, AppError> {
    let todo = repo.get(id)?;
    repo.update(
        id,
        UpdateTodo {
            completed: Some(!todo.completed),
            ..Default::default()
        },
    )?;
    Ok(Redirect::to(&format!("/todos/{id}/edit")))
}

async fn delete(
    State(repo): State<SharedRepo>,
    Path(id): Path<Uuid>,
) -> Result<Redirect, AppError> {
    repo.delete(id)?;
    Ok(Redirect::to("/"))
}

async fn not_found() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, Html("<h1>404 — not found</h1>".to_string()))
}

// ---- Helpers -------------------------------------------------------------

#[derive(Deserialize)]
struct TodoForm {
    title: String,
    #[serde(default)]
    description: String,
}

fn optional(s: String) -> Option<String> {
    let s = s.trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn render(t: impl Template) -> Result<Html<String>, AppError> {
    Ok(Html(t.render()?))
}

fn render_unchecked(t: impl Template) -> Html<String> {
    Html(t.render().expect("template render failed"))
}

// ---- Error mapping -------------------------------------------------------

struct AppError(domain::Error);

impl From<domain::Error> for AppError {
    fn from(e: domain::Error) -> Self {
        Self(e)
    }
}

impl From<askama::Error> for AppError {
    fn from(e: askama::Error) -> Self {
        Self(domain::Error::Storage(e.to_string()))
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
        (status, Html(format!("<h1>{status}</h1><p>{message}</p>"))).into_response()
    }
}
