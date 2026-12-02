//! Server-side entry point (compiled with `--features ssr`).

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::Router;
    use leptos::config::{get_configuration, LeptosOptions};
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};

    let conf = get_configuration(None).expect("failed to read leptos config");
    let leptos_options = conf.leptos_options;
    let addr = leptos_options.site_addr;
    let routes = generate_route_list(crate::app::App);

    let app = Router::new()
        .leptos_routes(&leptos_options, routes, {
            let leptos_options = leptos_options.clone();
            move || shell(leptos_options.clone())
        })
        .fallback(leptos_axum::file_and_error_handler(shell))
        .with_state(leptos_options);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("failed to bind address");

    println!("leptos app listening on http://{addr}");
    axum::serve(listener, app).await.expect("server error");
}

/// The HTML shell that Leptos streams the app into.
#[cfg(feature = "ssr")]
fn shell(options: LeptosOptions) -> impl IntoView {
    use leptos::prelude::*;

    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <HydrationScripts options=options.clone()/>
            </head>
            <body>
                <crate::app::App/>
            </body>
        </html>
    }
}

/// Non-SSR builds (CSR) have no native `main`; the WASM bundle calls `hydrate`.
#[cfg(not(feature = "ssr"))]
pub fn main() {}
