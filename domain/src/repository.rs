use crate::error::Result;
use crate::model::{CreateTodo, Todo, UpdateTodo};
use uuid::Uuid;

/// A storage backend for todos.
///
/// The trait is **synchronous** on purpose. A sync trait is the lowest common
/// denominator: it works directly inside a `std::net` server (no runtime), and
/// async frameworks like axum simply call it from their handlers or wrap it in
/// `tokio::task::spawn_blocking` when the backend does real I/O.
///
/// Implementations use interior mutability (`std::sync::Mutex` etc.) so the
/// same `Arc<dyn TodoRepository>` can be shared across threads.
pub trait TodoRepository: Send + Sync {
    fn create(&self, input: CreateTodo) -> Result<Todo>;
    fn list(&self) -> Result<Vec<Todo>>;
    fn get(&self, id: Uuid) -> Result<Todo>;
    fn update(&self, id: Uuid, input: UpdateTodo) -> Result<Todo>;
    /// Returns `true` if a row was removed, `false` if nothing matched.
    fn delete(&self, id: Uuid) -> Result<bool>;
}
