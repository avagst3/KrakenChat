-- This file should undo anything in `up.sql`
-- down.sql workaround (recreate table without column)
CREATE TABLE users_temp (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    password TEXT NOT NULL
);

INSERT INTO users_temp (id, name, password)
SELECT id, name, password FROM users;

DROP TABLE users;

ALTER TABLE users_temp RENAME TO users;
