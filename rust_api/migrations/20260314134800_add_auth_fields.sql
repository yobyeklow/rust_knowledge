-- Add new colums for Users table.
ALTER TABLE users ADD COLUMN email TEXT UNIQUE;
ALTER TABLE users ADD COLUMN password_hash TEXT;
--Update default values for new columns.
UPDATE users SET email = 'temp_'||id|| '@gmail.com' WHERE email IS NULL;
UPDATE users SET password_hash = 'temporary_hash' WHERE password_hash IS NULL;
--Add NOT NULL to new columns.
ALTER TABLE users ALTER COLUMN email SET NOT NULL;
ALTER TABLE users ALTER COLUMN password_hash SET NOT NULL;

--Create new table.
CREATE TABLE refresh_token(
    id UUID PRIMARY KEY,
    user_id INTEGER REFERENCES users(id),
    token TEXT NOT NULL,
    expires TIMESTAMP NOT NULL
);
