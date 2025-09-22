use futures::future::OkInto;
use serde_json::{Value,Error};

use crate::modules::data::models::converters::client_actions::SignMessage;

pub fn sign_event(data:Value){
    let sign_data:Result<SignMessage,Error> = serde_json::from_value(data);
    match sign_data {
        Ok(credential) => {},
        Err(e) => eprintln!("Failed to get sign data: {}",e)
    }
}

pub fn log_event(){

}