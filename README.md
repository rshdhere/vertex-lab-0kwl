# Helm Craft Chat

A real-time chat application built with Rust and Axum.

## Features

- Live messaging with Server-Sent Events (SSE)
- Message history on page load
- Username persistence in browser local storage
- REST API for sending and listing messages

## Getting started

```bash
cargo run
```

Open [http://localhost:3000](http://localhost:3000) in your browser.

## API

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/` | GET | Chat web UI |
| `/health` | GET | Health check (`{ "ok": true }`) |
| `/api/messages` | GET | List all messages |
| `/api/messages` | POST | Send a message (`{ "username", "content" }`) |
| `/api/events` | SSE | Real-time message stream |

## Environment

- `PORT` — server port (default: `3000`)
