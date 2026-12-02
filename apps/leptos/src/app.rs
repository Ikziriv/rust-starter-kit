//! The valuable part of the Leptos example: reusing the shared `domain` crate.
//!
//! Full CRUD (list, create, toggle, delete) is wired to the same
//! `TodoRepository` trait that backs every other app in the kit. Swap
//! `MemoryTodoRepository` for any other `TodoRepository` impl and every
//! frontend in the kit changes behavior together.

use leptos::prelude::*;
use leptos::task::spawn_local;

use domain::model::Todo;
use uuid::Uuid;

#[cfg(feature = "ssr")]
use {
    std::sync::{Arc, OnceLock},
    domain::model::CreateTodo,
    domain::repository::TodoRepository,
    domain::MemoryTodoRepository,
};

/// Server-side, shared repository. `OnceLock` keeps a single instance alive
/// for the lifetime of the server process. Server functions run only on the
/// server, so this is only compiled there.
#[cfg(feature = "ssr")]
fn repo() -> &'static Arc<dyn TodoRepository> {
    static REPO: OnceLock<Arc<dyn TodoRepository>> = OnceLock::new();
    REPO.get_or_init(|| Arc::new(MemoryTodoRepository::new()))
}

/// Read: fetch every todo.
#[server(GetTodos, "/api")]
pub async fn get_todos() -> Result<Vec<Todo>, ServerFnError> {
    repo()
        .list()
        .map_err(|e| ServerFnError::ServerError(e.to_string()))
}

/// Create: add a todo from a title.
#[server(AddTodo, "/api")]
pub async fn add_todo(title: String) -> Result<Todo, ServerFnError> {
    repo()
        .create(CreateTodo {
            title,
            description: None,
        })
        .map_err(|e| ServerFnError::ServerError(e.to_string()))
}

/// Update: flip a todo's completed flag.
#[server(ToggleTodo, "/api")]
pub async fn toggle_todo(id: Uuid) -> Result<Todo, ServerFnError> {
    let current = repo()
        .get(id)
        .map_err(|e| ServerFnError::ServerError(e.to_string()))?;
    repo()
        .update(
            id,
            domain::model::UpdateTodo {
                completed: Some(!current.completed),
                ..Default::default()
            },
        )
        .map_err(|e| ServerFnError::ServerError(e.to_string()))
}

/// Delete: remove a todo.
#[server(DeleteTodo, "/api")]
pub async fn delete_todo(id: Uuid) -> Result<(), ServerFnError> {
    repo()
        .delete(id)
        .map_err(|e| ServerFnError::ServerError(e.to_string()))?;
    Ok(())
}

/// The root component. Rendered on the server (SSR) and hydrated on the client.
#[component]
pub fn App() -> impl IntoView {
    let todos = Resource::new(|| (), |_| get_todos());
    let (title, set_title) = signal(String::new());

    let on_add = move |title: String| {
        spawn_local(async move {
            let _ = add_todo(title).await;
            todos.refetch();
        });
    };

    let on_toggle = move |id: Uuid| {
        spawn_local(async move {
            let _ = toggle_todo(id).await;
            todos.refetch();
        });
    };

    let on_delete = move |id: Uuid| {
        spawn_local(async move {
            let _ = delete_todo(id).await;
            todos.refetch();
        });
    };

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let value = title.get_untracked();
        if !value.trim().is_empty() {
            on_add(value);
            set_title.set(String::new());
        }
    };

    view! {
        <main>
            <h1>"Todos"</h1>

            <form on:submit=on_submit>
                <input
                    type="text"
                    name="title"
                    placeholder="What needs doing?"
                    prop:value=move || title.get()
                    on:input=move |ev| set_title.set(event_target_value(&ev))
                />
                <button type="submit">"Add"</button>
            </form>

            <Suspense fallback=move || view! { <p>"Loading…"</p> }>
                {move || match todos.get() {
                    Some(Ok(list)) => view! {
                        <ul>
                            {list.into_iter().map(|todo| {
                                let id = todo.id;
                                let completed = todo.completed;
                                let title = todo.title;
                                view! {
                                    <li>
                                        <input
                                            type="checkbox"
                                            prop:checked=completed
                                            on:change=move |_| on_toggle(id)
                                        />
                                        <span class:done=completed>{title}</span>
                                        <button
                                            class="danger"
                                            on:click=move |_| on_delete(id)
                                        >
                                            "Delete"
                                        </button>
                                    </li>
                                }
                            }).collect::<Vec<_>>()}
                        </ul>
                    }.into_any(),
                    Some(Err(e)) => view! { <p class="error">{e.to_string()}</p> }.into_any(),
                    None => view! { <p>"Loading…"</p> }.into_any(),
                }}
            </Suspense>
        </main>
    }
}
