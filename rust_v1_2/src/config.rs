use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const APP_VERSION: &str = "2.1";
pub const CREDIT: &str = "huuhoa43";
const EMBEDDED_DEFAULT_CONFIG: &str = include_str!("../../config.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_speed")]
    pub speed_multiplier: f64,
    #[serde(default = "default_delay")]
    pub startup_delay_seconds: f64,
    #[serde(default = "default_true")]
    pub stop_on_focus_change: bool,
    #[serde(default)]
    pub loop_song: bool,
    #[serde(default = "default_hud_pos")]
    pub hud_x: f32,
    #[serde(default = "default_hud_pos")]
    pub hud_y: f32,
    #[serde(default = "default_hud_opacity")]
    pub hud_opacity: f32,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub favorites: Vec<String>,
    #[serde(default)]
    pub shuffle: bool,
    #[serde(default)]
    pub auto_playlist: bool,
    #[serde(default)]
    pub only_in_game: bool,
    #[serde(default)]
    pub humanize: bool,
    #[serde(default = "default_true")]
    pub combat_panic_stop: bool,
    #[serde(default = "default_true")]
    pub hotkey_beep: bool,
    #[serde(default)]
    pub arpeggio_mode: bool,
    #[serde(default)]
    pub song_tags: HashMap<String, String>,
    #[serde(default)]
    pub play_counts: HashMap<String, u32>,
    #[serde(default)]
    pub song_transpose: HashMap<String, i32>,
}

fn default_hud_pos() -> f32 {
    24.0
}
fn default_hud_opacity() -> f32 {
    0.90
}

fn default_speed() -> f64 {
    1.0
}
fn default_delay() -> f64 {
    1.0
}
fn default_true() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            speed_multiplier: 1.0,
            startup_delay_seconds: 1.0,
            stop_on_focus_change: true,
            loop_song: false,
            hud_x: 24.0,
            hud_y: 24.0,
            hud_opacity: 0.90,
            language: None,
            favorites: Vec::new(),
            shuffle: false,
            auto_playlist: false,
            only_in_game: false,
            humanize: false,
            combat_panic_stop: true,
            hotkey_beep: true,
            arpeggio_mode: false,
            song_tags: HashMap::new(),
            play_counts: HashMap::new(),
            song_transpose: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hotkeys {
    #[serde(default = "default_prev")]
    pub prev_song: String,
    #[serde(default = "default_next")]
    pub next_song: String,
    #[serde(default = "default_play")]
    pub play_pause: String,
    #[serde(default = "default_exit")]
    pub exit: String,
}

fn default_prev() -> String {
    "F6".into()
}
fn default_next() -> String {
    "F7".into()
}
fn default_play() -> String {
    "F8".into()
}
fn default_exit() -> String {
    "F9".into()
}

impl Default for Hotkeys {
    fn default() -> Self {
        Self {
            prev_song: default_prev(),
            next_song: default_next(),
            play_pause: default_play(),
            exit: default_exit(),
        }
    }
}

/// Một nốt/sự kiện: [note, hold_sec, gap_sec, mouse_buttons]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteEvent(pub String, pub f64, pub f64, pub Vec<String>);

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub settings: Settings,
    pub hotkeys: Hotkeys,
    pub note_map: HashMap<String, String>,
    pub songs: Vec<(String, Vec<NoteEvent>)>,
    raw_extra: Map<String, Value>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut note_map = HashMap::new();
        for (k, v) in [
            ("1", "z"),
            ("2", "x"),
            ("3", "c"),
            ("4", "v"),
            ("5", "b"),
            ("6", "n"),
            ("7", "m"),
            ("8", ","),
        ] {
            note_map.insert(k.to_string(), v.to_string());
        }
        Self {
            settings: Settings::default(),
            hotkeys: Hotkeys::default(),
            note_map,
            songs: vec![(
                "Demo Scale".to_string(),
                vec![
                    NoteEvent("1".into(), 0.25, 0.05, vec![]),
                    NoteEvent("2".into(), 0.25, 0.05, vec![]),
                    NoteEvent("3".into(), 0.25, 0.05, vec![]),
                    NoteEvent("4".into(), 0.25, 0.05, vec![]),
                    NoteEvent("5".into(), 0.25, 0.05, vec![]),
                    NoteEvent("6".into(), 0.25, 0.05, vec![]),
                    NoteEvent("7".into(), 0.25, 0.05, vec![]),
                    NoteEvent("8".into(), 0.35, 0.05, vec![]),
                ],
            )],
            raw_extra: Map::new(),
        }
    }
}

