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
async fn run_photorec(app_handle: tauri::AppHandle, drive: String, target_dir: String) -> Result<String, String> {
    use tauri_plugin_shell::process::CommandEvent;
    use tauri::Emitter;

    let sidecar_path = app_handle
        .path()
        .resolve("binaries/photorec-x86_64-pc-windows-msvc.exe", tauri::path::BaseDirectory::Resource)
        .map_err(|e| e.to_string())?
        .to_string_lossy()
        .replace(r"\\?\", "");

    let drive_letter = drive.chars().next().unwrap_or('C').to_string().to_uppercase();
    
    // LE VRAI FIX EST ICI : 
    // En Rust, 4 antislashs deviennent 2 antislashs pour le binaire.
    // On envoie donc exactement "\\.\H:" à PhotoRec, qui est le format physique obligatoire.
    let drive_arg = format!("\\\\.\\{}:", drive_letter); 
    
    let target_arg = target_dir.replace("/", "\\");

    // L'argument /cmd de PhotoRec attend le disque suivi des commandes à simuler.
    // "search" lui dit d'appuyer sur le bouton "Search" de son interface interne.
    let (mut rx, _child) = app_handle.shell()
        .command(sidecar_path)
        .args(["/d", &target_arg, "/cmd", &drive_arg, "search"])
        .spawn()
        .map_err(|e| format!("Erreur de lancement : {}", e))?;

    let app_handle_clone = app_handle.clone();
    
    tauri::async_runtime::spawn(async move {
        while let Some(event) = rx.recv().await {
            if let CommandEvent::Stdout(line) = event {
                let text = String::from_utf8_lossy(&line).into_owned();
                let _ = app_handle_clone.emit("photorec-data", text);
            }
        }
        // Quand le processus se ferme, on prévient Vue.js
        let _ = app_handle_clone.emit("photorec-done", ());
    });

    Ok("Analyse démarrée en tâche de fond !".into())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![get_disks, run_photorec])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}