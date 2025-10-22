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

impl OMessage {
    pub fn success(content:serde_json::Value) -> OMessage {
        OMessage { status: OutMessageType::SUCCESS, content: content }
    }

    pub fn error(content:serde_json::Value) -> OMessage {
        OMessage { status: OutMessageType::ERROR, content: content }
    }

    pub fn warning(content:serde_json::Value) -> OMessage {
        OMessage { status: OutMessageType::WARNING, content: content }
    }

    pub fn info(content:serde_json::Value) -> OMessage {
        OMessage { status: OutMessageType::INFO, content: content }
    }
}