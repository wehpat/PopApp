use crate::database::db::DbState;
use chrono::{NaiveDate, Utc};
use rusqlite::{params, params_from_iter, Connection};
use serde::{Deserialize, Serialize};
use std::collections::hash_map::RandomState;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{Manager, State};
use tauri_plugin_opener::OpenerExt;

pub const EVIDENCE_RELATIVE_DIR: &str = "Transactions/evidience_file";
const TRX_SUFFIX_ALPHABET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const TRX_SUFFIX_LEN: usize = 6;
const MAX_TRX_ID_ATTEMPTS: usize = 64;

static TRX_COUNTER: AtomicU64 = AtomicU64::new(0);
static ALLOC_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Deserialize)]
pub struct UploadDataInput {
    pub transaction_date_ymd: String,
    pub original_filename: String,
    pub file_bytes: Vec<u8>,
}

#[derive(Debug, Serialize, Clone, PartialEq, Eq)]
pub struct UploadDataResponse {
    pub transaction_id: String,
    pub evidence_file_path: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SplitInput {
    pub user_id: String,
    pub user_name: String,
    pub owed_amount: i64,
    pub paid_amount: i64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct CreateTransactionInput {
    pub transaction_id: Option<String>,
    pub evidence_file_path: Option<String>,
    pub amount: i64,
    pub original_amount: Option<i64>,
    pub currency: String,
    pub sign: i32,
    pub payor_share: i64,
    pub role_label: String,
    pub primary_user_id: String,
    pub primary_user_name: String,
    pub created_by: String,
    pub transaction_type: String,
    pub transaction_status: String,
    pub store_id: Option<String>,
    pub store_name: Option<String>,
    pub remarks: String,
    pub notes: Option<String>,
    pub items: Option<serde_json::Value>,
    pub debt_summary: Option<serde_json::Value>,
    pub partial_payments: Option<serde_json::Value>,
    #[serde(default)]
    pub splits: Vec<SplitInput>,
    pub transaction_date_ymd: String,
    pub transaction_date: i64,
}

#[derive(Debug, Serialize, Clone, PartialEq, Eq)]
pub struct TransactionSplitRecord {
    pub id: String,
    pub transaction_id: String,
    pub user_id: String,
    pub user_name: String,
    pub owed_amount: i64,
    pub paid_amount: i64,
    pub is_paid: bool,
}

#[derive(Debug, Serialize, Clone, PartialEq, Eq)]
pub struct PaymentAllocationRecord {
    pub id: String,
    pub payment_transaction_id: String,
    pub target_transaction_id: String,
    pub split_id: Option<String>,
    pub allocated_amount: i64,
    pub created_at: i64,
}

#[derive(Debug, Serialize, Clone, Default, PartialEq, Eq)]
pub struct FifoSettlementSummary {
    pub allocations_created: usize,
    pub total_allocated_minor: i64,
    pub affected_transaction_ids: Vec<String>,
}

#[derive(Debug, Serialize, Clone)]
pub struct TransactionRecord {
    pub id: String,
    pub amount: i64,
    pub original_amount: Option<i64>,
    pub paid_amount: i64,
    pub currency: String,
    pub sign: i32,
    pub payor_share: i64,
    pub role_label: String,
    pub primary_user_id: String,
    pub primary_user_name: String,
    pub created_by: String,
    pub transaction_type: String,
    pub transaction_status: String,
    pub store_id: Option<String>,
    pub store_name: Option<String>,
    pub remarks: String,
    pub notes: Option<String>,
    pub evidence_file_path: Option<String>,
    pub items: Option<serde_json::Value>,
    pub debt_summary: Option<serde_json::Value>,
    pub partial_payments: Option<serde_json::Value>,
    pub transaction_date: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub splits: Vec<TransactionSplitRecord>,
    pub allocations_total: i64,
}

#[derive(Debug, Serialize, Clone)]
pub struct CreateTransactionResponse {
    pub transaction: TransactionRecord,
    pub fifo_summary: FifoSettlementSummary,
}

#[derive(Debug, Serialize, Clone, PartialEq, Eq)]
pub struct DeleteTransactionsResponse {
    pub deleted_ids: Vec<String>,
    pub deleted_count: usize,
    pub evidence_files_deleted: usize,
}

#[derive(Debug, Serialize, Clone, PartialEq, Eq)]
pub struct UserBalanceSummary {
    pub user_id: String,
    pub user_name: String,
    pub owes_you: i64,
    pub you_owe: i64,
    pub net_balance: i64,
    pub unpaid_count: usize,
}

#[derive(Debug, Serialize, Clone, PartialEq, Eq)]
pub struct TransactionDashboardSummary {
    pub current_user_id: String,
    pub currency: String,
    pub available_currencies: Vec<String>,
    pub total_owed_to_you: i64,
    pub total_you_owe: i64,
    pub net_debt_position: i64,
    pub total_income: i64,
    pub total_expenses: i64,
    pub total_investment: i64,
    pub total_payments_received: i64,
    pub total_payments_made: i64,
    pub debtors_count: usize,
    pub creditors_count: usize,
    pub user_summaries: Vec<UserBalanceSummary>,
}

pub(crate) fn parse_ymd_compact(transaction_date_ymd: &str) -> Result<String, String> {
    let trimmed = transaction_date_ymd.trim();
    let parsed = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").map_err(|e| {
        let msg = format!(
            "Invalid transaction_date_ymd '{}': expected YYYY-MM-DD ({})",
            trimmed, e
        );
        dev_err!("{}", msg);
        msg
    })?;
    Ok(parsed.format("%Y%m%d").to_string())
}

fn generate_trx_suffix(attempt: usize) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = TRX_COUNTER.fetch_add(1, Ordering::Relaxed);

    let mut result = String::with_capacity(TRX_SUFFIX_LEN);
    let mut seed = RandomState::new().build_hasher();
    seed.write_u128(nanos);
    seed.write_u64(seq);
    seed.write_usize(attempt);
    let mut value = seed.finish();

    for i in 0..TRX_SUFFIX_LEN {
        if i == 3 {
            let mut remix = RandomState::new().build_hasher();
            remix.write_u64(value);
            remix.write_u64(seq.wrapping_add(i as u64));
            value = remix.finish();
        }
        let idx = (value as usize) % TRX_SUFFIX_ALPHABET.len();
        result.push(TRX_SUFFIX_ALPHABET[idx] as char);
        value /= TRX_SUFFIX_ALPHABET.len() as u64;
    }

    result
}

pub(crate) fn sanitize_file_extension(original_filename: &str) -> String {
    let file_name = original_filename
        .rsplit(|c| c == '/' || c == '\\')
        .next()
        .unwrap_or("")
        .trim();

    let raw_ext = match file_name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && !ext.is_empty() => ext,
        _ => return String::new(),
    };

    let clean: String = raw_ext
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(10)
        .map(|c| c.to_ascii_lowercase())
        .collect();

    if clean.is_empty() {
        String::new()
    } else {
        format!(".{}", clean)
    }
}

pub(crate) fn generate_unique_trx_id(
    conn: &Connection,
    transaction_date_ymd: &str,
    check_evidence_dir: Option<(&Path, &str)>,
) -> Result<String, String> {
    let ymd_compact = parse_ymd_compact(transaction_date_ymd)?;

    for attempt in 0..MAX_TRX_ID_ATTEMPTS {
        let suffix = generate_trx_suffix(attempt);
        let candidate = format!("TRX-{}-{}", ymd_compact, suffix);

        let exists_in_db: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM transactions WHERE id = ?1)",
                params![&candidate],
                |row| row.get(0),
            )
            .map_err(|e| {
                let msg = format!("Failed to check TRX ID uniqueness in SQLite: {}", e);
                dev_err!("{}", msg);
                msg
            })?;

        if exists_in_db {
            dev_log!(
                "TRX ID collision in SQLite for '{}' (attempt {}), retrying",
                candidate,
                attempt + 1
            );
            continue;
        }

        if let Some((evidence_dir, ext)) = check_evidence_dir {
            let file_candidate = evidence_dir.join(format!("{}{}", candidate, ext));
            if file_candidate.exists() {
                dev_log!(
                    "TRX ID file collision on disk for {:?} (attempt {}), retrying",
                    file_candidate,
                    attempt + 1
                );
                continue;
            }
        }

        dev_log!(
            "Generated unique TRX ID '{}' on attempt {}",
            candidate,
            attempt + 1
        );
        return Ok(candidate);
    }

    let msg = format!(
        "Failed to generate a unique TRX ID after {} attempts",
        MAX_TRX_ID_ATTEMPTS
    );
    dev_err!("{}", msg);
    Err(msg)
}

pub(crate) fn resolve_evidence_dir_with_fallback(
    env_override: Option<String>,
    fallback_dir: Option<PathBuf>,
) -> Result<PathBuf, String> {
    if let Some(raw) = env_override {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            let path = PathBuf::from(trimmed);
            dev_log!("Resolved EVIDENCE_BASE_DIR from environment: {:?}", path);
            return Ok(path);
        }
    }

    if let Some(fallback) = fallback_dir {
        dev_log!(
            "EVIDENCE_BASE_DIR unset; using app_data_dir fallback: {:?}",
            fallback
        );
        return Ok(fallback);
    }

    let msg = "Failed to resolve evidence base directory: EVIDENCE_BASE_DIR is unset and fallback app_data_dir is unavailable.".to_string();
    dev_err!("{}", msg);
    Err(msg)
}

pub(crate) fn resolve_evidence_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let env_val = std::env::var("EVIDENCE_BASE_DIR").ok();
    let fallback = app.path().app_data_dir().ok();
    resolve_evidence_dir_with_fallback(env_val, fallback)
}

pub(crate) fn upload_evidence_to_base_dir(
    conn: &Connection,
    base_dir: &Path,
    payload: &UploadDataInput,
) -> Result<UploadDataResponse, String> {
    if payload.file_bytes.is_empty() {
        let msg = "Evidence file is empty and cannot be uploaded.".to_string();
        dev_err!("upload_data validation failed: {}", msg);
        return Err(msg);
    }

    let trimmed_filename = payload.original_filename.trim();
    if trimmed_filename.is_empty() {
        let msg = "Original filename is required for evidence upload.".to_string();
        dev_err!("upload_data validation failed: {}", msg);
        return Err(msg);
    }

    let ext = sanitize_file_extension(trimmed_filename);
    let target_dir = base_dir.join("Transactions").join("evidience_file");
    dev_log!(
        "Ensuring evidence directory exists: {:?} (sanitized ext: '{}')",
        target_dir,
        ext
    );

    std::fs::create_dir_all(&target_dir).map_err(|e| {
        let msg = format!(
            "Failed to create evidence directory {:?}: {}",
            target_dir, e
        );
        dev_err!("{}", msg);
        msg
    })?;

    let transaction_id =
        generate_unique_trx_id(conn, &payload.transaction_date_ymd, Some((&target_dir, &ext)))?;
    let target_filename = format!("{}{}", transaction_id, ext);
    let target_path = target_dir.join(&target_filename);

    dev_log!(
        "Writing {} byte(s) of evidence to {:?}",
        payload.file_bytes.len(),
        target_path
    );

    std::fs::write(&target_path, &payload.file_bytes).map_err(|e| {
        let msg = format!("Failed to write evidence file {:?}: {}", target_path, e);
        dev_err!("{}", msg);
        msg
    })?;

    let evidence_file_path = format!("{}/{}", EVIDENCE_RELATIVE_DIR, target_filename);
    dev_log!(
        "Evidence file persisted: trx_id='{}', relative_path='{}'",
        transaction_id,
        evidence_file_path
    );

    Ok(UploadDataResponse {
        transaction_id,
        evidence_file_path,
    })
}

pub(crate) fn is_valid_trx_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    if bytes.len() != 19 {
        return false;
    }
    if &bytes[0..4] != b"TRX-" || bytes[12] != b'-' {
        return false;
    }
    bytes[4..12].iter().all(|b| b.is_ascii_digit())
        && bytes[13..19]
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

pub(crate) fn cleanup_uploaded_evidence(
    base_dir: Option<&Path>,
    evidence_file_path: Option<&str>,
) {
    let (Some(base), Some(raw_rel)) = (base_dir, evidence_file_path) else {
        return;
    };

    let rel = raw_rel.trim();
    if !rel.starts_with("Transactions/evidience_file/") || rel.contains("..") {
        dev_err!(
            "Skipping evidence cleanup for unsafe or unrecognized relative path: '{}'",
            rel
        );
        return;
    }

    let mut full_path = base.to_path_buf();
    for segment in rel.split('/') {
        full_path.push(segment);
    }

    if full_path.exists() {
        match std::fs::remove_file(&full_path) {
            Ok(()) => {
                dev_log!(
                    "Cleaned up orphaned evidence file after rollback: {:?}",
                    full_path
                );
            }
            Err(err) => {
                dev_err!(
                    "Failed to remove orphaned evidence file {:?}: {}",
                    full_path,
                    err
                );
            }
        }
    }
}

fn validate_create_input(payload: &CreateTransactionInput) -> Result<(), String> {
    if payload.amount < 0 {
        return Err("Transaction amount cannot be negative.".to_string());
    }
    if let Some(orig) = payload.original_amount {
        if orig <= 0 {
            return Err("Original amount must be greater than zero when provided.".to_string());
        }
    }
    if payload.payor_share < 0 {
        return Err("Payor share cannot be negative.".to_string());
    }
    if payload.sign != -1 && payload.sign != 1 {
        return Err("Transaction sign must be -1 or 1.".to_string());
    }
    if payload.currency.trim().is_empty() {
        return Err("Currency is required.".to_string());
    }
    if payload.role_label.trim().is_empty() {
        return Err("Role label is required.".to_string());
    }
    if payload.primary_user_id.trim().is_empty() || payload.primary_user_name.trim().is_empty() {
        return Err("Primary user ID and name are required.".to_string());
    }
    if payload.created_by.trim().is_empty() {
        return Err("created_by is required.".to_string());
    }
    if payload.transaction_type.trim().is_empty() {
        return Err("Transaction type is required.".to_string());
    }

    for split in &payload.splits {
        if split.user_id.trim().is_empty() || split.user_name.trim().is_empty() {
            return Err("Each split requires a non-empty user_id and user_name.".to_string());
        }
        if split.owed_amount < 0 || split.paid_amount < 0 {
            return Err("Split amounts cannot be negative.".to_string());
        }
        if split.paid_amount > split.owed_amount {
            return Err(format!(
                "Split upfront paid_amount ({}) cannot exceed owed_amount ({}) for user '{}'.",
                split.paid_amount, split.owed_amount, split.user_name
            ));
        }
    }

    Ok(())
}

fn compute_initial_status(payload: &CreateTransactionInput) -> String {
    let role = payload.role_label.trim();
    let tx_type = payload.transaction_type.trim();

    if tx_type == "Payment" {
        if payload.amount == 0 {
            "Settled".to_string()
        } else {
            "Partial".to_string()
        }
    } else if role == "Paid by" && !payload.splits.is_empty() {
        let all_paid = payload
            .splits
            .iter()
            .all(|s| s.paid_amount >= s.owed_amount);
        let any_paid = payload.splits.iter().any(|s| s.paid_amount > 0);
        if all_paid {
            "Settled".to_string()
        } else if any_paid {
            "Partial".to_string()
        } else {
            "Unpaid".to_string()
        }
    } else if role == "Owes you" || role == "You owe" {
        if payload.amount == 0 {
            "Settled".to_string()
        } else {
            "Unpaid".to_string()
        }
    } else {
        "Settled".to_string()
    }
}

