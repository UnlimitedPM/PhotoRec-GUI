use serde::Serialize;
use tauri::{Emitter, Manager};
use tauri_plugin_shell::process::CommandEvent;
use tauri_plugin_shell::ShellExt;
use sysinfo::Disks;

#[derive(Serialize)]
pub struct DiskInfo {
    name: String,
    mount_point: String,
    total_space: u64,
    available_space: u64,
    is_removable: bool,
}

#[tauri::command]
fn get_disks() -> Vec<DiskInfo> {
    let disks = Disks::new_with_refreshed_list();
    let mut disk_list = Vec::new();
    for disk in &disks {
        disk_list.push(DiskInfo {
            name: disk.name().to_string_lossy().into_owned(),
            mount_point: disk.mount_point().to_string_lossy().into_owned(),
            total_space: disk.total_space(),
            available_space: disk.available_space(),
            is_removable: disk.is_removable(),
        });
    }
    disk_list
}

#[tauri::command]
fn stop_photorec() -> Result<String, String> {
    // On utilise la commande Windows taskkill pour forcer l'arrêt de PhotoRec
    let _ = std::process::Command::new("taskkill")
        .args(["/IM", "photorec-x86_64-pc-windows-msvc.exe", "/F"])
        .output()
        .map_err(|e| e.to_string())?;
        
    Ok("Signal d'arrêt envoyé".into())
}

#[tauri::command]
async fn run_photorec(app_handle: tauri::AppHandle, drive: String, target_dir: String) -> Result<String, String> {
    use tauri_plugin_shell::process::CommandEvent;
    use tauri::Emitter;

    let sidecar_path = app_handle
        .path()
        .resolve("binaries/photorec-x86_64-pc-windows-msvc.exe", tauri::path::BaseDirectory::Resource)
        .map_err(|e| e.to_string())?
        .to_string_lossy()
        .replace(r"\\?\", "");

    // On prépare le chemin pour PhotoRec (AVEC le slash final)
    let mut clean_target = target_dir.replace("/", "\\");
    if !clean_target.ends_with('\\') {
        clean_target.push('\\');
    }
    
    let _ = std::fs::create_dir_all(&clean_target);

    let drive_letter = drive.chars().next().unwrap_or('C').to_string().to_uppercase();
    let drive_arg = format!("\\\\.\\{}:", drive_letter); 

    let (mut rx, _child) = app_handle.shell()
        .command(sidecar_path)
        .current_dir(&clean_target)
        .args(["/d", &clean_target, "/cmd", &drive_arg, "search"])
        .spawn()
        .map_err(|e| format!("Erreur de lancement : {}", e))?;

    let app_handle_clone = app_handle.clone();
    let final_target = clean_target.clone(); 
    
    tauri::async_runtime::spawn(async move {
        // 1. On écoute le scan
        while let Some(event) = rx.recv().await {
            if let CommandEvent::Stdout(line) = event {
                let text = String::from_utf8_lossy(&line).into_owned();
                let _ = app_handle_clone.emit("photorec-data", text);
            }
        }
        
        // 2. LE FIX ULTIME POUR LES DROITS : 
        // On enlève le slash final pour ne pas faire bugger la commande Windows
        let icacls_target = final_target.trim_end_matches('\\');

        // On donne le contrôle total (F) à "Tout le monde" (*S-1-1-0) 
        // sur le dossier et tout ce qu'il contient (/T). /C force à continuer même s'il y a une petite erreur.
        let _ = std::process::Command::new("icacls")
            .args([icacls_target, "/grant", "*S-1-1-0:(OI)(CI)F", "/T", "/C"])
            .output();

        // 3. Fin
        let _ = app_handle_clone.emit("photorec-done", ());
    });

    Ok("Analyse démarrée !".into())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        // AJOUTE stop_photorec ICI 👇
        .invoke_handler(tauri::generate_handler![get_disks, run_photorec, stop_photorec]) 
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}