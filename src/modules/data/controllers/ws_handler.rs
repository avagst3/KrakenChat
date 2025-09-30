use std::sync::Arc;
use cocoon::MiniCocoon;
use serde_json::Error;
use tokio::sync::mpsc;
use tokio_tungstenite::{accept_async,tungstenite::Message};
use futures::{
    stream::StreamExt,
    SinkExt
};

use crate::modules::{crypto::elliptic::EllipticCurve, data::{controllers::{actions::log_action::{log_event, sign_event}, ws_server::AppState, ws_struct::ChannelManager}, models::converters::{crypto_types::KeyPoint, IO_messages::{IMessage, OMessage}}, repositories::{channels_repository::ChannelsRepository, user_channels_repository::UserChannelsRepository, users_repository::UserRepository}}, utils::enums::{InMessageType, OutMessageType}};

use socketioxide::{adapter::Adapter, extract::{AckSender, Data, SocketRef, State}, SocketIo};
use rmpv::Value;
use tracing::info;

#[derive(Clone)]
pub(super) struct SocketState{
    pub global_state : AppState,
    pub crypto_key : Option<MiniCocoon>,
    pub user_id : Option<String>
}

pub(crate) async fn on_connect(
    socket: SocketRef,
    Data(data): Data<Value>,
    State(state): State<AppState>,   // 👈 HERE
) {
    info!(ns = socket.ns(), ?socket.id, "Socket.IO connected");
    
    // Add reference to state data
    let mut socket_state = SocketState{
        global_state:state.clone(),
        crypto_key:None,
        user_id:None,
    };

    socket.emit("auth", &data).ok();

    socket.on("sign",sign_event);
    socket.on("log",generic_handler);
    socket.on("message",generic_handler);
    socket.on("update_picture_request",generic_handler);
    socket.on("new_room_request",generic_handler);
    socket.on("get_user_request",generic_handler);
    socket.on("add_user_request",generic_handler);
    socket.on("typing",generic_handler);
    socket.on("typing_end",generic_handler);
    socket.on("update_channel_name",generic_handler);
}
async fn generic_handler(socket: SocketRef,Data(data): Data<Value>,State(state): State<SocketState>) {
    info!("Receive unhandled socket event with {}",data);
    socket.emit("unhanlded_event", "This event is not handled").ok();
}