use std::env;

use diesel::{Connection, SqliteConnection};
use dotenvy::dotenv;

pub struct DBService {
    pub connection: SqliteConnection,
}

impl DBService {
    pub fn new() -> Self{
        dotenv().ok();
        let database_url = env::var("DATABASE_URL").expect("Database url must be specified in .env");
        let sql_connection = SqliteConnection::establish(&database_url).unwrap_or_else(|_| panic!("Error connecting to database {}",database_url));
        DBService{ connection: sql_connection }
    }
}