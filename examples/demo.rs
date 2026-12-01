//! Run with `bacon run -- --example demo`, then edit `index` and save.

use axum::{Router, response::Html, routing::get};

async fn index() -> Html<String> {
    Html(format!(
        "<!doctype html><script>{}</script><h1>Hello, World!</h1>",
        axum_livereload::JS
    ))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new()
        .route("/", get(index))
        .merge(axum_livereload::router());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
    eprintln!("Serving on http://{}/", listener.local_addr()?);
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            tokio::signal::ctrl_c().await.unwrap();
            axum_livereload::shutdown();
        })
        .await
}
