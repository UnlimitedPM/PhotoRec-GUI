use serde::Serialize;
use tauri::Manager; 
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
    
    let sidecar_path = app_handle
        .path()
        .resolve("binaries/photorec.exe", tauri::path::BaseDirectory::Resource)
        .map_err(|e: tauri::Error| e.to_string())?;

    let shell = app_handle.shell();
    
    // On utilise bien la variable 'drive' ici dans les arguments
    let output = shell
        .command("powershell")
        .args([
            "-Command",
            &format!(
                "Start-Process -FilePath '{}' -ArgumentList '/d','{}','{}','/cmd','search' -Verb RunAs -Wait", 
                sidecar_path.display(), 
                target_dir,
                drive // Ajout de l'argument drive pour PhotoRec
            )
        ])
        .output()
        .await
        .map_err(|e: tauri_plugin_shell::Error| e.to_string())?;

    if output.status.success() {
        Ok("Processus terminé".into())
    } else {
        Err("L'exécution a échoué ou l'utilisateur a refusé les droits admin.".into())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![get_disks, run_photorec])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}