-- Users
CREATE TABLE users_new (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE,
    password TEXT NOT NULL
);
INSERT INTO users_new (id, name, password)
SELECT lower(hex(id)) AS id, name, password FROM users; -- si id était BLOB
DROP TABLE users;
ALTER TABLE users_new RENAME TO users;

-- Channels
CREATE TABLE channels_new (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE
);
INSERT INTO channels_new (id, name)
SELECT lower(hex(id)) AS id, name FROM channels;
DROP TABLE channels;
ALTER TABLE channels_new RENAME TO channels;

-- User_channels
CREATE TABLE user_channels_new (
    user_id TEXT NOT NULL,
    channel_id TEXT NOT NULL,
    PRIMARY KEY (user_id, channel_id),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (channel_id) REFERENCES channels(id) ON DELETE CASCADE
);
INSERT INTO user_channels_new (user_id, channel_id)
SELECT lower(hex(user_id)), lower(hex(channel_id)) FROM user_channels;
DROP TABLE user_channels;
ALTER TABLE user_channels_new RENAME TO user_channels;
