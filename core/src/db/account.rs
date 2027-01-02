// account table: add, delete, list accounts and track when they were last seen.
// One account = one row here + one data database file: core/data/<account id>.db.

use rusqlite::{params, Connection};

use super::{create_data_database, remove_data_database};

// Add an account and create its data database. If the id already exists, nothing changes.
pub fn add_account(conn: &Connection, id: &str, email: &str) {
    conn.execute(
        "INSERT OR IGNORE INTO account (id, email, created_at, updated_at)
         VALUES (?1, ?2,
                 strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
                 strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))",
        params![id, email],
    )
    .expect("cannot insert account");

    // Every account has its own data database: core/data/<account id>.db.
    create_data_database(id);
}

// Delete an account and its data database file.
pub fn delete_account(conn: &Connection, id: &str) {
    conn.execute("DELETE FROM account WHERE id = ?1", params![id])
        .expect("cannot delete account");
    remove_data_database(id);
}

// Return all accounts as (id, email).
pub fn list_accounts(conn: &Connection) -> Vec<(String, String)> {
    let mut stmt = conn
        .prepare("SELECT id, email FROM account ORDER BY email")
        .expect("cannot prepare account select");
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .expect("cannot query accounts");
    rows.map(|row| row.expect("cannot read account row")).collect()
}

// Mark an account as seen now.
pub fn update_last_seen(conn: &Connection, id: &str) {
    conn.execute(
        "UPDATE account
         SET last_seen_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
         WHERE id = ?1",
        params![id],
    )
    .expect("cannot update last seen");
}

// Return true if the account was seen in the last 5 minutes.
pub fn is_online(conn: &Connection, id: &str) -> bool {
    let online: i64 = conn
        .query_row(
            "SELECT COALESCE(last_seen_at >= strftime('%Y-%m-%dT%H:%M:%SZ', 'now', '-5 minutes'), 0)
             FROM account
             WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .unwrap_or(0);
    online == 1
}

// Return true if the account is an admin.
pub fn is_admin(conn: &Connection, id: &str) -> bool {
    conn.query_row(
        "SELECT is_admin FROM account WHERE id = ?1",
        params![id],
        |row| row.get::<_, bool>(0),
    )
    .unwrap_or(false)
}

// Give or remove admin rights.
pub fn set_admin(conn: &Connection, id: &str, is_admin: bool) {
    conn.execute(
        "UPDATE account
         SET is_admin = ?2, updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
         WHERE id = ?1",
        params![id, is_admin],
    )
    .expect("cannot update admin");
}
