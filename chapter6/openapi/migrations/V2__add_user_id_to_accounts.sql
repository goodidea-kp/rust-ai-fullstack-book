-- V2: Add user_id to accounts with default, backfill, and index
-- AC-0.1.2: user_id UUID NOT NULL DEFAULT gen_random_uuid()
-- AC-0.1.3: idx_accounts_user_id ON accounts(user_id)

-- Ensure gen_random_uuid() is available
CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- 1) Add the column (nullable initially to allow backfill)
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS user_id UUID;

-- 2) Backfill existing rows with reserved system UUID
UPDATE accounts
SET user_id = '00000000-0000-0000-0000-000000000000'
WHERE user_id IS NULL;

-- 3) Set default and NOT NULL constraint going forward
ALTER TABLE accounts
    ALTER COLUMN user_id SET DEFAULT gen_random_uuid(),
    ALTER COLUMN user_id SET NOT NULL;

-- 4) Add an index to support user_id-based queries
CREATE INDEX IF NOT EXISTS idx_accounts_user_id ON accounts(user_id);
