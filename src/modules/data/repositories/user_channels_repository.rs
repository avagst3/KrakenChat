use diesel::prelude::*;
use diesel::r2d2::ConnectionManager;
use diesel::r2d2::Pool;
use diesel::SelectableHelper;

use crate::delete;
use crate::insert_new;
use crate::modules::data::models::db_models::Channel;
use crate::modules::data::models::db_models::User;
use crate::modules::data::models::db_models::UserChannel;
use crate::modules::data::services::db_service;
use crate::modules::data::services::db_service::DBService;
use crate::modules::utils::traits::DieselRepository;
use crate::schema::channels;
use crate::schema::user_channels;
use crate::schema::users;
use crate::select_all_jointure;

pub struct UserChannelsRepository{
    pub db_connection:Pool<ConnectionManager<SqliteConnection>>,
}

impl DieselRepository for UserChannelsRepository {
    fn get_conn(&self) ->diesel::r2d2::PooledConnection<ConnectionManager<SqliteConnection>> {
        self.db_connection.get().expect("Failed to get connection")
    }
}

impl UserChannelsRepository {
    pub fn new(db_service:&DBService) -> Self {
        UserChannelsRepository { db_connection: db_service.connection.clone() }
    }

    pub fn add_user_to_channel(&self,record:UserChannel) -> Result<UserChannel, diesel::result::Error>{
        let mut conn = self.get_conn();
        insert_new!(user_channels::table,UserChannel,record,&mut conn)
    }

    pub fn get_user_channels(&self, user_id: &String) -> Option<Vec<Channel>> {
        let mut conn = self.get_conn();
        select_all_jointure!(
            user_channels::table
                .inner_join(channels::table)
                .inner_join(users::table.on(users::id.eq(user_channels::user_id))),
            users::id.eq(user_id),
            (channels::id, channels::name),
            Channel,
            &mut conn
        )
    }

    pub fn get_channel_users(&self,channel_id:&String) -> std::option::Option<Vec<User>>{
        let mut conn = self.get_conn();
        select_all_jointure!(
            user_channels::table
                .inner_join(channels::table)
                .inner_join(users::table.on(users::id.eq(user_channels::user_id))),
            channels::id.eq(channel_id),
            (users::id,users::name,users::password,users::picture_path),
            User,
            &mut conn
        )
    }

    pub fn remove_user_from_channel(&self,channel_id:&String,user_id: &String) -> Result<usize, diesel::result::Error> {
        let mut conn = self.get_conn();
        delete!(user_channels::table
            .filter(user_channels::user_id.eq(user_id))
            .filter(user_channels::channel_id.eq(channel_id)),&mut conn)
    }
    
}