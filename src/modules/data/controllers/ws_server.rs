use std::sync::Arc;

use axum::routing::get;
use cocoon::MiniCocoon;
use num_bigint::BigUint;
use socketioxide::{SocketIo, SocketIoBuilder};
use tokio::net::TcpListener;

use crate::modules::{crypto::{crypto::get_rand_big_uint, elliptic::{self, EllipticCurve, Point}}, data::{controllers::{ws_handler::on_connect, ws_struct::ChannelManager}, repositories::{channels_repository::ChannelsRepository, user_channels_repository::UserChannelsRepository, users_repository::UserRepository}}};



#[derive(Clone)]
pub struct AppState {
    pub user_repo: Arc<UserRepository>,
    pub channel_repo: Arc<ChannelsRepository>,
    pub user_channels_repo : Arc<UserChannelsRepository>,
    pub curve: Arc<EllipticCurve>,
    pub server_point: Point,
    pub private_key : BigUint,
}


pub async fn start_server(
    address:&str,
    user_repository:Arc<UserRepository>,
    channel_repository:Arc<ChannelsRepository>,
    user_channels_repository:Arc<UserChannelsRepository>,
    curve:Arc<EllipticCurve>,
) -> Result<(),Box<dyn std::error::Error>>{
    let tcp_listener = TcpListener::bind(address).await?;
    let server_point = calc_server_point();
    let private_key = get_rand_big_uint(128);
    let state = AppState {
        user_repo: user_repository.clone(),
        channel_repo: channel_repository.clone(),
        user_channels_repo: user_channels_repository.clone(),
        curve: curve.clone(),
        server_point: server_point.clone(),
        private_key : private_key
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

pub fn calc_server_point() -> Point{
    let Gx_str = "40455016045274354558786913740346415152577205134457904349893168246228130477986";
    let Gy_str = "59843187096420954265061232259424777516499019789203856860384663025553505587502";
    
    let Gx = BigUint::parse_bytes(Gx_str.as_bytes(), 10).expect("Invalid number");
    let Gy = BigUint::parse_bytes(Gy_str.as_bytes(), 10).expect("Invalid number");
    elliptic::Point::new(Gx, Gy)
}