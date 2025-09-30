
use serde::Deserialize;

use crate::modules::data::models::converters::crypto_types::KeyPoint;


#[derive(Deserialize)]
pub(crate) struct SignDto{
    pub username:String,
    pub password:String,
    pub profile_picture:String,
    pub point:KeyPoint
}