
use std::env;

use diesel::{r2d2::{ConnectionManager, Pool}, SqliteConnection};
use dotenvy::dotenv;
use once_cell::sync::Lazy;

pub struct DBService {
    pub connection: Pool<ConnectionManager<SqliteConnection>>
}

impl DBService {
    pub fn new() -> Self{
        dotenv().ok();
        let database_url = env::var("DATABASE_URL").expect("Database url must be specified in .env");
        let manager = ConnectionManager::<SqliteConnection>::new(database_url);
        let pool = Pool::builder()
            .build(manager)
            .expect("Failled to create database connection");
        DBService{ connection: pool }
    }
}

pub static DB: Lazy<DBService> = Lazy::new(|| DBService::new());