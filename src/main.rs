use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use futures_util::{StreamExt, SinkExt};
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let addr = "127.0.0.1:9001";
    let listener = TcpListener::bind(&addr).await.expect("Erreur de binding");

    println!("Serveur WebSocket lancé sur ws://{addr}");

    while let Ok((stream, addr)) = listener.accept().await {
        tokio::spawn(handle_connection(stream, addr));
    }
}

async fn handle_connection(stream: tokio::net::TcpStream, addr: SocketAddr) {
    println!("Nouvelle connexion de {addr}");

    let ws_stream = match accept_async(stream).await {
        Ok(ws) => ws,
        Err(e) => {
            eprintln!("Échec WebSocket handshake avec {addr}: {e}");
            return;
        }
    };

    let (mut write, mut read) = ws_stream.split();

    while let Some(msg) = read.next().await {
        match msg {
            Ok(tokio_tungstenite::tungstenite::Message::Text(text)) => {
                println!("De {addr}: {text}");
                let _ = write.send(tokio_tungstenite::tungstenite::Message::Text(format!("Echo: {}", text).into())).await;
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!("Erreur WebSocket avec {addr}: {e}");
                break;
            }
        }
    }

    println!("Connexion fermée pour {addr}");
}
