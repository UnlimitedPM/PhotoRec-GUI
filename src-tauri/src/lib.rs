use regex::Regex;
use serde::Serialize;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use sysinfo::Disks;
use tauri::Emitter;
use tauri::Manager;
use tauri_plugin_shell::process::CommandEvent;
use tauri_plugin_shell::ShellExt;
// --- AJOUTS POUR L'ELEVATION ---
use std::env;
use std::ptr::null_mut;

// Indique si l'utilisateur a demandé l'arrêt de l'analyse en cours
static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);

// --- STRUCTURES ---

#[derive(Serialize)]
pub struct DiskInfo {
    name: String,
    mount_point: String,
    total_space: u64,
    available_space: u64,
    is_removable: bool,
}

#[derive(Clone, Serialize)]
struct ProgressPayload {
    percentage: u8,
    files: u32,
    eta: String,
}

#[derive(Clone, Serialize)]
struct FailurePayload {
    message: String,
}

// --- LOGIQUE D'ELEVATION (WINDOWS UNIQUEMENT) ---

#[cfg(windows)]
fn check_admin() {
    use winapi::um::shellapi::ShellExecuteW;
    use winapi::um::winuser::SW_SHOW;

    // Utilisation de la crate is_elevated
    if !is_elevated::is_elevated() { 
        let current_exe = env::current_exe().expect("Failed to get exe path");
        let path_wide: Vec<u16> = current_exe.to_str().unwrap().encode_utf16().chain(std::iter::once(0)).collect();
        let operation_wide: Vec<u16> = "runas".encode_utf16().chain(std::iter::once(0)).collect();

        unsafe {
            ShellExecuteW(
                null_mut(),
                operation_wide.as_ptr(),
                path_wide.as_ptr(),
                null_mut(),
                null_mut(),
                SW_SHOW,
            );
        }
        std::process::exit(0);
    }
}

// --- COMMANDES TAURI ---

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
    STOP_REQUESTED.store(true, Ordering::SeqCst);
    let _ = Command::new("taskkill")
        .args(["/IM", "photorec-x86_64-pc-windows-msvc.exe", "/F"])
        .output()
        .map_err(|e| e.to_string())?;
    Ok("Signal d'arrêt envoyé".into())
}

