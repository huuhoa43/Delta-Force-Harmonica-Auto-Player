use crate::config::APP_VERSION;
use serde_json::Value;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const GITHUB_API_LATEST: &str =
    "https://api.github.com/repos/huuhoa43/Delta-Force-Harmonica-Auto-Player/releases/latest";

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub version: String,
    pub download_url: Option<String>,
    pub html_url: String,
}

pub fn check_for_updates_async(slot: Arc<Mutex<Option<UpdateInfo>>>) {
    thread::spawn(move || {
        let mut cmd = Command::new("curl.exe");
        cmd.args(["-sL", "-m", "6", "-H", "User-Agent: DeltaForceHarmonica", GITHUB_API_LATEST]);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        let out = cmd.output();
        let Ok(out) = out else { return };
        if !out.status.success() {
            return;
        }
        let Ok(val) = serde_json::from_slice::<Value>(&out.stdout) else {
            return;
        };
        let Some(tag) = val.get("tag_name").and_then(|v| v.as_str()) else {
            return;
        };
        let clean_remote = tag.trim_start_matches(['v', 'V']);
        if is_newer(clean_remote, APP_VERSION) {
            let html_url = val
                .get("html_url")
                .and_then(|v| v.as_str())
                .unwrap_or("https://github.com/huuhoa43/Delta-Force-Harmonica-Auto-Player/releases/latest")
                .to_string();
            let download_url = val
                .get("assets")
                .and_then(|a| a.as_array())
                .and_then(|arr| {
                    arr.iter().find_map(|item| {
                        let name = item.get("name")?.as_str()?.to_lowercase();
                        if name.ends_with(".exe") {
                            item.get("browser_download_url")?.as_str().map(|s| s.to_string())
                        } else {
                            None
                        }
                    })
                });
            *slot.lock().unwrap() = Some(UpdateInfo {
                version: tag.to_string(),
                download_url,
                html_url,
            });
        }
    });
}

/// Tải bản .exe mới và tự thay thế file hiện tại rồi khởi động lại.
pub fn perform_self_update(info: &UpdateInfo) -> Result<String, String> {
    let Some(ref url) = info.download_url else {
        let _ = Command::new("cmd").args(["/C", "start", "", &info.html_url]).spawn();
        return Ok("Đã mở trang Releases để tải bản mới".into());
    };
    let cur_exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let new_exe = cur_exe.with_extension("new.exe");
    let mut dl_cmd = Command::new("curl.exe");
    dl_cmd.args(["-sL", "-o"]).arg(&new_exe).arg(url);
    #[cfg(windows)]
    dl_cmd.creation_flags(CREATE_NO_WINDOW);
    let status = dl_cmd
        .status()
        .map_err(|e| format!("Không chạy được curl.exe: {e}"))?;
    if !status.success() || !new_exe.exists() {
        return Err("Tải bản cập nhật thất bại".into());
    }

    let bat_path = cur_exe.with_extension("update.bat");
    let bat = format!(
        "@echo off\r\ntimeout /t 2 /nobreak >nul\r\nmove /Y \"{}\" \"{}\"\r\nstart \"\" \"{}\"\r\ndel \"%~f0\"\r\n",
        new_exe.display(),
        cur_exe.display(),
        cur_exe.display()
    );
    std::fs::write(&bat_path, bat).map_err(|e| e.to_string())?;
    Command::new("cmd")
        .args(["/C", "start", "/MIN", ""])
        .arg(&bat_path)
        .spawn()
        .map_err(|e| e.to_string())?;
    std::process::exit(0);
}

fn is_newer(remote: &str, local: &str) -> bool {
    let parse = |s: &str| -> Vec<u32> {
        s.split('.')
            .filter_map(|p| p.parse::<u32>().ok())
            .collect()
    };
    let r = parse(remote);
    let l = parse(local);
    let len = r.len().max(l.len());
    for i in 0..len {
        let rv = *r.get(i).unwrap_or(&0);
        let lv = *l.get(i).unwrap_or(&0);
        if rv != lv {
            return rv > lv;
        }
    }
    false
}
