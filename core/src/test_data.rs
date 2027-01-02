// Test data: create test accounts and people so there is something to look at.

use matetally_core::db;

// Create the test accounts and test people, then print them.
pub fn seed() {
    // accounts.db: one row per account. Short ids here; real ids will be UUIDv7.
    let accounts = db::create_accounts_database();
    db::account::add_account(&accounts, "a0001", "alice@example.com");
    db::account::add_account(&accounts, "a0002", "bob@example.com");

    // a0001 is the admin; a0001 was active just now, a0002 was never seen.
    db::account::set_admin(&accounts, "a0001", true);
    db::account::update_last_seen(&accounts, "a0001");

    // add_account creates each account's data database: core/data/<account id>.db.
    // Open a0001's one for the demo below.
    let conn = db::create_data_database("a0001");

    // Create
    db::person::add_person(&conn, "0001", "Alice");
    db::person::add_person(&conn, "0002", "Bob");

    // Update
    db::person::update_person_name(&conn, "0002", "Bobby");
    db::person::update_person_nickname(&conn, "0001", "Ali");
    db::person::update_person_notes(&conn, "0001", "Met at work.\nLikes coffee.");

    // Remove (one row)
    db::person::delete_person(&conn, "0002");

    // Read
    println!("accounts in accounts.db:");
    for (id, email) in db::account::list_accounts(&accounts) {
        println!("  {id}  {email}");
    }

    println!(
        "admin: a0001 {}  a0002 {}",
        db::account::is_admin(&accounts, "a0001"),
        db::account::is_admin(&accounts, "a0002")
    );
    println!(
        "online now: a0001 {}  a0002 {}",
        db::account::is_online(&accounts, "a0001"),
        db::account::is_online(&accounts, "a0002")
    );

    println!("people in a0001.db:");
    for (id, name) in db::person::list_people(&conn) {
        println!("  {id}  {name}");
    }

    println!("person 0001 details:");
    if let Some(person) = db::person::get_person(&conn, "0001") {
        println!("  name: {}", person.name);
        println!("  nickname: {}", person.nickname.unwrap_or_default());
        println!("  notes: {}", person.notes.unwrap_or_default());
    }
}
