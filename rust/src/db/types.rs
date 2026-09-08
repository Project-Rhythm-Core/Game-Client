#[derive(Debug)]
struct Beatmapset {
    id: i64,
    external_id: String,
    format: String,
    title: Option<String>,
    title_unicode: Option<String>,
    artist: Option<String>,
    artist_unicode: Option<String>,
    creator: Option<String>,
    source: Option<String>,
    tags: Option<String>,          // texto plano, separás con split_whitespace() si hace falta
    background_image: Option<String>,
    audio_filename: Option<String>,
    folder_path: String,
    preview_time: Option<i32>,
}

#[derive(Debug)]
struct Beatmap {
    id: i64,
    set_id: i64,
    file_hash: String,
    file_path: String,
    version: Option<String>,
    key_count: i8,
    difficulty_value: Option<f32>,
    hp_drain_rate: Option<f32>,
    overall_difficulty: Option<f32>,
}