impl AppConfig {
    pub fn find_config_path() -> PathBuf {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let p = dir.join("config.json");
                if p.exists() {
                    return p;
                }
            }
        }
        let cwd = PathBuf::from("config.json");
        if cwd.exists() {
            return cwd;
        }
        let parent = PathBuf::from("../config.json");
        if parent.exists() {
            return parent;
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                return dir.join("config.json");
            }
        }
        cwd
    }

    /// Nếu chưa có config.json thì tự tạo file mặc định chứa sẵn 3 bài hát gốc rồi nạp lên.
    pub fn load_or_create(path: &Path) -> Result<(Self, bool), String> {
        if !path.exists() {
            let _ = fs::write(path, EMBEDDED_DEFAULT_CONFIG);
            let cfg = Self::load(path)?;
            return Ok((cfg, true));
        }
        Ok((Self::load(path)?, false))
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| format!("Không đọc được {}: {e}", path.display()))?;
        let root: Value = serde_json::from_str(&text).map_err(|e| format!("Lỗi cú pháp JSON: {e}"))?;
        let obj = root.as_object().ok_or("config.json phải là JSON object")?;

        let settings: Settings = obj
            .get("settings")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|e| format!("Lỗi settings: {e}"))?
            .unwrap_or_default();

        let hotkeys: Hotkeys = obj
            .get("hotkeys")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|e| format!("Lỗi hotkeys: {e}"))?
            .unwrap_or_default();

        let note_map: HashMap<String, String> = obj
            .get("note_map")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|e| format!("Lỗi note_map: {e}"))?
            .unwrap_or_else(|| AppConfig::default().note_map);

        let mut songs = Vec::new();
        if let Some(songs_obj) = obj.get("songs").and_then(|v| v.as_object()) {
            for (title, ev_val) in songs_obj {
                let events: Vec<NoteEvent> = serde_json::from_value(ev_val.clone())
                    .map_err(|e| format!("Lỗi bài '{title}': {e}"))?;
                if !events.is_empty() {
                    songs.push((title.clone(), events));
                }
            }
        }

        Ok(Self {
            settings,
            hotkeys,
            note_map,
            songs,
            raw_extra: obj.clone(),
        })
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let mut root = self.raw_extra.clone();
        root.insert("schema_version".into(), Value::from(1));
        root.insert("credit".into(), Value::from(CREDIT));
        root.insert(
            "settings".into(),
            serde_json::to_value(&self.settings).map_err(|e| e.to_string())?,
        );
        root.insert(
            "hotkeys".into(),
            serde_json::to_value(&self.hotkeys).map_err(|e| e.to_string())?,
        );
        root.insert(
            "note_map".into(),
            serde_json::to_value(&self.note_map).map_err(|e| e.to_string())?,
        );
        let mut songs_map = Map::new();
        for (title, events) in &self.songs {
            songs_map.insert(
                title.clone(),
                serde_json::to_value(events).map_err(|e| e.to_string())?,
            );
        }
        root.insert("songs".into(), Value::Object(songs_map));

        let pretty = serde_json::to_string_pretty(&Value::Object(root)).map_err(|e| e.to_string())?;
        fs::write(path, pretty).map_err(|e| format!("Không lưu được {}: {e}", path.display()))
    }

    pub fn total_duration(events: &[NoteEvent], speed: f64) -> f64 {
        let s = speed.max(0.1);
        events.iter().map(|e| (e.1 + e.2) / s).sum()
    }
}
