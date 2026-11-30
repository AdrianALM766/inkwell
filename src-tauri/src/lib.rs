use tauri::Manager;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn import_book(app: tauri::AppHandle, source_path: String) -> Result<String, String> {
    let books_dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("books");
    //comando que crea la carpeta
   std::fs::create_dir_all(&books_dir).map_err(|e| e.to_string())?;
   //construir ruta final del archivo
   let file_name = format!("{}.epub", uuid::Uuid::new_v4());
   let dest_path = books_dir.join(file_name);
   std::fs::copy(&source_path, &dest_path).map_err(|e| e.to_string())?;
   Ok(dest_path.to_string_lossy().to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![import_book])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
