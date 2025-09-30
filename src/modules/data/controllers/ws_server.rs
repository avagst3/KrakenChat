use std::sync::Arc;

use axum::routing::get;
use socketioxide::{SocketIo, SocketIoBuilder};
use tokio::net::TcpListener;

use crate::modules::{crypto::elliptic::EllipticCurve, data::{controllers::{ws_handler::{ on_connect}, ws_struct::ChannelManager}, repositories::{channels_repository::ChannelsRepository, user_channels_repository::UserChannelsRepository, users_repository::UserRepository}}};



#[derive(Clone)]
pub struct AppState {
    pub user_repo: Arc<UserRepository>,
    pub channel_repo: Arc<ChannelsRepository>,
    pub curve: Arc<EllipticCurve>, // optional if you need to emit globally
}


pub async fn start_server(
    address:&str,
    user_repository:Arc<UserRepository>,
    channel_repository:Arc<ChannelsRepository>,
    user_channels_repository:Arc<UserChannelsRepository>,
    curve:Arc<EllipticCurve>,
) -> Result<(),Box<dyn std::error::Error>>{
    let tcp_listener = TcpListener::bind(address).await?;
    let state = AppState {
        user_repo: user_repository.clone(),
        channel_repo: channel_repository.clone(),
        curve: curve.clone(),
    };
    let (layer,io) = SocketIo::builder().with_state(state.clone()).build_layer();
    
    io.ns("/", on_connect);
    let app = axum::Router::new()
        .route("/", get(|| async{"Hello world"}))
        .with_state(state.clone())
        .layer(layer);
    axum::serve(tcp_listener, app).await.unwrap();
    Ok(())
}