BEGIN;

CREATE TABLE IF NOT EXISTS beatmapsets (
    id INTEGER PRIMARY KEY,
    external_id TEXT UNIQUE NOT NULL,
    format TEXT NOT NULL,
    title TEXT,
    title_unicode TEXT,
    artist TEXT,
    artist_unicode TEXT,
    creator TEXT,
    source TEXT,
    tags TEXT,
    background_image TEXT,
    audio_filename TEXT,
    folder_path TEXT NOT NULL,
    beatmap_set_id INTEGER,
    preview_time INTEGER
);

CREATE TABLE IF NOT EXISTS beatmaps (
    id INTEGER PRIMARY KEY,
    set_id INTEGER NOT NULL REFERENCES beatmapsets(id),
    file_path TEXT NOT NULL,
    last_modified INTEGER NOT NULL,
    version TEXT,
    key_count INTEGER NOT NULL,
    difficulty_value REAL,
    hp_drain_rate REAL,
    overall_difficulty REAL,
    note_count INTEGER,
    ln_count INTEGER
);

CREATE TABLE IF NOT EXISTS song_folders (
    id INTEGER PRIMARY KEY,
    folder TEXT UNIQUE,
    hash TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_beatmaps_set_id ON beatmaps(set_id);
CREATE INDEX IF NOT EXISTS idx_beatmapsets_external_id ON beatmapsets(external_id);

COMMIT;