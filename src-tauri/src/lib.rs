use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProfileOverview {
    id: String,
    name: String,
    path: String,
    history_count: i64,
    download_count: i64,
    cookie_count: i64,
    cache_bytes: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DashboardData {
    profiles: Vec<ProfileOverview>,
    total_history_count: i64,
    total_download_count: i64,
    total_cookie_count: i64,
    total_cache_bytes: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CleanupRequest {
    profile_ids: Vec<String>,
    clear_history: bool,
    clear_downloads: bool,
    clear_cookies: bool,
    clear_cache: bool,
    clear_site_storage: bool,
    clear_sessions: bool,
    close_chrome_first: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CleanupProfileResult {
    profile_id: String,
    attempted: usize,
    deleted: usize,
    failed: usize,
    warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CleanupResult {
    attempted: usize,
    deleted: usize,
    failed: usize,
    warnings: Vec<String>,
    profile_results: Vec<CleanupProfileResult>,
}

fn chrome_user_data_dir() -> Result<PathBuf, String> {
    let local_app_data = std::env::var("LOCALAPPDATA")
        .map_err(|_| "LOCALAPPDATA environment variable is not available.".to_string())?;
    Ok(Path::new(&local_app_data).join("Google").join("Chrome").join("User Data"))
}

fn read_profile_name(user_data_dir: &Path, profile_id: &str) -> Option<String> {
    let local_state_path = user_data_dir.join("Local State");
    let content = fs::read_to_string(local_state_path).ok()?;
    let json: serde_json::Value = serde_json::from_str(&content).ok()?;
    json.get("profile")
        .and_then(|v| v.get("info_cache"))
        .and_then(|v| v.get(profile_id))
        .and_then(|v| v.get("name"))
        .and_then(|v| v.as_str())
        .map(str::to_string)
}

fn list_profile_ids(user_data_dir: &Path) -> Result<Vec<String>, String> {
    let mut profile_ids = HashSet::new();
    profile_ids.insert("Default".to_string());

    let entries = fs::read_dir(user_data_dir)
        .map_err(|e| format!("Failed to scan Chrome profiles: {}", e))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name == "Default" || name.starts_with("Profile ") {
            profile_ids.insert(name.to_string());
        }
    }

    let mut list: Vec<String> = profile_ids.into_iter().collect();
    list.sort();
    Ok(list)
}

fn temp_copy_path(file_name: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("chrome_cleanup_{}_{}", stamp, file_name))
}

fn read_sqlite_count(db_path: &Path, query: &str) -> Option<i64> {
    if !db_path.exists() {
        return Some(0);
    }
    let file_name = db_path.file_name()?.to_string_lossy().to_string();
    let temp_path = temp_copy_path(&file_name);
    fs::copy(db_path, &temp_path).ok()?;
    let conn = Connection::open(temp_path.clone()).ok()?;
    let value = conn.query_row(query, [], |row| row.get::<_, i64>(0)).ok();
    let _ = fs::remove_file(temp_path);
    value
}

fn dir_size(path: &Path) -> u64 {
    if !path.exists() {
        return 0;
    }
    if path.is_file() {
        return fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    }
    let mut total = 0u64;
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            total += dir_size(&entry.path());
        }
    }
    total
}

fn profile_cache_bytes(user_data_dir: &Path, profile_dir: &Path) -> u64 {
    let targets = [
        profile_dir.join("Cache"),
        profile_dir.join("Code Cache"),
        profile_dir.join("GPUCache"),
        profile_dir.join("ShaderCache"),
        profile_dir.join("Service Worker").join("CacheStorage"),
        profile_dir.join("Service Worker").join("ScriptCache"),
        profile_dir.join("Media Cache"),
        user_data_dir.join("GrShaderCache"),
        user_data_dir.join("GraphiteDawnCache"),
    ];
    targets.iter().map(|p| dir_size(p)).sum()
}

#[tauri::command]
fn get_dashboard_data() -> Result<DashboardData, String> {
    let user_data_dir = chrome_user_data_dir()?;
    if !user_data_dir.exists() {
        return Err("Chrome user data directory was not found on this machine.".to_string());
    }

    let mut profiles = Vec::new();
    let mut total_history_count = 0i64;
    let mut total_download_count = 0i64;
    let mut total_cookie_count = 0i64;
    let mut total_cache_bytes = 0u64;

    for id in list_profile_ids(&user_data_dir)? {
        let profile_dir = user_data_dir.join(&id);
        let display_name = read_profile_name(&user_data_dir, &id).unwrap_or_else(|| id.clone());
        let name = if id == "Default" {
            format!("{} ({})", display_name, id)
        } else {
            display_name
        };

        let history_count = read_sqlite_count(
            &profile_dir.join("History"),
            "SELECT COUNT(1) FROM urls",
        )
        .unwrap_or(0);
        let download_count = read_sqlite_count(
            &profile_dir.join("History"),
            "SELECT COUNT(1) FROM downloads",
        )
        .unwrap_or(0);
        let cookie_count = read_sqlite_count(
            &profile_dir.join("Network").join("Cookies"),
            "SELECT COUNT(1) FROM cookies",
        )
        .or_else(|| read_sqlite_count(&profile_dir.join("Cookies"), "SELECT COUNT(1) FROM cookies"))
        .unwrap_or(0);
        let cache_bytes = profile_cache_bytes(&user_data_dir, &profile_dir);

        total_history_count += history_count;
        total_download_count += download_count;
        total_cookie_count += cookie_count;
        total_cache_bytes += cache_bytes;

        profiles.push(ProfileOverview {
            id: id.clone(),
            name,
            path: profile_dir.display().to_string(),
            history_count,
            download_count,
            cookie_count,
            cache_bytes,
        });
    }

    Ok(DashboardData {
        profiles,
        total_history_count,
        total_download_count,
        total_cookie_count,
        total_cache_bytes,
    })
}

