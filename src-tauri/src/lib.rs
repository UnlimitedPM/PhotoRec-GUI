use tauri::Manager; // Indispensable pour utiliser .path() sur app_handle
use tauri_plugin_shell::ShellExt;

#[tauri::command]
async fn run_photorec(app_handle: tauri::AppHandle, drive: String, target_dir: String) -> Result<String, String> {
    
    // 1. Résoudre le chemin du sidecar
    // Le nom doit correspondre exactement à celui déclaré dans tauri.conf.json (sans le suffixe d'architecture ici)
    let sidecar_path = app_handle
        .path()
        .resolve("binaries/photorec.exe", tauri::path::BaseDirectory::Resource)
        .map_err(|e: tauri::Error| e.to_string())?;

    // 2. Lancer via PowerShell pour forcer l'élévation (UAC)
    let shell = app_handle.shell();
    let output = shell
        .command("powershell")
        .args([
            "-Command",
            &format!(
                "Start-Process -FilePath '{}' -ArgumentList '/d','{}','/cmd','search' -Verb RunAs -Wait", 
                sidecar_path.display(), 
                target_dir
            )
        ])
        .output()
        .await
        .map_err(|e: tauri_plugin_shell::Error| e.to_string())?;

    if output.status.success() {
        Ok("Le processus PhotoRec s'est terminé.".into())
    } else {
        Err("L'exécution a échoué ou l'utilisateur a refusé les droits admin.".into())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![run_photorec])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}