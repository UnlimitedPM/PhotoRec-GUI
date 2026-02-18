use tauri_plugin_shell::ShellExt;

#[tauri::command]
async fn run_photorec(app_handle: tauri::AppHandle, drive: String, target_dir: String) -> Result<String, String> {
    // On récupère le plugin shell
    let shell = app_handle.shell();
    
    // On prépare le sidecar
    // Note : On map les erreurs vers String pour que Tauri puisse les envoyer au Frontend
    let output = shell
        .sidecar("photorec")
        .map_err(|e| e.to_string())? 
        .args([&drive, "/d", &target_dir, "/cmd", "search"])
        .output()
        .await
        .map_err(|e: tauri_plugin_shell::Error| e.to_string())?; // Changement du type ici

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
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