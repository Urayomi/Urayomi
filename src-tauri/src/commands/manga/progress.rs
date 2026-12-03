use std::path::Path;
use std::time::SystemTime;

use crate::models::Book;

use super::meta::update_book;

#[tauri::command(async)]
pub fn save_progress(path: &str, page: usize) -> Result<(), String> {
    update_book(Path::new(path), |book| {
        book.metadata.current_page = page;
        book.metadata.last_opened = SystemTime::now();
    })?;

    Ok(())
}

#[tauri::command(async)]
pub fn favorite_manga(path: &str) -> Result<Book, String> {
    update_book(Path::new(path), |book| book.favorite = !book.favorite)
}
