-- Your SQL goes here
CREATE TABLE users (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    uuid VARCHAR UNIQUE,
    username VARCHAR UNIQUE,
    password VARCHAR UNIQUE,
    image_path VARCHAR UNIQUE,
);


