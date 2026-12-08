use regex::Regex;
use serde::Serialize;
use std::collections::VecDeque;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;
use tauri::{Emitter, Manager, State};
use tauri_plugin_shell::process::{CommandChild, CommandEvent};
use tauri_plugin_shell::ShellExt;

#[cfg(windows)]
use std::env;
#[cfg(windows)]
use std::ptr::null_mut;

// Indique si l'utilisateur a demande l'arret de l'analyse en cours
static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);

// Nombre maximum de lignes conservees dans le journal
const LOG_MAX_LINES: usize = 800;

// --- STRUCTURES ---

#[derive(Serialize, Clone, Debug)]
pub struct SourceInfo {
    /// "volume" | "physical"
    kind: String,
    /// Chemin brut utilise par PhotoRec : \\.\C: ou \\.\PhysicalDrive0
    device: String,
    /// Libelle court affiche dans l'UI : "C:" ou "Disque 0"
    display: String,
    /// Nom de volume, sinon systeme de fichiers
    label: String,
    /// Modele du disque physique
    model: String,
    total_space: u64,
    free_space: u64,
    /// Index du disque physique (-1 si inconnu)
    disk_index: i32,
    removable: bool,
}

#[derive(Clone, Serialize)]
struct ProgressPayload {
    percentage: u8,
    files: u32,
    eta: String,
    pass: u8,
    sector: u64,
    total_sectors: u64,
    speed_mbps: f64,
    elapsed_secs: u64,
}

#[derive(Clone, Serialize)]
struct FailurePayload {
    message: String,
}

#[derive(Default, Debug, Clone)]
struct ScanState {
    percentage: u8,
    files: u32,
    eta: String,
    pass: u8,
    sector: u64,
    total_sectors: u64,
}

/// Etat partage avec l'application (processus enfant + journal)
#[derive(Default)]
struct AppState {
    child: Mutex<Option<CommandChild>>,
    log: Mutex<VecDeque<String>>,
}

// --- LOGIQUE D'ELEVATION (WINDOWS UNIQUEMENT) ---

