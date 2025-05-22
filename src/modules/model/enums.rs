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
    AUDIO,
}

#[derive(Serialize,Deserialize)]
pub enum MessageType {
    SIGN,
    LOG,
    COMMUNICATION,
    SUCCESS,
    ERROR,
}