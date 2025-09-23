use diesel::{RunQueryDsl, SqliteConnection};
use karkenhead::{modules::data::{models::db_models::{NewUser}, repositories::users_repository, services::db_service}, schema::users};

pub fn clean_database(conn: &mut SqliteConnection) {
    diesel::delete(users::table).execute(conn).expect("Failed to clean users table");
    // diesel::delete(channels::table).execute(conn).expect("Failed to clean channels table");
    // diesel::delete(user_channels::table).execute(conn).expect("Failed to clean user_channels table");
}

#[test]
fn test_user_repository() { 
    // Create all required element for the tests 
    let mut conn = db_service::DBService::new();
    let user = NewUser{id:"abcd".to_string(),name:"username",password:"password",picture_path:"picture.png".to_string()};
    let mut repo = users_repository::UserRepository::new(&mut conn);

    println!("---Test insertion---");
    // Test insertion
    let insertion = repo.add_user(user);
    assert!(insertion.is_ok(),"User insertion failed: {:?}", insertion.err());

    println!("---Test get by id---");
    // Test get by id
    let fetched_user = repo.get_by_id("abcd".to_string());
    assert!(fetched_user.is_ok(), "Failed to fetch user: {:?}", fetched_user.err());
    let binding = fetched_user.unwrap();
    let fetched_user = binding.first().unwrap();
    assert_eq!(fetched_user.id, "abcd");
    assert_eq!(fetched_user.name, "username");
    assert_eq!(fetched_user.picture_path, "picture.png");

    println!("---Test get by name---");
    // Test get by name
    let fetched_user = repo.get_by_username("username".to_string());
    assert!(fetched_user.is_ok(), "Failed to fetch user: {:?}", fetched_user.err());
    let binding = fetched_user.unwrap();
    let fetched_user = binding.first().unwrap();
    assert_eq!(fetched_user.id, "abcd");
    assert_eq!(fetched_user.name, "username");
    assert_eq!(fetched_user.picture_path, "picture.png");

    println!("---Test update get by picture path---");
    // Test update picture path
    let new_picture_path = String::from("my_pict.png"); 
    let update_path = repo.update_profile_picture("abcd".to_string(), new_picture_path.clone());
    assert!(update_path.is_ok(),"Failed to update path {:?}",update_path.err());
    assert_eq!(update_path.unwrap().picture_path,new_picture_path);

    println!("---Test update username---");
    // Test update username
    let new_username = String::from("acuso");
    let update_username = repo.update_username("abcd".to_string(), new_username.clone());
    assert!(update_username.is_ok(),"Failed to update username {:?}",update_username.err());
    assert_eq!(update_username.unwrap().name,new_username);

    clean_database(&mut conn.connection); //Cleaning the database from test data (only for sqlite)
}

