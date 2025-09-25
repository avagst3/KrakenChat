use diesel::{RunQueryDsl, SqliteConnection};
use karkenhead::{modules::data::{models::db_models::{NewChannel, NewUser, UserChannel}, repositories::{channels_repository::ChannelsRepository, user_channels_repository::UserChannelsRepository, users_repository::{self, UserRepository}}, services::db_service::{self, DB}}, schema::{channels, user_channels, users}};
use uuid::Uuid;

fn clean_database(conn: &mut SqliteConnection) {
    diesel::delete(users::table).execute(conn).expect("Failed to clean users table");
    diesel::delete(channels::table).execute(conn).expect("Failed to clean channels table");
    diesel::delete(user_channels::table).execute(conn).expect("Failed to clean user_channels table");
}

#[test]
fn test_user_repository() { 
    // Create all required element for the tests 
    let mut conn = &DB;
    let user = NewUser{id:"abcd".to_string(),name:"username",password:"password",picture_path:"picture.png".to_string()};
    let repo = users_repository::UserRepository::new(&mut conn);

    println!("---Test insertion---");
    // Test insertion
    let insertion = repo.add_user(user);
    assert!(insertion.is_ok(),"User insertion failed: {:?}", insertion.err());

    // Test get by id
    let fetched_user = repo.get_by_id(&"abcd".to_string());
    assert!(fetched_user.is_ok(), "Failed to fetch user: {:?}", fetched_user.err());
    let binding = fetched_user.unwrap();
    let fetched_user = binding.first().unwrap();
    assert_eq!(fetched_user.id, "abcd");
    assert_eq!(fetched_user.name, "username");
    assert_eq!(fetched_user.picture_path, "picture.png");

    // Test get by name
    let fetched_user = repo.get_by_username(&"username".to_string());
    assert!(fetched_user.is_ok(), "Failed to fetch user: {:?}", fetched_user.err());
    let binding = fetched_user.unwrap();
    let fetched_user = binding.first().unwrap();
    assert_eq!(fetched_user.id, "abcd");
    assert_eq!(fetched_user.name, "username");
    assert_eq!(fetched_user.picture_path, "picture.png");

    // Test update picture path
    let new_picture_path = String::from("my_pict.png"); 
    let update_path = repo.update_profile_picture(&"abcd".to_string(), &new_picture_path);
    assert!(update_path.is_ok(),"Failed to update path {:?}",update_path.err());
    assert_eq!(update_path.unwrap().picture_path,new_picture_path);

    // Test update username
    let new_username = String::from("acuso");
    let update_username = repo.update_username(&"abcd".to_string(), &new_username);
    assert!(update_username.is_ok(),"Failed to update username {:?}",update_username.err());
    assert_eq!(update_username.unwrap().name,new_username);
    let mut db_conn = conn.connection.get().expect("Failled to get connection");

    clean_database(&mut db_conn); //Cleaning the database from test data (only for sqlite)
    
}

#[test]
fn test_channels_repository() {
    let mut conn =&DB;
    let channel = NewChannel{id:"azert".to_string(),name:"chan"};
    let repo = ChannelsRepository::new(&mut conn);

    // Test insert new channel
    let insertion = repo.new_channel(channel);
    assert!(insertion.is_ok(),"Failed to insert channel: {:?}",insertion.err());

    // Test get channel by id
    let fetch_channel = repo.select_by_id(&"azert".to_string());
    assert!(fetch_channel.is_ok(),"Failed to get channel: {:?}",fetch_channel.err());
    let binding = fetch_channel.unwrap();
    let selected_channel =binding.first().unwrap();
    assert_eq!(selected_channel.name,"chan");

    // Test update channel name
    let new_name = String::from("mychan");
    let update_channel = repo.update_name(&"azert".to_string(), &new_name);
    assert!(update_channel.is_ok(),"Failed to update channel name:  {:?}",update_channel.err());
    assert_eq!(update_channel.unwrap().name,new_name);

    // Test delete channel
    let delete_result = repo.delete(&"azert".to_string());
    assert!(delete_result.is_ok(), "Failed to delete channel: {:?}", delete_result.err());
    assert_eq!(delete_result.unwrap(), 1); // Ensure one row was deleted
    // Verify channel no longer exists
    let fetch_after_delete = repo.select_by_id(&"azert".to_string());
    assert!(fetch_after_delete.is_ok(), "Failed to fetch channel after deletion: {:?}", fetch_after_delete.err());
    assert!(fetch_after_delete.unwrap().is_empty(), "Channel was not deleted properly");
    let mut db_conn = conn.connection.get().expect("Failled to get connection");
    clean_database(&mut db_conn);
}

#[test]
fn test_user_channel_repository()  {
    let mut conn = &DB;
    let repo = UserChannelsRepository::new(&mut conn);
    let u_repo = UserRepository::new(&mut conn);
    let c_repo = ChannelsRepository::new(&mut conn);
    let user = NewUser {id:Uuid::new_v4().to_string(),name:"user",password:"1234",picture_path:"pict.png".to_string()};
    let channel = NewChannel{id:Uuid::new_v4().to_string(),name:"my_channel"};
    let user_channel = UserChannel{user_id:user.id.clone(),channel_id:channel.id.clone()};
    let created_channel = c_repo.new_channel(channel).unwrap();
    let created_user = u_repo.add_user(user).unwrap();
    // Test insertion
    let insertion = repo.add_user_to_channel(user_channel);
    assert!(insertion.is_ok(),"Failed to join user to channel: {:?}",insertion.err());
    
    // Test get user channels
    let user_channels = repo.get_user_channels(&created_user.id);
    assert!(user_channels.is_some());
    let binding = user_channels.unwrap();
    assert!(!binding.is_empty());
    let first_channel = binding.first().unwrap();
    assert_eq!(created_channel.id.clone(),first_channel.id);

    // Test get channel users
    let channel_users = repo.get_channel_users(&created_channel.id);
    assert!(channel_users.is_some());
    let binding = channel_users.unwrap() ;
    assert!(!binding.is_empty());
    let first_user = binding.first().unwrap();
    assert_eq!(created_user.id.clone(),first_user.id);

    // Test delete user from channel
    let delete_user = repo.remove_user_from_channel(&created_channel.id, &created_user.id);
    assert!(delete_user.is_ok());
    assert_eq!(delete_user.unwrap(),1);
    let mut db_conn = conn.connection.get().expect("Failled to get connection");
    clean_database(&mut db_conn);
}