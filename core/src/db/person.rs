// Person table: add, read, update, delete and list people.

use rusqlite::{params, Connection};

// One person's details.
pub struct Person {
    pub id: String,
    pub name: String,
    pub nickname: Option<String>,
    pub notes: Option<String>,
}

// Add a person. If the id already exists, nothing changes.
pub fn add_person(conn: &Connection, id: &str, name: &str) {
    conn.execute(
        "INSERT OR IGNORE INTO person (id, name, created_at, updated_at)
         VALUES (?1, ?2,
                 strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
                 strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))",
        params![id, name],
    )
    .expect("cannot insert person");
}

// Return one person's details, or None if the id is not found.
pub fn get_person(conn: &Connection, id: &str) -> Option<Person> {
    conn.query_row(
        "SELECT id, name, nickname, notes FROM person WHERE id = ?1",
        params![id],
        |row| {
            Ok(Person {
                id: row.get(0)?,
                name: row.get(1)?,
                nickname: row.get(2)?,
                notes: row.get(3)?,
            })
        },
    )
    .ok()
}

// Change a person's name.
pub fn update_person_name(conn: &Connection, id: &str, new_name: &str) {
    conn.execute(
        "UPDATE person
         SET name = ?2, updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
         WHERE id = ?1",
        params![id, new_name],
    )
    .expect("cannot update person");
}

// Change a person's nickname.
pub fn update_person_nickname(conn: &Connection, id: &str, nickname: &str) {
    conn.execute(
        "UPDATE person
         SET nickname = ?2, updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
         WHERE id = ?1",
        params![id, nickname],
    )
    .expect("cannot update person");
}

// Change a person's notes.
pub fn update_person_notes(conn: &Connection, id: &str, notes: &str) {
    conn.execute(
        "UPDATE person
         SET notes = ?2, updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
         WHERE id = ?1",
        params![id, notes],
    )
    .expect("cannot update person");
}

// Delete a person.
pub fn delete_person(conn: &Connection, id: &str) {
    conn.execute("DELETE FROM person WHERE id = ?1", params![id])
        .expect("cannot delete person");
}

// Return all people as (id, name).
pub fn list_people(conn: &Connection) -> Vec<(String, String)> {
    let mut stmt = conn
        .prepare("SELECT id, name FROM person ORDER BY name")
        .expect("cannot prepare people select");
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .expect("cannot query people");
    rows.map(|row| row.expect("cannot read person row")).collect()
}
