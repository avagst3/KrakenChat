use diesel::prelude::*;
use diesel::SelectableHelper;

use crate::delete;
use crate::insert_new;
use crate::modules::data::models::db_models::Channel;
use crate::modules::data::models::db_models::User;
use crate::modules::data::models::db_models::UserChannel;
use crate::modules::data::services::db_service::DBService;
use crate::schema::channels;
use crate::schema::user_channels;
use crate::schema::users;
use crate::select_all_jointure;

pub struct UserChannelsRepository<'a>{
    pub db:&'a mut DBService,
}

impl<'a> UserChannelsRepository<'a>  {
    pub fn new(db_connection:&'a mut DBService) -> Self {
        UserChannelsRepository { db: db_connection }
    }

    pub fn add_user_to_channel(&mut self,record:UserChannel) -> Result<UserChannel, diesel::result::Error>{
        insert_new!(user_channels::table,UserChannel,record,&mut self.db.connection)
    }

    pub fn get_user_channels(&mut self, user_id: String) -> Option<Vec<Channel>> {
        select_all_jointure!(
            user_channels::table
                .inner_join(channels::table)
                .inner_join(users::table.on(users::id.eq(user_channels::user_id))),
            users::id.eq(user_id),
            (channels::id, channels::name),
            Channel,
            &mut self.db.connection
        )
    }

    pub fn get_channel_users(&mut self,channel_id:String) -> std::option::Option<Vec<User>>{
        select_all_jointure!(
            user_channels::table
                .inner_join(channels::table)
                .inner_join(users::table.on(users::id.eq(user_channels::user_id))),
            channels::id.eq(channel_id),
            (users::id,users::name,users::password,users::picture_path),
            User,
            &mut self.db.connection
        )
    }

    pub fn remove_user_from_channel(&mut self,channel_id:String,user_id: String) -> Result<usize, diesel::result::Error> {
        delete!(user_channels::table
            .filter(user_channels::user_id.eq(user_id))
            .filter(user_channels::channel_id.eq(channel_id)),&mut self.db.connection)
    }
    
}