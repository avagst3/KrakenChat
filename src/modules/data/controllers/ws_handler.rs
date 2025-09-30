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

pub(crate) async fn on_connect(
    socket: SocketRef,
    Data(data): Data<Value>,
    State(state): State<AppState>,   // 👈 HERE
) {
    info!(ns = socket.ns(), ?socket.id, "Socket.IO connected");
    
    // Add reference to state data
    let user_repo = state.user_repo.clone();
    let channel_repo = state.channel_repo.clone();
    let user_channels_repo = state.user_channels_repo.clone();
    let curve = state.curve.clone();
    let server_point = state.server_point;
    let private_key: Option<MiniCocoon> = None;

    socket.emit("auth", &data).ok();

    socket.on(
        "message",
        async |Data::<Value>(data), ack: AckSender| {
            info!(?data, "Received event");
    
            // Send acknowledgment immediately
            ack.send(&data).ok();

            todo!("Message proccessing");
        },
    );

    socket.on(
        "sign",
        async |Data::<Value>(data), ack: AckSender| {
            info!(?data, "Received event");

            ack.send(&data).ok();

            todo!("Sign processing");
        },
    );

    socket.on(
        "log",
        async |Data::<Value>(data), ack: AckSender| {
            info!(?data, "Received event");

            // Send acknowledgment immediately
            ack.send(&data).ok();

            todo!("Log processing");
        },
    );

    socket.on(
        "update_picture_request",
        async |Data::<Value>(data), ack: AckSender| {
            info!(?data, "Received event");

            // Send acknowledgment immediately
            ack.send(&data).ok();

            todo!("Update pp proccessing");
        },
    );

    socket.on(
        "new_room_request",
        async |Data::<Value>(data), ack: AckSender| {
            info!(?data, "Received event");

            // Send acknowledgment immediately
            ack.send(&data).ok();

            todo!("New room proccessing");
        },
    );

    socket.on(
        "get_user_request",
        async |Data::<Value>(data), ack: AckSender| {
            info!(?data, "Received event");

            // Send acknowledgment immediately
            ack.send(&data).ok();

            todo!("Get user proccessing");
        },
    );

    socket.on(
        "add_user_request",
        async |Data::<Value>(data), ack: AckSender| {
            info!(?data, "Received event");

            // Send acknowledgment immediately
            ack.send(&data).ok();

            todo!("Add user proccessing");
        },
    );

    socket.on(
        "typing",
        async |Data::<Value>(data), ack: AckSender| {
            info!(?data, "Received event");

            // Send acknowledgment immediately
            ack.send(&data).ok();

            todo!("Typing proccessing");
        },
    );

    socket.on(
        "typing_end",
        async |Data::<Value>(data), ack: AckSender| {
            info!(?data, "Received event");

            // Send acknowledgment immediately
            ack.send(&data).ok();

            todo!("Typing end proccessing");
        },
    );
    
    socket.on(
        "update_channel_name", 
        async |Data::<Value>(data), ack: AckSender| {
            info!(?data, "Received event");

            // Send acknowledgment immediately
            ack.send(&data).ok();

            todo!("Update channel name proccessing");
        },
    );
}

