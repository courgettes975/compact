//! Commandes IPC de Compact. Chaque commande appelle `compact_core::ops` (la sécurité
//! est dans le moteur, pas ici) et s'exécute hors du fil de l'interface.
//! Les chemins viennent de l'utilisateur (sélecteur de fichiers / glisser-déposer).

use compact_core::{ops, Error, Limits, Secret};
use serde_json::Value;
use std::path::PathBuf;

/// Jeton de l'opération en cours (l'interface n'en lance qu'une à la fois).
static CURRENT: std::sync::Mutex<Option<compact_core::cancel::CancelToken>> = std::sync::Mutex::new(None);

/// Annule l'opération en cours : le moteur s'arrête au prochain bloc et supprime ses sorties partielles.
#[tauri::command]
fn cancel_operation() -> bool {
    CURRENT.lock().ok().and_then(|g| g.clone()).map(|t| t.cancel()).is_some()
}

/// Exécute une opération bloquante sans geler la fenêtre (annulable via `cancel_operation`).
async fn blocking<F>(f: F) -> Result<Value, String>
where
    F: FnOnce() -> compact_core::Result<Value> + Send + 'static,
{
    let token = compact_core::cancel::CancelToken::new();
    if let Ok(mut g) = CURRENT.lock() {
        *g = Some(token.clone());
    }
    let r = tauri::async_runtime::spawn_blocking(move || compact_core::cancel::scope(&token, f)).await;
    if let Ok(mut g) = CURRENT.lock() {
        *g = None;
    }
    r
        .map_err(|e| e.to_string())?
        .map_err(|e| match e {
            // codes stables lus par l'interface ; jamais le mot de passe lui-même
            Error::PasswordRequired => "PASSWORD_REQUIRED".to_string(),
            Error::WrongPassword => "WRONG_PASSWORD".to_string(),
            Error::Cancelled => "CANCELLED".to_string(),
            other => other.to_string(),
        })
}

/// Le mot de passe n'existe côté Rust que dans un `Secret` (effacé à la libération).
fn secret(password: Option<String>) -> Option<Secret> {
    password.filter(|p| !p.is_empty()).map(Secret::new)
}

