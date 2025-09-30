use serde::Deserialize;

use crate::modules::data::models::converters::crypto_types::KeyPoint;

#[derive(Deserialize)]
pub(crate) struct LogDto{
    pub username : String,
    pub password : String,
    pub point : KeyPoint,
}