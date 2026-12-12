use bofe_app_tauri_plugin::BofeAppTauriPluginExt;

#[tauri::command]
async fn download(app: tauri::AppHandle, url: String, file_name: String) -> Result<(), String> {
    app.bofe_app_tauri_plugin()
        .download(&url, &file_name)
        .await
        .map_err(|err| err.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(bofe_app_tauri_plugin::init())
        .invoke_handler(tauri::generate_handler![download])
        .setup(|app| {
            app.bofe_app_tauri_plugin().set_light_status_bar(false);

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
