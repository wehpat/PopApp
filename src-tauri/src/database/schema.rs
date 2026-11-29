pub struct SchemaVariables {
    pub pragmas: &'static str,
    pub roles: &'static str,
    pub users: &'static str,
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
};