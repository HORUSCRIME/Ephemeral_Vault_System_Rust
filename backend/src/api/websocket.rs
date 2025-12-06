use crate::AppState;
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::Response,
};
use futures::{sink::SinkExt, stream::StreamExt};
use std::sync::Arc;

pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> Response {
    ws.on_upgrade(|socket| websocket_connection(socket, state))
}

async fn websocket_connection(stream: WebSocket, state: Arc<AppState>) {
    let (mut sender, mut receiver) = stream.split();

    let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(5));

    loop {
        tokio::select! {
            msg = receiver.next() => {
                if let Some(Ok(msg)) = msg {
                    if let Message::Text(text) = msg {
                        tracing::debug!("Received: {}", text);
                        
                        if text == "ping" {
                            let _ = sender.send(Message::Text("pong".to_string())).await;
                        }
                    } else if let Message::Close(_) = msg {
                        break;
                    }
                } else {
                    break;
                }
            }
            _ = interval.tick() => {
                if let Ok(count) = state.session_manager.get_active_sessions_count().await {
                    let update = serde_json::json!({
                        "type": "session_update",
                        "active_sessions": count,
                        "timestamp": chrono::Utc::now()
                    });
                    
                    if sender.send(Message::Text(update.to_string())).await.is_err() {
                        break;
                    }
                }
            }
        }
    }
}
