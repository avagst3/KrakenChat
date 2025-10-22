use tokio::sync::mpsc;
use tokio_tungstenite::{
    tungstenite::Message,
};

pub(super) type Sender = mpsc::UnboundedSender<Message>;