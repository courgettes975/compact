use std::path::PathBuf;

/// Commande IPC : détecte le format d'une archive (lecture seule).
#[tauri::command]
fn detect_format(path: String) -> Result<String, String> {
    rle_core::detect(&PathBuf::from(path))
        .map(|f| format!("{f:?}"))
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![detect_format])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de RLE Archive");
}
