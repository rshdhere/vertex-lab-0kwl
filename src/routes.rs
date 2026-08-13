use crate::chat::{ChatState, SendMessageRequest};
use axum::{
    extract::State,
    http::StatusCode,
    response::{
        sse::{Event, KeepAlive, Sse},
        Html, Json,
    },
    routing::get,
    Router,
};
use serde_json::json;
use std::{convert::Infallible, sync::Arc, time::Duration};
use tokio_stream::{wrappers::BroadcastStream, StreamExt};

pub fn router(state: Arc<ChatState>) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .route("/api/messages", get(list_messages).post(send_message))
        .route("/api/events", get(message_events))
        .with_state(state)
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({ "ok": true }))
}

async fn index() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

async fn list_messages(State(state): State<Arc<ChatState>>) -> Json<Vec<crate::chat::Message>> {
    Json(state.list_messages().await)
}

async fn send_message(
    State(state): State<Arc<ChatState>>,
    Json(body): Json<SendMessageRequest>,
) -> Result<Json<crate::chat::Message>, StatusCode> {
    let username = body.username.trim();
    let content = body.content.trim();

    if username.is_empty() || content.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    if username.len() > 32 || content.len() > 2000 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let message = state
        .send_message(username.to_string(), content.to_string())
        .await;
    Ok(Json(message))
}

async fn message_events(
    State(state): State<Arc<ChatState>>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let rx = state.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|result| match result {
        Ok(message) => {
            let data = serde_json::to_string(&message).ok()?;
            Some(Ok(Event::default().event("message").data(data)))
        }
        Err(_) => None,
    });

    Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keep-alive"),
    )
}
