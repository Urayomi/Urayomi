use std::fs::{create_dir_all, File};
use std::io::copy;
use std::path::Path;

use tauri::AppHandle;

use crate::models::{Book, BookMetadata, BookType};

use super::meta::{write_book, COVER_FILE, THUMBNAIL_DIR};

const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "gif", "webp", "bmp", "svg", "ico"];
const NOVEL_EXTENSIONS: &[&str] = &["html", "htm", "xhtml"];

#[tauri::command(async)]
pub fn process_manga(
    app: AppHandle,
    path: &str,
    name: &str,
    novel: bool,
    manga_name: &str,
) -> Result<Vec<String>, String> {
    let output_dir = super::manga_root(&app)?.join(name);

    let thumbnail_dir = output_dir.join(THUMBNAIL_DIR);
    create_dir_all(&thumbnail_dir).map_err(|e| e.to_string())?;

    let (images, pages) = extract_archive(path, &output_dir)?;

    let cover_location = images.first().ok_or("Manga contains no images")?;
    let thumbnail_location = create_thumbnail(cover_location, &thumbnail_dir.join(COVER_FILE))?;

    let book_type = if novel {
        BookType::Novel
    } else {
        BookType::Manga
    };
    let pages_to_read = if novel { pages } else { images };

    let metadata = BookMetadata {
        title: manga_name.to_string(),
        ..BookMetadata::default()
    };

    let book = Book::new(
        book_type,
        output_dir,
        thumbnail_location,
        pages_to_read,
        metadata,
    );

    write_book(book.location.as_path(), &book)?;

    Ok(book.pages)
}

fn extract_archive(path: &str, output_dir: &Path) -> Result<(Vec<String>, Vec<String>), String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;

    let mut images = Vec::new();
    let mut pages = Vec::new();

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;

        if entry.is_dir() {
            continue;
        }

        let Some(filename) = Path::new(entry.name()).file_name() else {
            return Err("Invalid filename".to_string());
        };

        let Some(extension) = Path::new(filename)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_ascii_lowercase)
        else {
            continue;
        };

        let output_path = output_dir.join(filename);
        let mut output = File::create(&output_path).map_err(|e| e.to_string())?;
        copy(&mut entry, &mut output).map_err(|e| e.to_string())?;

        let output_path = output_path.to_string_lossy().into_owned();

        if NOVEL_EXTENSIONS.contains(&extension.as_str()) {
            pages.push(output_path);
        } else if IMAGE_EXTENSIONS.contains(&extension.as_str()) {
            images.push(output_path);
        }
    }

    images.sort();
    pages.sort();

    Ok((images, pages))
}

fn create_thumbnail(cover_location: &str, thumbnail_path: &Path) -> Result<String, String> {
    let image = image::open(cover_location).map_err(|e| e.to_string())?;

    image
        .thumbnail(240, 360) // low quality cuz you cant really tell + optimized
        .save(thumbnail_path)
        .map_err(|e| e.to_string())?;

    Ok(thumbnail_path.to_string_lossy().into_owned())
}
