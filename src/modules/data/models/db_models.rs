use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use crate::schema::{users, channels, user_channels};



#[derive(Queryable,Selectable,Serialize,Deserialize)]
pub struct User {
    pub id: String,
    pub name: String,
    pub password: String,
    pub picture_path:String,
}

#[derive(Insertable)]
#[diesel(table_name = users)]
pub struct NewUser<'a> {
    pub id: String,
    pub name: &'a str,
    pub password: &'a str,
    pub picture_path:String,
}

#[derive(Queryable,Selectable,Serialize,Deserialize)]
pub struct Channel {
    pub id: String,
    pub name: String,
}

#[derive(Insertable)]
#[diesel(table_name = channels)]
pub struct NewChannel<'a> {
    pub id: String,
    pub name: &'a str,
}

#[derive(Queryable, Insertable, Associations, Identifiable,Selectable)]
#[diesel(table_name = user_channels)]
#[diesel(belongs_to(User, foreign_key = user_id))]
#[diesel(belongs_to(Channel, foreign_key = channel_id))]
#[diesel(primary_key(user_id, channel_id))]
pub struct UserChannel {
    pub user_id: String,
    pub channel_id: String,
}