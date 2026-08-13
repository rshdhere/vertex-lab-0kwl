mod chat;
mod routes;

use chat::ChatState;
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let state = ChatState::new();
    let app = routes::router(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = TcpListener::bind(addr).await.expect("failed to bind");

    println!("Chat server listening on http://localhost:{port}");

    axum::serve(listener, app).await.expect("server error");
}
