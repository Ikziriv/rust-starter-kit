//! Shared domain layer for the Rust web starter kit.
//!
//! Every example app (native std, axum, askama, leptos, axum+sveltekit)
//! depends on this crate so the same model, errors, and storage backends
//! are reused across all of them. This is the whole point of the kit:
//! learn *one* domain + repository, then swap the web layer freely.

pub mod error;
pub mod memory;
pub mod model;
pub mod repository;

pub use error::{Error, Result};
pub use memory::MemoryTodoRepository;
pub use model::{CreateTodo, Todo, UpdateTodo};
pub use repository::TodoRepository;
