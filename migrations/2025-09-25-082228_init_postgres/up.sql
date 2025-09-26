-- Your SQL goes here
CREATE TABLE users (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    password TEXT NOT NULL,
    picture_path TEXT NOT NULL
);
CREATE TABLE channels (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL
);
CREATE TABLE user_channels (
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    channel_id TEXT NOT NULL REFERENCES channels(id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, channel_id)
);
