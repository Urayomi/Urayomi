pub mod import;
pub mod library;
mod meta;
pub mod progress;

use std::path::PathBuf;

use tauri::{AppHandle, Manager};

pub use import::process_manga;
pub use library::{get_manga, get_manga_list, get_novel_page};
pub use progress::{favorite_manga, save_progress};

fn manga_root(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("manga"))
}
