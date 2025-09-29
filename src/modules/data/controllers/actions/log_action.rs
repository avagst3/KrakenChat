use std::{fs::File, io::{Read, Write}, sync::Arc};
use num_bigint::BigUint;
use  uuid::Uuid;
use serde_json::{Value,Error};

use crate::{modules::{crypto::{crypto::get_rand_big_uint, elliptic::{EllipticCurve, Point}}, data::{models::{converters::{client_actions::{LogMessage, SignMessage}, crypto_types::KeyPoint, server_actions::LogDataMessage}, db_models::NewUser, errors::websocket_errors::EventHandlingErrors}, repositories::users_repository::UserRepository}}, schema::users::picture_path};

pub fn sign_event(
    data: Value,
    user_repository: Arc<UserRepository>,
    curve: Arc<EllipticCurve>,
) -> Result<KeyPoint, EventHandlingErrors> {
    let credential: SignMessage = serde_json::from_value(data)?;
    let computed_point = compute_user_point(credential.user_point, curve);
    let user_id = Uuid::new_v4().to_string();
    let file_path = format!("{}.txt",user_id);
    let mut picture_file = File::create(&file_path)?;
    picture_file.write(credential.profile_picture.as_bytes())?;
    user_repository.add_user(NewUser {
        id: Uuid::new_v4().to_string(),
        name: &credential.username,
        password: &credential.password,
        picture_path: file_path,
    })?;
    let string_point = KeyPoint::from_point(computed_point);
    Ok(string_point)
}

pub fn log_event(
    data: Value,
    user_repository: Arc<UserRepository>,
    curve: Arc<EllipticCurve>
)->Result<LogDataMessage,EventHandlingErrors>{
    let credential:LogMessage = serde_json::from_value(data)?;
    let computed_point = compute_user_point(credential.user_point, curve);
    let binding = user_repository.get_by_username(&credential.username)?;
    let user = binding.first().unwrap();
    let mut image_file = File::open(&user.picture_path)?;
    let mut image_content = String::new();
    image_file.read_to_string(&mut image_content)?;
    let string_point = KeyPoint::from_point(computed_point);
    let message = LogDataMessage{profile_picture:image_content,server_point:string_point};
    Ok(message)
}

fn compute_user_point(user_point:KeyPoint,curve:Arc<EllipticCurve>) -> Point {
    let user_x_as_buint = BigUint::parse_bytes(user_point.x.as_bytes(), 10).expect("Failed to parser user X point");
    let user_y_as_buint = BigUint::parse_bytes(user_point.y.as_bytes(), 10).expect("Failed to parse user Y point");
    let user_point = Point{x:user_x_as_buint,y:user_y_as_buint};
    let a = get_rand_big_uint(128);
    curve.scalar_multiply(&user_point, &a)
}