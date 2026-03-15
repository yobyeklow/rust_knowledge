DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name='refresh_token' AND column_name='created_at') THEN
        ALTER TABLE refresh_token ADD COLUMN created_at TIMESTAMP DEFAULT NOW();
    END IF;
END $$;

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name='refresh_token' AND column_name='expires') THEN
        ALTER TABLE refresh_token RENAME COLUMN expires TO expires_at;
    END IF;
END $$;

UPDATE refresh_token SET user_id = 0 WHERE user_id IS NULL;
ALTER TABLE refresh_token ALTER COLUMN user_id SET NOT NULL;

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.table_constraints WHERE constraint_name = 'refresh_token_user_id_fkey' AND table_name = 'refresh_token') THEN
        ALTER TABLE refresh_token DROP CONSTRAINT refresh_token_user_id_fkey;
    END IF;
END $$;

ALTER TABLE refresh_token ADD CONSTRAINT refresh_token_user_id_fkey
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE;
