use std::sync::Arc;
use serde_json::Error;
use tokio::sync::mpsc;
use tokio_tungstenite::{accept_async,tungstenite::Message};
use futures::{
    stream::StreamExt,
    SinkExt
};

use crate::modules::{crypto::elliptic::EllipticCurve, data::{controllers::{actions::log_action::{log_event, sign_event}, ws_struct::ChannelManager}, models::converters::{crypto_types::KeyPoint, IO_messages::{IMessage, OMessage}}, repositories::{channels_repository::ChannelsRepository, user_channels_repository::UserChannelsRepository, users_repository::UserRepository}}, utils::enums::{InMessageType, OutMessageType}};

pub(super) async fn handle_client(
    stream: tokio::net::TcpStream,
    addr: std::net::SocketAddr,
    channel_manager: Arc<ChannelManager>,
    user_repository:Arc<UserRepository>,
    channel_repository:Arc<ChannelsRepository>,
    user_channels_repository:Arc<UserChannelsRepository>,
    curve:Arc<EllipticCurve>,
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
                            InMessageType::SIGN => {
                                let event_result = sign_event(message_struct.content, user_repository.clone(),curve.clone());
                                match event_result {
                                    Ok(action_success) => {
                                        let keypoint_json = serde_json::to_value(action_success).unwrap();
                                        let output_message = OMessage::success(keypoint_json);
                                        let json_message = serde_json::to_string(&output_message).unwrap();
                                        tx.send(Message::Text(json_message.into())).unwrap()
                                    }
                                    Err(action_error) =>{
                                        let error_as_json = serde_json::to_value(action_error.to_string()).unwrap();
                                        let output_message = OMessage::error(error_as_json);
                                        let json_message = serde_json::to_string(&output_message).unwrap();
                                        tx.send(Message::Text(json_message.into())).unwrap()
                                    }
                                }
                            },
                            InMessageType::COMMUNICATION => {}
                            InMessageType::LOG => {
                                let event_result = log_event(message_struct.content, user_repository.clone(),curve.clone());
                                match event_result {
                                    Ok(action_success) => {
                                        let keypoint_json = serde_json::to_value(action_success).unwrap();
                                        let output_message = OMessage::success(keypoint_json);
                                        let json_message = serde_json::to_string(&output_message).unwrap();
                                        tx.send(Message::Text(json_message.into())).unwrap()
                                    }
                                    Err(action_error) =>{
                                        let error_as_json = serde_json::to_value(action_error.to_string()).unwrap();
                                        let output_message = OMessage::error(error_as_json);
                                        let json_message = serde_json::to_string(&output_message).unwrap();
                                        tx.send(Message::Text(json_message.into())).unwrap()
                                    }
                                }
                            }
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