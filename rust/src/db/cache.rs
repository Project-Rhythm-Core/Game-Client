use godot::global::godot_print;
use rusqlite::Connection;

pub fn update_folder_cache(conn: &Connection, folder: &str, hash: &str, mtime: i64) {
    let result = conn.execute(
        "INSERT INTO song_folders (folder, hash, last_modified)
            VALUES (?1, ?2, ?3)
            ON CONFLICT(folder) DO UPDATE SET hash = ?2, last_modified = ?3",
        rusqlite::params![folder, hash, mtime]
    );

    if let Err(e) = result {
        godot_print!("Error updating song_folders: {:?}", e);
    }
}