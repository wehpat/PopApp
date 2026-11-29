use crate::database::db::DbState;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use tauri::State;

const DEFAULT_ROLE_ID: &str = "dXNlcg"; // Base64("user")

#[derive(Debug, Serialize, Deserialize)]
pub struct RoleItem {
    pub id: String,
    pub key_name: String,
    pub name: String,
    pub role_access: Vec<String>,
    pub description: Option<String>,
}

impl RoleItem {
    pub fn all(conn: &Connection) -> Result<Vec<Self>, String> {
        let mut stmt = conn
            .prepare(
                "SELECT id, key_name, name, role_access, description
                 FROM roles
                 ORDER BY name ASC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map([], |row| {
                let raw_access: String = row.get(3)?;
                let parsed_access: Vec<String> =
                    serde_json::from_str(&raw_access).unwrap_or_default();

                Ok(Self {
                    id: row.get(0)?,
                    key_name: row.get(1)?,
                    name: row.get(2)?,
                    role_access: parsed_access,
                    description: row.get(4)?,
                })
            })
            .map_err(|e| e.to_string())?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserAccount {
    pub id: String,
    pub username: String,
    pub email: Option<String>,
    pub display_name: String,
    pub role_id: String,
    pub role: String, // Projected by decoding Base64 `role_id`
    pub is_active: i32,
    pub created_at_ts: i64,
    pub created_at_readable: String,
}

impl UserAccount {
    pub fn decode_base64(encoded: &str) -> Result<String, String> {
        let bytes = URL_SAFE_NO_PAD
            .decode(encoded.as_bytes())
            .map_err(|e| format!("Invalid Base64 string: {e}"))?;

        String::from_utf8(bytes).map_err(|e| format!("Invalid UTF-8 string: {e}"))
    }

    pub fn all(conn: &Connection) -> Result<Vec<Self>, String> {
        let mut stmt = conn
            .prepare(
                "SELECT id, username, email, display_name, role_id, is_active, created_at_ts, created_at_readable
                 FROM users
                 ORDER BY created_at_ts ASC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map([], |row| {
                let role_id: String = row.get(4)?;
                let projected_role =
                    Self::decode_base64(&role_id).unwrap_or_else(|_| "user".to_string());

                Ok(Self {
                    id: row.get(0)?,
                    username: row.get(1)?,
                    email: row.get(2)?,
                    display_name: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
                    role_id,
                    role: projected_role,
                    is_active: row.get(5)?,
                    created_at_ts: row.get(6)?,
                    created_at_readable: row.get(7)?,
                })
            })
            .map_err(|e| e.to_string())?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    pub fn create(
        conn: &Connection,
        username: String,
        display_name: String,
        role_id: String,
        created_at_ts: i64,
        created_at_readable: String,
    ) -> Result<Self, String> {
        let id = URL_SAFE_NO_PAD.encode(username.as_bytes());
        let resolved_role_id = if role_id.trim().is_empty() {
            DEFAULT_ROLE_ID.to_string()
        } else {
            role_id.trim().to_string()
        };

        let projected_role =
            Self::decode_base64(&resolved_role_id).unwrap_or_else(|_| "user".to_string());

        let user_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM users", [], |row| row.get(0))
            .map_err(|e| e.to_string())?;
        let is_active = if user_count == 0 { 1 } else { 0 };

        conn.execute(
            "INSERT INTO users (id, username, email, display_name, role_id, is_active, created_at_ts, created_at_readable)
             VALUES (?1, ?2, NULL, ?3, ?4, ?5, ?6, ?7)",
            params![
                id,
                username,
                display_name,
                resolved_role_id,
                is_active,
                created_at_ts,
                created_at_readable
            ],
        )
            .map_err(|e| {
                if e.to_string().contains("UNIQUE constraint failed") {
                    "Username already exists.".to_string()
                } else {
                    e.to_string()
                }
            })?;

        Ok(Self {
            id,
            username,
            email: None,
            display_name,
            role_id: resolved_role_id,
            role: projected_role,
            is_active,
            created_at_ts,
            created_at_readable,
        })
    }

    pub fn set_active(conn: &Connection, user_id: &str) -> Result<(), String> {
        conn.execute("UPDATE users SET is_active = 0", [])
            .map_err(|e| e.to_string())?;

        let updated = conn
            .execute(
                "UPDATE users SET is_active = 1 WHERE id = ?1",
                params![user_id],
            )
            .map_err(|e| e.to_string())?;

        if updated == 0 {
            return Err("User not found.".to_string());
        }

        Ok(())
    }

    pub fn search(conn: &Connection, query: &str) -> Result<Vec<Self>, String> {
        let trimmed = query.trim().to_lowercase();
        if trimmed.is_empty() {
            return Self::all(conn);
        }

        let escaped = trimmed
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        let pattern = format!("%{}%", escaped);

        let mut stmt = conn
            .prepare(
                "SELECT id, username, email, display_name, role_id, is_active, created_at_ts, created_at_readable
                 FROM users
                 WHERE LOWER(COALESCE(display_name, '')) LIKE ?1 ESCAPE '\\'
                    OR LOWER(COALESCE(email, '')) LIKE ?1 ESCAPE '\\'
                    OR LOWER(username) LIKE ?1 ESCAPE '\\'
                 ORDER BY created_at_ts ASC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map(params![pattern], |row| {
                let role_id: String = row.get(4)?;
                let projected_role =
                    Self::decode_base64(&role_id).unwrap_or_else(|_| "user".to_string());

                Ok(Self {
                    id: row.get(0)?,
                    username: row.get(1)?,
                    email: row.get(2)?,
                    display_name: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
                    role_id,
                    role: projected_role,
                    is_active: row.get(5)?,
                    created_at_ts: row.get(6)?,
                    created_at_readable: row.get(7)?,
                })
            })
            .map_err(|e| e.to_string())?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }
}

// --- Tauri IPC Commands ---

#[tauri::command]
pub fn get_roles(db: State<'_, DbState>) -> Result<Vec<RoleItem>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    RoleItem::all(&conn)
}

#[tauri::command]
pub fn get_users(db: State<'_, DbState>) -> Result<Vec<UserAccount>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    UserAccount::all(&conn)
}

#[tauri::command]
pub fn add_user(
    db: State<'_, DbState>,
    username: String,
    display_name: String,
    role_id: String,
    created_at_ts: i64,
    created_at_readable: String,
) -> Result<UserAccount, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    UserAccount::create(
        &conn,
        username,
        display_name,
        role_id,
        created_at_ts,
        created_at_readable,
    )
}

#[tauri::command]
pub fn switch_active_user(db: State<'_, DbState>, user_id: String) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    UserAccount::set_active(&conn, &user_id)
}

#[tauri::command]
pub fn decode_user_id(encoded_id: String) -> Result<String, String> {
    UserAccount::decode_base64(&encoded_id)
}

#[tauri::command]
pub fn search_users(db: State<'_, DbState>, query: String) -> Result<Vec<UserAccount>, String> {
    let timer = dev_start!("Searching Users");

    let conn = db.0.lock().map_err(|e| {
        dev_err!("Searching Users mutex lock failed: {e}");
        e.to_string()
    })?;

    let results = UserAccount::search(&conn, &query).map_err(|e| {
        dev_err!("Searching Users query failed: {e}");
        e
    })?;

    dev_end!(timer, "query='{}' -> {} result(s)", query, results.len());
    Ok(results)
}