use diesel::prelude::*;
use diesel::r2d2::ConnectionManager;
use diesel::r2d2::Pool;
use diesel::SelectableHelper;

use crate::delete;
use crate::insert_new;
use crate::modules::data::models::db_models::Channel;
use crate::modules::data::models::db_models::NewChannel;
use crate::modules::data::services::db_service::DBService;
use crate::modules::utils::traits::DieselRepository;
use crate::schema::channels;
use crate::schema::channels::id;
use crate::schema::channels::name;
use crate::select_with_filer;
use crate::update;

pub struct ChannelsRepository{
    db_connection: Pool<ConnectionManager<SqliteConnection>>,
}

impl DieselRepository for ChannelsRepository  {
    fn get_conn(&self) ->diesel::r2d2::PooledConnection<ConnectionManager<SqliteConnection>> {
        self.db_connection.get().expect("Failed to get connection")
    }
}

impl ChannelsRepository   {
    pub fn new(db_connection:&DBService) -> Self {
        ChannelsRepository { db_connection: db_connection.connection.clone() } // here clone don't copy the reference but add a reference (due to pool)
    }

    pub fn new_channel(&self,channel:NewChannel) -> Result<Channel, diesel::result::Error> {
        let mut conn = self.get_conn();
        insert_new!(channels::table,Channel,channel,&mut conn)
    }

    pub fn select_by_id(&self,channel_id:&String) -> Result<Vec<Channel>,diesel::result::Error> {
        let mut conn = self.get_conn();
        select_with_filer!(channels::table,id.eq(channel_id),Channel,&mut conn)
    }

    pub fn update_name(&self,channel_id:&String,new_name:&String) -> Result<Channel,diesel::result::Error> {
        let mut conn = self.get_conn();
        update!(channels::table,channel_id,name.eq(new_name),Channel,&mut conn)
    }

    pub fn delete(&self,channel_id:&String) -> Result<usize, diesel::result::Error> {
        let mut conn = self.get_conn();
        delete!(channels::table.filter(id.eq(channel_id)),&mut conn)
    }
}