fn serialize_optional_json(
    value: &Option<serde_json::Value>,
    field_name: &str,
) -> Result<Option<String>, String> {
    match value {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(v) => serde_json::to_string(v).map(Some).map_err(|e| {
            let msg = format!("Failed to serialize '{}' JSON snapshot: {}", field_name, e);
            dev_err!("{}", msg);
            msg
        }),
    }
}

fn parse_optional_json(raw: Option<String>) -> Option<serde_json::Value> {
    raw.and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
}

fn load_splits_map(
    conn: &Connection,
    tx_ids: Option<&[String]>,
) -> Result<HashMap<String, Vec<TransactionSplitRecord>>, String> {
    let mut map: HashMap<String, Vec<TransactionSplitRecord>> = HashMap::new();

    match tx_ids {
        Some(ids) => {
            if ids.is_empty() {
                return Ok(map);
            }
            for chunk in ids.chunks(500) {
                let placeholders = vec!["?"; chunk.len()].join(", ");
                let sql = format!(
                    "SELECT id, transaction_id, user_id, user_name, owed_amount, paid_amount, is_paid
                     FROM transaction_splits
                     WHERE transaction_id IN ({})
                     ORDER BY id ASC",
                    placeholders
                );
                let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
                let rows = stmt
                    .query_map(params_from_iter(chunk.iter()), |row| {
                        let is_paid_int: i32 = row.get(6)?;
                        Ok(TransactionSplitRecord {
                            id: row.get(0)?,
                            transaction_id: row.get(1)?,
                            user_id: row.get(2)?,
                            user_name: row.get(3)?,
                            owed_amount: row.get(4)?,
                            paid_amount: row.get(5)?,
                            is_paid: is_paid_int != 0,
                        })
                    })
                    .map_err(|e| e.to_string())?;
                for item in rows {
                    let split = item.map_err(|e| e.to_string())?;
                    map.entry(split.transaction_id.clone())
                        .or_default()
                        .push(split);
                }
            }
        }
        None => {
            let mut stmt = conn
                .prepare(
                    "SELECT id, transaction_id, user_id, user_name, owed_amount, paid_amount, is_paid
                     FROM transaction_splits
                     ORDER BY id ASC",
                )
                .map_err(|e| e.to_string())?;

            let rows = stmt
                .query_map([], |row| {
                    let is_paid_int: i32 = row.get(6)?;
                    Ok(TransactionSplitRecord {
                        id: row.get(0)?,
                        transaction_id: row.get(1)?,
                        user_id: row.get(2)?,
                        user_name: row.get(3)?,
                        owed_amount: row.get(4)?,
                        paid_amount: row.get(5)?,
                        is_paid: is_paid_int != 0,
                    })
                })
                .map_err(|e| e.to_string())?;

            for item in rows {
                let split = item.map_err(|e| e.to_string())?;
                map.entry(split.transaction_id.clone())
                    .or_default()
                    .push(split);
            }
        }
    }

    Ok(map)
}

fn load_allocation_totals(
    conn: &Connection,
    tx_ids: Option<&[String]>,
) -> Result<(HashMap<String, i64>, HashMap<String, i64>), String> {
    let mut payment_totals: HashMap<String, i64> = HashMap::new();
    let mut target_totals: HashMap<String, i64> = HashMap::new();

    match tx_ids {
        Some(ids) => {
            if ids.is_empty() {
                return Ok((payment_totals, target_totals));
            }
            for chunk in ids.chunks(500) {
                let placeholders = vec!["?"; chunk.len()].join(", ");

                let pay_sql = format!(
                    "SELECT payment_transaction_id, COALESCE(SUM(allocated_amount), 0)
                     FROM payment_allocations
                     WHERE payment_transaction_id IN ({})
                     GROUP BY payment_transaction_id",
                    placeholders
                );
                let mut pay_stmt = conn.prepare(&pay_sql).map_err(|e| e.to_string())?;
                let pay_rows = pay_stmt
                    .query_map(params_from_iter(chunk.iter()), |row| {
                        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
                    })
                    .map_err(|e| e.to_string())?;
                for r in pay_rows {
                    let (tx_id, total) = r.map_err(|e| e.to_string())?;
                    payment_totals.insert(tx_id, total);
                }

                let target_sql = format!(
                    "SELECT target_transaction_id, COALESCE(SUM(allocated_amount), 0)
                     FROM payment_allocations
                     WHERE target_transaction_id IN ({})
                     GROUP BY target_transaction_id",
                    placeholders
                );
                let mut target_stmt = conn.prepare(&target_sql).map_err(|e| e.to_string())?;
                let target_rows = target_stmt
                    .query_map(params_from_iter(chunk.iter()), |row| {
                        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
                    })
                    .map_err(|e| e.to_string())?;
                for r in target_rows {
                    let (tx_id, total) = r.map_err(|e| e.to_string())?;
                    target_totals.insert(tx_id, total);
                }
            }
        }
        None => {
            {
                let mut stmt = conn
                    .prepare(
                        "SELECT payment_transaction_id, COALESCE(SUM(allocated_amount), 0)
                         FROM payment_allocations
                         GROUP BY payment_transaction_id",
                    )
                    .map_err(|e| e.to_string())?;
                let rows = stmt
                    .query_map([], |row| {
                        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
                    })
                    .map_err(|e| e.to_string())?;
                for r in rows {
                    let (tx_id, total) = r.map_err(|e| e.to_string())?;
                    payment_totals.insert(tx_id, total);
                }
            }

            {
                let mut stmt = conn
                    .prepare(
                        "SELECT target_transaction_id, COALESCE(SUM(allocated_amount), 0)
                         FROM payment_allocations
                         GROUP BY target_transaction_id",
                    )
                    .map_err(|e| e.to_string())?;
                let rows = stmt
                    .query_map([], |row| {
                        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
                    })
                    .map_err(|e| e.to_string())?;
                for r in rows {
                    let (tx_id, total) = r.map_err(|e| e.to_string())?;
                    target_totals.insert(tx_id, total);
                }
            }
        }
    }

    Ok((payment_totals, target_totals))
}

fn map_transaction_row(
    row: &rusqlite::Row<'_>,
    splits_map: &mut HashMap<String, Vec<TransactionSplitRecord>>,
    payment_totals: &HashMap<String, i64>,
    target_totals: &HashMap<String, i64>,
) -> rusqlite::Result<TransactionRecord> {
    let id: String = row.get(0)?;
    let transaction_type: String = row.get(10)?;
    let items_raw: Option<String> = row.get(17)?;
    let debt_summary_raw: Option<String> = row.get(18)?;
    let partial_payments_raw: Option<String> = row.get(19)?;

    let splits = splits_map.remove(&id).unwrap_or_default();
    let allocations_total = if transaction_type == "Payment" {
        *payment_totals.get(&id).unwrap_or(&0)
    } else {
        *target_totals.get(&id).unwrap_or(&0)
    };

    Ok(TransactionRecord {
        id,
        amount: row.get(1)?,
        original_amount: row.get(2)?,
        paid_amount: row.get(3)?,
        currency: row.get(4)?,
        sign: row.get(5)?,
        payor_share: row.get(6)?,
        role_label: row.get(7)?,
        primary_user_id: row.get(8)?,
        primary_user_name: row.get(9)?,
        created_by: row.get(11)?,
        transaction_type,
        transaction_status: row.get(12)?,
        store_id: row.get(13)?,
        store_name: row.get(14)?,
        remarks: row.get(15)?,
        notes: row.get(16)?,
        evidence_file_path: row.get(20)?,
        items: parse_optional_json(items_raw),
        debt_summary: parse_optional_json(debt_summary_raw),
        partial_payments: parse_optional_json(partial_payments_raw),
        transaction_date: row.get(21)?,
        created_at: row.get(22)?,
        updated_at: row.get(23)?,
        splits,
        allocations_total,
    })
}

pub(crate) fn get_transactions_in_conn(
    conn: &Connection,
    active_user_id: Option<&str>,
) -> Result<Vec<TransactionRecord>, String> {
    let mut empty_splits: HashMap<String, Vec<TransactionSplitRecord>> = HashMap::new();
    let empty_pay_totals: HashMap<String, i64> = HashMap::new();
    let empty_target_totals: HashMap<String, i64> = HashMap::new();

    let mut records = match active_user_id {
        Some(raw_uid) => {
            let uid = raw_uid.trim();
            if uid.is_empty() {
                return Ok(Vec::new());
            }

            let mut stmt = conn
                .prepare(
                    "SELECT
                        t.id, t.amount, t.original_amount, t.paid_amount, t.currency, t.sign, t.payor_share,
                        t.role_label, t.primary_user_id, t.primary_user_name, t.transaction_type, t.created_by,
                        t.transaction_status, t.store_id, t.store_name, t.remarks, t.notes,
                        t.items, t.debt_summary, t.partial_payments, t.evidence_file_path,
                        t.transaction_date, t.created_at, t.updated_at
                     FROM transactions t
                     WHERE t.primary_user_id = ?1
                        OR t.created_by = ?1
                        OR EXISTS (
                            SELECT 1
                            FROM transaction_splits s
                            WHERE s.transaction_id = t.id
                              AND s.user_id = ?1
                        )
                        OR EXISTS (
                            SELECT 1
                            FROM payment_allocations pa
                            LEFT JOIN transaction_splits ps ON ps.id = pa.split_id
                            LEFT JOIN transactions pt ON pt.id = pa.payment_transaction_id
                            LEFT JOIN transactions tt ON tt.id = pa.target_transaction_id
                            WHERE (
                                pa.payment_transaction_id = t.id
                                AND (ps.user_id = ?1 OR tt.primary_user_id = ?1 OR tt.created_by = ?1)
                            )
                            OR (
                                pa.target_transaction_id = t.id
                                AND (ps.user_id = ?1 OR pt.primary_user_id = ?1 OR pt.created_by = ?1)
                            )
                        )
                     ORDER BY t.transaction_date DESC, t.created_at DESC, t.id DESC",
                )
                .map_err(|e| e.to_string())?;

            let rows = stmt
                .query_map(params![uid], |row| {
                    map_transaction_row(
                        row,
                        &mut empty_splits,
                        &empty_pay_totals,
                        &empty_target_totals,
                    )
                })
                .map_err(|e| e.to_string())?;

            rows.collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?
        }
        None => {
            let mut stmt = conn
                .prepare(
                    "SELECT
                        id, amount, original_amount, paid_amount, currency, sign, payor_share,
                        role_label, primary_user_id, primary_user_name, transaction_type, created_by,
                        transaction_status, store_id, store_name, remarks, notes,
                        items, debt_summary, partial_payments, evidence_file_path,
                        transaction_date, created_at, updated_at
                     FROM transactions
                     ORDER BY transaction_date DESC, created_at DESC, id DESC",
                )
                .map_err(|e| e.to_string())?;

            let rows = stmt
                .query_map([], |row| {
                    map_transaction_row(
                        row,
                        &mut empty_splits,
                        &empty_pay_totals,
                        &empty_target_totals,
                    )
                })
                .map_err(|e| e.to_string())?;

            rows.collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?
        }
    };

    if records.is_empty() {
        return Ok(records);
    }

    let tx_ids: Vec<String> = records.iter().map(|r| r.id.clone()).collect();
    let filter_ids = if active_user_id.is_some() {
        Some(tx_ids.as_slice())
    } else {
        None
    };

    let mut splits_map = load_splits_map(conn, filter_ids)?;
    let (payment_totals, target_totals) = load_allocation_totals(conn, filter_ids)?;

    for rec in &mut records {
        rec.splits = splits_map.remove(&rec.id).unwrap_or_default();
        rec.allocations_total = if rec.transaction_type == "Payment" {
            *payment_totals.get(&rec.id).unwrap_or(&0)
        } else {
            *target_totals.get(&rec.id).unwrap_or(&0)
        };
    }

    Ok(records)
}

pub(crate) fn get_transaction_by_id(
    conn: &Connection,
    transaction_id: &str,
) -> Result<TransactionRecord, String> {
    let mut splits_map: HashMap<String, Vec<TransactionSplitRecord>> = HashMap::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT id, transaction_id, user_id, user_name, owed_amount, paid_amount, is_paid
                 FROM transaction_splits
                 WHERE transaction_id = ?1
                 ORDER BY id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![transaction_id], |row| {
                let is_paid_int: i32 = row.get(6)?;
                Ok(TransactionSplitRecord {
                    id: row.get(0)?,
                    transaction_id: row.get(1)?,
                    user_id: row.get(2)?,
                    user_name: row.get(3)?,
                    owed_amount: row.get(4)?,
                    paid_amount: row.get(5)?,
                    is_paid: is_paid_int != 0,
                })
            })
            .map_err(|e| e.to_string())?;
        let splits = rows
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        splits_map.insert(transaction_id.to_string(), splits);
    }

    let payment_total: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(allocated_amount), 0) FROM payment_allocations WHERE payment_transaction_id = ?1",
            params![transaction_id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    let target_total: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(allocated_amount), 0) FROM payment_allocations WHERE target_transaction_id = ?1",
            params![transaction_id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    let mut payment_totals = HashMap::new();
    payment_totals.insert(transaction_id.to_string(), payment_total);
    let mut target_totals = HashMap::new();
    target_totals.insert(transaction_id.to_string(), target_total);

    conn.query_row(
        "SELECT
            id, amount, original_amount, paid_amount, currency, sign, payor_share,
            role_label, primary_user_id, primary_user_name, transaction_type, created_by,
            transaction_status, store_id, store_name, remarks, notes,
            items, debt_summary, partial_payments, evidence_file_path,
            transaction_date, created_at, updated_at
         FROM transactions
         WHERE id = ?1",
        params![transaction_id],
        |row| map_transaction_row(row, &mut splits_map, &payment_totals, &target_totals),
    )
    .map_err(|e| format!("Failed to fetch transaction '{}': {}", transaction_id, e))
}

