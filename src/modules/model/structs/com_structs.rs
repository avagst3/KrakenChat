use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::model::enums::MessageType;


#[derive(Serialize,Deserialize)]
pub struct IOMessage{
    pub message_type:MessageType,
    pub content : serde_json::Value,
}

#[derive(Serialize,Deserialize)]
pub struct SignMessage {
    pub username:String,
    pub password:String,
    
}

#[derive(Serialize,Deserialize)]
pub struct KeyPoint{
    pub x: String,
    pub y:String,
}

#[derive(Serialize,Deserialize)]
pub struct CommunicationMessage{
    pub client_id : Uuid,
    pub target_id: Uuid,
    pub media:MessageType,
    pub content:String,
}

#[derive(Deserialize)]
pub struct ServerComMessage{
    pub sender_id : Uuid,
    pub media:MessageType,
    pub content:String
}



