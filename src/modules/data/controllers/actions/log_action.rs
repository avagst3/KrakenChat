use std::{fs::File, io::{Read, Write}, sync::Arc};
use cocoon::MiniCocoon;
use num_bigint::BigUint;
use socketioxide::extract::{Data, SocketRef, State};
use tracing::debug;
use  uuid::Uuid;
use serde_json::{Value,Error};

use crate::modules::{
    crypto::{
        crypto::derive_key,
        elliptic::{EllipticCurve, Point}
    },
    data::{
        controllers::ws_handler::SocketState, 
        models::{
            converters::
                crypto_types::KeyPoint
            , 
            db_models::NewUser, 
            dtos::{error_dto::ErrorDto, log_dto::LogDto, logged_dto::LoggedDto, sign_dto::SignDto}, 
            errors::websocket_errors::EventHandlingErrors
        }
    }
};

pub async fn sign_event(
    socket: SocketRef,Data(data): Data<Value>,State(mut state): State<SocketState>
) {
    debug!("Start handling sign event with: {}",data);
    let parse_data: Result<SignDto, Error> = serde_json::from_value(data);
    let user_repo = state.global_state.user_repo.clone();
    let pk = state.global_state.private_key.clone();
    match parse_data {
        Ok(sign_dto) => {
            debug!("creating user");
            let computed_point = compute_user_point(sign_dto.point, state.global_state.curve.clone(),pk);
            state.crypto_key = Some(computed_point.clone());
            let user_id = Uuid::new_v4().to_string();
            let file_path = format!("{}.txt",user_id);
            let mut picture_file = File::create(&file_path).unwrap(); // No error handling on file creation => just believe in god and everything works
            picture_file.write(sign_dto.profile_picture.as_bytes()).unwrap(); // Same here but in addition to pray you have to donate to charity
            let insertion_ok = user_repo.add_user(NewUser {
                id: Uuid::new_v4().to_string(),
                name: &sign_dto.username,
                password: &sign_dto.password,
                picture_path: file_path,
            });
            match insertion_ok {
                Ok(_user) => {
                    let data = LoggedDto{
                        point : KeyPoint::from_point(state.global_state.server_point.clone()),
                        profile_picture : sign_dto.profile_picture,
                        channels : Vec::new()                        
                    };
                    socket.emit("logged", &data).ok();
                }
                Err(error) => {
                    let data = ErrorDto{error:EventHandlingErrors::from(error).to_string()};
                    socket.emit("error", &data).ok();
                }
            }
        }
        Err(error) => {
            let data = ErrorDto{error:EventHandlingErrors::from(error).to_string()};
            socket.emit("error", &data).ok();
        }
    }
   
}

pub async fn log_event(
    socket: SocketRef,Data(data): Data<Value>,State(mut state): State<SocketState>
){
    debug!("Start handling log event with: {}",data);
    let parse_data: Result<LogDto, Error> = serde_json::from_value(data);
    let user_repo = state.global_state.user_repo.clone();
    let user_channels_repo = state.global_state.user_channels_repo.clone();
    let pk = state.global_state.private_key.clone();
    match parse_data {
        Ok(log_dto) => {
            debug!("get user");
            let computed_point = compute_user_point(log_dto.point, state.global_state.curve.clone(),pk);
            state.crypto_key = Some(computed_point);
            let binding = user_repo.get_by_username(&log_dto.username);            
            match binding {
                Ok(user_vec) => {
                    debug!("matching user exist");
                    let first_user = user_vec.first();
                    if let Some(user) = first_user {
                        if user.password == log_dto.password {
                            let user_channels_binding = user_channels_repo.get_user_channels(&user.id);
                            state.user_id = Some(user.id.clone());
                            let mut image_file = File::open(&user.picture_path).unwrap(); // we still believe in god here
                            let mut image_content = String::new();
                            let _ = image_file.read_to_string(&mut image_content);
                            let data = LoggedDto{
                                point : KeyPoint::from_point(state.global_state.server_point.clone()),
                                profile_picture : image_content,
                                channels : user_channels_binding.unwrap_or_else(||Vec::new())                        
                            };
                            socket.emit("logged", &data).ok();
                        }else {
                            let data = ErrorDto{error:EventHandlingErrors::WrongPasswordError.to_string()} ;
                            socket.emit("error", &data).ok();
                        }
                        
                    }else {
                        let data = ErrorDto{error:EventHandlingErrors::UserNotFoundError.to_string()} ;
                        socket.emit("error", &data).ok();
                    }
                }
                Err(error) => {
                    let data = ErrorDto{error:EventHandlingErrors::from(error).to_string()};
                    socket.emit("error", &data).ok();
                }
            }
        }
        Err(error) => {
            let data = ErrorDto{error:EventHandlingErrors::from(error).to_string()};
            socket.emit("error", &data).ok();
        }
    }
}

fn compute_user_point(user_point:KeyPoint,curve:Arc<EllipticCurve>,private_key:BigUint) -> MiniCocoon {
    let user_x_as_b_uint = BigUint::parse_bytes(user_point.x.as_bytes(), 10).expect("Failed to parser user X point");
    let user_y_as_b_uint = BigUint::parse_bytes(user_point.y.as_bytes(), 10).expect("Failed to parse user Y point");
    let user_point = Point{x:user_x_as_b_uint,y:user_y_as_b_uint};
    let curve_point =  curve.scalar_multiply(&user_point, &private_key);
    let crypto_key = derive_key(curve_point.x);
    MiniCocoon::from_key(&crypto_key, &[0,32])
}