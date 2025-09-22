
use karkenhead::modules::controllers::ws_controller::handle_message;
use tokio::net::{TcpListener};



#[tokio::main]
async fn main() {
    let addr = "127.0.0.1:9001";
    let listener = TcpListener::bind(&addr).await.expect("Erreur de binding");

    println!("Serveur WebSocket lancé sur ws://{addr}");
    
    while let Ok((stream, addr)) = listener.accept().await {
        tokio::spawn(handle_message(stream, addr));
    }
}