pub(crate) fn create_transaction_in_conn(
    conn: &mut Connection,
    evidence_base_dir: Option<&Path>,
    payload: &CreateTransactionInput,
) -> Result<CreateTransactionResponse, String> {
    let result = (|| -> Result<CreateTransactionResponse, String> {
        validate_create_input(payload)?;

        let tx = conn.transaction().map_err(|e| {
            let msg = format!("Failed to start SQLite transaction: {}", e);
            dev_err!("{}", msg);
            msg
        })?;

        let trx_id = match payload
            .transaction_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(provided_id) => {
                if !is_valid_trx_id(provided_id) {
                    let msg = format!(
                        "Invalid pre-generated transaction_id format '{}': expected TRX-YYYYMMDD-XXXXXX",
                        provided_id
                    );
                    dev_err!("{}", msg);
                    return Err(msg);
                }
                let exists: bool = tx
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM transactions WHERE id = ?1)",
                        params![provided_id],
                        |row| row.get(0),
                    )
                    .map_err(|e| e.to_string())?;
                if exists {
                    let msg = format!("Transaction ID '{}' already exists.", provided_id);
                    dev_err!("{}", msg);
                    return Err(msg);
                }
                dev_log!("Reusing pre-generated TRX ID from upload_data: '{}'", provided_id);
                provided_id.to_string()
            }
            None => generate_unique_trx_id(&tx, &payload.transaction_date_ymd, None)?,
        };

        let evidence_file_path = payload
            .evidence_file_path
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);

        let items_json = serialize_optional_json(&payload.items, "items")?;
        let debt_summary_json = serialize_optional_json(&payload.debt_summary, "debt_summary")?;
        let partial_payments_json =
            serialize_optional_json(&payload.partial_payments, "partial_payments")?;

        let initial_status = compute_initial_status(payload);
        let now_ms = Utc::now().timestamp_millis();

        let store_id = payload
            .store_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let store_name = payload
            .store_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let notes = payload
            .notes
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);

        dev_log!(
            "Inserting master transaction '{}' (role='{}', type='{}', amount={}, currency='{}', requested_status='{}', initial_status='{}')",
            trx_id,
            payload.role_label.trim(),
            payload.transaction_type.trim(),
            payload.amount,
            payload.currency.trim(),
            payload.transaction_status.trim(),
            initial_status
        );

        tx.execute(
            "INSERT INTO transactions (
                id, amount, original_amount, paid_amount, currency, sign, payor_share,
                role_label, primary_user_id, primary_user_name, created_by,
                transaction_type, transaction_status,
                store_id, store_name, remarks, notes, evidence_file_path,
                items, debt_summary, partial_payments,
                transaction_date, created_at, updated_at
            ) VALUES (
                ?1, ?2, ?3, 0, ?4, ?5, ?6,
                ?7, ?8, ?9, ?10,
                ?11, ?12,
                ?13, ?14, ?15, ?16, ?17,
                ?18, ?19, ?20,
                ?21, ?22, ?23
            )",
            params![
                &trx_id,
                payload.amount,
                payload.original_amount,
                payload.currency.trim(),
                payload.sign,
                payload.payor_share,
                payload.role_label.trim(),
                payload.primary_user_id.trim(),
                payload.primary_user_name.trim(),
                payload.created_by.trim(),
                payload.transaction_type.trim(),
                &initial_status,
                &store_id,
                &store_name,
                payload.remarks.trim(),
                &notes,
                &evidence_file_path,
                &items_json,
                &debt_summary_json,
                &partial_payments_json,
                payload.transaction_date,
                now_ms,
                now_ms,
            ],
        )
        .map_err(|e| {
            let msg = format!("Failed to insert transaction '{}': {}", trx_id, e);
            dev_err!("{}", msg);
            msg
        })?;

        if payload.role_label.trim() == "Paid by" && !payload.splits.is_empty() {
            dev_log!(
                "Inserting {} split row(s) for transaction '{}'",
                payload.splits.len(),
                trx_id
            );
            for (idx, split) in payload.splits.iter().enumerate() {
                let split_id = format!("SPL-{}-{:02}", trx_id, idx + 1);
                let is_paid = if split.paid_amount >= split.owed_amount {
                    1
                } else {
                    0
                };
                tx.execute(
                    "INSERT INTO transaction_splits (
                        id, transaction_id, user_id, user_name, owed_amount, paid_amount, is_paid
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![
                        &split_id,
                        &trx_id,
                        split.user_id.trim(),
                        split.user_name.trim(),
                        split.owed_amount,
                        split.paid_amount,
                        is_paid,
                    ],
                )
                .map_err(|e| {
                    let msg = format!(
                        "Failed to insert split '{}' for transaction '{}': {}",
                        split_id, trx_id, e
                    );
                    dev_err!("{}", msg);
                    msg
                })?;
            }
        }

        let role = payload.role_label.trim();
        let tx_type = payload.transaction_type.trim();
        let currency = payload.currency.trim();
        let primary_user_id = payload.primary_user_id.trim();

        let fifo_summary = if tx_type == "Payment"
            && (role == "You owe" || role == "Owes you")
        {
            reconcile_fifo_in_tx(&tx, Some(primary_user_id), Some(currency))?
        } else if role == "You owe" || role == "Owes you" {
            reconcile_fifo_in_tx(&tx, Some(primary_user_id), Some(currency))?
        } else if role == "Paid by" && !payload.splits.is_empty() {
            let mut merged = FifoSettlementSummary::default();
            let mut seen_users: HashSet<String> = HashSet::new();
            let mut affected_set: HashSet<String> = HashSet::new();

            for split in &payload.splits {
                if split.paid_amount >= split.owed_amount {
                    continue;
                }
                let uid = split.user_id.trim().to_string();
                if !seen_users.insert(uid.clone()) {
                    continue;
                }
                let sub = reconcile_fifo_in_tx(&tx, Some(&uid), Some(currency))?;
                merged.allocations_created += sub.allocations_created;
                merged.total_allocated_minor += sub.total_allocated_minor;
                for id in sub.affected_transaction_ids {
                    if affected_set.insert(id.clone()) {
                        merged.affected_transaction_ids.push(id);
                    }
                }
            }
            merged
        } else {
            FifoSettlementSummary::default()
        };

        let record = get_transaction_by_id(&tx, &trx_id)?;
        tx.commit().map_err(|e| {
            let msg = format!("Failed to commit transaction '{}': {}", trx_id, e);
            dev_err!("{}", msg);
            msg
        })?;

        Ok(CreateTransactionResponse {
            transaction: record,
            fifo_summary,
        })
    })();

    if result.is_err() {
        cleanup_uploaded_evidence(evidence_base_dir, payload.evidence_file_path.as_deref());
    }

    result
}

fn generate_allocation_id(now_ms: i64) -> String {
    let seq = ALLOC_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("ALC-{}-{:06}", now_ms, seq)
}

fn recompute_split_parent_status(
    tx: &rusqlite::Transaction<'_>,
    parent_transaction_id: &str,
    now_ms: i64,
) -> Result<String, String> {
    let mut stmt = tx
        .prepare(
            "SELECT owed_amount, paid_amount, is_paid
             FROM transaction_splits
             WHERE transaction_id = ?1",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map(params![parent_transaction_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i32>(2)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    let mut total_splits = 0usize;
    let mut all_paid = true;
    let mut any_paid = false;

    for item in rows {
        let (owed, paid, is_paid) = item.map_err(|e| e.to_string())?;
        total_splits += 1;
        if is_paid == 0 && paid < owed {
            all_paid = false;
        }
        if paid > 0 {
            any_paid = true;
        }
    }

    let status = if total_splits == 0 || all_paid {
        "Settled"
    } else if any_paid {
        "Partial"
    } else {
        "Unpaid"
    };

    tx.execute(
        "UPDATE transactions
         SET transaction_status = ?1, updated_at = ?2
         WHERE id = ?3",
        params![status, now_ms, parent_transaction_id],
    )
    .map_err(|e| {
        let msg = format!(
            "Failed to recompute parent status for '{}': {}",
            parent_transaction_id, e
        );
        dev_err!("{}", msg);
        msg
    })?;

    Ok(status.to_string())
}

struct UnspentPaymentRow {
    id: String,
    role_label: String,
    primary_user_id: String,
    currency: String,
    amount: i64,
    paid_amount: i64,
}

struct ReceivableTargetRow {
    target_tx_id: String,
    split_id: Option<String>,
    total_owed: i64,
    already_paid: i64,
}

pub(crate) fn reconcile_fifo_in_tx(
    tx: &rusqlite::Transaction<'_>,
    user_id_filter: Option<&str>,
    currency_filter: Option<&str>,
) -> Result<FifoSettlementSummary, String> {
    let user_filter = user_id_filter.map(str::trim).filter(|s| !s.is_empty());
    let curr_filter = currency_filter.map(str::trim).filter(|s| !s.is_empty());

    dev_log!(
        "Running FIFO reconciliation (user_filter={:?}, currency_filter={:?})",
        user_filter,
        curr_filter
    );

    let payments: Vec<UnspentPaymentRow> = {
        let mut stmt = tx
            .prepare(
                "SELECT id, role_label, primary_user_id, currency, amount, paid_amount
                 FROM transactions
                 WHERE transaction_type = 'Payment'
                   AND role_label IN ('You owe', 'Owes you')
                   AND amount > paid_amount
                   AND (?1 IS NULL OR primary_user_id = ?1)
                   AND (?2 IS NULL OR currency = ?2)
                 ORDER BY transaction_date ASC, created_at ASC, id ASC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map(params![user_filter, curr_filter], |row| {
                Ok(UnspentPaymentRow {
                    id: row.get(0)?,
                    role_label: row.get(1)?,
                    primary_user_id: row.get(2)?,
                    currency: row.get(3)?,
                    amount: row.get(4)?,
                    paid_amount: row.get(5)?,
                })
            })
            .map_err(|e| e.to_string())?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?
    };

    dev_log!("FIFO found {} unspent payment candidate(s)", payments.len());

    let now_ms = Utc::now().timestamp_millis();
    let mut allocations_created: usize = 0;
    let mut total_allocated_minor: i64 = 0;
    let mut affected_set: HashSet<String> = HashSet::new();
    let mut affected_ids: Vec<String> = Vec::new();

    let mut push_affected = |id: String| {
        if affected_set.insert(id.clone()) {
            affected_ids.push(id);
        }
    };

    for payment in payments {
        let mut remaining = payment.amount - payment.paid_amount;
        if remaining <= 0 {
            continue;
        }
        let mut newly_spent: i64 = 0;

        if payment.role_label == "You owe" {
            let debts: Vec<(String, i64, i64)> = {
                let mut stmt = tx
                    .prepare(
                        "SELECT id, amount, paid_amount
                         FROM transactions
                         WHERE role_label = 'You owe'
                           AND transaction_type != 'Payment'
                           AND primary_user_id = ?1
                           AND currency = ?2
                           AND amount > paid_amount
                         ORDER BY transaction_date ASC, created_at ASC, id ASC",
                    )
                    .map_err(|e| e.to_string())?;

                let rows = stmt
                    .query_map(params![&payment.primary_user_id, &payment.currency], |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, i64>(1)?,
                            row.get::<_, i64>(2)?,
                        ))
                    })
                    .map_err(|e| e.to_string())?;

                rows.collect::<Result<Vec<_>, _>>()
                    .map_err(|e| e.to_string())?
            };

            for (debt_id, debt_amount, debt_paid) in debts {
                if remaining <= 0 {
                    break;
                }
                let debt_remaining = debt_amount - debt_paid;
                if debt_remaining <= 0 {
                    continue;
                }

                let alloc = remaining.min(debt_remaining);
                let alloc_id = generate_allocation_id(now_ms);
                tx.execute(
                    "INSERT INTO payment_allocations (
                        id, payment_transaction_id, target_transaction_id, split_id, allocated_amount, created_at
                    ) VALUES (?1, ?2, ?3, NULL, ?4, ?5)",
                    params![&alloc_id, &payment.id, &debt_id, alloc, now_ms],
                )
                .map_err(|e| {
                    let msg = format!(
                        "Failed to insert payable allocation '{}' ({} -> {}): {}",
                        alloc_id, payment.id, debt_id, e
                    );
                    dev_err!("{}", msg);
                    msg
                })?;

                let new_debt_paid = debt_paid + alloc;
                let new_debt_status = if new_debt_paid >= debt_amount {
                    "Settled"
                } else {
                    "Partial"
                };

                tx.execute(
                    "UPDATE transactions
                     SET paid_amount = ?1, transaction_status = ?2, updated_at = ?3
                     WHERE id = ?4",
                    params![new_debt_paid, new_debt_status, now_ms, &debt_id],
                )
                .map_err(|e| e.to_string())?;

                remaining -= alloc;
                newly_spent += alloc;
                allocations_created += 1;
                total_allocated_minor += alloc;
                push_affected(debt_id.clone());

                dev_log!(
                    "FIFO Payable: payment '{}' allocated {} minor -> debt '{}' (paid={}/{}, status='{}', credit_left={})",
                    payment.id,
                    alloc,
                    debt_id,
                    new_debt_paid,
                    debt_amount,
                    new_debt_status,
                    remaining
                );
            }
        } else if payment.role_label == "Owes you" {
            let targets: Vec<ReceivableTargetRow> = {
                let mut stmt = tx
                    .prepare(
                        "SELECT
                            t.id AS target_tx_id,
                            s.id AS split_id,
                            s.owed_amount AS total_owed,
                            s.paid_amount AS already_paid,
                            t.transaction_date AS tx_date,
                            t.created_at AS tx_created_at
                         FROM transaction_splits s
                         INNER JOIN transactions t ON t.id = s.transaction_id
                         WHERE s.user_id = ?1
                           AND t.currency = ?2
                           AND t.role_label = 'Paid by'
                           AND t.transaction_type != 'Payment'
                           AND s.is_paid = 0
                           AND s.owed_amount > s.paid_amount

                         UNION ALL

                         SELECT
                            t.id AS target_tx_id,
                            NULL AS split_id,
                            t.amount AS total_owed,
                            t.paid_amount AS already_paid,
                            t.transaction_date AS tx_date,
                            t.created_at AS tx_created_at
                         FROM transactions t
                         WHERE t.role_label = 'Owes you'
                           AND t.transaction_type != 'Payment'
                           AND t.primary_user_id = ?1
                           AND t.currency = ?2
                           AND t.amount > t.paid_amount

                         ORDER BY tx_date ASC, tx_created_at ASC, target_tx_id ASC, split_id ASC",
                    )
                    .map_err(|e| e.to_string())?;

                let rows = stmt
                    .query_map(params![&payment.primary_user_id, &payment.currency], |row| {
                        Ok(ReceivableTargetRow {
                            target_tx_id: row.get(0)?,
                            split_id: row.get(1)?,
                            total_owed: row.get(2)?,
                            already_paid: row.get(3)?,
                        })
                    })
                    .map_err(|e| e.to_string())?;

                rows.collect::<Result<Vec<_>, _>>()
                    .map_err(|e| e.to_string())?
            };

            for target in targets {
                if remaining <= 0 {
                    break;
                }
                let debt_remaining = target.total_owed - target.already_paid;
                if debt_remaining <= 0 {
                    continue;
                }

                let alloc = remaining.min(debt_remaining);
                let alloc_id = generate_allocation_id(now_ms);
                tx.execute(
                    "INSERT INTO payment_allocations (
                        id, payment_transaction_id, target_transaction_id, split_id, allocated_amount, created_at
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![
                        &alloc_id,
                        &payment.id,
                        &target.target_tx_id,
                        &target.split_id,
                        alloc,
                        now_ms
                    ],
                )
                .map_err(|e| {
                    let msg = format!(
                        "Failed to insert receivable allocation '{}' ({} -> {}): {}",
                        alloc_id, payment.id, target.target_tx_id, e
                    );
                    dev_err!("{}", msg);
                    msg
                })?;

                if let Some(split_id) = target.split_id.as_deref() {
                    let new_split_paid = target.already_paid + alloc;
                    let new_is_paid = if new_split_paid >= target.total_owed {
                        1
                    } else {
                        0
                    };
                    tx.execute(
                        "UPDATE transaction_splits
                         SET paid_amount = ?1, is_paid = ?2
                         WHERE id = ?3",
                        params![new_split_paid, new_is_paid, split_id],
                    )
                    .map_err(|e| e.to_string())?;

                    let parent_status =
                        recompute_split_parent_status(tx, &target.target_tx_id, now_ms)?;

                    dev_log!(
                        "FIFO Receivable (split): payment '{}' allocated {} minor -> split '{}' on '{}' (paid={}/{}, is_paid={}, parent='{}', credit_left={})",
                        payment.id,
                        alloc,
                        split_id,
                        target.target_tx_id,
                        new_split_paid,
                        target.total_owed,
                        new_is_paid,
                        parent_status,
                        remaining - alloc
                    );
                } else {
                    let new_debt_paid = target.already_paid + alloc;
                    let new_debt_status = if new_debt_paid >= target.total_owed {
                        "Settled"
                    } else {
                        "Partial"
                    };
                    tx.execute(
                        "UPDATE transactions
                         SET paid_amount = ?1, transaction_status = ?2, updated_at = ?3
                         WHERE id = ?4",
                        params![new_debt_paid, new_debt_status, now_ms, &target.target_tx_id],
                    )
                    .map_err(|e| e.to_string())?;

                    dev_log!(
                        "FIFO Receivable (direct): payment '{}' allocated {} minor -> debt '{}' (paid={}/{}, status='{}', credit_left={})",
                        payment.id,
                        alloc,
                        target.target_tx_id,
                        new_debt_paid,
                        target.total_owed,
                        new_debt_status,
                        remaining - alloc
                    );
                }

                remaining -= alloc;
                newly_spent += alloc;
                allocations_created += 1;
                total_allocated_minor += alloc;
                push_affected(target.target_tx_id);
            }
        }

        if newly_spent > 0 {
            let new_payment_paid = payment.paid_amount + newly_spent;
            let new_payment_status = if new_payment_paid >= payment.amount {
                "Settled"
            } else {
                "Partial"
            };
            tx.execute(
                "UPDATE transactions
                 SET paid_amount = ?1, transaction_status = ?2, updated_at = ?3
                 WHERE id = ?4",
                params![new_payment_paid, new_payment_status, now_ms, &payment.id],
            )
            .map_err(|e| e.to_string())?;
            push_affected(payment.id.clone());

            if new_payment_paid < payment.amount {
                dev_log!(
                    "FIFO Carry-Forward: payment '{}' has {} minor unspent credit remaining (status='Partial')",
                    payment.id,
                    payment.amount - new_payment_paid
                );
            } else {
                dev_log!(
                    "FIFO Payment '{}' fully allocated ({} minor, status='Settled')",
                    payment.id,
                    new_payment_paid
                );
            }
        }
    }

    Ok(FifoSettlementSummary {
        allocations_created,
        total_allocated_minor,
        affected_transaction_ids: affected_ids,
    })
}

