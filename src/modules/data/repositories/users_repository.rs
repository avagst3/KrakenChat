use crate::{ insert_new, modules::{data::{models::db_models::{NewUser, User}, services::db_service::DBService}, utils::traits::DieselRepository}, schema::users::{self, id,name, picture_path}, select_with_filer, update};
use diesel::{prelude::*, r2d2::{ConnectionManager, Pool, PooledConnection}};
use diesel::SelectableHelper;
pub struct UserRepository{
    db_connection : Pool<ConnectionManager<SqliteConnection>>,
}

impl DieselRepository for UserRepository {
    fn get_conn(&self) ->PooledConnection<ConnectionManager<SqliteConnection>> {
        self.db_connection.get().expect("Failed to get connection")
    }
}

impl UserRepository {
    pub fn new(service:&DBService)-> Self{
        UserRepository { db_connection: service.connection.clone() }
    }

    pub fn get_by_id(&self,user_id:&String) -> Result<Vec<User>, diesel::result::Error>{
        let mut conn = self.get_conn();
        select_with_filer!(users::table,id.eq(user_id),User,&mut conn)
    }

    pub fn get_by_username(&self,username:&String)-> Result<Vec<User>, diesel::result::Error>{
        let mut conn = self.get_conn();
        select_with_filer!(users::table,name.eq(username),User,&mut conn)
    }

    pub fn add_user(&self, user: NewUser) -> Result<User, diesel::result::Error> {
        let mut conn = self.get_conn();
        insert_new!(users::table, User, user, &mut conn)
    }

    pub fn update_username(&self,user_id:&String,new_username:&String)-> Result<User, diesel::result::Error>{
        let mut conn = self.get_conn();
        update!(users::table,user_id,name.eq(new_username),User,&mut conn)
    }

    pub fn update_profile_picture(&self,user_id:&String,new_picture_path:&String)-> Result<User, diesel::result::Error>{
        let mut conn = self.get_conn();
        update!(users::table,user_id,picture_path.eq(new_picture_path),User,&mut conn)
    }

}