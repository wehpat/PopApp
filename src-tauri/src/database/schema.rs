pub struct SchemaVariables {
    pub pragmas: &'static str,
    pub roles: &'static str,
    pub users: &'static str,
    pub transactions: &'static str,
    pub transaction_splits: &'static str,
    pub payment_allocations: &'static str,
    pub transaction_indexes: &'static str,
}

pub const SCHEMA: SchemaVariables = SchemaVariables {
    pragmas: "PRAGMA foreign_keys = ON;",

    roles: "
        CREATE TABLE IF NOT EXISTS roles (
            id TEXT PRIMARY KEY,
            key_name TEXT UNIQUE NOT NULL,
            name TEXT NOT NULL,
            role_access TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(role_access)),
            description TEXT
        );
    ",

    users: "
        CREATE TABLE IF NOT EXISTS users (
            id TEXT PRIMARY KEY,
            username TEXT UNIQUE NOT NULL,
            email TEXT UNIQUE,
            display_name TEXT,
            role_id TEXT NOT NULL DEFAULT 'dXNlcg',
            is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
            created_at_ts INTEGER NOT NULL DEFAULT (unixepoch()),
            created_at_readable TEXT NOT NULL,
            FOREIGN KEY (role_id) REFERENCES roles(id)
        );
    ",

    transactions: "
        CREATE TABLE IF NOT EXISTS transactions (
            id TEXT PRIMARY KEY,
            amount INTEGER NOT NULL CHECK (amount >= 0),
            original_amount INTEGER CHECK (original_amount IS NULL OR original_amount > 0),
            paid_amount INTEGER NOT NULL DEFAULT 0 CHECK (paid_amount >= 0),
            currency TEXT NOT NULL DEFAULT 'PHP',
            sign INTEGER NOT NULL CHECK (sign IN (-1, 1)),
            payor_share INTEGER NOT NULL DEFAULT 0 CHECK (payor_share >= 0),

            role_label TEXT NOT NULL,
            primary_user_id TEXT NOT NULL,
            primary_user_name TEXT NOT NULL,
            created_by TEXT NOT NULL,
            transaction_type TEXT NOT NULL,
            transaction_status TEXT NOT NULL,

            store_id TEXT,
            store_name TEXT,
            remarks TEXT NOT NULL DEFAULT '',
            notes TEXT,
            evidence_file_path TEXT,

            items TEXT CHECK (items IS NULL OR json_valid(items)),
            debt_summary TEXT CHECK (debt_summary IS NULL OR json_valid(debt_summary)),
            partial_payments TEXT CHECK (partial_payments IS NULL OR json_valid(partial_payments)),

            transaction_date INTEGER NOT NULL,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );
    ",

    transaction_splits: "
        CREATE TABLE IF NOT EXISTS transaction_splits (
            id TEXT PRIMARY KEY,
            transaction_id TEXT NOT NULL,
            user_id TEXT NOT NULL,
            user_name TEXT NOT NULL,
            owed_amount INTEGER NOT NULL CHECK (owed_amount >= 0),
            paid_amount INTEGER NOT NULL DEFAULT 0 CHECK (paid_amount >= 0),
            is_paid INTEGER NOT NULL DEFAULT 0 CHECK (is_paid IN (0, 1)),

            FOREIGN KEY (transaction_id) REFERENCES transactions(id) ON DELETE CASCADE
        );
    ",

    payment_allocations: "
        CREATE TABLE IF NOT EXISTS payment_allocations (
            id TEXT PRIMARY KEY,
            payment_transaction_id TEXT NOT NULL,
            target_transaction_id TEXT NOT NULL,
            split_id TEXT,
            allocated_amount INTEGER NOT NULL CHECK (allocated_amount > 0),
            created_at INTEGER NOT NULL,

            FOREIGN KEY (payment_transaction_id) REFERENCES transactions(id) ON DELETE CASCADE,
            FOREIGN KEY (target_transaction_id) REFERENCES transactions(id) ON DELETE CASCADE,
            FOREIGN KEY (split_id) REFERENCES transaction_splits(id) ON DELETE CASCADE
        );
    ",

    transaction_indexes: "
        CREATE INDEX IF NOT EXISTS idx_transactions_date ON transactions(transaction_date DESC);
        CREATE INDEX IF NOT EXISTS idx_transactions_user_role ON transactions(primary_user_id, role_label, transaction_status);
        CREATE INDEX IF NOT EXISTS idx_splits_tx ON transaction_splits(transaction_id);
        CREATE INDEX IF NOT EXISTS idx_splits_user_unpaid ON transaction_splits(user_id, is_paid);
        CREATE INDEX IF NOT EXISTS idx_allocations_payment ON payment_allocations(payment_transaction_id);
        CREATE INDEX IF NOT EXISTS idx_allocations_target ON payment_allocations(target_transaction_id);
    ",
};