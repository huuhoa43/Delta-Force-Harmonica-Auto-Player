use crate::config::{AppConfig, NoteEvent};
use crate::win32;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayState {
    Idle,
    Countdown,
    Playing,
    Paused,
}

#[derive(Debug, Clone)]
pub struct PlaybackSnapshot {
    pub state: PlayState,
    pub song_title: String,
    pub current_note: String,
    pub elapsed_sec: f64,
    pub total_sec: f64,
    pub countdown_sec: f64,
    pub finished_naturally: bool,
    pub status_msg: String,
}

impl Default for PlaybackSnapshot {
    fn default() -> Self {
        Self {
            state: PlayState::Idle,
            song_title: String::new(),
            current_note: "-".into(),
            elapsed_sec: 0.0,
            total_sec: 0.0,
            countdown_sec: 0.0,
            finished_naturally: false,
            status_msg: "Sẵn sàng — Nhấn F8 hoặc nút Play".into(),
        }
    }
}

pub struct PlayerEngine {
    pub snapshot: Arc<Mutex<PlaybackSnapshot>>,
    stop_flag: Arc<AtomicBool>,
    pause_flag: Arc<AtomicBool>,
}

impl PlayerEngine {
    pub fn new() -> Self {
        Self {
            snapshot: Arc::new(Mutex::new(PlaybackSnapshot::default())),
            stop_flag: Arc::new(AtomicBool::new(false)),
            pause_flag: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_active(&self) -> bool {
        let s = self.snapshot.lock().unwrap();
        matches!(s.state, PlayState::Countdown | PlayState::Playing | PlayState::Paused)
    }

    pub fn toggle_pause(&self) {
        let mut s = self.snapshot.lock().unwrap();
        match s.state {
            PlayState::Playing => {
                self.pause_flag.store(true, Ordering::SeqCst);
                s.state = PlayState::Paused;
                s.status_msg = "Đang tạm dừng — Nhấn F8 để tiếp tục".into();
            }
            PlayState::Paused => {
                self.pause_flag.store(false, Ordering::SeqCst);
                s.state = PlayState::Playing;
                s.status_msg = "Đang phát...".into();
            }
            _ => {}
        }
    }

    pub fn stop(&self, reason: &str) {
        self.stop_flag.store(true, Ordering::SeqCst);
        self.pause_flag.store(false, Ordering::SeqCst);
        let mut s = self.snapshot.lock().unwrap();
        s.state = PlayState::Idle;
        s.current_note = "-".into();
        s.status_msg = reason.to_string();
    }

    pub fn start(&self, title: String, events: Vec<NoteEvent>, cfg: &AppConfig) {
        self.stop("Khởi động bài mới...");
        thread::sleep(Duration::from_millis(20));

        self.stop_flag.store(false, Ordering::SeqCst);
        self.pause_flag.store(false, Ordering::SeqCst);

        let snap = Arc::clone(&self.snapshot);
        let stop_flag = Arc::clone(&self.stop_flag);
        let pause_flag = Arc::clone(&self.pause_flag);

        let speed = cfg.settings.speed_multiplier.clamp(0.25, 4.0);
        let delay = cfg.settings.startup_delay_seconds.clamp(0.0, 10.0);
        let stop_on_focus = cfg.settings.stop_on_focus_change;
        let loop_song = cfg.settings.loop_song;
        let humanize = cfg.settings.humanize;
        let panic_stop = cfg.settings.combat_panic_stop;
        let transpose = *cfg.settings.song_transpose.get(&title).unwrap_or(&0);
        let note_map: HashMap<String, String> = cfg.note_map.clone();
        let total_sec = AppConfig::total_duration(&events, speed);

        thread::spawn(move || {
            {
                let mut s = snap.lock().unwrap();
                s.state = PlayState::Countdown;
                s.song_title = title.clone();
                s.elapsed_sec = 0.0;
                s.total_sec = total_sec;
                s.countdown_sec = delay;
                s.finished_naturally = false;
                s.status_msg = format!("Chuẩn bị phát sau {:.1}s...", delay);
            }

            // Chờ startup_delay_seconds (cập nhật countdown_sec cho Mini HUD)
            let wait_start = Instant::now();
            while wait_start.elapsed().as_secs_f64() < delay {
                if stop_flag.load(Ordering::SeqCst) {
                    return;
                }
                let rem = (delay - wait_start.elapsed().as_secs_f64()).max(0.0);
                snap.lock().unwrap().countdown_sec = rem;
                thread::sleep(Duration::from_millis(20));
            }
            snap.lock().unwrap().countdown_sec = 0.0;

            let target_hwnd = win32::foreground_hwnd();
            let mut held_mouse: HashSet<String> = HashSet::new();
            let mut held_key: Option<String> = None;

            let release_all = |hk: &mut Option<String>, hm: &mut HashSet<String>| {
                if let Some(k) = hk.take() {
                    win32::send_key(&k, false);
                }
                for b in hm.drain() {
                    win32::send_mouse(&b, false);
                }
            };

            loop {
                {
                    let mut s = snap.lock().unwrap();
                    s.state = PlayState::Playing;
                    s.elapsed_sec = 0.0;
                    s.status_msg = "Đang phát...".into();
                }

                let song_start = Instant::now();
                let mut paused_total = Duration::ZERO;
                let mut timeline = 0.0f64;

                let mut idx_seed: u64 = 1;
                for ev in &events {
                    if stop_flag.load(Ordering::SeqCst) {
                        release_all(&mut held_key, &mut held_mouse);
                        return;
                    }

                    // Combat Panic Stop: vừa chạm phím 1/2/3 rút súng là dừng kèn ngay
                    if panic_stop && win32::is_combat_panic_key_down() {
                        release_all(&mut held_key, &mut held_mouse);
                        let mut s = snap.lock().unwrap();
                        s.state = PlayState::Idle;
                        s.current_note = "-".into();
                        s.status_msg = "Dừng khẩn cấp (Combat Panic 1/2/3)".into();
                        return;
                    }

                    // Xử lý Pause
                    if pause_flag.load(Ordering::SeqCst) {
                        release_all(&mut held_key, &mut held_mouse);
                        let p_start = Instant::now();
                        while pause_flag.load(Ordering::SeqCst) {
                            if stop_flag.load(Ordering::SeqCst) {
                                return;
                            }
                            thread::sleep(Duration::from_millis(15));
                        }
                        paused_total += p_start.elapsed();
                    }

                    // Kiểm tra đổi cửa sổ (Alt+Tab)
                    if stop_on_focus && target_hwnd != 0 && win32::foreground_hwnd() != target_hwnd {
                        release_all(&mut held_key, &mut held_mouse);
                        let mut s = snap.lock().unwrap();
                        s.state = PlayState::Idle;
                        s.current_note = "-".into();
                        s.status_msg = "Đã tự dừng (Alt+Tab rời cửa sổ)".into();
                        return;
                    }

                    // Humanize nhẹ (±5..10ms) cho tiếng kèn tự nhiên
                    let jitter = if humanize {
                        idx_seed = idx_seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                        let r = ((idx_seed >> 33) % 21) as f64 - 10.0; // -10..+10ms
                        r / 1000.0
                    } else {
                        0.0
                    };
                    let hold_sec = (ev.1 / speed + jitter).max(0.015);
                    let gap_sec = (ev.2 / speed).max(0.0);
                    let is_rest = ev.0.eq_ignore_ascii_case("REST");

                    // Áp dụng dịch tông riêng của bài hát nếu có
                    let (note_token, trans_btns) = if !is_rest && transpose != 0 {
                        transpose_note(&ev.0, &ev.3, transpose)
                    } else {
                        (ev.0.clone(), ev.3.clone())
                    };

                    // Đồng bộ nút chuột giữ liên tục
                    let desired: HashSet<String> = trans_btns.iter().map(|b| b.to_uppercase()).collect();
                    let to_release: Vec<String> = held_mouse.difference(&desired).cloned().collect();
                    for b in to_release {
                        win32::send_mouse(&b, false);
                        held_mouse.remove(&b);
                    }
                    let to_press: Vec<String> = desired.difference(&held_mouse).cloned().collect();
                    for b in to_press {
                        win32::send_mouse(&b, true);
                        held_mouse.insert(b);
                    }

                    let mapped_key = if is_rest {
                        None
                    } else {
                        Some(note_map.get(&note_token).cloned().unwrap_or_else(|| note_token.clone()))
                    };

                    if let Some(ref k) = mapped_key {
                        win32::send_key(k, true);
                        held_key = Some(k.clone());
                    }

                    {
                        let mut s = snap.lock().unwrap();
                        s.current_note = if is_rest { "REST".into() } else { ev.0.clone() };
                        s.elapsed_sec = timeline;
                    }

                    // Chờ hết thời gian giữ phím (timeline tuyệt đối, không trôi nhịp)
                    timeline += hold_sec;
                    if !sleep_until_timeline(
                        song_start,
                        paused_total,
                        timeline,
                        &stop_flag,
                        &pause_flag,
                        stop_on_focus,
                        target_hwnd,
                    ) {
                        release_all(&mut held_key, &mut held_mouse);
                        if stop_on_focus && target_hwnd != 0 && win32::foreground_hwnd() != target_hwnd {
                            let mut s = snap.lock().unwrap();
                            s.state = PlayState::Idle;
                            s.current_note = "-".into();
                            s.status_msg = "Đã tự dừng (Alt+Tab rời cửa sổ)".into();
                        }
                        return;
                    }

                    if let Some(k) = held_key.take() {
                        win32::send_key(&k, false);
                    }

                    if gap_sec > 0.0 {
                        timeline += gap_sec;
                        if !sleep_until_timeline(
                            song_start,
                            paused_total,
                            timeline,
                            &stop_flag,
                            &pause_flag,
                            stop_on_focus,
                            target_hwnd,
                        ) {
                            release_all(&mut held_key, &mut held_mouse);
                            return;
                        }
                    }
                }

                release_all(&mut held_key, &mut held_mouse);
                if !loop_song || stop_flag.load(Ordering::SeqCst) {
                    break;
                }
            }

            let mut s = snap.lock().unwrap();
            s.state = PlayState::Idle;
            s.current_note = "-".into();
            s.elapsed_sec = total_sec;
            s.finished_naturally = true;
            s.status_msg = "Hoàn thành bài hát!".into();
        });
    }
}

fn transpose_note(note: &str, buttons: &[String], shift: i32) -> (String, Vec<String>) {
    let base = match note.trim().to_lowercase().as_str() {
        "1" | "z" => 0,
        "2" | "x" => 2,
        "3" | "c" => 4,
        "4" | "v" => 5,
        "5" | "b" => 7,
        "6" | "n" => 9,
        "7" | "m" => 11,
        "8" | "," => 12,
        _ => return (note.to_string(), buttons.to_vec()),
    };
    let mut off = base;
    for b in buttons {
        match b.to_uppercase().as_str() {
            "LEFT" => off -= 12,
            "RIGHT" => off += 12,
            "MIDDLE" => off += 1,
            _ => {}
        }
    }
    off += shift;
    while off < -12 { off += 12; }
    while off > 25 { off -= 12; }
    let (n, mid) = if off == 25 {
        ("8", true)
    } else if off == 24 {
        ("8", false)
    } else {
        match off.rem_euclid(12) {
            0 => ("1", false), 1 => ("1", true), 2 => ("2", false), 3 => ("2", true),
            4 => ("3", false), 5 => ("4", false), 6 => ("4", true), 7 => ("5", false),
            8 => ("5", true), 9 => ("6", false), 10 => ("6", true), _ => ("7", false),
        }
    };
    let mut out = Vec::new();
    if off < 0 { out.push("LEFT".into()); } else if off >= 12 { out.push("RIGHT".into()); }
    if mid { out.push("MIDDLE".into()); }
    (n.to_string(), out)
}

fn sleep_until_timeline(
    start: Instant,
    paused: Duration,
    target_sec: f64,
    stop_flag: &AtomicBool,
    pause_flag: &AtomicBool,
    stop_on_focus: bool,
    target_hwnd: isize,
) -> bool {
    loop {
        if stop_flag.load(Ordering::SeqCst) {
            return false;
        }
        if pause_flag.load(Ordering::SeqCst) {
            return true;
        }
        if stop_on_focus && target_hwnd != 0 && win32::foreground_hwnd() != target_hwnd {
            return false;
        }
        let now_sec = start.elapsed().saturating_sub(paused).as_secs_f64();
        let rem = target_sec - now_sec;
        if rem <= 0.0 {
            return true;
        }
        let step = rem.min(0.01);
        thread::sleep(Duration::from_secs_f64(step));
    }
}