pub(crate) fn run_fifo_settlement_in_conn(
    conn: &mut Connection,
    user_id: Option<&str>,
    currency: Option<&str>,
) -> Result<FifoSettlementSummary, String> {
    let tx = conn.transaction().map_err(|e| {
        let msg = format!("Failed to start FIFO SQLite transaction: {}", e);
        dev_err!("{}", msg);
        msg
    })?;

    let summary = reconcile_fifo_in_tx(&tx, user_id, currency)?;

    tx.commit().map_err(|e| {
        let msg = format!("Failed to commit FIFO SQLite transaction: {}", e);
        dev_err!("{}", msg);
        msg
    })?;

    Ok(summary)
}

#[allow(dead_code)]
pub(crate) fn get_payment_allocations_in_conn(
    conn: &Connection,
) -> Result<Vec<PaymentAllocationRecord>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, payment_transaction_id, target_transaction_id, split_id, allocated_amount, created_at
             FROM payment_allocations
             ORDER BY created_at ASC, id ASC",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |row| {
            Ok(PaymentAllocationRecord {
                id: row.get(0)?,
                payment_transaction_id: row.get(1)?,
                target_transaction_id: row.get(2)?,
                split_id: row.get(3)?,
                allocated_amount: row.get(4)?,
                created_at: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

// --- Tauri IPC Commands ---

#[tauri::command]
pub fn upload_data(
    app: tauri::AppHandle,
    db: State<'_, DbState>,
    payload: UploadDataInput,
) -> Result<UploadDataResponse, String> {
    let timer = dev_start!("Upload Transaction Evidence");
    dev_log!(
        "upload_data request: date='{}', original_filename='{}', size={} bytes",
        payload.transaction_date_ymd,
        payload.original_filename,
        payload.file_bytes.len()
    );

    let base_dir = resolve_evidence_dir(&app)?;

    let conn = db.0.lock().map_err(|e| {
        let msg = format!("Upload Transaction Evidence mutex lock failed: {}", e);
        dev_err!("{}", msg);
        msg
    })?;

    let response = upload_evidence_to_base_dir(&conn, &base_dir, &payload)?;

    dev_end!(
        timer,
        "trx_id='{}', path='{}', bytes={}",
        response.transaction_id,
        response.evidence_file_path,
        payload.file_bytes.len()
    );
    Ok(response)
}

#[tauri::command]
pub fn create_transaction(
    app: tauri::AppHandle,
    db: State<'_, DbState>,
    payload: CreateTransactionInput,
) -> Result<CreateTransactionResponse, String> {
    let timer = dev_start!("Create Transaction");
    dev_log!(
        "create_transaction request: pre_id={:?}, role='{}', type='{}', amount={}, splits={}, evidence={:?}",
        payload.transaction_id,
        payload.role_label,
        payload.transaction_type,
        payload.amount,
        payload.splits.len(),
        payload.evidence_file_path
    );

    let evidence_base_dir = resolve_evidence_dir(&app).ok();

    let mut conn = db.0.lock().map_err(|e| {
        let msg = format!("Create Transaction mutex lock failed: {}", e);
        dev_err!("{}", msg);
        cleanup_uploaded_evidence(
            evidence_base_dir.as_deref(),
            payload.evidence_file_path.as_deref(),
        );
        msg
    })?;

    let response =
        create_transaction_in_conn(&mut conn, evidence_base_dir.as_deref(), &payload)?;

    dev_end!(
        timer,
        "id='{}', status='{}', splits={}, fifo_allocations={}",
        response.transaction.id,
        response.transaction.transaction_status,
        response.transaction.splits.len(),
        response.fifo_summary.allocations_created
    );
    Ok(response)
}

#[tauri::command]
pub fn get_transactions(
    db: State<'_, DbState>,
    active_user_id: Option<String>,
) -> Result<Vec<TransactionRecord>, String> {
    let timer = dev_start!("Get Transactions");

    let conn = db.0.lock().map_err(|e| {
        let msg = format!("Get Transactions mutex lock failed: {}", e);
        dev_err!("{}", msg);
        msg
    })?;

    let records = get_transactions_in_conn(&conn, active_user_id.as_deref()).map_err(|e| {
        dev_err!("Get Transactions query failed: {}", e);
        e
    })?;

    dev_end!(
        timer,
        "loaded {} transaction(s) for active_user_id={:?}",
        records.len(),
        active_user_id
    );
    Ok(records)
}

#[tauri::command]
pub fn run_fifo_settlement(
    db: State<'_, DbState>,
    user_id: Option<String>,
    currency: Option<String>,
) -> Result<FifoSettlementSummary, String> {
    let timer = dev_start!("Run FIFO Settlement");
    dev_log!(
        "run_fifo_settlement request: user_id={:?}, currency={:?}",
        user_id,
        currency
    );

    let mut conn = db.0.lock().map_err(|e| {
        let msg = format!("Run FIFO Settlement mutex lock failed: {}", e);
        dev_err!("{}", msg);
        msg
    })?;

    let summary =
        run_fifo_settlement_in_conn(&mut conn, user_id.as_deref(), currency.as_deref())?;

    dev_end!(
        timer,
        "allocations={}, total_minor={}, affected={}",
        summary.allocations_created,
        summary.total_allocated_minor,
        summary.affected_transaction_ids.len()
    );
    Ok(summary)
}

pub(crate) fn resolve_evidence_file_for_transaction(
    conn: &Connection,
    primary_base_dir: Option<&Path>,
    fallback_base_dir: Option<&Path>,
    transaction_id: &str,
) -> Result<PathBuf, String> {
    let trimmed_id = transaction_id.trim();
    if trimmed_id.is_empty() {
        return Err("Transaction ID is required to open evidence.".to_string());
    }

    let rel_path_opt: Option<String> = conn
        .query_row(
            "SELECT evidence_file_path FROM transactions WHERE id = ?1",
            params![trimmed_id],
            |row| row.get(0),
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                format!("Transaction '{}' was not found.", trimmed_id)
            }
            other => format!("Failed to look up transaction '{}': {}", trimmed_id, other),
        })?;

    let rel_path = rel_path_opt
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("Transaction '{}' has no attached evidence file.", trimmed_id))?;

    if rel_path.contains("..") || rel_path.starts_with('/') || rel_path.starts_with('\\') {
        return Err(format!("Invalid evidence path stored for '{}'.", trimmed_id));
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(base) = primary_base_dir {
        candidates.push(base.join(&rel_path));
    }
    if let Some(fallback) = fallback_base_dir {
        let fb_candidate = fallback.join(&rel_path);
        if !candidates.contains(&fb_candidate) {
            candidates.push(fb_candidate);
        }
    }

    for candidate in &candidates {
        if candidate.exists() && candidate.is_file() {
            return Ok(candidate.clone());
        }
    }

    let filename = Path::new(&rel_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&rel_path);
    Err(format!(
        "Evidence file '{}' could not be found on disk.",
        filename
    ))
}

#[tauri::command]
pub fn open_transaction_evidence(
    app: tauri::AppHandle,
    db: State<'_, DbState>,
    transaction_id: String,
) -> Result<(), String> {
    let timer = dev_start!("Open Transaction Evidence");
    dev_log!(
        "open_transaction_evidence request: transaction_id='{}'",
        transaction_id
    );

    let primary_base = resolve_evidence_dir(&app).ok();
    let fallback_base = app.path().app_data_dir().ok();

    let resolved_path = {
        let conn = db.0.lock().map_err(|e| {
            let msg = format!("Open Transaction Evidence mutex lock failed: {}", e);
            dev_err!("{}", msg);
            msg
        })?;

        resolve_evidence_file_for_transaction(
            &conn,
            primary_base.as_deref(),
            fallback_base.as_deref(),
            &transaction_id,
        )
        .map_err(|e| {
            dev_err!("Failed to resolve evidence for '{}': {}", transaction_id, e);
            e
        })?
    };

    let path_str = resolved_path.to_string_lossy().to_string();
    dev_log!("Opening evidence file via system opener: '{}'", path_str);

    app.opener()
        .open_path(&path_str, None::<&str>)
        .map_err(|e| {
            let msg = format!("Failed to open evidence file: {}", e);
            dev_err!("{}", msg);
            msg
        })?;

    dev_end!(timer, "opened '{}'", path_str);
    Ok(())
}

