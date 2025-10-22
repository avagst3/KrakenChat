use std::{collections::HashMap, sync::Arc};
use tokio::sync::Mutex;
use uuid::Uuid;

pub type LogedClients = Arc<Mutex<HashMap<Uuid, WriteFunction>>>;
pub type WriteFunction = Arc<Mutex<tokio_tungstenite::tungstenite::protocol::Message>>;
