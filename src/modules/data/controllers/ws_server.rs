use std::sync::Arc;

use tokio::net::TcpListener;

use crate::modules::data::controllers::{ws_handler::handle_client, ws_struct::ChannelManager};

pub async fn start_server(address:String) -> Result<(),Box<dyn std::error::Error>>{
    let tcp_listener = TcpListener::bind(address.clone()).await;
    match tcp_listener {        
        Ok(listener) => {
            println!("Server started at {}",address);
            let channel_manager = Arc::new(ChannelManager::new());
            while let Ok((stream,addr)) = listener.accept().await {
                let channel_manager = channel_manager.clone();
                tokio::spawn(handle_client(stream, addr, channel_manager));
            } 
        }
        Err(e) => eprintln!("Failed to launch the server at {} due to {}",address,e)
    }
    Ok(())
}