fn delete_evidence_file_at_bases(
    primary_base_dir: Option<&Path>,
    fallback_base_dir: Option<&Path>,
    raw_rel: &str,
) -> bool {
    let rel = raw_rel.trim();
    if !rel.starts_with("Transactions/evidience_file/")
        || rel.contains("..")
        || rel.starts_with('/')
        || rel.starts_with('\\')
    {
        dev_err!(
            "Skipping evidence file deletion for unsafe or unrecognized relative path: '{}'",
            rel
        );
        return false;
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(base) = primary_base_dir {
        let mut path = base.to_path_buf();
        for segment in rel.split('/') {
            path.push(segment);
        }
        candidates.push(path);
    }
    if let Some(fallback) = fallback_base_dir {
        let mut path = fallback.to_path_buf();
        for segment in rel.split('/') {
            path.push(segment);
        }
        if !candidates.contains(&path) {
            candidates.push(path);
        }
    }

    let mut deleted_any = false;
    for candidate in candidates {
        if candidate.exists() && candidate.is_file() {
            match std::fs::remove_file(&candidate) {
                Ok(()) => {
                    dev_log!("Deleted evidence file: {:?}", candidate);
                    deleted_any = true;
                }
                Err(err) => {
                    dev_err!("Failed to delete evidence file {:?}: {}", candidate, err);
                }
            }
        }
    }
    deleted_any
}

pub(crate) fn delete_transactions_in_conn(
    conn: &mut Connection,
    primary_base_dir: Option<&Path>,
    fallback_base_dir: Option<&Path>,
    transaction_ids: &[String],
) -> Result<DeleteTransactionsResponse, String> {
    let mut unique_ids: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for raw_id in transaction_ids {
        let trimmed = raw_id.trim();
        if !trimmed.is_empty() && seen.insert(trimmed.to_string()) {
            unique_ids.push(trimmed.to_string());
        }
    }

    if unique_ids.is_empty() {
        return Err("At least one transaction ID is required for deletion.".to_string());
    }

    let now_ms = Utc::now().timestamp_millis();
    let tx = conn.transaction().map_err(|e| {
        let msg = format!("Failed to start SQLite delete transaction: {}", e);
        dev_err!("{}", msg);
        msg
    })?;

    let mut existing_ids: Vec<String> = Vec::new();
    let mut existing_set: HashSet<String> = HashSet::new();
    let mut evidence_paths: Vec<String> = Vec::new();

    for id in &unique_ids {
        let row: Option<(String, Option<String>)> = match tx.query_row(
            "SELECT id, evidence_file_path FROM transactions WHERE id = ?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        ) {
            Ok(v) => Some(v),
            Err(rusqlite::Error::QueryReturnedNoRows) => None,
            Err(e) => {
                let msg = format!("Failed to query transaction '{}': {}", id, e);
                dev_err!("{}", msg);
                return Err(msg);
            }
        };

        if let Some((found_id, ev_path)) = row {
            existing_set.insert(found_id.clone());
            existing_ids.push(found_id);
            if let Some(p) = ev_path.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
                evidence_paths.push(p);
            }
        }
    }

    if existing_ids.is_empty() {
        tx.commit().map_err(|e| e.to_string())?;
        return Ok(DeleteTransactionsResponse {
            deleted_ids: Vec::new(),
            deleted_count: 0,
            evidence_files_deleted: 0,
        });
    }

    // Collect all payment_allocations touching any deleted transaction so we can
    // reverse their effects on surviving transactions and splits before CASCADE delete.
    let mut split_reversals: HashMap<String, i64> = HashMap::new();
    let mut parent_tx_ids_to_recompute: HashSet<String> = HashSet::new();
    let mut direct_target_reversals: HashMap<String, i64> = HashMap::new();
    let mut payment_reversals: HashMap<String, i64> = HashMap::new();
    let mut seen_alloc_ids: HashSet<String> = HashSet::new();

    {
        let mut stmt = tx
            .prepare(
                "SELECT id, payment_transaction_id, target_transaction_id, split_id, allocated_amount
                 FROM payment_allocations
                 WHERE payment_transaction_id = ?1 OR target_transaction_id = ?1",
            )
            .map_err(|e| e.to_string())?;

        for id in &existing_ids {
            let rows = stmt
                .query_map(params![id], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, Option<String>>(3)?,
                        row.get::<_, i64>(4)?,
                    ))
                })
                .map_err(|e| e.to_string())?;

            for item in rows {
                let (alloc_id, payment_tx_id, target_tx_id, split_id, allocated_amount) =
                    item.map_err(|e| e.to_string())?;
                if !seen_alloc_ids.insert(alloc_id) {
                    continue;
                }

                let deleting_payment = existing_set.contains(&payment_tx_id);
                let deleting_target = existing_set.contains(&target_tx_id);

                if deleting_payment && !deleting_target {
                    if let Some(sid) = split_id {
                        *split_reversals.entry(sid).or_insert(0) += allocated_amount;
                        parent_tx_ids_to_recompute.insert(target_tx_id);
                    } else {
                        *direct_target_reversals.entry(target_tx_id).or_insert(0) +=
                            allocated_amount;
                    }
                } else if deleting_target && !deleting_payment {
                    *payment_reversals.entry(payment_tx_id).or_insert(0) += allocated_amount;
                }
            }
        }
    }

    // Reverse allocations on surviving splits
    for (split_id, reversed_minor) in &split_reversals {
        let (owed_amount, paid_amount): (i64, i64) = tx
            .query_row(
                "SELECT owed_amount, paid_amount FROM transaction_splits WHERE id = ?1",
                params![split_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(|e| e.to_string())?;

        let new_paid = (paid_amount - *reversed_minor).max(0);
        let new_is_paid = if new_paid >= owed_amount { 1 } else { 0 };
        tx.execute(
            "UPDATE transaction_splits SET paid_amount = ?1, is_paid = ?2 WHERE id = ?3",
            params![new_paid, new_is_paid, split_id],
        )
        .map_err(|e| e.to_string())?;
    }

    for parent_tx_id in &parent_tx_ids_to_recompute {
        recompute_split_parent_status(&tx, parent_tx_id, now_ms)?;
    }

    // Reverse allocations on surviving direct target transactions
    for (target_tx_id, reversed_minor) in &direct_target_reversals {
        let (amount, paid_amount): (i64, i64) = tx
            .query_row(
                "SELECT amount, paid_amount FROM transactions WHERE id = ?1",
                params![target_tx_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(|e| e.to_string())?;

        let new_paid = (paid_amount - *reversed_minor).max(0);
        let new_status = if new_paid >= amount {
            "Settled"
        } else if new_paid > 0 {
            "Partial"
        } else {
            "Unpaid"
        };
        tx.execute(
            "UPDATE transactions
             SET paid_amount = ?1, transaction_status = ?2, updated_at = ?3
             WHERE id = ?4",
            params![new_paid, new_status, now_ms, target_tx_id],
        )
        .map_err(|e| e.to_string())?;
    }

    // Reverse allocations on surviving Payment transactions (restore unspent credit)
    for (payment_tx_id, reversed_minor) in &payment_reversals {
        let (amount, paid_amount): (i64, i64) = tx
            .query_row(
                "SELECT amount, paid_amount FROM transactions WHERE id = ?1",
                params![payment_tx_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(|e| e.to_string())?;

        let new_paid = (paid_amount - *reversed_minor).max(0);
        let new_status = if new_paid >= amount {
            "Settled"
        } else {
            "Partial"
        };
        tx.execute(
            "UPDATE transactions
             SET paid_amount = ?1, transaction_status = ?2, updated_at = ?3
             WHERE id = ?4",
            params![new_paid, new_status, now_ms, payment_tx_id],
        )
        .map_err(|e| e.to_string())?;
    }

    // Delete transactions (ON DELETE CASCADE removes transaction_splits & payment_allocations)
    for id in &existing_ids {
        tx.execute("DELETE FROM transactions WHERE id = ?1", params![id])
            .map_err(|e| {
                let msg = format!("Failed to delete transaction '{}': {}", id, e);
                dev_err!("{}", msg);
                msg
            })?;
    }

    tx.commit().map_err(|e| {
        let msg = format!("Failed to commit transaction deletion: {}", e);
        dev_err!("{}", msg);
        msg
    })?;

    // Delete evidence files from disk only after the database commit succeeds
    let mut evidence_files_deleted = 0usize;
    for rel_path in &evidence_paths {
        if delete_evidence_file_at_bases(primary_base_dir, fallback_base_dir, rel_path) {
            evidence_files_deleted += 1;
        }
    }

    let deleted_count = existing_ids.len();
    Ok(DeleteTransactionsResponse {
        deleted_ids: existing_ids,
        deleted_count,
        evidence_files_deleted,
    })
}

#[tauri::command]
pub fn delete_transactions(
    app: tauri::AppHandle,
    db: State<'_, DbState>,
    transaction_ids: Vec<String>,
) -> Result<DeleteTransactionsResponse, String> {
    let timer = dev_start!("Delete Transactions");
    dev_log!(
        "delete_transactions request: count={}, ids={:?}",
        transaction_ids.len(),
        transaction_ids
    );

    let primary_base = resolve_evidence_dir(&app).ok();
    let fallback_base = app.path().app_data_dir().ok();

    let mut conn = db.0.lock().map_err(|e| {
        let msg = format!("Delete Transactions mutex lock failed: {}", e);
        dev_err!("{}", msg);
        msg
    })?;

    let response = delete_transactions_in_conn(
        &mut conn,
        primary_base.as_deref(),
        fallback_base.as_deref(),
        &transaction_ids,
    )?;

    dev_end!(
        timer,
        "deleted={}, evidence_files_deleted={}",
        response.deleted_count,
        response.evidence_files_deleted
    );
    Ok(response)
}

pub(crate) fn get_transaction_dashboard_summary_in_conn(
    conn: &Connection,
    current_user_id: &str,
    currency_filter: Option<&str>,
) -> Result<TransactionDashboardSummary, String> {
    let active_uid = current_user_id.trim();

    let mut available_currencies: Vec<String> = {
        let mut stmt = conn
            .prepare("SELECT DISTINCT currency FROM transactions ORDER BY currency ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?
    };

    let active_currency = match currency_filter.map(str::trim).filter(|s| !s.is_empty()) {
        Some(c) => c.to_string(),
        None => {
            if available_currencies.is_empty()
                || available_currencies.iter().any(|c| c == "PHP")
            {
                "PHP".to_string()
            } else {
                available_currencies[0].clone()
            }
        }
    };

    if !available_currencies.iter().any(|c| c == &active_currency) {
        available_currencies.push(active_currency.clone());
        available_currencies.sort();
    }

    if active_uid.is_empty() {
        return Ok(TransactionDashboardSummary {
            current_user_id: String::new(),
            currency: active_currency,
            available_currencies,
            total_owed_to_you: 0,
            total_you_owe: 0,
            net_debt_position: 0,
            total_income: 0,
            total_expenses: 0,
            total_investment: 0,
            total_payments_received: 0,
            total_payments_made: 0,
            debtors_count: 0,
            creditors_count: 0,
            user_summaries: Vec::new(),
        });
    }

    // Load all registered users so we resolve canonical names and include all other users
    let mut known_users: HashMap<String, String> = HashMap::new();
    let mut user_accum: HashMap<String, UserBalanceSummary> = HashMap::new();
    {
        let mut stmt = conn
            .prepare("SELECT id, username, COALESCE(display_name, '') FROM users")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        for row in rows {
            let (id, username, display_name) = row.map_err(|e| e.to_string())?;
            let label = if !display_name.trim().is_empty() {
                display_name.trim().to_string()
            } else {
                username.trim().to_string()
            };
            known_users.insert(id.clone(), label.clone());
            if id != active_uid {
                user_accum.insert(
                    id.clone(),
                    UserBalanceSummary {
                        user_id: id,
                        user_name: label,
                        owes_you: 0,
                        you_owe: 0,
                        net_balance: 0,
                        unpaid_count: 0,
                    },
                );
            }
        }
    }

    let transactions = get_transactions_in_conn(conn, Some(active_uid))?;

    let mut total_income: i64 = 0;
    let mut total_expenses: i64 = 0;
    let mut total_investment: i64 = 0;
    let mut total_payments_received: i64 = 0;
    let mut total_payments_made: i64 = 0;

    let is_current = |uid: &str, created_by: &str| -> bool {
        uid == active_uid || (uid == "You" && created_by == active_uid)
    };

    let ensure_user = |accum: &mut HashMap<String, UserBalanceSummary>,
                       uid: &str,
                       fallback_name: &str|
     -> Option<String> {
        let trimmed_id = uid.trim();
        if trimmed_id.is_empty() || trimmed_id == active_uid || trimmed_id == "You" {
            return None;
        }
        let resolved_name = known_users
            .get(trimmed_id)
            .cloned()
            .or_else(|| {
                let f = fallback_name.trim();
                if !f.is_empty() {
                    Some(f.to_string())
                } else {
                    None
                }
            })
            .unwrap_or_else(|| trimmed_id.to_string());

        accum
            .entry(trimmed_id.to_string())
            .or_insert_with(|| UserBalanceSummary {
                user_id: trimmed_id.to_string(),
                user_name: resolved_name,
                owes_you: 0,
                you_owe: 0,
                net_balance: 0,
                unpaid_count: 0,
            });
        Some(trimmed_id.to_string())
    };

    for tx in &transactions {
        if tx.currency != active_currency {
            continue;
        }

        if tx.role_label == "Income" || tx.transaction_type == "Income" {
            if is_current(&tx.primary_user_id, &tx.created_by) {
                total_income += tx.amount;
            }
            continue;
        }

        if tx.role_label == "Investment" || tx.transaction_type == "Investment" {
            if is_current(&tx.primary_user_id, &tx.created_by) {
                total_investment += tx.amount;
            }
            continue;
        }

        if tx.transaction_type == "Payment" {
            if tx.role_label == "Owes you" {
                if tx.created_by == active_uid && tx.primary_user_id != active_uid {
                    total_payments_received += tx.amount;
                } else if tx.primary_user_id == active_uid && tx.created_by != active_uid {
                    total_payments_made += tx.amount;
                }
            } else if tx.role_label == "You owe" {
                if tx.created_by == active_uid && tx.primary_user_id != active_uid {
                    total_payments_made += tx.amount;
                } else if tx.primary_user_id == active_uid && tx.created_by != active_uid {
                    total_payments_received += tx.amount;
                }
            }
            continue;
        }

        if tx.role_label == "Paid by" {
            if is_current(&tx.primary_user_id, &tx.created_by) {
                if tx.splits.is_empty() {
                    total_expenses += tx.amount;
                } else {
                    total_expenses += tx.payor_share;
                    for split in &tx.splits {
                        let remaining = (split.owed_amount - split.paid_amount).max(0);
                        if let Some(key) =
                            ensure_user(&mut user_accum, &split.user_id, &split.user_name)
                        {
                            if remaining > 0 {
                                if let Some(entry) = user_accum.get_mut(&key) {
                                    entry.owes_you += remaining;
                                    entry.unpaid_count += 1;
                                }
                            }
                        }
                    }
                }
            } else {
                for split in &tx.splits {
                    if split.user_id == active_uid {
                        let remaining = (split.owed_amount - split.paid_amount).max(0);
                        if let Some(key) = ensure_user(
                            &mut user_accum,
                            &tx.primary_user_id,
                            &tx.primary_user_name,
                        ) {
                            if remaining > 0 {
                                if let Some(entry) = user_accum.get_mut(&key) {
                                    entry.you_owe += remaining;
                                    entry.unpaid_count += 1;
                                }
                            }
                        }
                    }
                }
            }
            continue;
        }

        if tx.role_label == "Owes you" {
            let remaining = (tx.amount - tx.paid_amount).max(0);
            if tx.created_by == active_uid && tx.primary_user_id != active_uid {
                if let Some(key) =
                    ensure_user(&mut user_accum, &tx.primary_user_id, &tx.primary_user_name)
                {
                    if remaining > 0 {
                        if let Some(entry) = user_accum.get_mut(&key) {
                            entry.owes_you += remaining;
                            entry.unpaid_count += 1;
                        }
                    }
                }
            } else if tx.primary_user_id == active_uid && tx.created_by != active_uid {
                if let Some(key) = ensure_user(&mut user_accum, &tx.created_by, "") {
                    if remaining > 0 {
                        if let Some(entry) = user_accum.get_mut(&key) {
                            entry.you_owe += remaining;
                            entry.unpaid_count += 1;
                        }
                    }
                }
            }
            continue;
        }

        if tx.role_label == "You owe" {
            let remaining = (tx.amount - tx.paid_amount).max(0);
            if tx.created_by == active_uid && tx.primary_user_id != active_uid {
                if let Some(key) =
                    ensure_user(&mut user_accum, &tx.primary_user_id, &tx.primary_user_name)
                {
                    if remaining > 0 {
                        if let Some(entry) = user_accum.get_mut(&key) {
                            entry.you_owe += remaining;
                            entry.unpaid_count += 1;
                        }
                    }
                }
            } else if tx.primary_user_id == active_uid && tx.created_by != active_uid {
                if let Some(key) = ensure_user(&mut user_accum, &tx.created_by, "") {
                    if remaining > 0 {
                        if let Some(entry) = user_accum.get_mut(&key) {
                            entry.owes_you += remaining;
                            entry.unpaid_count += 1;
                        }
                    }
                }
            }
        }
    }

    let mut user_summaries: Vec<UserBalanceSummary> = user_accum
        .into_values()
        .map(|mut u| {
            u.net_balance = u.owes_you - u.you_owe;
            u
        })
        .collect();

    user_summaries.sort_by(|a, b| {
        let a_activity = a.owes_you + a.you_owe;
        let b_activity = b.owes_you + b.you_owe;
        b_activity
            .cmp(&a_activity)
            .then_with(|| b.owes_you.cmp(&a.owes_you))
            .then_with(|| {
                a.user_name
                    .to_lowercase()
                    .cmp(&b.user_name.to_lowercase())
            })
    });

    let total_owed_to_you: i64 = user_summaries.iter().map(|u| u.owes_you).sum();
    let total_you_owe: i64 = user_summaries.iter().map(|u| u.you_owe).sum();
    let net_debt_position = total_owed_to_you - total_you_owe;
    let debtors_count = user_summaries.iter().filter(|u| u.owes_you > 0).count();
    let creditors_count = user_summaries.iter().filter(|u| u.you_owe > 0).count();

    Ok(TransactionDashboardSummary {
        current_user_id: active_uid.to_string(),
        currency: active_currency,
        available_currencies,
        total_owed_to_you,
        total_you_owe,
        net_debt_position,
        total_income,
        total_expenses,
        total_investment,
        total_payments_received,
        total_payments_made,
        debtors_count,
        creditors_count,
        user_summaries,
    })
}

#[tauri::command]
pub fn get_transaction_dashboard_summary(
    db: State<'_, DbState>,
    current_user_id: String,
    currency: Option<String>,
) -> Result<TransactionDashboardSummary, String> {
    let timer = dev_start!("Get Transaction Dashboard Summary");
    dev_log!(
        "get_transaction_dashboard_summary request: current_user_id='{}', currency={:?}",
        current_user_id,
        currency
    );

    let conn = db.0.lock().map_err(|e| {
        let msg = format!("Get Transaction Dashboard Summary mutex lock failed: {}", e);
        dev_err!("{}", msg);
        msg
    })?;

    let summary =
        get_transaction_dashboard_summary_in_conn(&conn, &current_user_id, currency.as_deref())?;

    dev_end!(
        timer,
        "owed_to_you={}, you_owe={}, users={}",
        summary.total_owed_to_you,
        summary.total_you_owe,
        summary.user_summaries.len()
    );
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::schema::SCHEMA;
    use std::collections::HashSet;

    fn setup_test_db() -> Connection {
        let conn = Connection::open_in_memory().expect("open in-memory sqlite");
        conn.execute_batch(SCHEMA.pragmas).unwrap();
        conn.execute_batch(SCHEMA.roles).unwrap();
        conn.execute_batch(SCHEMA.users).unwrap();
        conn.execute_batch(SCHEMA.transactions).unwrap();
        conn.execute_batch(SCHEMA.transaction_splits).unwrap();
        conn.execute_batch(SCHEMA.payment_allocations).unwrap();
        conn.execute_batch(SCHEMA.transaction_indexes).unwrap();
        conn
    }

    fn create_temp_test_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "pop_tx_test_{}_{}_{}",
            label,
            std::process::id(),
            nanos
        ));
        std::fs::create_dir_all(&dir).expect("create temp test dir");
        dir
    }

    #[test]
    fn test_sanitize_file_extension() {
        assert_eq!(sanitize_file_extension("receipt.JPG"), ".jpg");
        assert_eq!(sanitize_file_extension("../../evil/path/proof.png"), ".png");
        assert_eq!(sanitize_file_extension("C:\\Users\\test\\scan.PDF"), ".pdf");
        assert_eq!(sanitize_file_extension("weird.jp!g$"), ".jpg");
        assert_eq!(sanitize_file_extension("weird.jp!g..$"), "");
        assert_eq!(sanitize_file_extension("no_extension"), "");
        assert_eq!(sanitize_file_extension(".hidden"), "");
        assert_eq!(sanitize_file_extension("file.!!!"), "");
    }

    #[test]
    fn test_generate_unique_trx_id_format_and_uniqueness() {
        let conn = setup_test_db();
        let mut seen = HashSet::new();

        for _ in 0..50 {
            let id = generate_unique_trx_id(&conn, "2026-11-30", None).expect("generate id");
            assert!(id.starts_with("TRX-20261130-"), "unexpected id: {}", id);
            assert_eq!(id.len(), 19);
            let suffix = &id[13..];
            assert!(
                suffix.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()),
                "suffix must be uppercase alphanumeric: {}",
                suffix
            );
            assert!(seen.insert(id), "duplicate id generated");
        }
    }

    #[test]
    fn test_upload_data_persists_renamed_file_and_returns_relative_path() {
        let conn = setup_test_db();
        let temp_base = create_temp_test_dir("upload_ok");

        let payload = UploadDataInput {
            transaction_date_ymd: "2026-11-30".to_string(),
            original_filename: "my receipt.JPEG".to_string(),
            file_bytes: b"fake-jpeg-binary-content".to_vec(),
        };

        let result =
            upload_evidence_to_base_dir(&conn, &temp_base, &payload).expect("upload succeeds");

        assert!(result.transaction_id.starts_with("TRX-20261130-"));
        assert_eq!(
            result.evidence_file_path,
            format!("Transactions/evidience_file/{}.jpeg", result.transaction_id)
        );

        let disk_path = temp_base
            .join("Transactions")
            .join("evidience_file")
            .join(format!("{}.jpeg", result.transaction_id));
        assert!(disk_path.exists(), "expected file on disk at {:?}", disk_path);
        assert_eq!(
            std::fs::read(&disk_path).expect("read written file"),
            b"fake-jpeg-binary-content"
        );

        let _ = std::fs::remove_dir_all(&temp_base);
    }

    #[test]
    fn test_upload_data_rejects_empty_bytes_or_invalid_inputs() {
        let conn = setup_test_db();
        let temp_base = create_temp_test_dir("upload_invalid");

        let empty_bytes = UploadDataInput {
            transaction_date_ymd: "2026-11-30".to_string(),
            original_filename: "receipt.png".to_string(),
            file_bytes: vec![],
        };
        assert!(upload_evidence_to_base_dir(&conn, &temp_base, &empty_bytes).is_err());

        let empty_name = UploadDataInput {
            transaction_date_ymd: "2026-11-30".to_string(),
            original_filename: "   ".to_string(),
            file_bytes: vec![1, 2, 3],
        };
        assert!(upload_evidence_to_base_dir(&conn, &temp_base, &empty_name).is_err());

        let bad_date = UploadDataInput {
            transaction_date_ymd: "30-11-2026".to_string(),
            original_filename: "receipt.png".to_string(),
            file_bytes: vec![1, 2, 3],
        };
        assert!(upload_evidence_to_base_dir(&conn, &temp_base, &bad_date).is_err());

        let _ = std::fs::remove_dir_all(&temp_base);
    }

    #[test]
    fn test_resolve_evidence_dir_prefers_env_then_fallback() {
        let fallback = PathBuf::from("C:\\fallback\\app_data");
        let resolved_env = resolve_evidence_dir_with_fallback(
            Some("D:\\Desktop App Project\\App-File\\Pop-Files".to_string()),
            Some(fallback.clone()),
        )
        .expect("resolve env");
        assert_eq!(
            resolved_env,
            PathBuf::from("D:\\Desktop App Project\\App-File\\Pop-Files")
        );

        let resolved_fallback =
            resolve_evidence_dir_with_fallback(Some("   ".to_string()), Some(fallback.clone()))
                .expect("resolve fallback");
        assert_eq!(resolved_fallback, fallback);

        assert!(resolve_evidence_dir_with_fallback(None, None).is_err());
    }

    fn base_tx_input() -> CreateTransactionInput {
        CreateTransactionInput {
            transaction_id: None,
            evidence_file_path: None,
            amount: 160_000,
            original_amount: None,
            currency: "PHP".to_string(),
            sign: -1,
            payor_share: 160_000,
            role_label: "Paid by".to_string(),
            primary_user_id: "user_you".to_string(),
            primary_user_name: "You".to_string(),
            created_by: "user_you".to_string(),
            transaction_type: "Grocery".to_string(),
            transaction_status: "Settled".to_string(),
            store_id: Some("sm".to_string()),
            store_name: Some("SM Supermarket".to_string()),
            remarks: "Weekly groceries".to_string(),
            notes: None,
            items: Some(serde_json::json!([
                { "name": "Rice", "qty": 1, "price": 160_000, "sharedWith": ["You"] }
            ])),
            debt_summary: None,
            partial_payments: None,
            splits: vec![],
            transaction_date_ymd: "2026-11-30".to_string(),
            transaction_date: 1_796_000_000_000,
        }
    }

    #[test]
    fn test_solo_expense_income_investment_and_others_null_store() {
        let mut conn = setup_test_db();

        let solo = create_transaction_in_conn(&mut conn, None, &base_tx_input())
            .expect("create solo expense");
        assert!(solo.transaction.id.starts_with("TRX-20261130-"));
        assert_eq!(solo.transaction.amount, 160_000);
        assert_eq!(solo.transaction.transaction_status, "Settled");
        assert!(solo.transaction.splits.is_empty());

        let mut others_input = base_tx_input();
        others_input.transaction_type = "Others".to_string();
        others_input.store_id = None;
        others_input.store_name = None;
        others_input.remarks = "Parking fee".to_string();
        others_input.transaction_date = 1_796_100_000_000;
        let others = create_transaction_in_conn(&mut conn, None, &others_input)
            .expect("create Others tx");
        assert_eq!(others.transaction.store_id, None);
        assert_eq!(others.transaction.store_name, None);
        assert_eq!(others.transaction.transaction_status, "Settled");

        let mut income_input = base_tx_input();
        income_input.role_label = "Income".to_string();
        income_input.transaction_type = "Income".to_string();
        income_input.sign = 1;
        income_input.amount = 5_000_000;
        income_input.payor_share = 0;
        income_input.transaction_date = 1_796_200_000_000;
        let income = create_transaction_in_conn(&mut conn, None, &income_input)
            .expect("create income tx");
        assert_eq!(income.transaction.transaction_status, "Settled");

        let all = get_transactions_in_conn(&conn, None).expect("get_transactions");
        assert_eq!(all.len(), 3);
        assert_eq!(all[0].id, income.transaction.id);
        assert_eq!(all[1].id, others.transaction.id);
        assert_eq!(all[2].id, solo.transaction.id);
    }

    #[test]
    fn test_split_expense_with_upfront_partials_does_not_create_payment_allocations() {
        let mut conn = setup_test_db();

        let mut input = base_tx_input();
        input.amount = 250_000; // Net after ₱500 upfront partial
        input.original_amount = Some(300_000);
        input.payor_share = 80_000;
        input.partial_payments = Some(serde_json::json!({ "user_miguel": 50_000 }));
        input.debt_summary = Some(serde_json::json!({
            "user_miguel": 60_000,
            "user_yssa": 110_000
        }));
        input.splits = vec![
            SplitInput {
                user_id: "user_miguel".to_string(),
                user_name: "Miguel".to_string(),
                owed_amount: 110_000,
                paid_amount: 50_000,
            },
            SplitInput {
                user_id: "user_yssa".to_string(),
                user_name: "Yssa".to_string(),
                owed_amount: 110_000,
                paid_amount: 0,
            },
        ];

        let res =
            create_transaction_in_conn(&mut conn, None, &input).expect("create split expense");
        assert_eq!(res.transaction.amount, 250_000);
        assert_eq!(res.transaction.original_amount, Some(300_000));
        assert_eq!(res.transaction.transaction_status, "Partial");
        assert_eq!(res.transaction.splits.len(), 2);
        assert_eq!(res.transaction.splits[0].owed_amount, 110_000);
        assert_eq!(res.transaction.splits[0].paid_amount, 50_000);
        assert!(!res.transaction.splits[0].is_paid);
        assert_eq!(res.transaction.splits[1].owed_amount, 110_000);
        assert_eq!(res.transaction.splits[1].paid_amount, 0);
        assert!(!res.transaction.splits[1].is_paid);

        let alloc_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM payment_allocations", [], |r| r.get(0))
            .unwrap();
        assert_eq!(alloc_count, 0);
    }

    #[test]
    fn test_split_expense_fully_covered_upfront_is_settled() {
        let mut conn = setup_test_db();
        let mut input = base_tx_input();
        input.amount = 100_000;
        input.original_amount = Some(200_000);
        input.payor_share = 100_000;
        input.splits = vec![SplitInput {
            user_id: "user_miguel".to_string(),
            user_name: "Miguel".to_string(),
            owed_amount: 100_000,
            paid_amount: 100_000,
        }];

        let res = create_transaction_in_conn(&mut conn, None, &input).expect("create settled split");
        assert_eq!(res.transaction.transaction_status, "Settled");
        assert!(res.transaction.splits[0].is_paid);
    }

    #[test]
    fn test_upload_first_reuses_trx_id_and_cleans_up_orphan_on_db_failure() {
        let mut conn = setup_test_db();
        let temp_base = create_temp_test_dir("upload_create_flow");

        let uploaded = upload_evidence_to_base_dir(
            &conn,
            &temp_base,
            &UploadDataInput {
                transaction_date_ymd: "2026-11-30".to_string(),
                original_filename: "receipt.jpg".to_string(),
                file_bytes: b"receipt-bytes".to_vec(),
            },
        )
        .expect("upload first");

        let mut tx_input = base_tx_input();
        tx_input.transaction_id = Some(uploaded.transaction_id.clone());
        tx_input.evidence_file_path = Some(uploaded.evidence_file_path.clone());

        let created = create_transaction_in_conn(&mut conn, Some(&temp_base), &tx_input)
            .expect("create with pre-generated id");
        assert_eq!(created.transaction.id, uploaded.transaction_id);
        assert_eq!(
            created.transaction.evidence_file_path.as_deref(),
            Some(uploaded.evidence_file_path.as_str())
        );

        // Now upload a second file and trigger a DB failure (duplicate transaction_id) to verify cleanup.
        let uploaded_second = upload_evidence_to_base_dir(
            &conn,
            &temp_base,
            &UploadDataInput {
                transaction_date_ymd: "2026-11-30".to_string(),
                original_filename: "receipt2.jpg".to_string(),
                file_bytes: b"receipt-bytes-2".to_vec(),
            },
        )
        .expect("upload second");

        let orphan_disk_path = temp_base
            .join("Transactions")
            .join("evidience_file")
            .join(format!("{}.jpg", uploaded_second.transaction_id));
        assert!(orphan_disk_path.exists());

        let mut failing_input = base_tx_input();
        // Reuse already-inserted ID so DB insert fails, while pointing to the newly uploaded file.
        failing_input.transaction_id = Some(uploaded.transaction_id.clone());
        failing_input.evidence_file_path = Some(uploaded_second.evidence_file_path.clone());

        assert!(create_transaction_in_conn(&mut conn, Some(&temp_base), &failing_input).is_err());
        assert!(
            !orphan_disk_path.exists(),
            "orphaned evidence file should be removed when create_transaction fails"
        );

        let _ = std::fs::remove_dir_all(&temp_base);
    }

    #[test]
    fn test_payable_fifo_settles_oldest_you_owe_debts_first() {
        let mut conn = setup_test_db();

        let mut debt_old = base_tx_input();
        debt_old.role_label = "You owe".to_string();
        debt_old.transaction_type = "Grocery".to_string();
        debt_old.primary_user_id = "user_yssa".to_string();
        debt_old.primary_user_name = "Yssa".to_string();
        debt_old.amount = 50_000; // ₱500
        debt_old.payor_share = 0;
        debt_old.transaction_date_ymd = "2026-11-01".to_string();
        debt_old.transaction_date = 1_793_491_200_000;
        let old_res = create_transaction_in_conn(&mut conn, None, &debt_old).unwrap();

        let mut debt_new = debt_old.clone();
        debt_new.amount = 80_000; // ₱800
        debt_new.transaction_date_ymd = "2026-11-05".to_string();
        debt_new.transaction_date = 1_793_836_800_000;
        let new_res = create_transaction_in_conn(&mut conn, None, &debt_new).unwrap();

        let mut payment = debt_old.clone();
        payment.transaction_type = "Payment".to_string();
        payment.amount = 100_000; // ₱1,000
        payment.transaction_date_ymd = "2026-11-10".to_string();
        payment.transaction_date = 1_794_268_800_000;
        let pay_res = create_transaction_in_conn(&mut conn, None, &payment).unwrap();

        assert_eq!(pay_res.fifo_summary.allocations_created, 2);
        assert_eq!(pay_res.fifo_summary.total_allocated_minor, 100_000);
        assert_eq!(pay_res.transaction.paid_amount, 100_000);
        assert_eq!(pay_res.transaction.transaction_status, "Settled");
        assert_eq!(pay_res.transaction.allocations_total, 100_000);

        let old_after = get_transaction_by_id(&conn, &old_res.transaction.id).unwrap();
        assert_eq!(old_after.paid_amount, 50_000);
        assert_eq!(old_after.transaction_status, "Settled");

        let new_after = get_transaction_by_id(&conn, &new_res.transaction.id).unwrap();
        assert_eq!(new_after.paid_amount, 50_000);
        assert_eq!(new_after.transaction_status, "Partial");

        let allocs = get_payment_allocations_in_conn(&conn).unwrap();
        assert_eq!(allocs.len(), 2);
        assert_eq!(allocs[0].target_transaction_id, old_res.transaction.id);
        assert_eq!(allocs[0].split_id, None);
        assert_eq!(allocs[0].allocated_amount, 50_000);
        assert_eq!(allocs[1].target_transaction_id, new_res.transaction.id);
        assert_eq!(allocs[1].split_id, None);
        assert_eq!(allocs[1].allocated_amount, 50_000);
    }

    #[test]
    fn test_receivable_fifo_settles_splits_and_direct_debts_in_chronological_order() {
        let mut conn = setup_test_db();

        // Older split bill on Nov 1: Miguel owes 110_000 gross, 50_000 upfront partial => 60_000 remaining
        let mut split_bill = base_tx_input();
        split_bill.amount = 250_000;
        split_bill.original_amount = Some(300_000);
        split_bill.payor_share = 80_000;
        split_bill.transaction_date_ymd = "2026-11-01".to_string();
        split_bill.transaction_date = 1_793_491_200_000;
        split_bill.splits = vec![
            SplitInput {
                user_id: "user_miguel".to_string(),
                user_name: "Miguel".to_string(),
                owed_amount: 110_000,
                paid_amount: 50_000,
            },
            SplitInput {
                user_id: "user_yssa".to_string(),
                user_name: "Yssa".to_string(),
                owed_amount: 110_000,
                paid_amount: 110_000,
            },
        ];
        let split_res = create_transaction_in_conn(&mut conn, None, &split_bill).unwrap();
        assert_eq!(split_res.transaction.transaction_status, "Partial");
        let miguel_split_id = split_res.transaction.splits[0].id.clone();

        // Newer direct 'Owes you' debt on Nov 3: Miguel owes 70_000
        let mut direct_debt = base_tx_input();
        direct_debt.role_label = "Owes you".to_string();
        direct_debt.sign = 1;
        direct_debt.primary_user_id = "user_miguel".to_string();
        direct_debt.primary_user_name = "Miguel".to_string();
        direct_debt.amount = 70_000;
        direct_debt.payor_share = 0;
        direct_debt.transaction_date_ymd = "2026-11-03".to_string();
        direct_debt.transaction_date = 1_793_664_000_000;
        let direct_res = create_transaction_in_conn(&mut conn, None, &direct_debt).unwrap();

        // Miguel pays 90_000 on Nov 8
        let mut payment = direct_debt.clone();
        payment.transaction_type = "Payment".to_string();
        payment.amount = 90_000;
        payment.transaction_date_ymd = "2026-11-08".to_string();
        payment.transaction_date = 1_794_096_000_000;
        let pay_res = create_transaction_in_conn(&mut conn, None, &payment).unwrap();

        assert_eq!(pay_res.fifo_summary.allocations_created, 2);
        assert_eq!(pay_res.fifo_summary.total_allocated_minor, 90_000);
        assert_eq!(pay_res.transaction.transaction_status, "Settled");
        assert_eq!(pay_res.transaction.paid_amount, 90_000);

        let split_after = get_transaction_by_id(&conn, &split_res.transaction.id).unwrap();
        assert_eq!(split_after.transaction_status, "Settled");
        assert_eq!(split_after.splits[0].paid_amount, 110_000);
        assert!(split_after.splits[0].is_paid);

        let direct_after = get_transaction_by_id(&conn, &direct_res.transaction.id).unwrap();
        assert_eq!(direct_after.paid_amount, 30_000);
        assert_eq!(direct_after.transaction_status, "Partial");

        let allocs = get_payment_allocations_in_conn(&conn).unwrap();
        assert_eq!(allocs.len(), 2);
        assert_eq!(allocs[0].target_transaction_id, split_res.transaction.id);
        assert_eq!(allocs[0].split_id.as_deref(), Some(miguel_split_id.as_str()));
        assert_eq!(allocs[0].allocated_amount, 60_000);
        assert_eq!(allocs[1].target_transaction_id, direct_res.transaction.id);
        assert_eq!(allocs[1].split_id, None);
        assert_eq!(allocs[1].allocated_amount, 30_000);
    }

    #[test]
    fn test_overpayment_carry_forward_auto_applies_to_future_direct_and_split_debts() {
        let mut conn = setup_test_db();

        // Miguel owes ₱1,000
        let mut debt1 = base_tx_input();
        debt1.role_label = "Owes you".to_string();
        debt1.sign = 1;
        debt1.primary_user_id = "user_miguel".to_string();
        debt1.primary_user_name = "Miguel".to_string();
        debt1.amount = 100_000;
        debt1.payor_share = 0;
        debt1.transaction_date_ymd = "2026-11-01".to_string();
        debt1.transaction_date = 1_793_491_200_000;
        let d1 = create_transaction_in_conn(&mut conn, None, &debt1).unwrap();

        // Miguel overpays ₱1,500 => settles ₱1,000 and leaves ₱500 carry-forward credit
        let mut pay = debt1.clone();
        pay.transaction_type = "Payment".to_string();
        pay.amount = 150_000;
        pay.transaction_date_ymd = "2026-11-02".to_string();
        pay.transaction_date = 1_793_577_600_000;
        let p_res = create_transaction_in_conn(&mut conn, None, &pay).unwrap();

        assert_eq!(p_res.transaction.paid_amount, 100_000);
        assert_eq!(p_res.transaction.transaction_status, "Partial");
        assert_eq!(
            get_transaction_by_id(&conn, &d1.transaction.id)
                .unwrap()
                .transaction_status,
            "Settled"
        );

        // New ₱300 split bill for Miguel consumes ₱300 of the ₱500 credit (leaving ₱200)
        let mut split_bill = base_tx_input();
        split_bill.amount = 60_000;
        split_bill.payor_share = 30_000;
        split_bill.transaction_date_ymd = "2026-11-05".to_string();
        split_bill.transaction_date = 1_793_836_800_000;
        split_bill.splits = vec![SplitInput {
            user_id: "user_miguel".to_string(),
            user_name: "Miguel".to_string(),
            owed_amount: 30_000,
            paid_amount: 0,
        }];
        let s_res = create_transaction_in_conn(&mut conn, None, &split_bill).unwrap();
        assert_eq!(s_res.fifo_summary.allocations_created, 1);
        assert_eq!(s_res.fifo_summary.total_allocated_minor, 30_000);
        assert_eq!(s_res.transaction.transaction_status, "Settled");
        assert!(s_res.transaction.splits[0].is_paid);

        // New ₱800 direct debt for Miguel consumes remaining ₱200 credit
        let mut debt2 = debt1.clone();
        debt2.amount = 80_000;
        debt2.transaction_date_ymd = "2026-11-06".to_string();
        debt2.transaction_date = 1_793_923_200_000;
        let d2 = create_transaction_in_conn(&mut conn, None, &debt2).unwrap();

        assert_eq!(d2.fifo_summary.allocations_created, 1);
        assert_eq!(d2.fifo_summary.total_allocated_minor, 20_000);
        assert_eq!(d2.transaction.paid_amount, 20_000);
        assert_eq!(d2.transaction.transaction_status, "Partial");

        let p_after = get_transaction_by_id(&conn, &p_res.transaction.id).unwrap();
        assert_eq!(p_after.paid_amount, 150_000);
        assert_eq!(p_after.transaction_status, "Settled");
    }

    #[test]
    fn test_currency_mismatch_isolation_and_manual_fifo_idempotency() {
        let mut conn = setup_test_db();

        // PHP debt for Miguel
        let mut php_debt = base_tx_input();
        php_debt.role_label = "Owes you".to_string();
        php_debt.sign = 1;
        php_debt.currency = "PHP".to_string();
        php_debt.primary_user_id = "user_miguel".to_string();
        php_debt.primary_user_name = "Miguel".to_string();
        php_debt.amount = 100_000;
        php_debt.payor_share = 0;
        let debt_res = create_transaction_in_conn(&mut conn, None, &php_debt).unwrap();

        // USD Payment for Miguel must NOT settle PHP debt
        let mut usd_payment = php_debt.clone();
        usd_payment.currency = "USD".to_string();
        usd_payment.transaction_type = "Payment".to_string();
        usd_payment.amount = 50_000;
        let pay_res = create_transaction_in_conn(&mut conn, None, &usd_payment).unwrap();

        assert_eq!(pay_res.fifo_summary.allocations_created, 0);
        assert_eq!(pay_res.transaction.paid_amount, 0);
        assert_eq!(pay_res.transaction.transaction_status, "Partial");
        assert_eq!(
            get_transaction_by_id(&conn, &debt_res.transaction.id)
                .unwrap()
                .transaction_status,
            "Unpaid"
        );

        // Manual FIFO run should be idempotent (0 allocations because currencies do not match)
        let manual = run_fifo_settlement_in_conn(&mut conn, None, None).unwrap();
        assert_eq!(manual.allocations_created, 0);
        assert_eq!(manual.total_allocated_minor, 0);
    }

    #[test]
    fn test_json_validity_check_constraint_enforced() {
        let conn = setup_test_db();
        let res = conn.execute(
            "INSERT INTO transactions (
                id, amount, currency, sign, payor_share, role_label,
                primary_user_id, primary_user_name, created_by, transaction_type,
                transaction_status, remarks, items, transaction_date, created_at, updated_at
            ) VALUES (
                'TRX-20261130-BADJSN', 1000, 'PHP', -1, 1000, 'Paid by',
                'user_you', 'You', 'user_you', 'Grocery',
                'Settled', 'Bad JSON test', '{invalid json', 1796000000000, 1796000000000, 1796000000000
            )",
            [],
        );
        assert!(res.is_err(), "SQLite CHECK (json_valid(items)) should reject invalid JSON");
    }

    #[test]
    fn test_resolve_evidence_file_for_transaction() {
        let mut conn = setup_test_db();
        let primary_dir = create_temp_test_dir("open_primary");
        let fallback_dir = create_temp_test_dir("open_fallback");

        let uploaded = upload_evidence_to_base_dir(
            &conn,
            &primary_dir,
            &UploadDataInput {
                transaction_date_ymd: "2026-12-03".to_string(),
                original_filename: "receipt.pdf".to_string(),
                file_bytes: b"%PDF-1.4 test".to_vec(),
            },
        )
        .expect("upload evidence");

        let mut input = base_tx_input();
        input.transaction_id = Some(uploaded.transaction_id.clone());
        input.evidence_file_path = Some(uploaded.evidence_file_path.clone());
        create_transaction_in_conn(&mut conn, Some(&primary_dir), &input)
            .expect("create transaction");

        let resolved = resolve_evidence_file_for_transaction(
            &conn,
            Some(&primary_dir),
            Some(&fallback_dir),
            &uploaded.transaction_id,
        )
        .expect("should resolve uploaded evidence file");
        assert!(resolved.ends_with(format!("{}.pdf", uploaded.transaction_id)));

        // Missing transaction returns error
        let missing = resolve_evidence_file_for_transaction(
            &conn,
            Some(&primary_dir),
            Some(&fallback_dir),
            "TRX-DOES-NOT-EXIST",
        );
        assert!(missing.is_err());

        let _ = std::fs::remove_dir_all(&primary_dir);
        let _ = std::fs::remove_dir_all(&fallback_dir);
    }

    #[test]
    fn test_delete_multiple_transactions_with_and_without_evidence() {
        let mut conn = setup_test_db();
        let primary_dir = create_temp_test_dir("delete_multi_primary");
        let fallback_dir = create_temp_test_dir("delete_multi_fallback");

        // Tx 1: with evidence file and splits
        let up1 = upload_evidence_to_base_dir(
            &conn,
            &primary_dir,
            &UploadDataInput {
                transaction_date_ymd: "2026-12-01".to_string(),
                original_filename: "receipt1.jpg".to_string(),
                file_bytes: b"receipt-one-bytes".to_vec(),
            },
        )
        .expect("upload 1");
        let mut tx1 = base_tx_input();
        tx1.transaction_id = Some(up1.transaction_id.clone());
        tx1.evidence_file_path = Some(up1.evidence_file_path.clone());
        tx1.splits = vec![SplitInput {
            user_id: "user_miguel".to_string(),
            user_name: "Miguel".to_string(),
            owed_amount: 50_000,
            paid_amount: 0,
        }];
        let res1 = create_transaction_in_conn(&mut conn, Some(&primary_dir), &tx1).unwrap();

        // Tx 2: without evidence file
        let tx2 = base_tx_input();
        let res2 = create_transaction_in_conn(&mut conn, Some(&primary_dir), &tx2).unwrap();

        // Tx 3: survivor with its own evidence file (must remain untouched)
        let up3 = upload_evidence_to_base_dir(
            &conn,
            &primary_dir,
            &UploadDataInput {
                transaction_date_ymd: "2026-12-02".to_string(),
                original_filename: "keep.png".to_string(),
                file_bytes: b"keep-me".to_vec(),
            },
        )
        .expect("upload 3");
        let mut tx3 = base_tx_input();
        tx3.transaction_id = Some(up3.transaction_id.clone());
        tx3.evidence_file_path = Some(up3.evidence_file_path.clone());
        let res3 = create_transaction_in_conn(&mut conn, Some(&primary_dir), &tx3).unwrap();

        let file1 = primary_dir.join(&up1.evidence_file_path);
        let file3 = primary_dir.join(&up3.evidence_file_path);
        assert!(file1.exists());
        assert!(file3.exists());

        let del = delete_transactions_in_conn(
            &mut conn,
            Some(&primary_dir),
            Some(&fallback_dir),
            &[
                res1.transaction.id.clone(),
                res2.transaction.id.clone(),
                res1.transaction.id.clone(), // duplicate should be deduplicated
            ],
        )
        .expect("delete succeeds");

        assert_eq!(del.deleted_count, 2);
        assert_eq!(del.evidence_files_deleted, 1);
        assert!(!file1.exists(), "evidence file for deleted tx1 must be removed");
        assert!(file3.exists(), "evidence file for surviving tx3 must remain");

        let remaining = get_transactions_in_conn(&conn, None).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id, res3.transaction.id);

        // Cascaded splits for tx1 should be gone
        let split_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM transaction_splits", [], |r| r.get(0))
            .unwrap();
        assert_eq!(split_count, 0);

        // Empty list returns error
        assert!(delete_transactions_in_conn(&mut conn, Some(&primary_dir), None, &[]).is_err());

        let _ = std::fs::remove_dir_all(&primary_dir);
        let _ = std::fs::remove_dir_all(&fallback_dir);
    }

    #[test]
    fn test_delete_reverses_fifo_allocations_on_surviving_rows() {
        let mut conn = setup_test_db();

        // Create a split debt where Miguel owes 1000.00
        let mut split_tx = base_tx_input();
        split_tx.role_label = "Paid by".to_string();
        split_tx.amount = 200_000;
        split_tx.payor_share = 100_000;
        split_tx.splits = vec![SplitInput {
            user_id: "user_miguel".to_string(),
            user_name: "Miguel".to_string(),
            owed_amount: 100_000,
            paid_amount: 0,
        }];
        let split_res = create_transaction_in_conn(&mut conn, None, &split_tx).unwrap();
        assert_eq!(split_res.transaction.transaction_status, "Unpaid");

        // Miguel pays 1000.00 -> settles the split via FIFO
        let mut payment = base_tx_input();
        payment.role_label = "Owes you".to_string();
        payment.transaction_type = "Payment".to_string();
        payment.sign = 1;
        payment.primary_user_id = "user_miguel".to_string();
        payment.primary_user_name = "Miguel".to_string();
        payment.amount = 100_000;
        payment.payor_share = 0;
        let pay_res = create_transaction_in_conn(&mut conn, None, &payment).unwrap();
        assert_eq!(pay_res.fifo_summary.allocations_created, 1);

        let split_after_pay = get_transaction_by_id(&conn, &split_res.transaction.id).unwrap();
        assert_eq!(split_after_pay.transaction_status, "Settled");
        assert!(split_after_pay.splits[0].is_paid);

        // Deleting the payment must revert the surviving split back to Unpaid
        delete_transactions_in_conn(&mut conn, None, None, &[pay_res.transaction.id.clone()])
            .expect("delete payment");

        let split_after_del = get_transaction_by_id(&conn, &split_res.transaction.id).unwrap();
        assert_eq!(split_after_del.transaction_status, "Unpaid");
        assert_eq!(split_after_del.splits[0].paid_amount, 0);
        assert!(!split_after_del.splits[0].is_paid);
        assert!(get_payment_allocations_in_conn(&conn).unwrap().is_empty());

        // Now recreate the payment and delete the split debt instead:
        // surviving payment should recover its unspent credit (paid_amount = 0, status = Partial)
        let pay2_res = create_transaction_in_conn(&mut conn, None, &payment).unwrap();
        assert_eq!(pay2_res.transaction.paid_amount, 100_000);
        assert_eq!(pay2_res.transaction.transaction_status, "Settled");

        delete_transactions_in_conn(&mut conn, None, None, &[split_res.transaction.id.clone()])
            .expect("delete split debt");

        let pay2_after = get_transaction_by_id(&conn, &pay2_res.transaction.id).unwrap();
        assert_eq!(pay2_after.paid_amount, 0);
        assert_eq!(pay2_after.transaction_status, "Partial");
        assert!(get_payment_allocations_in_conn(&conn).unwrap().is_empty());
    }

    #[test]
    fn test_dashboard_summary_aggregates_income_debts_and_user_balances() {
        let mut conn = setup_test_db();

        // Seed role + users
        conn.execute(
            "INSERT INTO roles (id, key_name, name, role_access) VALUES ('dXNlcg', 'user', 'User', '[]')",
            [],
        )
        .unwrap();
        for (id, uname, dname) in [
            ("user_you", "you", "Alex"),
            ("user_miguel", "miguel", "Miguel"),
            ("user_yssa", "yssa", "Yssa"),
            ("user_joan", "joan", "Joan"),
        ] {
            conn.execute(
                "INSERT INTO users (id, username, display_name, role_id, is_active, created_at_readable)
                 VALUES (?1, ?2, ?3, 'dXNlcg', 1, '2026-12-01')",
                params![id, uname, dname],
            )
            .unwrap();
        }

        // 1. Income for Alex: 50,000.00
        let mut income = base_tx_input();
        income.role_label = "Income".to_string();
        income.transaction_type = "Income".to_string();
        income.sign = 1;
        income.primary_user_id = "user_you".to_string();
        income.primary_user_name = "You".to_string();
        income.created_by = "user_you".to_string();
        income.amount = 5_000_000;
        create_transaction_in_conn(&mut conn, None, &income).unwrap();

        // 2. Investment for Alex: 10,000.00
        let mut invest = base_tx_input();
        invest.role_label = "Investment".to_string();
        invest.transaction_type = "Investment".to_string();
        invest.sign = -1;
        invest.primary_user_id = "user_you".to_string();
        invest.primary_user_name = "You".to_string();
        invest.created_by = "user_you".to_string();
        invest.amount = 1_000_000;
        create_transaction_in_conn(&mut conn, None, &invest).unwrap();

        // 3. Alex paid 3,000.00 split: payor_share = 1,000.00, Miguel owes 1,000.00, Yssa owes 1,000.00
        let mut split_tx = base_tx_input();
        split_tx.role_label = "Paid by".to_string();
        split_tx.transaction_type = "Grocery".to_string();
        split_tx.primary_user_id = "user_you".to_string();
        split_tx.primary_user_name = "You".to_string();
        split_tx.created_by = "user_you".to_string();
        split_tx.amount = 300_000;
        split_tx.payor_share = 100_000;
        split_tx.splits = vec![
            SplitInput {
                user_id: "user_miguel".to_string(),
                user_name: "Miguel".to_string(),
                owed_amount: 100_000,
                paid_amount: 25_000, // already partially paid 250.00 -> 750.00 remaining
            },
            SplitInput {
                user_id: "user_yssa".to_string(),
                user_name: "Yssa".to_string(),
                owed_amount: 100_000,
                paid_amount: 0,
            },
        ];
        create_transaction_in_conn(&mut conn, None, &split_tx).unwrap();

        // 4. Direct "You owe": Alex owes Miguel 400.00
        let mut owe_miguel = base_tx_input();
        owe_miguel.role_label = "You owe".to_string();
        owe_miguel.transaction_type = "Food & Drinks".to_string();
        owe_miguel.primary_user_id = "user_miguel".to_string();
        owe_miguel.primary_user_name = "Miguel".to_string();
        owe_miguel.created_by = "user_you".to_string();
        owe_miguel.amount = 40_000;
        create_transaction_in_conn(&mut conn, None, &owe_miguel).unwrap();

        // 5. Personal non-split expense by Alex: 500.00
        let mut personal = base_tx_input();
        personal.role_label = "Paid by".to_string();
        personal.transaction_type = "Transportation".to_string();
        personal.primary_user_id = "user_you".to_string();
        personal.primary_user_name = "You".to_string();
        personal.created_by = "user_you".to_string();
        personal.amount = 50_000;
        create_transaction_in_conn(&mut conn, None, &personal).unwrap();

        // 6. Yssa makes a partial payment of 300.00 -> FIFO reduces Yssa's split from 1,000 to 700
        let mut yssa_pay = base_tx_input();
        yssa_pay.role_label = "Owes you".to_string();
        yssa_pay.transaction_type = "Payment".to_string();
        yssa_pay.sign = 1;
        yssa_pay.primary_user_id = "user_yssa".to_string();
        yssa_pay.primary_user_name = "Yssa".to_string();
        yssa_pay.created_by = "user_you".to_string();
        yssa_pay.amount = 30_000;
        create_transaction_in_conn(&mut conn, None, &yssa_pay).unwrap();

        // Check summary for Alex (user_you)
        let alex_summary =
            get_transaction_dashboard_summary_in_conn(&conn, "user_you", Some("PHP")).unwrap();

        assert_eq!(alex_summary.currency, "PHP");
        assert_eq!(alex_summary.total_income, 5_000_000);
        assert_eq!(alex_summary.total_investment, 1_000_000);
        assert_eq!(alex_summary.total_expenses, 150_000); // 100k payor_share + 50k personal
        assert_eq!(alex_summary.total_payments_received, 30_000);
        assert_eq!(alex_summary.total_owed_to_you, 145_000); // Miguel 75k + Yssa 70k
        assert_eq!(alex_summary.total_you_owe, 40_000); // Alex owes Miguel 40k
        assert_eq!(alex_summary.net_debt_position, 105_000);
        assert_eq!(alex_summary.debtors_count, 2);
        assert_eq!(alex_summary.creditors_count, 1);
        assert_eq!(alex_summary.user_summaries.len(), 3); // Miguel, Yssa, Joan (zero balance)

        // Sorted by activity desc: Miguel (75k+40k=115k), Yssa (70k), Joan (0)
        assert_eq!(alex_summary.user_summaries[0].user_id, "user_miguel");
        assert_eq!(alex_summary.user_summaries[0].owes_you, 75_000);
        assert_eq!(alex_summary.user_summaries[0].you_owe, 40_000);
        assert_eq!(alex_summary.user_summaries[0].net_balance, 35_000);

        assert_eq!(alex_summary.user_summaries[1].user_id, "user_yssa");
        assert_eq!(alex_summary.user_summaries[1].owes_you, 70_000);
        assert_eq!(alex_summary.user_summaries[1].you_owe, 0);

        assert_eq!(alex_summary.user_summaries[2].user_id, "user_joan");
        assert_eq!(alex_summary.user_summaries[2].owes_you, 0);
        assert_eq!(alex_summary.user_summaries[2].you_owe, 0);

        // Perspective check: switch to Miguel -> Alex owes Miguel 40k, Miguel owes Alex 75k
        let miguel_summary =
            get_transaction_dashboard_summary_in_conn(&conn, "user_miguel", Some("PHP")).unwrap();
        assert_eq!(miguel_summary.total_owed_to_you, 40_000);
        assert_eq!(miguel_summary.total_you_owe, 75_000);
        assert_eq!(miguel_summary.net_debt_position, -35_000);
        let alex_row = miguel_summary
            .user_summaries
            .iter()
            .find(|u| u.user_id == "user_you")
            .unwrap();
        assert_eq!(alex_row.owes_you, 40_000);
        assert_eq!(alex_row.you_owe, 75_000);
    }

    #[test]
    fn test_get_transactions_filters_by_active_user_across_tables() {
        let mut conn = setup_test_db();

        // 1. Personal expense by Bob (Alice has NO concern)
        let mut bob_personal = base_tx_input();
        bob_personal.role_label = "Paid by".to_string();
        bob_personal.transaction_type = "Grocery".to_string();
        bob_personal.primary_user_id = "user_bob".to_string();
        bob_personal.primary_user_name = "Bob".to_string();
        bob_personal.created_by = "user_bob".to_string();
        bob_personal.amount = 10_000;
        let bob_personal_res = create_transaction_in_conn(&mut conn, None, &bob_personal).unwrap();

        // 2. Split paid by Bob involving Charlie only (Alice has NO concern)
        let mut bob_charlie_split = base_tx_input();
        bob_charlie_split.role_label = "Paid by".to_string();
        bob_charlie_split.transaction_type = "Food & Drinks".to_string();
        bob_charlie_split.primary_user_id = "user_bob".to_string();
        bob_charlie_split.primary_user_name = "Bob".to_string();
        bob_charlie_split.created_by = "user_bob".to_string();
        bob_charlie_split.amount = 20_000;
        bob_charlie_split.payor_share = 10_000;
        bob_charlie_split.splits = vec![SplitInput {
            user_id: "user_charlie".to_string(),
            user_name: "Charlie".to_string(),
            owed_amount: 10_000,
            paid_amount: 0,
        }];
        let bob_charlie_split_res =
            create_transaction_in_conn(&mut conn, None, &bob_charlie_split).unwrap();

        // 3. Payment from Charlie to Bob allocating to Bob-Charlie split (Alice has NO concern)
        let mut charlie_pay = base_tx_input();
        charlie_pay.role_label = "Owes you".to_string();
        charlie_pay.transaction_type = "Payment".to_string();
        charlie_pay.sign = 1;
        charlie_pay.primary_user_id = "user_charlie".to_string();
        charlie_pay.primary_user_name = "Charlie".to_string();
        charlie_pay.created_by = "user_bob".to_string();
        charlie_pay.amount = 5_000;
        let charlie_pay_res = create_transaction_in_conn(&mut conn, None, &charlie_pay).unwrap();

        // 4. Split paid by Bob involving Alice in transaction_splits (Alice IS concerned)
        let mut bob_alice_split = base_tx_input();
        bob_alice_split.role_label = "Paid by".to_string();
        bob_alice_split.transaction_type = "Grocery".to_string();
        bob_alice_split.primary_user_id = "user_bob".to_string();
        bob_alice_split.primary_user_name = "Bob".to_string();
        bob_alice_split.created_by = "user_bob".to_string();
        bob_alice_split.amount = 30_000;
        bob_alice_split.payor_share = 15_000;
        bob_alice_split.splits = vec![SplitInput {
            user_id: "user_alice".to_string(),
            user_name: "Alice".to_string(),
            owed_amount: 15_000,
            paid_amount: 0,
        }];
        let bob_alice_split_res =
            create_transaction_in_conn(&mut conn, None, &bob_alice_split).unwrap();

        // 5. Direct debt created by Alice for Charlie (Alice IS concerned via created_by)
        let mut alice_created_debt = base_tx_input();
        alice_created_debt.role_label = "Owes you".to_string();
        alice_created_debt.transaction_type = "Food & Drinks".to_string();
        alice_created_debt.primary_user_id = "user_charlie".to_string();
        alice_created_debt.primary_user_name = "Charlie".to_string();
        alice_created_debt.created_by = "user_alice".to_string();
        alice_created_debt.amount = 8_000;
        let alice_created_res =
            create_transaction_in_conn(&mut conn, None, &alice_created_debt).unwrap();

        // 6. Third-party payment allocated via payment_allocations to Alice's split
        let mut third_party_pay = base_tx_input();
        third_party_pay.role_label = "Owes you".to_string();
        third_party_pay.transaction_type = "Payment".to_string();
        third_party_pay.sign = 1;
        third_party_pay.primary_user_id = "user_dave".to_string();
        third_party_pay.primary_user_name = "Dave".to_string();
        third_party_pay.created_by = "user_bob".to_string();
        third_party_pay.amount = 4_000;
        let third_party_pay_res =
            create_transaction_in_conn(&mut conn, None, &third_party_pay).unwrap();

        let alice_split_id = bob_alice_split_res.transaction.splits[0].id.clone();
        conn.execute(
            "INSERT INTO payment_allocations (id, payment_transaction_id, target_transaction_id, split_id, allocated_amount, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                "alloc_test_alice_split",
                third_party_pay_res.transaction.id,
                bob_alice_split_res.transaction.id,
                alice_split_id,
                4_000_i64,
                1_700_000_000_i64
            ],
        )
        .unwrap();

        // Alice should ONLY see: bob_alice_split (via transaction_splits),
        // alice_created_debt (via created_by), and third_party_pay (via payment_allocations).
        let alice_txs = get_transactions_in_conn(&conn, Some("user_alice")).unwrap();
        let alice_ids: HashSet<String> = alice_txs.iter().map(|t| t.id.clone()).collect();

        assert_eq!(alice_txs.len(), 3);
        assert!(alice_ids.contains(&bob_alice_split_res.transaction.id));
        assert!(alice_ids.contains(&alice_created_res.transaction.id));
        assert!(alice_ids.contains(&third_party_pay_res.transaction.id));
        assert!(!alice_ids.contains(&bob_personal_res.transaction.id));
        assert!(!alice_ids.contains(&bob_charlie_split_res.transaction.id));
        assert!(!alice_ids.contains(&charlie_pay_res.transaction.id));

        // Verify splits & allocation totals are populated accurately for Alice's matched records
        let matched_split_tx = alice_txs
            .iter()
            .find(|t| t.id == bob_alice_split_res.transaction.id)
            .unwrap();
        assert_eq!(matched_split_tx.splits.len(), 1);
        assert_eq!(matched_split_tx.splits[0].user_id, "user_alice");
        assert_eq!(matched_split_tx.allocations_total, 4_000);

        let matched_pay_tx = alice_txs
            .iter()
            .find(|t| t.id == third_party_pay_res.transaction.id)
            .unwrap();
        assert_eq!(matched_pay_tx.allocations_total, 4_000);

        // Unrelated user Eve should get 0 transactions
        let eve_txs = get_transactions_in_conn(&conn, Some("user_eve")).unwrap();
        assert!(eve_txs.is_empty());

        // Empty active_user_id should safely return 0 transactions
        let empty_txs = get_transactions_in_conn(&conn, Some("   ")).unwrap();
        assert!(empty_txs.is_empty());

        // None (unfiltered) returns all 6 transactions
        let all_txs = get_transactions_in_conn(&conn, None).unwrap();
        assert_eq!(all_txs.len(), 6);
    }
}
