//! A CRUD HTTP server built on nothing but `std` + the shared `domain` crate.
//!
//! There is no tokio, no axum, no hyper — just `std::net::TcpListener`, a
//! hand-rolled HTTP/1.1 request parser, and JSON built with serde_json. It
//! exists to show how thin the framework layer really is over a clean domain.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

use domain::error::Error;
use domain::model::{CreateTodo, UpdateTodo};
use domain::repository::TodoRepository;
use domain::MemoryTodoRepository;
use serde_json::json;
use uuid::Uuid;

type SharedRepo = Arc<dyn TodoRepository>;

const HOST: &str = "127.0.0.1:3000";

fn main() {
    let repo: SharedRepo = Arc::new(MemoryTodoRepository::new());
    let listener = TcpListener::bind(HOST).expect("failed to bind address");
    println!("native (std-only) server listening on http://{HOST}");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let repo = Arc::clone(&repo);
                std::thread::spawn(move || {
                    if let Err(e) = handle_connection(stream, &repo) {
                        eprintln!("connection error: {e}");
                    }
                });
            }
            Err(e) => eprintln!("accept failed: {e}"),
        }
    }
}

fn handle_connection(mut stream: TcpStream, repo: &SharedRepo) -> std::io::Result<()> {
    // Prevent a slow client from pinning a worker thread forever.
    stream.set_read_timeout(Some(std::time::Duration::from_secs(5)))?;

    let mut buffer = [0u8; 16_384];
    let n = stream.read(&mut buffer)?;
    if n == 0 {
        return Ok(());
    }

    let (method, path, body) = parse_request(&buffer[..n]);
    let response = route(repo, &method, &path, &body);

    stream.write_all(response.as_bytes())?;
    stream.flush()
}

/// Minimal HTTP/1.1 request parser: request line, a few headers, and the body
/// sliced by `Content-Length`. Good enough to demonstrate the concept.
fn parse_request(raw: &[u8]) -> (String, String, String) {
    let header_end = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .unwrap_or(raw.len());

    let head = String::from_utf8_lossy(&raw[..header_end]).to_string();

    let mut lines = head.split("\r\n");
    let mut parts = lines.next().unwrap_or("").split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let path = parts.next().unwrap_or("").to_string();

    let mut content_length = 0usize;
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                content_length = value.trim().parse().unwrap_or(0);
            }
        }
    }

    let body_start = (header_end + 4).min(raw.len());
    let body_end = (body_start + content_length).min(raw.len());
    let body = String::from_utf8_lossy(&raw[body_start..body_end]).to_string();

    (method, path, body)
}

fn route(repo: &SharedRepo, method: &str, path: &str, body: &str) -> String {
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();

    match (method, segments.as_slice()) {
        ("GET", ["health"]) => json_response(200, json!({ "status": "ok" })),

        ("GET", ["todos"]) => match repo.list() {
            Ok(todos) => json_response(200, json!(todos)),
            Err(e) => error_response(&e),
        },

        ("POST", ["todos"]) => match serde_json::from_str::<CreateTodo>(body) {
            Ok(input) => match repo.create(input) {
                Ok(todo) => json_response(201, json!(todo)),
                Err(e) => error_response(&e),
            },
            Err(e) => json_response(400, json!({ "error": format!("invalid JSON: {e}") })),
        },

        ("GET", ["todos", id]) => with_id(id, |id| match repo.get(id) {
            Ok(todo) => json_response(200, json!(todo)),
            Err(e) => error_response(&e),
        }),

        ("PUT", ["todos", id]) => {
            with_id(id, |id| match serde_json::from_str::<UpdateTodo>(body) {
                Ok(input) => match repo.update(id, input) {
                    Ok(todo) => json_response(200, json!(todo)),
                    Err(e) => error_response(&e),
                },
                Err(e) => json_response(400, json!({ "error": format!("invalid JSON: {e}") })),
            })
        }

        ("DELETE", ["todos", id]) => with_id(id, |id| match repo.delete(id) {
            Ok(true) => response(204, "No Content", ""),
            Ok(false) => error_response(&Error::NotFound),
            Err(e) => error_response(&e),
        }),

        _ => json_response(404, json!({ "error": "not found" })),
    }
}

/// Parse a path segment as a `Uuid`, returning a `400` on failure.
fn with_id(id: &str, f: impl FnOnce(Uuid) -> String) -> String {
    match Uuid::parse_str(id) {
        Ok(uuid) => f(uuid),
        Err(_) => json_response(400, json!({ "error": "invalid id" })),
    }
}

fn error_response(e: &Error) -> String {
    let (status, msg) = match e {
        Error::NotFound => (404, "not found"),
        Error::InvalidTitle => (422, "title must not be empty"),
        Error::Storage(m) => (500, m.as_str()),
    };
    json_response(status, json!({ "error": msg }))
}

fn json_response(status: u16, body: serde_json::Value) -> String {
    let body = serde_json::to_string(&body).unwrap_or_else(|_| "{}".to_string());
    response(status, "application/json", &body)
}

fn response(status: u16, content_type: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len(),
        reason = reason_phrase(status),
    )
}

fn reason_phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        400 => "Bad Request",
        404 => "Not Found",
        422 => "Unprocessable Entity",
        500 => "Internal Server Error",
        _ => "Unknown",
    }
}
