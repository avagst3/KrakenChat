use diesel::prelude::*;
use diesel::SelectableHelper;

use crate::delete;
use crate::insert_new;
use crate::modules::data::models::db_models::Channel;
use crate::modules::data::models::db_models::NewChannel;
use crate::modules::data::services::db_service::DBService;
use crate::schema::channels;
use crate::schema::channels::id;
use crate::schema::channels::name;
use crate::select_with_filer;
use crate::update;

pub struct ChannelsRepository<'a>{
    db:&'a mut DBService,
}
impl<'a> ChannelsRepository <'a>  {
    pub fn new(db_connection:&'a mut DBService) -> Self {
        ChannelsRepository { db: db_connection }
    }

    pub fn new_channel(&mut self,channel:NewChannel) -> Result<Channel, diesel::result::Error> {
        insert_new!(channels::table,Channel,channel,&mut self.db.connection)
    }

    pub fn select_by_id(&mut self,channel_id:String) -> Result<Vec<Channel>,diesel::result::Error> {
        select_with_filer!(channels::table,id.eq(channel_id),Channel,&mut self.db.connection)
    }

    pub fn update_name(&mut self,channel_id:String,new_name:String) -> Result<Channel,diesel::result::Error> {
        update!(channels::table,channel_id,name.eq(new_name),Channel,&mut self.db.connection)
    }

    pub fn delete(&mut self,channel_id:String) -> Result<usize, diesel::result::Error> {
        delete!(channels::table.filter(id.eq(channel_id)),&mut self.db.connection)
    }
}