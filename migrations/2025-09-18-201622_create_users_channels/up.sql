-- Your SQL goes here
DROP TABLE users;
DROP TABLE groups;
DROP TABLE user_groups;

-- Table des utilisateurs
CREATE TABLE users (
    id BLOB PRIMARY KEY NOT NULL, -- UUID stocké en BLOB (16 octets)
    name TEXT NOT NULL UNIQUE,
    password TEXT NOT NULL
);

-- Table des channels
CREATE TABLE channels (
    id BLOB PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE
);

-- Table de liaison many-to-many
CREATE TABLE user_channels (
    user_id BLOB NOT NULL,
    channel_id BLOB NOT NULL,
    PRIMARY KEY (user_id, channel_id),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (channel_id) REFERENCES channels(id) ON DELETE CASCADE
);
