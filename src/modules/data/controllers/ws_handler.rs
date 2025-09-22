use std::sync::Arc;
use serde_json::Error;
use tokio::sync::mpsc;
use tokio_tungstenite::{accept_async,tungstenite::Message};
use futures::{
    stream::StreamExt,
    SinkExt
};

use crate::modules::{data::{controllers::ws_struct::ChannelManager, models::converters::IO_messages::IMessage}, utils::enums::InMessageType};

pub(super) async fn handle_client(
    stream: tokio::net::TcpStream,
    addr: std::net::SocketAddr,
    channel_manager: Arc<ChannelManager>,
){
    let ws_stream = accept_async(stream).await.expect("Error during WebSocket handshake");
    println!("New WebSocket connection: {}",addr);

    let(mut write,mut read) = ws_stream.split();
    let(tx,mut rx) = mpsc::unbounded_channel();

    let channel_manager = channel_manager;

    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            write.send(msg).await.expect("Failed to send message");
        }
    });
    let mut current_channel = String::new();
    while let Some(message) = read.next().await {
        match message {
            Ok(Message::Text(message_text)) => {
                let message_as_string = message_text.to_string();
                let message_content:Result<IMessage,Error> = serde_json::from_str(&message_as_string);
                match message_content {
                    Ok(message_struct) => {
                        match message_struct.message_type {
                            InMessageType::SIGN => {}
                            InMessageType::COMMUNICATION => {}
                            InMessageType::LOG => {}
                            InMessageType::OTHER => {}
                            _ => eprintln!("Request with unknown message type")
                        }
                    }
                    Err(e) => eprintln!("Failed to parse message: {}",e)
                }
            }
            Ok(_) => {}
            Err(error) => eprintln!("Failed to read message : {}",error)
        }
    }
}