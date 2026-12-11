use bofe_app_tauri_plugin::BofeAppTauriPluginExt;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(bofe_app_tauri_plugin::init())
        .setup(|app| {
            app.bofe_app_tauri_plugin().set_light_status_bar(false);

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
