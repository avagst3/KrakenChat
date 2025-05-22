#[derive(Debug)]
pub enum MessageParseError {
    InvalidMessageFormat,
    JsonError(serde_json::Error),
    UnsupportedMessageType,
}