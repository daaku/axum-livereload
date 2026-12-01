#![doc = include_str!("../readme.md")]
#![warn(missing_docs)]

use std::convert::Infallible;
use std::future::ready;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::http::header;
use axum::response::sse::{Event, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use futures_util::stream::{self, Stream, StreamExt};
use tokio::sync::Notify;

/// The client script, for inlining. Also served at `/livereload.js`.
pub const JS: &str = include_str!("livereload.js");

/// Serves the event stream at `/livereload` and the script at `/livereload.js`.
pub fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new()
        .route("/livereload", get(events))
        .route("/livereload.js", get(script))
}

static TOKEN: LazyLock<String> = LazyLock::new(|| {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format!("{}-{}", now.as_micros(), std::process::id())
});

async fn script() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        JS,
    )
        .into_response()
}

/// Closes open event streams so they don't block a graceful shutdown.
pub fn shutdown() {
    STOPPED.store(true, Ordering::SeqCst);
    STOP.notify_waiters();
}

static STOPPED: AtomicBool = AtomicBool::new(false);
static STOP: Notify = Notify::const_new();

async fn stopped() {
    let mut notified = std::pin::pin!(STOP.notified());
    // Register before checking so a notification isn't missed.
    notified.as_mut().enable();
    if !STOPPED.load(Ordering::SeqCst) {
        notified.await;
    }
}

async fn events() -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let token = Event::default().event("token").data(TOKEN.as_str());
    let end = stream::once(stopped()).filter_map(|()| ready(None));
    Sse::new(stream::once(ready(Ok(token))).chain(end))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    async fn get(path: &str) -> Response {
        router()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn serves_the_script() {
        let res = get("/livereload.js").await;
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers()[header::CONTENT_TYPE],
            "text/javascript; charset=utf-8"
        );
        let body = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        assert_eq!(body, JS.as_bytes());
        assert!(JS.contains("new EventSource('/livereload')"));
    }

    #[tokio::test]
    async fn sends_the_token_and_stays_open_until_shutdown() {
        let res = get("/livereload").await;
        assert_eq!(res.headers()[header::CONTENT_TYPE], "text/event-stream");
        let mut body = res.into_body().into_data_stream();
        let first = body.next().await.unwrap().unwrap();
        assert_eq!(first, format!("event: token\ndata: {}\n\n", *TOKEN));
        let wait = std::time::Duration::from_millis(50);
        let more = tokio::time::timeout(wait, body.next()).await;
        assert!(more.is_err(), "stream should stay open");

        shutdown();
        assert!(body.next().await.is_none(), "shutdown ends open streams");
        let mut later = get("/livereload").await.into_body().into_data_stream();
        assert!(later.next().await.is_some());
        assert!(later.next().await.is_none(), "and those opened after it");
    }
}