#[cfg(windows)]
fn check_admin() {
    use winapi::um::shellapi::ShellExecuteW;
    use winapi::um::winuser::SW_SHOW;

    // Utilisation de la crate is_elevated
    if !is_elevated::is_elevated() {
        let current_exe = env::current_exe().expect("Failed to get exe path");
        let path_wide: Vec<u16> = current_exe
            .to_str()
            .unwrap()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let operation_wide: Vec<u16> = "runas"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();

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

// --- LISTE DES SOURCES ---

#[tauri::command]
fn get_sources() -> Vec<SourceInfo> {
    #[cfg(windows)]
    {
        if let Some(list) = windows_sources() {
            if !list.is_empty() {
                return list;
            }
        }
    }
    sysinfo_sources()
}

/// Interroge le module Storage de PowerShell pour obtenir partitions + disques
/// physiques (nom de volume, modele, index de disque, espace libre).
#[cfg(windows)]
fn windows_sources() -> Option<Vec<SourceInfo>> {
    const SCRIPT: &str = r#"
$ErrorActionPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8

$parts = @{}
foreach ($p in Get-Partition) {
  $letter = [string]$p.DriveLetter
  if ($letter -match '^[A-Za-z]$') { $parts[$letter.ToUpper()] = [int]$p.DiskNumber }
}

$disks = @(Get-Disk)

$vols = @()
foreach ($v in Get-Volume) {
  $letter = [string]$v.DriveLetter
  if ($letter -notmatch '^[A-Za-z]$') { continue }
  $key = $letter.ToUpper()
  $idx = -1
  if ($parts.ContainsKey($key)) { $idx = $parts[$key] }
  $model = ''
  foreach ($disk in $disks) { if ([int]$disk.Number -eq $idx) { $model = [string]$disk.FriendlyName } }
  $vols += [pscustomobject]@{
    letter     = $key
    label      = [string]$v.FileSystemLabel
    fs         = [string]$v.FileSystem
    size       = [uint64]$v.Size
    free       = [uint64]$v.SizeRemaining
    removable  = ([string]$v.DriveType -eq 'Removable')
    disk_index = $idx
    model      = $model
  }
}

$phys = @()
foreach ($disk in $disks) {
  $phys += [pscustomobject]@{
    index = [int]$disk.Number
    model = [string]$disk.FriendlyName
    size  = [uint64]$disk.Size
    bus   = [string]$disk.BusType
  }
}

ConvertTo-Json -InputObject ([pscustomobject]@{ volumes = $vols; disks = $phys }) -Depth 5 -Compress
"#;

    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            SCRIPT,
        ])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(text.trim()).ok()?;
    let mut list = Vec::new();

    if let Some(volumes) = json.get("volumes").and_then(|v| v.as_array()) {
        for volume in volumes {
            let letter = volume.get("letter").and_then(|v| v.as_str()).unwrap_or("");
            if letter.is_empty() {
                continue;
            }
            let label = volume.get("label").and_then(|v| v.as_str()).unwrap_or("");
            let fs = volume.get("fs").and_then(|v| v.as_str()).unwrap_or("");
            let model = volume.get("model").and_then(|v| v.as_str()).unwrap_or("");
            list.push(SourceInfo {
                kind: "volume".into(),
                device: format!("\\\\.\\{}:", letter),
                display: format!("{}:", letter),
                label: if label.is_empty() {
                    fs.to_string()
                } else {
                    label.to_string()
                },
                model: model.to_string(),
                total_space: volume.get("size").and_then(|v| v.as_u64()).unwrap_or(0),
                free_space: volume.get("free").and_then(|v| v.as_u64()).unwrap_or(0),
                disk_index: volume
                    .get("disk_index")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(-1) as i32,
                removable: volume
                    .get("removable")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
            });
        }
    }

    if let Some(disks) = json.get("disks").and_then(|v| v.as_array()) {
        for disk in disks {
            let index = match disk.get("index").and_then(|v| v.as_i64()) {
                Some(index) if index >= 0 => index as i32,
                _ => continue,
            };
            let model = disk.get("model").and_then(|v| v.as_str()).unwrap_or("");
            let size = disk.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
            if size == 0 {
                continue;
            }
            list.push(SourceInfo {
                kind: "physical".into(),
                device: format!("\\\\.\\PhysicalDrive{}", index),
                display: format!("Disque {}", index),
                label: model.to_string(),
                model: model.to_string(),
                total_space: size,
                free_space: 0,
                disk_index: index,
                removable: false,
            });
        }
    }

    if list.is_empty() {
        None
    } else {
        Some(list)
    }
}

/// Repli si PowerShell n'est pas disponible : volumes vus par sysinfo
fn sysinfo_sources() -> Vec<SourceInfo> {
    let disks = sysinfo::Disks::new_with_refreshed_list();
    let mut list = Vec::new();
    for disk in &disks {
        let mount = disk.mount_point().to_string_lossy().into_owned();
        let letter = mount
            .chars()
            .find(|c| c.is_ascii_alphabetic())
            .unwrap_or('C')
            .to_ascii_uppercase();
        list.push(SourceInfo {
            kind: "volume".into(),
            device: format!("\\\\.\\{}:", letter),
            display: format!("{}:", letter),
            label: disk.file_system().to_string_lossy().into_owned(),
            model: disk.name().to_string_lossy().into_owned(),
            total_space: disk.total_space(),
            free_space: disk.available_space(),
            disk_index: -1,
            removable: disk.is_removable(),
        });
    }
    list
}

// --- COMMANDES TAURI ---

#[tauri::command]
fn stop_photorec(state: State<AppState>) -> Result<String, String> {
    STOP_REQUESTED.store(true, Ordering::SeqCst);
    let child = state.child.lock().map_err(|e| e.to_string())?.take();
    match child {
        Some(child) => child
            .kill()
            .map(|_| "Signal d'arret envoye".to_string())
            .map_err(|e| e.to_string()),
        None => Err("Aucune analyse en cours".into()),
    }
}

