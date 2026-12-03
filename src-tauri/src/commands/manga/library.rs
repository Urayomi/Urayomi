use std::path::Path;

use tauri::AppHandle;

use crate::models::Book;

use super::meta::{read_book, COVER_FILE, THUMBNAIL_DIR};

#[tauri::command(async)]
pub fn get_manga_list(app: AppHandle) -> Result<Vec<Book>, String> {
    let data_dir = super::manga_root(&app)?;
    let entries = std::fs::read_dir(&data_dir).map_err(|e| e.to_string())?;

    let manga_list = entries
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let dir = entry.path();
            let mut book = read_book(&dir).ok()?;

            let thumbnail = dir.join(THUMBNAIL_DIR).join(COVER_FILE);
            if thumbnail.exists() {
                book.cover_location = thumbnail.to_string_lossy().into_owned();
            }

            book.pages = Vec::new();

            Some(book)
        })
        .collect();

    Ok(manga_list)
}

#[tauri::command(async)]
pub fn get_manga(path: &str) -> Result<Book, String> {
    read_book(Path::new(path))
}

#[tauri::command(async)]
pub fn get_novel_page(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| e.to_string())
}
