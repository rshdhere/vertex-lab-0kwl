use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Message {
    pub id: Uuid,
    pub username: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct SendMessageRequest {
    pub username: String,
    pub content: String,
}

pub struct ChatState {
    messages: RwLock<Vec<Message>>,
    tx: broadcast::Sender<Message>,
}

impl ChatState {
    pub fn new() -> Arc<Self> {
        let (tx, _) = broadcast::channel(256);
        Arc::new(Self {
            messages: RwLock::new(Vec::new()),
            tx,
        })
    }

    pub async fn list_messages(&self) -> Vec<Message> {
        self.messages.read().await.clone()
    }

    pub async fn send_message(&self, username: String, content: String) -> Message {
        let message = Message {
            id: Uuid::new_v4(),
            username: username.trim().to_string(),
            content: content.trim().to_string(),
            created_at: Utc::now(),
        };

        self.messages.write().await.push(message.clone());
        let _ = self.tx.send(message.clone());
        message
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Message> {
        self.tx.subscribe()
    }
}
