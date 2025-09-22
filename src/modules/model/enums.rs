use serde::{Deserialize, Serialize};

#[derive(Serialize,Deserialize)]
pub enum StatusCode {
    SUCCESS,
    ERROR_SENDER,
    ERROR_RECEIVER,
    ERROR_SERVER,
}
#[derive(Serialize,Deserialize)]
pub enum Media {
    MESSAGE,
    IMAGE,
    FILE,
    VOICE_NOTE,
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