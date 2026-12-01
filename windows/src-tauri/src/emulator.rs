//! Emulator Android: memakai Android SDK & AVD yang sudah terpasang (Android Studio).
//! Tidak mengunduh apa pun; hanya membaca daftar AVD dan menjalankan emulator.

use crate::{run_blocking, spawn_session, RunOut, Sessions};
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, State};

const EXE: &str = if cfg!(windows) { ".exe" } else { "" };

fn emulator_exe(sdk: &Path) -> PathBuf {
    sdk.join("emulator").join(format!("emulator{EXE}"))
}

/// Lokasi SDK: ANDROID_HOME / ANDROID_SDK_ROOT, lalu lokasi bawaan Android Studio.
fn sdk_root(app: &AppHandle) -> Option<PathBuf> {
    let mut c: Vec<PathBuf> = ["ANDROID_HOME", "ANDROID_SDK_ROOT"]
        .iter()
        .filter_map(|k| std::env::var_os(k).map(PathBuf::from))
        .collect();
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        c.push(PathBuf::from(local).join("Android").join("Sdk"));
    }
    if let Ok(home) = app.path().home_dir() {
        c.push(home.join("AppData/Local/Android/Sdk"));
        c.push(home.join("Library/Android/sdk"));
        c.push(home.join("Android/Sdk"));
    }
    c.into_iter().find(|d| emulator_exe(d).is_file())
}

/// Lokasi AVD: ANDROID_AVD_HOME, ANDROID_USER_HOME\avd, lalu %USERPROFILE%\.android\avd.
fn avd_home(app: &AppHandle) -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("ANDROID_AVD_HOME") {
        return Some(PathBuf::from(d));
    }
    if let Some(d) = std::env::var_os("ANDROID_USER_HOME") {
        return Some(PathBuf::from(d).join("avd"));
    }
    app.path().home_dir().ok().map(|h| h.join(".android").join("avd"))
}

fn props(path: &Path) -> HashMap<String, String> {
    let text = std::fs::read(path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    text.lines()
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}

#[derive(Serialize)]
pub struct Avd {
    name: String,
    display: String,
    api: String,
    ram_mb: u32,
    cores: u32,
    play_store: bool,
    device: String,
    /// System image AVD ini masih ada di SDK.
    image_ok: bool,
    path: String,
}

#[derive(Serialize)]
pub struct EmuState {
    sdk: Option<String>,
    version: Option<String>,
    avd_home: Option<String>,
    avds: Vec<Avd>,
}

#[tauri::command]
pub fn emu_state(app: AppHandle) -> EmuState {
    let sdk = sdk_root(&app);
    let home = avd_home(&app);
    let version = sdk.as_ref().and_then(|s| props(&s.join("emulator/source.properties")).remove("Pkg.Revision"));
    let mut avds = vec![];
    if let Some(home) = &home {
        for entry in std::fs::read_dir(home).into_iter().flatten().flatten() {
            let file = entry.path();
            if file.extension().and_then(|e| e.to_str()) != Some("ini") {
                continue;
            }
            let name = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            let ini = props(&file);
            let dir = ini
                .get("path")
                .map(PathBuf::from)
                .filter(|p| p.is_dir())
                .or_else(|| ini.get("path.rel").map(|r| home.parent().unwrap_or(home).join(r)))
                .unwrap_or_else(|| home.join(format!("{name}.avd")));
            let cfg = props(&dir.join("config.ini"));
            if cfg.is_empty() {
                continue;
            }
            let sysdir = cfg.get("image.sysdir.1").cloned().unwrap_or_default();
            let image_ok = sdk.as_ref().map(|s| s.join(&sysdir).is_dir()).unwrap_or(false);
            let ram = cfg.get("hw.ramSize").map(|r| r.trim_end_matches(['M', 'm', 'B'])).and_then(|r| r.parse().ok());
            avds.push(Avd {
                display: cfg.get("avd.ini.displayname").cloned().unwrap_or_else(|| name.replace('_', " ")),
                api: cfg.get("target").or(ini.get("target")).cloned().unwrap_or_default().replace("android-", ""),
                ram_mb: ram.unwrap_or(2048),
                cores: cfg.get("hw.cpu.ncore").and_then(|c| c.parse().ok()).unwrap_or(2),
                play_store: cfg.get("PlayStore.enabled").map(|v| v == "true" || v == "yes").unwrap_or(false),
                device: cfg.get("hw.device.name").cloned().unwrap_or_default(),
                image_ok,
                path: dir.to_string_lossy().into_owned(),
                name,
            });
        }
    }
    avds.sort_by(|a, b| a.display.to_lowercase().cmp(&b.display.to_lowercase()));
    EmuState {
        sdk: sdk.map(|p| p.to_string_lossy().into_owned()),
        version,
        avd_home: home.map(|p| p.to_string_lossy().into_owned()),
        avds,
    }
}

/// `emulator -accel-check`: apakah akselerasi (WHPX / AEHD / HVF) bisa dipakai di PC ini.
#[tauri::command]
pub async fn emu_accel_check(app: AppHandle) -> Result<RunOut, String> {
    let sdk = sdk_root(&app).ok_or("no-sdk")?;
    let exe = emulator_exe(&sdk).to_string_lossy().into_owned();
    tauri::async_runtime::spawn_blocking(move || run_blocking(&exe, &["-accel-check".into()]))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn emu_start(
    app: AppHandle,
    sessions: State<Sessions>,
    name: String,
    cold_boot: bool,
    no_boot_anim: bool,
) -> Result<(), String> {
    let sdk = sdk_root(&app).ok_or("no-sdk")?;
    let exe = emulator_exe(&sdk).to_string_lossy().into_owned();
    let mut args: Vec<String> = vec!["-avd".into(), name.clone(), "-gpu".into(), "auto".into()];
    if no_boot_anim {
        args.push("-no-boot-anim".into());
    }
    if cold_boot {
        args.push("-no-snapshot-load".into());
    }
    let sdk_s = sdk.to_string_lossy().into_owned();
    let mut env = vec![("ANDROID_SDK_ROOT".to_string(), sdk_s.clone()), ("ANDROID_HOME".to_string(), sdk_s)];
    if let Some(h) = avd_home(&app) {
        env.push(("ANDROID_AVD_HOME".into(), h.to_string_lossy().into_owned()));
    }
    spawn_session(&app, &sessions, format!("emu|{name}"), "emulator", &exe, &args, &env)
}
