use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::{data::models::converters::crypto_types::KeyPoint, utils::enums::Media};

#[derive(Serialize,Deserialize)]
pub struct SignMessage {
    pub username:String,
    pub password:String,
    pub profile_picture:String,
    pub user_point : KeyPoint,
}

#[derive(Serialize,Deserialize)]
pub struct LogMessage{
    pub username:String,
    pub password:String,
    pub user_point: KeyPoint,
}

#[derive(Serialize,Deserialize)]
pub struct CommunicationMessage{
    pub client_id : Uuid,
    pub target_id: Uuid,
    pub channel_id : String,
    pub media:Media,
    pub content:String,
}