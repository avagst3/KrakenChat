use std::fmt::Display;

#[non_exhaustive]
#[derive(Debug)]
pub enum EventHandlingErrors{
    JsonParsingError(serde_json::Error),
    DataBaseError(diesel::result::Error),
    FileError(std::io::Error),
    UserNotFoundError,
    WrongPasswordError,
}

impl From<serde_json::Error> for EventHandlingErrors {
    fn from(error:serde_json::Error) -> Self {
        Self::JsonParsingError(error)
    }
}

impl From<diesel::result::Error> for EventHandlingErrors {
    fn from(value: diesel::result::Error) -> Self {
        Self::DataBaseError(value)
    }
}

impl From<std::io::Error> for EventHandlingErrors {
    fn from(value: std::io::Error) -> Self {
        Self::FileError(value)
    }
}

impl Display for EventHandlingErrors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DataBaseError(e) => Display::fmt(e, f),
            Self::JsonParsingError(e) => Display::fmt(e, f),
            Self::FileError(e) => Display::fmt(&e, f),
            Self::UserNotFoundError => Display::fmt(&self, f),
            Self::WrongPasswordError=> Display::fmt(&self, f),
        }
    }
}

impl std::error::Error for EventHandlingErrors {}