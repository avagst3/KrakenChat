use diesel::{SqliteConnection,prelude::*};

use crate::db_models::{Group, User, UserGroup};
use crate::select_all_jointure;
use crate::{db_models::NewUserGroup, insert_new};
use crate::schema::{groups,user_groups,users};

/// Create a new link between a user entity and a group entity
/// 
/// # Arguments
/// 
/// - `conn` (`&mut SqliteConnection`) - Initial database connection
/// - `user_id` (`i32`) - Target user id
/// - `group_id` (`i32`) - Target group id
/// 
/// # Returns
/// 
/// - `Option<UserGroup>` - Result of the query
/// 
/// # Examples
/// 
/// ```
/// use crate::...;
/// 
/// let _ = new_link(conn,0,0);
/// ```
pub fn new_link(conn:&mut SqliteConnection,user_id:i32,group_id:i32)->Option<UserGroup>{
    let new_link =NewUserGroup{user_id:user_id,group_id:group_id};
    insert_new!(user_groups::table,UserGroup,new_link,conn).ok()
}

/// Get all groups that a specific user is in
/// 
/// # Arguments
/// 
/// - `conn` (`&mut SqliteConnection`) - Initial database connection
/// - `user_id` (`i32`) - Target user Id
/// 
/// # Returns
/// 
/// - `Option<Vec<Group>>` - Query result (list of groups objects)
/// 
/// # Examples
/// 
/// ```
/// use crate::...;
/// 
/// let _ = get_user_groups();
/// ```
pub fn get_user_groups(conn: &mut SqliteConnection, user_id: i32) -> Option<Vec<Group>> {
    select_all_jointure!(groups::table,
        user_groups::table.on(groups::id.eq(user_groups::group_id)),
        user_groups::user_id.eq(user_id),
        groups::all_columns,
        Group,
        conn
    )
}

pub fn get_group_users(conn: &mut SqliteConnection, group_id: i32) -> Option<Vec<User>> {
    select_all_jointure!(users::table,
        user_groups::table.on(users::id.eq(user_groups::user_id)),
        user_groups::group_id.eq(group_id),
        users::all_columns,
        User,
        conn
    )
}