#[tauri::command]
fn detect_format(path: String) -> Result<String, String> {
    compact_core::detect(&PathBuf::from(path)).map(|f| format!("{f:?}")).map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_archive(path: String, password: Option<String>) -> Result<Value, String> {
    blocking(move || ops::list(&PathBuf::from(path), secret(password).as_ref())).await
}

#[tauri::command]
async fn test_archive(path: String, password: Option<String>) -> Result<Value, String> {
    blocking(move || ops::test(&PathBuf::from(path), &Limits::default(), secret(password).as_ref())).await
}

#[tauri::command]
async fn diagnose_archive(path: String, password: Option<String>) -> Result<Value, String> {
    blocking(move || ops::diagnose(&PathBuf::from(path), &Limits::default(), secret(password).as_ref())).await
}

#[tauri::command]
async fn extract_archive(path: String, dest: String, password: Option<String>) -> Result<Value, String> {
    blocking(move || ops::extract(&PathBuf::from(path), &PathBuf::from(dest), &Limits::default(), secret(password).as_ref())).await
}

#[tauri::command]
async fn create_archive(out: String, inputs: Vec<String>, format: String, password: Option<String>, level: Option<u8>) -> Result<Value, String> {
    blocking(move || {
        let inputs: Vec<PathBuf> = inputs.into_iter().map(PathBuf::from).collect();
        ops::create_with(&PathBuf::from(out), &inputs, &format, &ops::CreateOpts { level, smart: false }, secret(password).as_ref())
    })
    .await
}

#[tauri::command]
async fn preview_entry(path: String, entry: String, password: Option<String>) -> Result<Value, String> {
    blocking(move || ops::preview(&PathBuf::from(path), &entry, 16 * 1024, secret(password).as_ref())).await
}

#[tauri::command]
async fn extract_selected(path: String, names: Vec<String>, dest: String, password: Option<String>) -> Result<Value, String> {
    blocking(move || ops::extract_selected(&PathBuf::from(path), &names, &PathBuf::from(dest), &Limits::default(), secret(password).as_ref())).await
}

#[tauri::command]
async fn list_dir(path: String) -> Result<Value, String> {
    blocking(move || ops::list_dir(&PathBuf::from(path))).await
}

/// Fichier recu du Finder (macOS) avant que l'interface ne le demande.
static OPENED: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Fichier passé en argument au lancement (menu contextuel de l'Explorateur / Ouvrir avec).
/// Seulement un fichier existant ; l'ouverture reste en lecture seule jusqu'à action de l'utilisateur.
#[tauri::command]
fn startup_path() -> Option<String> {
    // macOS : le Finder transmet le fichier par un evenement (RunEvent::Opened), pas par argv.
    if let Some(p) = OPENED.lock().ok().and_then(|mut g| g.take()) {
        return Some(p);
    }
    std::env::args_os().nth(1).map(PathBuf::from).filter(|p| p.is_file()).map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
fn list_profiles() -> Value {
    serde_json::to_value(compact_core::profile::builtin()).unwrap_or(Value::Null)
}

#[tauri::command]
async fn create_profile_archive(out: String, inputs: Vec<String>, profile: String, password: Option<String>) -> Result<Value, String> {
    blocking(move || {
        let inputs: Vec<PathBuf> = inputs.into_iter().map(PathBuf::from).collect();
        let p = compact_core::profile::by_name(&profile)?;
        ops::create_profile(&PathBuf::from(out), &inputs, &p, secret(password).as_ref())
    })
    .await
}

#[tauri::command]
async fn bench_inputs(inputs: Vec<String>, runs: u32) -> Result<Value, String> {
    blocking(move || {
        let inputs: Vec<PathBuf> = inputs.into_iter().map(PathBuf::from).collect();
        ops::bench(&inputs, runs)
    })
    .await
}

#[tauri::command]
async fn repair_archive(path: String, out: String, password: Option<String>) -> Result<Value, String> {
    blocking(move || ops::repair(&PathBuf::from(path), &PathBuf::from(out), &Limits::default(), secret(password).as_ref())).await
}

#[tauri::command]
async fn modify_archive(path: String, out: String, add: Vec<String>, remove: Vec<String>, password: Option<String>) -> Result<Value, String> {
    blocking(move || {
        let add: Vec<PathBuf> = add.into_iter().map(PathBuf::from).collect();
        ops::modify(&PathBuf::from(path), &PathBuf::from(out), &add, &remove, &Limits::default(), secret(password).as_ref())
    })
    .await
}

#[tauri::command]
async fn split_archive(path: String, size_mib: u64) -> Result<Value, String> {
    blocking(move || ops::split(&PathBuf::from(path), size_mib.saturating_mul(1 << 20))).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            detect_format,
            list_archive,
            test_archive,
            diagnose_archive,
            extract_archive,
            create_archive,
            list_profiles,
            startup_path,
            cancel_operation,
            preview_entry,
            extract_selected,
            list_dir,
            create_profile_archive,
            bench_inputs,
            repair_archive,
            modify_archive,
            split_archive
        ])
        .build(tauri::generate_context!())
        .expect("erreur au lancement de Compact")
        .run(|_app, _event| {
            // macOS uniquement (non compile ni teste sur cette machine Windows - voir PHASE-09).
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Opened { urls } = &_event {
                use tauri::Emitter;
                if let Some(p) = urls.iter().filter_map(|u| u.to_file_path().ok()).find(|p| p.is_file()) {
                    let p = p.to_string_lossy().into_owned();
                    if let Ok(mut g) = OPENED.lock() {
                        *g = Some(p.clone());
                    }
                    let _ = _app.emit("compact-cli://open-file", p);
                }
            }
        });
}

