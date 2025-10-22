use serde::Serialize;

use crate::modules::data::models::{converters::crypto_types::KeyPoint, db_models::Channel};

#[derive(Serialize)]
pub(crate) struct LoggedDto{
    pub point : KeyPoint,
    pub profile_picture : String,
    pub channels : Vec<Channel>
}