use super::schema::SCHEMA;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::Mutex;

pub struct DbState(pub Mutex<Connection>);

pub fn init_db(db_path: &Path) -> Result<Connection, rusqlite::Error> {
    let timer = dev_start!("Initializing SQLite Database");
    dev_log!("Database path: {:?}", db_path);

    let conn = Connection::open(db_path)?;

    conn.execute_batch(SCHEMA.pragmas)?;
    conn.execute_batch(SCHEMA.roles)?;
    conn.execute_batch(SCHEMA.users)?;
    conn.execute_batch(SCHEMA.transactions)?;
    conn.execute_batch(SCHEMA.transaction_splits)?;
    conn.execute_batch(SCHEMA.payment_allocations)?;
    conn.execute_batch(SCHEMA.transaction_indexes)?;

    seed_default_roles(&conn)?;
    dev_end!(timer, "Schemas & default roles ready");

    Ok(conn)
}

fn seed_default_roles(conn: &Connection) -> Result<(), rusqlite::Error> {
    let all_workspaces = vec![
        URL_SAFE_NO_PAD.encode("finance".as_bytes()), // "ZmluYW5jZQ"
        URL_SAFE_NO_PAD.encode("health".as_bytes()),  // "aGVhbHRo"
    ];
    let default_access_json =
        serde_json::to_string(&all_workspaces).unwrap_or_else(|_| "[]".to_string());

    let defaults = [
        ("user", "User", &default_access_json, "Standard local profile"),
        ("admin", "Admin", &default_access_json, "Administrator profile"),
    ];

    for (key_name, name, role_access, description) in defaults {
        let id = URL_SAFE_NO_PAD.encode(key_name.as_bytes());
        conn.execute(
            "INSERT OR IGNORE INTO roles (id, key_name, name, role_access, description)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, key_name, name, role_access, description],
        )?;
    }

    Ok(())
}