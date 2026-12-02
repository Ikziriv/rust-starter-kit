# Rust Web Starter Kit

One shared domain layer, five ways to serve it over the web. A single **Todo
CRUD** is implemented against the *same* repository, exposed through:

| App | Stack | What it demonstrates | Port |
| --- | --- | --- | --- |
| `apps/native` | **Pure std** (`std::net`) | Hand-rolled HTTP/1.1, no framework, no tokio | 3000 |
| `apps/axum` | **axum** + tokio | Idiomatic JSON REST API | 3001 |
| `apps/askama` | **axum + askama** | Server-rendered HTML + form POST/redirect | 3002 |
| `apps/leptos` | **Leptos** (SSR + WASM) | UI written in Rust, hydrates on the client | 3003 |
| `apps/axum-sveltekit` | **axum + SvelteKit** | Rust JSON API + Svelte 5 frontend | 4000 / 5173 |

## The one idea

The kit is a Cargo **workspace** around a single crate, `domain/`, that holds:

- the `Todo` model (`domain::model`),
- a `TodoRepository` trait (`domain::repository`),
- a zero-config `MemoryTodoRepository` (`domain::memory`).

Every frontend is a thin adapter over that trait. Learn the domain once, then
focus on *how* each framework handles routing, state, and rendering — the
comparison is the point.

```mermaid
flowchart TB
    subgraph Domain["domain (shared)"]
        M[Todo model]
        R[TodoRepository trait]
        MR[MemoryTodoRepository]
    end

    N[native std] --> R
    A[axum JSON] --> R
    AK[askama HTML] --> R
    L[leptos WASM] --> R
    S[axum + sveltekit] --> R

    MR -. implements .-> R
```

## Layout

```
.
├── Cargo.toml            # workspace: domain + native + axum + askama + sveltekit backend
├── domain/               # shared model, error, TodoRepository trait, memory repo
└── apps/
    ├── native/           # std-only HTTP server
    ├── axum/             # JSON REST API
    ├── askama/           # server-rendered HTML (templates/)
    ├── leptos/           # full-stack Rust (own crate, needs cargo-leptos)
    └── axum-sveltekit/
        ├── backend/      # axum JSON API under /api (workspace member)
        └── frontend/     # SvelteKit 2 + Svelte 5 (npm)
```

## Prerequisites

- Rust (stable) — `rustc` + `cargo`
- Node + npm (only for the SvelteKit frontend)

## Run it

Each app is self-contained and runs from the repo root with `cargo run -p …`:

```sh
# JSON REST API (axum)
cargo run -p axum-app
curl http://127.0.0.1:3001/todos

# Server-rendered HTML (askama) — open in a browser
cargo run -p askama-app

# Pure std, zero dependencies beyond the domain crate
cargo run -p native

# Build / check everything in one go
cargo check --workspace
```

### axum + SvelteKit

Two processes: the Rust API and the Vite dev server (which proxies `/api`):

```sh
# terminal 1
cargo run -p sveltekit-backend

# terminal 2
cd apps/axum-sveltekit/frontend
npm install
npm run dev          # http://localhost:5173
```

### Leptos

```sh
cd apps/leptos
# one-time: cargo install cargo-leptos --locked && rustup target add wasm32-unknown-unknown
cargo leptos watch   # http://127.0.0.1:3003
```

See `apps/leptos/README.md` for details — Leptos is kept out of the workspace
because it needs its own target + feature setup.

## The shared API

All JSON backends expose the same contract (the native and askama apps map it
onto raw HTTP and HTML forms, respectively):

| Method | Path | Body | Result |
| --- | --- | --- | --- |
| `GET` | `/health` | — | `{ "status": "ok" }` |
| `GET` | `/todos` | — | `[Todo]` |
| `POST` | `/todos` | `{ "title", "description"? }` | `201` + `Todo` |
| `GET` | `/todos/{id}` | — | `Todo` |
| `PUT` | `/todos/{id}` | `{ "title"? , "description"? , "completed"? }` | `Todo` |
| `DELETE` | `/todos/{id}` | — | `204` |

Errors are `{ "error": "message" }` with `404` (not found), `422` (empty title),
or `500` (storage). The domain error → HTTP status mapping is defined *per app*
(`struct AppError`) so `domain` stays framework-agnostic.

## Persistence & production

The default `MemoryTodoRepository` is in-memory so the kit runs with **zero
setup**. It is deliberately trivial to swap:

```rust
let repo: Arc<dyn TodoRepository> = Arc::new(MemoryTodoRepository::new());
// let repo: Arc<dyn TodoRepository> = Arc::new(MyPostgresRepo::new(...));
```

For real apps the common Rust production choices are:

- **`sqlx` + PostgreSQL** (or SQLite) — async, compile-time-checked queries;
  the standard pairing with axum.
- **`sea-orm` / `diesel`** — full ORMs.
- `sled` / `redb` — pure-Rust embedded stores if you need persistence without a
  server.

> Note: `rusqlite`/`sqlx`-SQLite bundle a C library, so they need a C
> toolchain (this machine has none). That's why the kit ships a pure-Rust
> memory repo instead — add your DB driver when you add the toolchain.

To add a backend, implement `TodoRepository` in `domain/` (see
`domain/src/memory.rs` as the template) and change the one `let repo = …` line
in any app.

## Adding a new frontend

1. `cargo new` a crate under `apps/`, add it to the workspace `members`.
2. Depend on `domain = { workspace = true }`.
3. Build a `Router`/handler that calls the `TodoRepository` trait.
4. Copy the `AppError` mapping from an existing app.

That's the whole pattern — the domain never changes, only the web layer does.
