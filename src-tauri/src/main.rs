#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use std::fs;
use std::path::Path;
use lofty::file::TaggedFileExt;
use lofty::probe::Probe;
use lofty::tag::Accessor;

#[derive(Serialize)]
struct DirEntry {
    name: String,
    path: String,
    is_file: bool,
    artist: Option<String>,
    album: Option<String>,
    genre: Option<String>,
    title: Option<String>,
}

#[tauri::command]
fn read_directory(dir_path: String) -> Vec<DirEntry> {
    let mut entries = Vec::new();
    if let Ok(read_dir) = fs::read_dir(&dir_path) {
        for entry in read_dir.flatten() {
            if let Ok(metadata) = entry.metadata() {
                if metadata.is_file() {
                    let file_path_str = entry.path().to_string_lossy().to_string();
                    let file_name_str = entry.file_name().to_string_lossy().to_string();

                    let mut artist = None;
                    let mut album = None;
                    let mut genre = None;
                    let mut title = None;

                    if let Ok(tagged_file) = Probe::open(entry.path())
                        .and_then(|probe| probe.read()) {

                        if let Some(tag) = tagged_file.primary_tag().or_else(|| tagged_file.first_tag()) {
                            artist = tag.artist().map(|s| s.to_string());
                            album = tag.album().map(|s| s.to_string());
                            genre = tag.genre().map(|s| s.to_string());
                            title = tag.title().map(|s| s.to_string());
                        }
                    }

                    entries.push(DirEntry {
                        name: file_name_str,
                        path: file_path_str,
                        is_file: true,
                        artist,
                        album,
                        genre,
                        title,
                    });
                }
            }
        }
    }
    entries
}

#[tauri::command]
fn check_path_exists(dir_path: String) -> bool {
    let path = Path::new(&dir_path);
    path.exists() && path.is_dir()
}

#[tauri::command]
fn join_path(base: String, part: String) -> String {
    Path::new(&base)
        .join(&part)
        .to_string_lossy()
        .to_string()
}

#[tauri::command]
fn read_file_bytes(file_path: String) -> Result<Vec<u8>, String> {
    fs::read(&file_path).map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            read_directory,
            check_path_exists,
            join_path,
            read_file_bytes,
        ])
        .run(tauri::generate_context!())
        .expect("error while running BitBeat");
}
