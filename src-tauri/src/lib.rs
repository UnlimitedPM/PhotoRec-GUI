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
    // 1. On récupère le chemin vers le binaire sidecar via le resolver de Tauri
    // Note: Le nom ici est celui du fichier sans l'architecture ni l'extension .exe
    // Dans src/lib.rs, remplace la résolution du chemin par celle-ci :
    let sidecar_path = app_handle
        .path()
        .resolve("binaries/photorec-x86_64-pc-windows-msvc.exe", tauri::path::BaseDirectory::Resource)
        .or_else(|_| {
            // Si la résolution standard échoue, on tente de construire le chemin manuellement
            app_handle.path().app_local_data_dir().map(|p| p.join("binaries/photorec-x86_64-pc-windows-msvc.exe"))
        })
        .map_err(|e| e.to_string())?;

    if !sidecar_path.exists() {
        return Err(format!("Fichier binaire manquant à l'emplacement : {:?}", sidecar_path));
    }

    let shell = app_handle.shell();
    
    // 2. Préparation de l'argument de destination et du disque
    // On force les guillemets pour éviter les erreurs avec les espaces
    let powershell_cmd = format!(
        "Start-Process -FilePath '{}' -ArgumentList '/d','\"{}\"','\"{}\"','/cmd','search' -Verb RunAs -Wait", 
        sidecar_path.to_string_lossy(), 
        target_dir,
        drive
    );

    let output = shell
        .command("powershell")
        .args(["-Command", &powershell_cmd])
        .output()
        .await
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok("L'opération est terminée ou la fenêtre PhotoRec a été fermée.".into())
    } else {
        Err("L'opération a été annulée ou une erreur est survenue.".into())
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