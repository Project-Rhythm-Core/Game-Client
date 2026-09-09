use godot::global::godot_print;
use rusqlite::Connection;

pub fn update_folder_cache(conn: &Connection, folder: &str, hash: String) {
    let result = conn.execute(
        "INSERT INTO song_folders (folder, hash, last_modified)
            VALUES (?1, ?2, ?3)
            ON CONFLICT(folder) DO UPDATE SET hash = ?2",
        rusqlite::params![folder, hash]
    );

    if let Err(e) = result {
        godot_print!("Error updating song_folders: {:?}", e);
    }
}

pub fn get_song_folder_cache(conn: &Connection, folder: &str) -> Option<String> {
    conn.query_row("SELECT hash FROM song_folders WHERE folder = ?1",
        [folder],
        |row| row.get(0)
    )
    .ok()
}