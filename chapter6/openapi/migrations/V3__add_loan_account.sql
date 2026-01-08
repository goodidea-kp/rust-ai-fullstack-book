-- V3: Create loan_accounts table and enforce linkage to LOAN_ACCOUNT category
-- Purpose:
-- - Store loan-specific account details normalized from models/part_019.rs LoanAccount
-- - Enforce that only accounts with category = 'LOAN_ACCOUNT' can have loan details
-- - Backfill rows for existing LOAN_ACCOUNT accounts

-- 1) Table for loan account details
CREATE TABLE IF NOT EXISTS loan_accounts (
    account_id UUID PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE,
    -- Snapshot/metrics fields
    annual_percentage_rate DOUBLE PRECISION,
    balance_as_of TIMESTAMPTZ,
    principal_balance DOUBLE PRECISION,
    escrow_balance DOUBLE PRECISION,
    original_principal DOUBLE PRECISION,
    -- Dates and schedule
    originating_date DATE,
    loan_term INTEGER,
    total_number_of_payments INTEGER,
    next_payment_amount DOUBLE PRECISION,
    next_payment_date DATE,
    payment_frequency TEXT,      -- matches enum name in API model
    compounding_period TEXT,     -- matches enum name in API model
    pay_off_amount DOUBLE PRECISION,
    last_payment_amount DOUBLE PRECISION,
    last_payment_date DATE,
    maturity_date DATE,
    -- YTD and provider details
    interest_paid_year_to_date DOUBLE PRECISION,
    current_school TEXT,
    loan_provider_name TEXT,
    -- Interest rate details (flexible structure)
    charged_interest JSONB,
    -- Timestamps
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 2) Trigger to enforce that referenced account has category LOAN_ACCOUNT
CREATE OR REPLACE FUNCTION enforce_loan_account_category()
RETURNS TRIGGER AS $$
BEGIN
  -- Use PERFORM + FOUND to avoid IF EXISTS parsing issues in some environments
  PERFORM 1
  FROM accounts a
  WHERE a.id = NEW.account_id
    AND a.category = 'LOAN_ACCOUNT';

  IF NOT FOUND THEN
    RAISE EXCEPTION 'loan_accounts.account_id % must reference an account with category LOAN_ACCOUNT', NEW.account_id;
  END IF;

  RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_trigger WHERE tgname = 'loan_accounts_enforce_category_ins') THEN
    EXECUTE 'DROP TRIGGER loan_accounts_enforce_category_ins ON loan_accounts';
  END IF;
END
$$ LANGUAGE plpgsql;

CREATE TRIGGER loan_accounts_enforce_category_ins
BEFORE INSERT ON loan_accounts
FOR EACH ROW EXECUTE FUNCTION enforce_loan_account_category();

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_trigger WHERE tgname = 'loan_accounts_enforce_category_upd') THEN
    EXECUTE 'DROP TRIGGER loan_accounts_enforce_category_upd ON loan_accounts';
  END IF;
END
$$ LANGUAGE plpgsql;

CREATE TRIGGER loan_accounts_enforce_category_upd
BEFORE UPDATE OF account_id ON loan_accounts
FOR EACH ROW EXECUTE FUNCTION enforce_loan_account_category();

-- 3) Backfill for existing LOAN_ACCOUNT rows
INSERT INTO loan_accounts (account_id)
SELECT a.id
FROM accounts a
LEFT JOIN loan_accounts la ON la.account_id = a.id
WHERE a.category = 'LOAN_ACCOUNT'
  AND la.account_id IS NULL;

-- 4) Helpful indexes
CREATE INDEX IF NOT EXISTS idx_loan_accounts_next_payment_date ON loan_accounts (next_payment_date);
CREATE INDEX IF NOT EXISTS idx_loan_accounts_maturity_date ON loan_accounts (maturity_date);
