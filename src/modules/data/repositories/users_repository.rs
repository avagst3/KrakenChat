use crate::{insert_new, modules::data::{models::db_models::{NewUser, User}, services::db_service::DBService}, schema::users};
use diesel::{SelectableHelper,RunQueryDsl};
pub struct UserRepository<'a>{
    db : &'a mut DBService,
}

impl<'a> UserRepository<'a> {
    pub fn new(db_connection:&'a mut DBService)-> Self{
        UserRepository { db: db_connection }
    }

    pub fn get_by_id(&mut self,id:String){

    }

    pub fn get_by_username(&mut self,username:String){

    }

    pub fn add_user(&mut self, user: NewUser) -> Result<User, diesel::result::Error> {
        insert_new!(users::table, User, user, &mut self.db.connection)
    }

    pub fn update_username(&mut self){

    }

    pub fn update_profile_picture(&mut self){

    }

}