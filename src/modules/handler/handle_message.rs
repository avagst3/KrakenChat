use std::{collections::HashMap, net::SocketAddr, sync::Arc};
use tokio::sync::Mutex;
use serde_json::{self, json};
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::{accept_async, tungstenite::Message};

use crate::modules::{ model::{enums::MessageType, structs::{com_structs::IOMessage, errors::MessageParseError}, types::LogedClients}};

use super::{handle_communication::handle_communication, handle_register::{handle_log, handle_sign}};


/// Handle connection for a client
/// 
/// # Arguments
/// 
/// - `stream` (`tokio`) - Describe this parameter.
/// - `address` (`SocketAddr`) - Describe this parameter.
/// 
/// # Examples
/// 
/// ```no_run
/// use crate::...;
/// 
/// async {
///   let result = handle_connection().await;
/// };
/// ```
pub async fn handle_message(stream:tokio::net::TcpStream,address:SocketAddr) {

    let ws_stream = match accept_async(stream).await {
        Ok(ws) => ws,
        Err(e) => {
            eprintln!("Error while upgrating to websocket {}",e);
            return ;
        },
    };

    let clients:LogedClients = Arc::new(Mutex::new(HashMap::new()));

    //split stream into read and write function
    let (mut write, mut read) = ws_stream.split();

    //loop for recive and treating message
    while let Some(msg) = read.next().await {
        match msg {
            Ok(message) => {
                let _ = match parse_message(message) {
                    Ok(msg) => {
                        match msg.message_type {
                            crate::modules::model::enums::MessageType::SIGN => handle_sign(msg.content),
                            crate::modules::model::enums::MessageType::LOG => handle_log(),
                            crate::modules::model::enums::MessageType::COMMUNICATION => handle_communication(),
                            _ => {},
                        }
                    },
                    Err(err) => {
                        match err {
                             MessageParseError::InvalidMessageFormat => {
                                let message = error_message_as_string("Mauvais format de donnée");
                                let _ = write.send(Message::Text(message.into()));
                            },
                            MessageParseError::JsonError(_error) => {
                                let message = error_message_as_string("Le message n'est pas un json");
                                let _ = write.send(Message::Text(message.into()));
                            },
                            MessageParseError::UnsupportedMessageType => {
                                let message = error_message_as_string("Type de message non supporté");
                                let _ = write.send(Message::Text(message.into()));
                            },
                        }
                    },
                };
            }
            Err(e) => {
                break;
            }
        }
    }

}


fn parse_message(message:Message) -> Result<IOMessage,MessageParseError>{
    let text = match message {
        Message::Text(t) => t,
        Message::Binary(b) => String::from_utf8(b.to_vec()).map_err(|_| MessageParseError::InvalidMessageFormat)?.into(),
        _ => return Err(MessageParseError::UnsupportedMessageType),
    };

    serde_json::from_str(&text).map_err(MessageParseError::JsonError)
}

fn error_message_as_string(message:&str) -> String{
    let message = IOMessage{
        message_type:MessageType::ERROR,
        content : json!({"message":message})
    } ;
    serde_json::to_string(&message).unwrap()
}