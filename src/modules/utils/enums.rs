use serde::{Deserialize, Serialize};

#[derive(Serialize,Deserialize)]
pub enum StatusCode {
    SUCCESS,
    ErrorSender,
    ErrorReceiver,
    ErrorServer,
}
#[derive(Serialize,Deserialize)]
pub enum Media {
    MESSAGE,
    IMAGE,
    FILE,
    VoiceNote,
}

#[derive(Serialize,Deserialize)]
pub enum InMessageType {
    SIGN,
    LOG,
    COMMUNICATION,
    OTHER,
}

#[derive(Serialize,Deserialize)]
pub enum OutMessageType {    
    SUCCESS,
    ERROR,
    WARNING,
    INFO,
}