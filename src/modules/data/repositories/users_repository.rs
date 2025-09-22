use crate::{ insert_new, modules::data::{models::db_models::{NewUser, User}, services::db_service::DBService}, schema::users::{self, id,name, picture_path}, select_with_filer, update};
use diesel::prelude::*;
use diesel::SelectableHelper;
pub struct UserRepository<'a>{
    db : &'a mut DBService,
}

impl<'a> UserRepository<'a> {
    pub fn new(db_connection:&'a mut DBService)-> Self{
        UserRepository { db: db_connection }
    }

    pub fn get_by_id(&mut self,user_id:String) -> Result<Vec<User>, diesel::result::Error>{
        select_with_filer!(users::table,id.eq(user_id),User,&mut self.db.connection)
    }

    pub fn get_by_username(&mut self,username:String)-> Result<Vec<User>, diesel::result::Error>{
        select_with_filer!(users::table,name.eq(username),User,&mut self.db.connection)
    }

    pub fn add_user(&mut self, user: NewUser) -> Result<User, diesel::result::Error> {
        insert_new!(users::table, User, user, &mut self.db.connection)
    }

    pub fn update_username(&mut self,user_id:String,new_username:String)-> Result<User, diesel::result::Error>{
        update!(users::table,user_id,name.eq(new_username),User,&mut self.db.connection)
    }

    pub fn update_profile_picture(&mut self,user_id:String,new_picture_path:String)-> Result<User, diesel::result::Error>{
        update!(users::table,user_id,picture_path.eq(new_picture_path),User,&mut self.db.connection)
    }

}