#[tauri::command]
fn get_scan_log(state: State<AppState>) -> Vec<String> {
    match state.log.lock() {
        Ok(log) => log.iter().cloned().collect(),
        Err(_) => Vec::new(),
    }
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
fn open_release_page(url: String) -> Result<(), String> {
    const ALLOWED: &str = "https://github.com/UnlimitedPM/PhotoRec-GUI";
    if !url.starts_with(ALLOWED) {
        return Err("URL non autorisee".into());
    }
    Command::new("cmd")
        .args(["/C", "start", "", &url])
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

// --- PARSING DE LA SORTIE PHOTOREC ---

struct Regexes {
    sectors: Regex,
    files: Regex,
    eta: Regex,
    pass: Regex,
}

impl Regexes {
    fn new() -> Self {
        Self {
            sectors: Regex::new(r"(?i)sector\s+(\d+)\s*/\s*(\d+)").unwrap(),
            files: Regex::new(r"(?i)(\d+)\s+(?:files?|fichiers?)\b").unwrap(),
            eta: Regex::new(r"(?i)(?:Estimated time|Temps estim)[^\d]*(\d+h\d+m\d+s?)").unwrap(),
            pass: Regex::new(r"(?i)pass\s+(\d+)\s*-").unwrap(),
        }
    }
}

/// Met a jour l'etat du scan a partir du texte de l'ecran vt100.
/// Retourne `true` si quelque chose a change.
fn update_scan_state(text: &str, state: &mut ScanState, re: &Regexes) -> bool {
    let mut updated = false;

    if let Some(caps) = re.sectors.captures(text) {
        if let (Ok(sector), Ok(total)) = (caps[1].parse::<u64>(), caps[2].parse::<u64>()) {
            if sector != state.sector {
                state.sector = sector;
                updated = true;
            }
            if total != state.total_sectors {
                state.total_sectors = total;
                updated = true;
            }
        }
    }

    if let Some(caps) = re.pass.captures(text) {
        if let Ok(pass) = caps[1].parse::<u8>() {
            if pass != state.pass {
                state.pass = pass;
                updated = true;
            }
        }
    }

    for caps in re.files.captures_iter(text) {
        if let Ok(files) = caps[1].parse::<u32>() {
            if files > state.files {
                state.files = files;
                updated = true;
            }
        }
    }

    if let Some(caps) = re.eta.captures(text) {
        let eta = caps[1].to_string();
        if eta != state.eta {
            state.eta = eta;
            updated = true;
        }
    }

    if state.total_sectors > 0 {
        let percentage = ((state.sector as f64 / state.total_sectors as f64) * 100.0) as u8;
        if percentage != state.percentage {
            state.percentage = percentage;
            updated = true;
        }
    }

    updated
}

fn ansi_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"\x1b(?:\[[0-9;?]*[ -/]*[@-~]|\][^\x07\x1b]*(?:\x07|\x1b\\)|[()][A-Za-z0-9]|[@-Z\\-_=<>])|\x07",
        )
        .unwrap()
    })
}

fn strip_ansi(input: &str) -> String {
    ansi_regex()
        .replace_all(input, "")
        .chars()
        .filter(|c| !c.is_control() && *c != '\u{fffd}')
        .collect()
}

/// Empile les lignes utiles de la sortie PhotoRec dans le journal (borne).
fn append_log(log: &Mutex<VecDeque<String>>, chunk: &[u8]) {
    let text = String::from_utf8_lossy(chunk);
    let Ok(mut log) = log.lock() else {
        return;
    };
    for raw_line in text.split(['\r', '\n']) {
        let line = strip_ansi(raw_line);
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if log.back().map(|last| last == line).unwrap_or(false) {
            continue;
        }
        log.push_back(line.to_string());
        while log.len() > LOG_MAX_LINES {
            log.pop_front();
        }
    }
}

/// Verifie qu'on n'ecrit pas sur le disque en cours d'analyse.
fn destination_is_on_source(source_device: &str, target_dir: &str) -> bool {
    if source_device.contains("PhysicalDrive") || !source_device.starts_with("\\\\.\\") {
        return false;
    }
    let Some(source_letter) = source_device
        .strip_prefix("\\\\.\\")
        .and_then(|rest| rest.chars().next())
    else {
        return false;
    };
    let Some(target_letter) = target_dir.chars().find(|c| c.is_ascii_alphabetic()) else {
        return false;
    };
    source_letter.eq_ignore_ascii_case(&target_letter)
}

