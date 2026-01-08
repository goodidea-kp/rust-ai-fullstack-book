-- Migration: V1__create_accounts
-- Purpose: Create initial accounts table for domain Account entity

CREATE TABLE IF NOT EXISTS accounts (
    id UUID PRIMARY KEY,
    category TEXT NOT NULL,
    nickname TEXT,
    product_name TEXT,
    product_id TEXT,
    description TEXT,
    status TEXT,
    account_open_date DATE,
    account_close_date DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Helpful indexes for common lookups
CREATE INDEX IF NOT EXISTS idx_accounts_category ON accounts (category);
CREATE INDEX IF NOT EXISTS idx_accounts_created_at ON accounts (created_at);
