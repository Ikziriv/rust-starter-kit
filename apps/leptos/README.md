# Leptos (full-stack Rust + WASM)

Leptos lets you write the UI *in Rust*: components render on the server (SSR),
then "hydrate" on the client as a WebAssembly bundle. It is the natural choice
when you want one language end-to-end and React-like reactivity without JS.

## Why this crate is not in the main workspace

Leptos needs the `cargo-leptos` CLI and the `wasm32-unknown-unknown` target,
and it compiles the same crate twice with mutually exclusive feature sets
(`ssr` vs `hydrate`). That feature/target story conflicts with the plain native
binary apps, so it lives in its own crate here instead of the top-level
`Cargo.toml` workspace.

## One-time setup

```sh
# The CLI that orchestrates SSR + WASM + auto-reload.
cargo install cargo-leptos --locked

# The browser target.
rustup target add wasm32-unknown-unknown
```

## Run it

From this directory (`apps/leptos`):

```sh
cargo leptos watch
```

Then open <http://127.0.0.1:3003>. `cargo leptos watch` rebuilds and reloads on
change; `cargo leptos build` produces a production bundle.

## How it reuses the shared domain

`src/app.rs` is the interesting file. It imports the same `domain` crate the
other apps use and calls it from **server functions** (the `#[server]` macros):

- `get_todos`, `add_todo`, `toggle_todo` — RPC calls that run only on the server.
- A single `Arc<dyn TodoRepository>` (a `MemoryTodoRepository`) is shared across
  requests via `OnceLock`.

Swap `MemoryTodoRepository` for any other `TodoRepository` implementation and
this frontend changes behavior in lockstep with the native / axum / askama apps.

## Version note

This example targets **Leptos 0.7**. Leptos' API moves quickly. If your
installed `cargo-leptos` generates a newer template, run:

```sh
cargo leptos new my-app
```

…then port over the `domain` wiring from `src/app.rs` — the `#[server]` +
`Resource` + shared-repo pattern is identical across versions. The key idea is
independent of the exact macro signatures: **a shared `TodoRepository` trait
backing server functions**.
