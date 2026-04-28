use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProfileInfo {
    id: String,
    name: String,
    path: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CleanupRequest {
    profile_id: String,
    clear_history: bool,
    clear_cookies: bool,
    clear_cache: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CleanupResult {
    attempted: usize,
    deleted: usize,
    failed: usize,
    warnings: Vec<String>,
    details: Vec<String>,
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

#[tauri::command]
fn list_profiles() -> Result<Vec<ProfileInfo>, String> {
    let user_data_dir = chrome_user_data_dir()?;
    if !user_data_dir.exists() {
        return Err("Chrome user data directory was not found on this machine.".to_string());
    }

    let mut profile_ids = HashSet::new();
    profile_ids.insert("Default".to_string());

    let entries = fs::read_dir(&user_data_dir)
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

    let mut profiles: Vec<ProfileInfo> = profile_ids
        .into_iter()
        .map(|id| {
            let display_name = read_profile_name(&user_data_dir, &id).unwrap_or_else(|| id.clone());
            let name = if id == "Default" {
                format!("{} ({})", display_name, id)
            } else {
                display_name
            };
            ProfileInfo {
                id: id.clone(),
                name,
                path: user_data_dir.join(&id).display().to_string(),
            }
        })
        .collect();

    profiles.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(profiles)
}

fn delete_path(path: &Path, details: &mut Vec<String>, warnings: &mut Vec<String>) -> (usize, usize, usize) {
    if !path.exists() {
        return (1, 0, 0);
    }

    let target = path.display().to_string();
    let result = if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };

    match result {
        Ok(_) => {
            details.push(format!("Deleted {}", target));
            (1, 1, 0)
        }
        Err(e) => {
            let msg = format!("Failed to delete {}: {}", target, e);
            details.push(msg.clone());
            warnings.push(msg);
            (1, 0, 1)
        }
    }
}

#[tauri::command]
fn cleanup_profile(request: CleanupRequest) -> Result<CleanupResult, String> {
    let user_data_dir = chrome_user_data_dir()?;
    let profile_dir = user_data_dir.join(&request.profile_id);
    if !profile_dir.exists() {
        return Err(format!(
            "Selected profile '{}' does not exist.",
            request.profile_id
        ));
    }

    let mut attempted = 0usize;
    let mut deleted = 0usize;
    let mut failed = 0usize;
    let mut warnings = Vec::new();
    let mut details = Vec::new();

    if request.clear_history {
        let history_targets = [
            profile_dir.join("History"),
            profile_dir.join("History-journal"),
            profile_dir.join("Archived History"),
            profile_dir.join("Archived History-journal"),
            profile_dir.join("Visited Links"),
        ];

        for path in history_targets {
            let (a, d, f) = delete_path(&path, &mut details, &mut warnings);
            attempted += a;
            deleted += d;
            failed += f;
        }
    }

    if request.clear_cookies {
        let cookie_targets = [
            profile_dir.join("Cookies"),
            profile_dir.join("Cookies-journal"),
            profile_dir.join("Network").join("Cookies"),
            profile_dir.join("Network").join("Cookies-journal"),
        ];

        for path in cookie_targets {
            let (a, d, f) = delete_path(&path, &mut details, &mut warnings);
            attempted += a;
            deleted += d;
            failed += f;
        }
    }

    if request.clear_cache {
        let cache_targets = [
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

        for path in cache_targets {
            let (a, d, f) = delete_path(&path, &mut details, &mut warnings);
            attempted += a;
            deleted += d;
            failed += f;
        }
    }

    if failed > 0 {
        warnings.push(
            "Some files could not be deleted. Close all Chrome windows and run cleanup again."
                .to_string(),
        );
    }

    Ok(CleanupResult {
        attempted,
        deleted,
        failed,
        warnings,
        details,
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![list_profiles, cleanup_profile])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
