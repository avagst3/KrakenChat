use std::{fs::File, io::{Read, Write}, sync::Arc};
use cocoon::MiniCocoon;
use num_bigint::BigUint;
use socketioxide::extract::{Data, SocketRef, State};
use tracing::{debug, error};
use  uuid::Uuid;
use serde_json::{Value,Error};

use crate::modules::{
    crypto::{
        crypto::{derive_key, get_rand_big_uint},
        elliptic::{EllipticCurve, Point}
    },
    data::{
        controllers::ws_handler::SocketState, 
        models::{
            converters::{
                client_actions::LogMessage, 
                crypto_types::KeyPoint, 
                server_actions::LogDataMessage
            }, 
            db_models::NewUser, 
            dtos::{error_dto::ErrorDto, log_dto::LogDto, logged_dto::LoggedDto, sign_dto::{self, SignDto}}, 
            errors::websocket_errors::EventHandlingErrors
        }, 
        repositories::users_repository::UserRepository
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
            state.crypto_key = Some(computed_point);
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
    let parse_data: Result<LogDto, Error> = serde_json::from_value(data);
    let user_repo = state.global_state.user_repo.clone();
    let computed_point = compute_user_point(credential.user_point, curve);
    let binding = user_repository.get_by_username(&credential.username);
    let user = binding.first().unwrap();
    let mut image_file = File::open(&user.picture_path);
    let mut image_content = String::new();
    image_file.read_to_string(&mut image_content);
    let string_point = KeyPoint::from_point(computed_point);
    let message = LogDataMessage{profile_picture:image_content,server_point:string_point};
}

fn compute_user_point(user_point:KeyPoint,curve:Arc<EllipticCurve>,private_key:BigUint) -> MiniCocoon {
    let user_x_as_buint = BigUint::parse_bytes(user_point.x.as_bytes(), 10).expect("Failed to parser user X point");
    let user_y_as_buint = BigUint::parse_bytes(user_point.y.as_bytes(), 10).expect("Failed to parse user Y point");
    let user_point = Point{x:user_x_as_buint,y:user_y_as_buint};
    let a = get_rand_big_uint(128);
    let curve_point =  curve.scalar_multiply(&user_point, &a);
    let crypto_key = derive_key(curve_point.x);
    MiniCocoon::from_key(crypto_key, &[0,32])
}