#[tauri::command]
fn open_folder(path: String) -> Result<(), String> {
    let clean_path = path.replace("/", "\\");
    Command::new("explorer")
        .arg(&clean_path)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn run_photorec(
    app_handle: tauri::AppHandle,
    drive: String,
    target_dir: String,
    is_ext: bool,
    extensions: Vec<String>,
) -> Result<String, String> {
    let sidecar_path = app_handle
        .path()
        .resolve(
            "binaries/photorec-x86_64-pc-windows-msvc.exe",
            tauri::path::BaseDirectory::Resource,
        )
        .map_err(|e| e.to_string())?
        .to_string_lossy()
        .replace(r"\\?\", "");

    let mut clean_target = target_dir.replace("/", "\\");
    if !clean_target.ends_with('\\') {
        clean_target.push('\\');
    }
    let _ = std::fs::create_dir_all(&clean_target);

    let drive_letter = drive
        .chars()
        .next()
        .unwrap_or('C')
        .to_string()
        .to_uppercase();
    let drive_arg = format!("\\\\.\\{}:", drive_letter);

    let mut cmd_parts = Vec::new();
    if is_ext {
        cmd_parts.push("options,mode_ext2".to_string());
    }
    cmd_parts.push("fileopt,everything,disable".to_string());
    for ext in extensions {
        cmd_parts.push(format!("{},enable", ext));
    }
    cmd_parts.push("search".to_string());

    let cmd_sequence = cmd_parts.join(",");

    STOP_REQUESTED.store(false, Ordering::SeqCst);

    let (mut rx, _child) = app_handle
        .shell()
        .command(sidecar_path)
        .current_dir(&clean_target)
        .args(["/d", &clean_target, "/cmd", &drive_arg, &cmd_sequence])
        .spawn()
        .map_err(|e| format!("Erreur : {}", e))?;

    let app_handle_clone = app_handle.clone();
    let final_target = clean_target.clone();

    tauri::async_runtime::spawn(async move {
        let sector_re = Regex::new(r"(?i)sector\s+(\d+)\s*/\s*(\d+)").unwrap();
        let files_re = Regex::new(r"(?i)(\d+)\s+(?:files?|fichiers?)\b").unwrap();
        let eta_re = Regex::new(r"(?i)(?:Estimated time|Temps estim)[^\d]*(\d+h\d+m\d+s?)").unwrap();

        let mut terminal = vt100::Parser::new(25, 80, 0);
        let mut current_files = 0;
        let mut current_progress = 0;
        let mut current_eta = String::from("Calcul en cours...");

        let mut exit_code: Option<i32> = None;
        let mut runtime_error: Option<String> = None;

        loop {
            match rx.recv().await {
                None => break,
                Some(CommandEvent::Stdout(bytes)) | Some(CommandEvent::Stderr(bytes)) => {
                    terminal.process(&bytes);
                    let screen_text = terminal.screen().contents();
                    let mut updated = false;

                    for caps in sector_re.captures_iter(&screen_text) {
                        if let (Ok(c), Ok(t)) = (caps[1].parse::<f64>(), caps[2].parse::<f64>()) {
                            if t > 0.0 {
                                let new_progress = ((c / t) * 100.0) as u8;
                                if new_progress != current_progress {
                                    current_progress = new_progress;
                                    updated = true;
                                }
                            }
                        }
                    }

                    for caps in files_re.captures_iter(&screen_text) {
                        if let Ok(f) = caps[1].parse::<u32>() {
                            if f > current_files {
                                current_files = f;
                                updated = true;
                            }
                        }
                    }

                    for caps in eta_re.captures_iter(&screen_text) {
                        let new_eta = caps[1].to_string();
                        if new_eta != current_eta {
                            current_eta = new_eta;
                            updated = true;
                        }
                    }

                    if updated {
                        let payload = ProgressPayload {
                            percentage: current_progress,
                            files: current_files,
                            eta: current_eta.clone(),
                        };
                        let _ = app_handle_clone.emit("photorec-progress", payload);
                    }
                }
                Some(CommandEvent::Error(err)) => {
                    runtime_error = Some(err);
                }
                Some(CommandEvent::Terminated(payload)) => {
                    exit_code = payload.code;
                    break;
                }
                Some(_) => {}
            }
        }

        std::thread::sleep(std::time::Duration::from_millis(500));
        let screen_text = terminal.screen().contents();

        // PhotoRec affiche "Press Enter key to quit." lorsqu'il n'a pas pu
        // démarrer (par exemple si le sous-dossier "63" de terminfo manque
        // à côté de l'exécutable). On remonte l'erreur au lieu de faire
        // croire que l'analyse s'est bien terminée.
        let startup_failure =
            screen_text.contains("Press Enter key to quit") || screen_text.contains("terminfo file");

        if let Some(message) = runtime_error {
            let _ = app_handle_clone.emit("photorec-failed", FailurePayload { message });
            return;
        }

        if startup_failure {
            let tail = screen_text
                .lines()
                .map(|line| line.trim())
                .filter(|line| !line.is_empty())
                .rev()
                .take(3)
                .collect::<Vec<&str>>()
                .into_iter()
                .rev()
                .collect::<Vec<&str>>()
                .join(" ");
            let _ = app_handle_clone.emit(
                "photorec-failed",
                FailurePayload {
                    message: format!(
                        "PhotoRec n'a pas pu démarrer : {}. Vérifie que le dossier « binaries » contient bien le sous-dossier « 63 » (fichiers terminfo) à côté de l'exécutable.",
                        tail
                    ),
                },
            );
            return;
        }

        std::thread::sleep(std::time::Duration::from_millis(1000));
        let fix_path = final_target.trim_end_matches('\\');
        let _ = Command::new("takeown").args(["/F", fix_path, "/R", "/D", "Y"]).output();
        let _ = Command::new("icacls").args([fix_path, "/grant", "*S-1-1-0:(OI)(CI)F", "/T", "/C", "/Q"]).output();

        let stopped = STOP_REQUESTED.swap(false, Ordering::SeqCst);
        if stopped {
            let _ = app_handle_clone.emit("photorec-stopped", ());
        } else if matches!(exit_code, Some(code) if code != 0) {
            let _ = app_handle_clone.emit(
                "photorec-failed",
                FailurePayload {
                    message: format!(
                        "PhotoRec s'est arrêté avec le code {}.",
                        exit_code.unwrap_or(-1)
                    ),
                },
            );
        } else {
            let _ = app_handle_clone.emit("photorec-done", ());
        }
    });

    Ok("Analyse démarrée !".into())
}

// --- ENTREE PRINCIPALE ---

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 1. Déclenche l'UAC sur Windows avant de lancer Tauri
    #[cfg(windows)]
    check_admin();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_disks,
            run_photorec,
            stop_photorec,
            open_folder
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
