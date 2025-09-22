use serde_json::Value;

use crate::modules::model::{structs::client_actions::SignMessage, traits::EventHandler};

pub struct HandleSign;

impl EventHandler for HandleSign {
     async fn handle(&self, content:Value, mut writer:futures_util::stream::SplitSink<tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>, tokio_tungstenite::tungstenite::Message>) {
        let parsed_message: Result<SignMessage, _> = serde_json::from_value(content);
        match parsed_message {
            Ok(message) => {
                // Handle the successfully parsed message
                if let Err(e) = writer.send(tokio_tungstenite::tungstenite::Message::Text(format!("Received: {:?}", message))).await {
                    eprintln!("Failed to send message: {}", e);
                }
            }
            Err(e) => {
                // Handle the error, e.g., log it or return it
                eprintln!("Failed to parse SignMessage: {}", e);
            }
        }
    }
}





pub fn handle_log(){

}