#[tauri::command]
async fn run_photorec(
    app_handle: tauri::AppHandle,
    drive: String,
    device: Option<String>,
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

    if !std::path::Path::new(&sidecar_path).exists() {
        return Err(format!(
            "Le moteur PhotoRec est introuvable : {}",
            sidecar_path
        ));
    }

    // Source : soit un chemin de peripherique deja construit (volume ou disque
    // physique), soit une image disque (chemin de fichier).
    let device_arg = match device.filter(|d| !d.trim().is_empty()) {
        Some(device) => device,
        None => {
            let drive_letter = drive
                .chars()
                .find(|c| c.is_ascii_alphabetic())
                .unwrap_or('C')
                .to_ascii_uppercase();
            format!("\\\\.\\{}:", drive_letter)
        }
    };

    if destination_is_on_source(&device_arg, &target_dir) {
        return Err(
            "La destination ne peut pas se trouver sur le disque analyse. Choisis un autre disque."
                .into(),
        );
    }

    let mut clean_target = target_dir.replace("/", "\\");
    if !clean_target.ends_with('\\') {
        clean_target.push('\\');
    }
    std::fs::create_dir_all(&clean_target)
        .map_err(|e| format!("Impossible de creer le dossier de destination : {}", e))?;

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

    let (mut rx, child) = app_handle
        .shell()
        .command(sidecar_path)
        .current_dir(&clean_target)
        .args(["/d", &clean_target, "/cmd", &device_arg, &cmd_sequence])
        .spawn()
        .map_err(|e| format!("Erreur : {}", e))?;

    {
        let app_state = app_handle.state::<AppState>();
        {
            let mut slot = app_state.child.lock().map_err(|e| e.to_string())?;
            *slot = Some(child);
        }
        {
            let mut log = app_state.log.lock().map_err(|e| e.to_string())?;
            log.clear();
        }
    }

    let app_handle_clone = app_handle.clone();
    let final_target = clean_target.clone();

    tauri::async_runtime::spawn(async move {
        let re = Regexes::new();
        let mut terminal = vt100::Parser::new(25, 100, 0);
        let mut scan = ScanState {
            eta: "Calcul en cours...".to_string(),
            ..Default::default()
        };
        let started = Instant::now();

        let mut exit_code: Option<i32> = None;
        let mut runtime_error: Option<String> = None;

        loop {
            match rx.recv().await {
                None => break,
                Some(CommandEvent::Stdout(bytes)) | Some(CommandEvent::Stderr(bytes)) => {
                    terminal.process(&bytes);
                    {
                        let app_state = app_handle_clone.state::<AppState>();
                        append_log(&app_state.log, &bytes);
                    }

                    let screen_text = terminal.screen().contents();
                    if update_scan_state(&screen_text, &mut scan, &re) {
                        let elapsed_secs = started.elapsed().as_secs();
                        let speed_mbps = if elapsed_secs > 0 {
                            (scan.sector as f64 * 512.0) / (elapsed_secs as f64) / 1_000_000.0
                        } else {
                            0.0
                        };
                        let payload = ProgressPayload {
                            percentage: scan.percentage,
                            files: scan.files,
                            eta: scan.eta.clone(),
                            pass: scan.pass,
                            sector: scan.sector,
                            total_sectors: scan.total_sectors,
                            speed_mbps,
                            elapsed_secs,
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

        {
            let app_state = app_handle_clone.state::<AppState>();
            let mut slot = app_state.child.lock().unwrap_or_else(|e| e.into_inner());
            *slot = None;
        }

        std::thread::sleep(std::time::Duration::from_millis(500));
        let screen_text = terminal.screen().contents();

        // PhotoRec affiche "Press Enter key to quit." lorsqu'il n'a pas pu
        // demarrer (par exemple si le sous-dossier "63" de terminfo manque
        // a cote de l'executable).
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
                        "PhotoRec n'a pas pu demarrer : {}. Verifie que le dossier « binaries » contient bien le sous-dossier « 63 » (fichiers terminfo) a cote de l'executable.",
                        tail
                    ),
                },
            );
            return;
        }

        std::thread::sleep(std::time::Duration::from_millis(1000));
        let fix_path = final_target.trim_end_matches('\\');
        let _ = Command::new("takeown")
            .args(["/F", fix_path, "/R", "/D", "Y"])
            .output();
        let _ = Command::new("icacls")
            .args([fix_path, "/grant", "*S-1-1-0:(OI)(CI)F", "/T", "/C", "/Q"])
            .output();

        let stopped = STOP_REQUESTED.swap(false, Ordering::SeqCst);
        if stopped {
            let _ = app_handle_clone.emit("photorec-stopped", ());
        } else if matches!(exit_code, Some(code) if code != 0) {
            let _ = app_handle_clone.emit(
                "photorec-failed",
                FailurePayload {
                    message: format!(
                        "PhotoRec s'est arrete avec le code {}.",
                        exit_code.unwrap_or(-1)
                    ),
                },
            );
        } else {
            let _ = app_handle_clone.emit("photorec-done", ());
        }
    });

    Ok("Analyse demarree !".into())
}

// --- ENTREE PRINCIPALE ---

/// Tue le processus PhotoRec encore en cours (fermeture de l'application).
fn kill_running_child(app_handle: &tauri::AppHandle) {
    let state = app_handle.state::<AppState>();
    let child = match state.child.lock() {
        Ok(mut slot) => slot.take(),
        Err(_) => None,
    };
    if let Some(child) = child {
        STOP_REQUESTED.store(true, Ordering::SeqCst);
        let _ = child.kill();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 1. Declenche l'UAC sur Windows avant de lancer Tauri
    #[cfg(windows)]
    check_admin();

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            get_sources,
            run_photorec,
            stop_photorec,
            get_scan_log,
            open_folder,
            open_release_page
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app_handle, event| {
        // Ne jamais laisser une analyse PhotoRec tourner apres la fermeture
        if matches!(
            event,
            tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit
        ) {
            kill_running_child(app_handle);
        }
    });
}

// --- TESTS ---

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> ScanState {
        let re = Regexes::new();
        let mut state = ScanState::default();
        update_scan_state(text, &mut state, &re);
        state
    }

    #[test]
    fn parse_ligne_de_pass() {
        let state = parse(
            "Pass 1 - Reading sector 5000/10000, 0/12 headers found\n\
             Elapsed time 0h00m17s - Estimated time to completion 2h30m59",
        );
        assert_eq!(state.pass, 1);
        assert_eq!(state.sector, 5000);
        assert_eq!(state.total_sectors, 10000);
        assert_eq!(state.percentage, 50);
        assert_eq!(state.eta, "2h30m59");
    }

    #[test]
    fn parse_compteur_de_fichiers() {
        assert_eq!(parse("1234 files found").files, 1234);
        assert_eq!(parse("42 fichiers recuperes").files, 42);
    }

    #[test]
    fn compteur_de_fichiers_ne_regresse_pas() {
        let re = Regexes::new();
        let mut state = ScanState::default();
        update_scan_state("500 files found", &mut state, &re);
        update_scan_state("120 files found", &mut state, &re);
        assert_eq!(state.files, 500);
    }

    #[test]
    fn eta_par_defaut_si_absent() {
        let state = parse("Pass 0 - Reading sector 1/2");
        assert_eq!(state.eta, "");
    }

    #[test]
    fn strip_ansi_supprime_les_sequences() {
        assert_eq!(strip_ansi("\x1b[2J\x1b[HHello"), "Hello");
        assert_eq!(strip_ansi("\x1b[1;32mOK\x1b[0m"), "OK");
        assert_eq!(strip_ansi("\x1b(BPhotoRec"), "PhotoRec");
        assert_eq!(strip_ansi("\x1b]0;titre\x07Suite"), "Suite");
    }

    #[test]
    fn destination_sur_le_meme_volume() {
        assert!(destination_is_on_source("\\\\.\\E:", "E:\\Backup"));
        assert!(destination_is_on_source("\\\\.\\e:", "e:/Backup"));
        assert!(!destination_is_on_source("\\\\.\\E:", "C:\\Backup"));
        // Un disque physique n'a pas de lettre : pas de blocage automatique
        assert!(!destination_is_on_source(
            "\\\\.\\PhysicalDrive1",
            "E:\\Backup"
        ));
    }
}
