use std::collections::HashMap;
use std::sync::Mutex;

use chrono::Utc;
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::model::{CreateTodo, Todo, UpdateTodo};
use crate::repository::TodoRepository;

/// A thread-safe, in-memory repository. Data is lost on restart.
///
/// This is the zero-config default used by every example app, so the kit runs
/// out of the box without a database. Swap it for a real backend by changing a
/// single line in each `main.rs`.
#[derive(Default)]
pub struct MemoryTodoRepository {
    store: Mutex<HashMap<Uuid, Todo>>,
}

impl MemoryTodoRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

impl TodoRepository for MemoryTodoRepository {
    fn create(&self, input: CreateTodo) -> Result<Todo> {
        let title = input.title.trim().to_string();
        if title.is_empty() {
            return Err(Error::InvalidTitle);
        }

        let now = Utc::now();
        let todo = Todo {
            id: Uuid::new_v4(),
            title,
            description: input.description,
            completed: false,
            created_at: now,
            updated_at: now,
        };

        self.store.lock().unwrap().insert(todo.id, todo.clone());
        Ok(todo)
    }

    fn list(&self) -> Result<Vec<Todo>> {
        let mut todos: Vec<Todo> = self.store.lock().unwrap().values().cloned().collect();
        todos.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(todos)
    }

    fn get(&self, id: Uuid) -> Result<Todo> {
        self.store
            .lock()
            .unwrap()
            .get(&id)
            .cloned()
            .ok_or(Error::NotFound)
    }

    fn update(&self, id: Uuid, input: UpdateTodo) -> Result<Todo> {
        let mut store = self.store.lock().unwrap();
        let todo = store.get_mut(&id).ok_or(Error::NotFound)?;

        if let Some(title) = input.title {
            let title = title.trim().to_string();
            if title.is_empty() {
                return Err(Error::InvalidTitle);
            }
            todo.title = title;
        }
        if let Some(description) = input.description {
            todo.description = Some(description);
        }
        if let Some(completed) = input.completed {
            todo.completed = completed;
        }

        todo.updated_at = Utc::now();
        Ok(todo.clone())
    }

    fn delete(&self, id: Uuid) -> Result<bool> {
        Ok(self.store.lock().unwrap().remove(&id).is_some())
    }
}
