use serde::{Deserialize, Serialize};

use crate::modules::utils::enums::{InMessageType, OutMessageType};





#[derive(Serialize,Deserialize)]
pub struct IMessage{
    pub message_type:InMessageType,
    pub content : serde_json::Value,
}

#[derive(Serialize,Deserialize)]
pub struct OMessage{
    pub status:OutMessageType,
    pub content :serde_json::Value,
}