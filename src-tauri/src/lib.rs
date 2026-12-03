pub mod commands;
pub mod models;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    {
        builder = builder.plugin(tauri_plugin_drpc::init());
    }

    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::manga::import::process_manga,
            commands::manga::library::get_manga_list,
            commands::manga::library::get_manga,
            commands::manga::library::get_novel_page,
            commands::manga::progress::save_progress,
            commands::manga::progress::favorite_manga
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
