mod autostart;
mod compatibility;
mod heroic;
mod launcher;
mod local;
mod models;
mod steam;
mod tray;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(compatibility::DownloadManagerState::default())
        .manage(launcher::RunningGamesState::default())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            autostart::get_autostart_enabled,
            autostart::set_autostart_enabled,
            compatibility::get_compatibility_layers,
            compatibility::remove_compatibility_layer,
            compatibility::fetch_remote_compatibility_layers,
            compatibility::download_compatibility_layer,
            compatibility::pause_download,
            compatibility::resume_download,
            compatibility::cancel_download,
            local::get_library_games,
            local::get_game_statistics,
            local::pick_game_file,
            local::pick_cover_image,
            local::find_local_cover,
            local::allow_asset_files,
            steam::get_steam_games,
            heroic::get_heroic_games,
            launcher::launch_game,
            launcher::install_game,
            launcher::open_game_folder,
            launcher::is_game_running,
            launcher::force_stop_game,
            launcher::read_launch_log,
        ])
        .setup(|app| {
            tray::setup_tray(app.handle())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
