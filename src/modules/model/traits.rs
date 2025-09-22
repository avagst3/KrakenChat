use futures_util::stream::SplitSink;
use serde_json::Value;
use tokio::net::TcpStream;
use tokio_tungstenite::{tungstenite::Message, WebSocketStream};

pub trait EventHandler{
    async fn handle(&self, content:Value,writer:SplitSink<WebSocketStream<TcpStream>, Message>);
}