fn delete_path(path: &Path, warnings: &mut Vec<String>) -> (usize, usize, usize) {
    if !path.exists() {
        return (0, 0, 0);
    }
    let target = path.display().to_string();
    let result = if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    match result {
        Ok(_) => (1, 1, 0),
        Err(e) => {
            warnings.push(format!("Failed to delete {}: {}", target, e));
            (1, 0, 1)
        }
    }
}

fn try_close_chrome() -> Result<(), String> {
    let output = Command::new("taskkill")
        .args(["/IM", "chrome.exe", "/F"])
        .output()
        .map_err(|e| format!("Failed to execute taskkill: {}", e))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let message = if stderr.trim().is_empty() {
        stdout
    } else {
        stderr
    };
    if message.to_lowercase().contains("not found") {
        return Ok(());
    }
    Err(format!("Could not close Chrome process: {}", message.trim()))
}

fn cleanup_single_profile(user_data_dir: &Path, profile_id: &str, request: &CleanupRequest) -> CleanupProfileResult {
    let profile_dir = user_data_dir.join(profile_id);
    let mut attempted = 0usize;
    let mut deleted = 0usize;
    let mut failed = 0usize;
    let mut warnings = Vec::new();

    if !profile_dir.exists() {
        return CleanupProfileResult {
            profile_id: profile_id.to_string(),
            attempted: 0,
            deleted: 0,
            failed: 1,
            warnings: vec![format!("Profile '{}' was not found.", profile_id)],
        };
    }

    let mut targets: Vec<PathBuf> = Vec::new();

    if request.clear_history {
        targets.extend([
            profile_dir.join("History"),
            profile_dir.join("History-journal"),
            profile_dir.join("Archived History"),
            profile_dir.join("Archived History-journal"),
            profile_dir.join("Visited Links"),
            profile_dir.join("Top Sites"),
            profile_dir.join("Top Sites-journal"),
        ]);
    }
    if request.clear_downloads {
        targets.extend([
            profile_dir.join("History"),
            profile_dir.join("History-journal"),
        ]);
    }
    if request.clear_cookies {
        targets.extend([
            profile_dir.join("Cookies"),
            profile_dir.join("Cookies-journal"),
            profile_dir.join("Network").join("Cookies"),
            profile_dir.join("Network").join("Cookies-journal"),
        ]);
    }
    if request.clear_cache {
        targets.extend([
            profile_dir.join("Cache"),
            profile_dir.join("Code Cache"),
            profile_dir.join("GPUCache"),
            profile_dir.join("ShaderCache"),
            profile_dir.join("Service Worker").join("CacheStorage"),
            profile_dir.join("Service Worker").join("ScriptCache"),
            profile_dir.join("Media Cache"),
            user_data_dir.join("GrShaderCache"),
            user_data_dir.join("GraphiteDawnCache"),
        ]);
    }
    if request.clear_site_storage {
        targets.extend([
            profile_dir.join("Local Storage"),
            profile_dir.join("Session Storage"),
            profile_dir.join("IndexedDB"),
            profile_dir.join("WebStorage"),
            profile_dir.join("Storage"),
            profile_dir.join("File System"),
            profile_dir.join("Service Worker").join("Database"),
        ]);
    }
    if request.clear_sessions {
        targets.extend([
            profile_dir.join("Sessions"),
            profile_dir.join("Current Session"),
            profile_dir.join("Current Tabs"),
            profile_dir.join("Last Session"),
            profile_dir.join("Last Tabs"),
        ]);
    }

    let mut dedup = HashSet::new();
    targets.retain(|p| dedup.insert(p.to_string_lossy().to_string()));

    for path in targets {
        let (a, d, f) = delete_path(&path, &mut warnings);
        attempted += a;
        deleted += d;
        failed += f;
    }

    if failed > 0 {
        warnings.push(
            "Some items were locked. Enable 'Close Chrome first' and run again for stronger cleanup."
                .to_string(),
        );
    }

    CleanupProfileResult {
        profile_id: profile_id.to_string(),
        attempted,
        deleted,
        failed,
        warnings,
    }
}

#[tauri::command]
fn cleanup_profiles(request: CleanupRequest) -> Result<CleanupResult, String> {
    if request.profile_ids.is_empty() {
        return Err("No profiles selected.".to_string());
    }
    let user_data_dir = chrome_user_data_dir()?;

    let mut warnings = Vec::new();
    if request.close_chrome_first {
        if let Err(err) = try_close_chrome() {
            warnings.push(err);
        }
    }

    let mut profile_results = Vec::new();
    let mut attempted = 0usize;
    let mut deleted = 0usize;
    let mut failed = 0usize;

    for profile_id in &request.profile_ids {
        let profile_result = cleanup_single_profile(&user_data_dir, profile_id, &request);
        attempted += profile_result.attempted;
        deleted += profile_result.deleted;
        failed += profile_result.failed;
        for warning in &profile_result.warnings {
            warnings.push(format!("{}: {}", profile_id, warning));
        }
        profile_results.push(profile_result);
    }

    Ok(CleanupResult {
        attempted,
        deleted,
        failed,
        warnings,
        profile_results,
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_dashboard_data, cleanup_profiles])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
