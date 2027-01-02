// Database control: paths, open, create and remove SQLite database files.
// accounts.db lists all accounts. Each account has its own data database file.

use std::path::{Path, PathBuf};

use rusqlite::Connection;

pub mod account;
pub mod person;

// Schema of the accounts database.
const ACCOUNT_SCHEMA: &str = include_str!("db/schema/account.sql");

// Schema of each account's data database.
const DATA_SCHEMA: &str = include_str!("db/schema/person.sql");

// Folder that holds all database files: core/data.
pub fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

// Path of the accounts database: core/data/accounts.db.
pub fn accounts_database_path() -> PathBuf {
    data_dir().join("accounts.db")
}

// Path of one account's data database: core/data/<account id>.db.
pub fn data_database_path(account_id: &str) -> PathBuf {
    data_dir().join(format!("{account_id}.db"))
}

// Open a database file and enable foreign keys.
pub fn open(path: &Path) -> Connection {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("cannot create data folder");
    }
    let conn = Connection::open(path).expect("cannot open database");
    conn.execute_batch("PRAGMA foreign_keys = ON;")
        .expect("cannot enable foreign keys");
    conn
}

// Create the accounts database and its tables, then return the connection.
pub fn create_accounts_database() -> Connection {
    let conn = open(&accounts_database_path());
    conn.execute_batch(ACCOUNT_SCHEMA)
        .expect("cannot create account tables");
    conn
}

// Create one account's data database and its tables, then return the connection.
pub fn create_data_database(account_id: &str) -> Connection {
    let conn = open(&data_database_path(account_id));
    conn.execute_batch(DATA_SCHEMA)
        .expect("cannot create data tables");
    conn
}

// Delete the accounts database file.
pub fn remove_accounts_database() {
    let path = accounts_database_path();
    if path.exists() {
        std::fs::remove_file(path).expect("cannot remove accounts.db");
    }
}

// Delete one account's data database file.
pub fn remove_data_database(account_id: &str) {
    let path = data_database_path(account_id);
    if path.exists() {
        std::fs::remove_file(path).expect("cannot remove data database");
    }
}
