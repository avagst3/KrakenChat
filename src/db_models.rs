use diesel::prelude::*;
use serde::{Serialize, Deserialize};
use crate::schema::*;

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = groups)]
pub struct Group {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = users)]
pub struct User {
    pub id: i32,
    pub uuid: String,
    pub username: String,
    pub password: String,
    pub image_path: Option<String>,
}

#[derive(Debug, Queryable, Identifiable, Associations, Serialize, Deserialize,Selectable)]
#[diesel(table_name = user_groups)]
#[diesel(primary_key(user_id, group_id))]
#[diesel(belongs_to(User))]
#[diesel(belongs_to(Group))]
pub struct UserGroup {
    pub user_id: i32,
    pub group_id: i32,
}


#[derive(Insertable)]
#[diesel(table_name = groups)]
pub struct NewGroup<'a> {
    pub name: &'a str,
}

#[derive(Insertable)]
#[diesel(table_name = users)]
pub struct NewUser<'a> {
    pub uuid: &'a str,
    pub username: &'a str,
    pub password: &'a str,
    pub image_path: Option<&'a str>,
}

#[derive(Insertable)]
#[diesel(table_name = user_groups)]
pub struct NewUserGroup {
    pub user_id: i32,
    pub group_id: i32,
}
