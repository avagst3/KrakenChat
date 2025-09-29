use std::sync::Arc;

use tokio::net::TcpListener;

use crate::modules::{crypto::elliptic::EllipticCurve, data::{controllers::{ws_handler::handle_client, ws_struct::ChannelManager}, repositories::{channels_repository::ChannelsRepository, user_channels_repository::UserChannelsRepository, users_repository::UserRepository}}};

pub async fn start_server(
    address:&str,
    user_repository:Arc<UserRepository>,
    channel_repository:Arc<ChannelsRepository>,
    user_channels_repository:Arc<UserChannelsRepository>,
    curve:Arc<EllipticCurve>,
) -> Result<(),Box<dyn std::error::Error>>{
    let tcp_listener = TcpListener::bind(address).await;
    match tcp_listener {        
        Ok(listener) => {
            println!("Server started at {}",address);
            let channel_manager = Arc::new(ChannelManager::new());
            while let Ok((stream,addr)) = listener.accept().await {
                let channel_manager = channel_manager.clone();
                tokio::spawn(
                    handle_client(
                    stream,
                    addr, 
                    channel_manager.clone(),
                    user_repository.clone(),
                    channel_repository.clone(),
                    user_channels_repository.clone(),
                    curve.clone()
                )
            );
            } 
        }
        Err(e) => eprintln!("Failed to launch the server at {} due to {}",address,e)
    }
    Ok(())
}