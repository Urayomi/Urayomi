use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};

use crate::models::Book;

pub const METADATA_FILE: &str = "meta.json";
pub const THUMBNAIL_DIR: &str = "thumbnail";
pub const COVER_FILE: &str = "cover.webp";

pub fn metadata_path(dir: &Path) -> PathBuf {
    dir.join(METADATA_FILE)
}

pub fn read_book(dir: &Path) -> Result<Book, String> {
    let file = File::open(metadata_path(dir)).map_err(|e| e.to_string())?;

    serde_json::from_reader(BufReader::new(file)).map_err(|e| e.to_string())
}

pub fn update_book<F>(dir: &Path, update: F) -> Result<Book, String>
where
    F: FnOnce(&mut Book),
{
    let mut book = read_book(dir)?;
    update(&mut book);
    write_book(dir, &book)?;
    Ok(book)
}

pub fn write_book(dir: &Path, book: &Book) -> Result<(), String> {
    let json = serde_json::to_string_pretty(book).map_err(|e| e.to_string())?;
    fs::write(metadata_path(dir), json).map_err(|e| e.to_string())
}
