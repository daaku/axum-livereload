# axum-livereload

Reloads the browser when an [axum] server restarts. Pair it with a watcher like
[bacon] or [cargo-watch]. Only use it in development.

```rust,no_run
use axum::{Router, response::Html, routing::get};

async fn index() -> Html<&'static str> {
    Html("<!doctype html><script src=/livereload.js></script>Hello, World!")
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new()
        .route("/", get(index))
        .merge(axum_livereload::router());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            tokio::signal::ctrl_c().await.unwrap();
            axum_livereload::shutdown();
        })
        .await
}
```

Call `shutdown` when a graceful shutdown begins, otherwise the open event
streams will block it.

[axum]: https://docs.rs/axum
[bacon]: https://dystroy.org/bacon/
[cargo-watch]: https://crates.io/crates/cargo-watch
