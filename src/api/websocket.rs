use axum::{
    extract::{
        ws::{Message, WebSocket},
        Extension, State, WebSocketUpgrade,
    },
    response::Response,
};
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::{error, info};

pub async fn handle_websocket(
    ws: WebSocketUpgrade,
    Extension(tx): Extension<broadcast::Sender<serde_json::Value>>,
) -> Response {
    ws.on_upgrade(|socket| handle_socket(socket, tx))
}

async fn handle_socket(socket: WebSocket, tx: broadcast::Sender<serde_json::Value>) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = tx.subscribe();

    // Task para enviar mensagens do broadcast para o cliente
    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            let json_msg = match serde_json::to_string(&msg) {
                Ok(s) => s,
                Err(e) => {
                    error!("Erro ao serializar mensagem: {}", e);
                    continue;
                }
            };

            if sender.send(Message::Text(json_msg)).await.is_err() {
                break;
            }
        }
    });

    // Task para receber mensagens do cliente
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if let Message::Text(text) = msg {
                info!("Mensagem recebida do WebSocket: {}", text);
                // Aqui você pode processar mensagens do cliente se necessário
            } else if let Message::Close(_) = msg {
                break;
            }
        }
    });

    // Aguardar uma das tasks terminar
    tokio::select! {
        _ = (&mut send_task) => recv_task.abort(),
        _ = (&mut recv_task) => send_task.abort(),
    };

    info!("Conexão WebSocket fechada");
}

