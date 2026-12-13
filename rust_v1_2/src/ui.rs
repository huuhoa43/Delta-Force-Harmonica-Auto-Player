use crate::audio::AudioPreview;
use crate::config::{AppConfig, NoteEvent, APP_VERSION, CREDIT};
use crate::engine::{PlayState, PlayerEngine};
use crate::midi::{self, MidiTrackInfo};
use crate::recorder::LiveRecorder;
use crate::share;
use crate::tray::SystemTray;
use crate::updater::{self, UpdateInfo};
use crate::win32;
use eframe::egui::{self, Color32, ColorImage, Pos2, Rect, RichText, Rounding, Stroke, TextureHandle, Vec2};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const BANNER_PNG: &[u8] = include_bytes!("../assets/harmonica_banner.png");
const TAGS: [&str; 4] = ["Meme", "Anime", "Nhạc Việt", "Chill"];

// Bảng màu Obsidian & Burnished Copper/Gold
const BG_OBSIDIAN: Color32 = Color32::from_rgb(0x0B, 0x0A, 0x09);
const BG_PANEL: Color32 = Color32::from_rgb(0x13, 0x11, 0x0F);
const BG_CARD: Color32 = Color32::from_rgb(0x1B, 0x17, 0x14);
const BG_SURFACE: Color32 = Color32::from_rgb(0x26, 0x20, 0x1B);
const GOLD_BRIGHT: Color32 = Color32::from_rgb(0xE8, 0xAE, 0x68);
const COPPER_ACCENT: Color32 = Color32::from_rgb(0xC8, 0x8A, 0x4B);
const COPPER_DIM: Color32 = Color32::from_rgb(0x4E, 0x3A, 0x26);
const DANGER_RED: Color32 = Color32::from_rgb(0xC5, 0x30, 0x30);
const TEXT_CREAM: Color32 = Color32::from_rgb(0xF5, 0xEF, 0xE6);
const TEXT_MUTED: Color32 = Color32::from_rgb(0x9C, 0x8F, 0x80);
const SUCCESS_GREEN: Color32 = Color32::from_rgb(0x4A, 0xDE, 0x80);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lang {
    Vi,
    En,
}

impl Lang {
    fn from_code(code: &str) -> Option<Self> {
        match code.to_lowercase().as_str() {
            "vi" => Some(Lang::Vi),
            "en" => Some(Lang::En),
            _ => None,
        }
    }
    fn code(self) -> &'static str {
        match self {
            Lang::Vi => "vi",
            Lang::En => "en",
        }
    }
    fn t<'a>(self, vi: &'a str, en: &'a str) -> &'a str {
        match self {
            Lang::Vi => vi,
            Lang::En => en,
        }
    }
}

struct UndoDeleted {
    index: usize,
    title: String,
    events: Vec<NoteEvent>,
    was_fav: bool,
    tag: Option<String>,
    deleted_at: Instant,
}

#[derive(Clone)]
struct PendingMidiImport {
    path: PathBuf,
    tracks: Vec<MidiTrackInfo>,
}

#[derive(Clone)]
struct PendingDuplicate {
    title: String,
    events: Vec<NoteEvent>,
}

pub struct HarmonicaApp {
    config_path: PathBuf,
    config: AppConfig,
    engine: PlayerEngine,
    audio: AudioPreview,
    tray: SystemTray,
    recorder: LiveRecorder,
    selected_idx: usize,
    search_query: String,
    tag_filter: String,
    show_hud: bool,
    hud_edit_mode: bool,
    last_hud_opacity: f32,
    hud_pos_shared: Arc<Mutex<(f32, f32)>>,
    lang: Option<Lang>,
    banner_tex: Option<TextureHandle>,
    toast_msg: Option<String>,
    // Modals & Editors
    show_import_modal: bool,
    import_code_buf: String,
    show_settings_modal: bool,
    show_guide_modal: bool,
    show_editor_modal: bool,
    confirm_delete_title: Option<String>,
    undo_deleted: Option<UndoDeleted>,
    renaming_buf: Option<String>,
    pending_midi: Option<PendingMidiImport>,
    pending_dup: Option<PendingDuplicate>,
    // Update & Shuffle
    update_info: Arc<Mutex<Option<UpdateInfo>>>,
    rng_seed: u64,
    prev_down: bool,
    next_down: bool,
    play_down: bool,
    stop_down: bool,
}

impl HarmonicaApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_vietnamese_fonts(&cc.egui_ctx);
        apply_obsidian_gold_theme(&cc.egui_ctx);

        let banner_tex = load_banner_texture(&cc.egui_ctx);
        let config_path = AppConfig::find_config_path();
        let (config, toast) = match AppConfig::load_or_create(&config_path) {
            Ok((c, created)) => {
                let song_count = c.songs.len();
                (
                    c,
                    if created {
                        Some(format!("Đã tự tạo config.json mặc định ({song_count} bài hát)"))
                    } else {
                        None
                    },
                )
            }
            Err(err) => (AppConfig::default(), Some(format!("Default config ({err})"))),
        };

        let saved_lang = config
            .settings
            .language
            .as_deref()
            .and_then(Lang::from_code);

        let hud_pos_shared = Arc::new(Mutex::new((
            config.settings.hud_x,
            config.settings.hud_y,
        )));

        let update_info = Arc::new(Mutex::new(None));
        updater::check_for_updates_async(Arc::clone(&update_info));

        Self {
            config_path,
            config,
            engine: PlayerEngine::new(),
            audio: AudioPreview::new(),
            tray: SystemTray::new(),
            recorder: LiveRecorder::new(),
            selected_idx: 0,
            search_query: String::new(),
            tag_filter: String::new(),
            show_hud: false,
            hud_edit_mode: false,
            last_hud_opacity: -1.0,
            hud_pos_shared,
            lang: saved_lang,
            banner_tex,
            toast_msg: toast,
            show_import_modal: false,
            import_code_buf: String::new(),
            show_settings_modal: false,
            show_guide_modal: false,
            show_editor_modal: false,
            confirm_delete_title: None,
            undo_deleted: None,
            renaming_buf: None,
            pending_midi: None,
            pending_dup: None,
            update_info,
            rng_seed: 0x1234_5678_9ABC_DEF0,
            prev_down: false,
            next_down: false,
            play_down: false,
            stop_down: false,
        }
    }

    fn set_language(&mut self, l: Lang) {
        self.lang = Some(l);
        self.config.settings.language = Some(l.code().to_string());
        let _ = self.config.save(&self.config_path);
    }

    fn beep_if_enabled(&self) {
        if self.config.settings.hotkey_beep {
            self.audio.beep();
        }
    }

    fn poll_global_hotkeys(&mut self, l: Lang) {
        // Chỉ bật phím tắt khi đang trong game Delta Force (nếu bật tùy chọn)
        if self.config.settings.only_in_game && !win32::is_delta_force_focused() {
            return;
        }
        let check = |key: &str, was_down: &mut bool| -> bool {
            let down = win32::parse_vk(key).map(win32::is_key_down).unwrap_or(false);
            let triggered = down && !*was_down;
            *was_down = down;
            triggered
        };

        if check(&self.config.hotkeys.prev_song.clone(), &mut self.prev_down) {
            self.beep_if_enabled();
            self.select_prev();
        }
        if check(&self.config.hotkeys.next_song.clone(), &mut self.next_down) {
            self.beep_if_enabled();
            self.select_next();
        }
        if check(&self.config.hotkeys.play_pause.clone(), &mut self.play_down) {
            self.beep_if_enabled();
            self.toggle_play_pause();
        }
        if check(&self.config.hotkeys.exit.clone(), &mut self.stop_down) {
            self.beep_if_enabled();
            self.audio.stop();
            self.engine
                .stop(l.t("Đã dừng khẩn cấp (Hotkey)", "Emergency stopped (Hotkey)"));
        }
    }

    fn select_prev(&mut self) {
        if !self.config.songs.is_empty() {
            if self.engine.is_active() {
                self.engine.stop("Chuyển bài...");
            }
            self.audio.stop();
            self.selected_idx = if self.selected_idx == 0 {
                self.config.songs.len() - 1
            } else {
                self.selected_idx - 1
            };
            self.sync_selected_to_snapshot();
        }
    }

    fn select_next(&mut self) {
        if !self.config.songs.is_empty() {
            if self.engine.is_active() {
                self.engine.stop("Chuyển bài...");
            }
            self.audio.stop();
            if self.config.settings.shuffle && self.config.songs.len() > 1 {
                self.rng_seed = self.rng_seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let mut next = (self.rng_seed >> 33) as usize % self.config.songs.len();
                if next == self.selected_idx {
                    next = (next + 1) % self.config.songs.len();
                }
                self.selected_idx = next;
            } else {
                self.selected_idx = (self.selected_idx + 1) % self.config.songs.len();
            }
            self.sync_selected_to_snapshot();
        }
    }

    fn sync_selected_to_snapshot(&self) {
        if let Some((title, events)) = self.config.songs.get(self.selected_idx) {
            let mut s = self.engine.snapshot.lock().unwrap();
            s.song_title = title.clone();
            s.elapsed_sec = 0.0;
            s.total_sec = AppConfig::total_duration(events, self.config.settings.speed_multiplier);
        }
    }

    fn toggle_play_pause(&mut self) {
        self.audio.stop();
        if self.engine.is_active() {
            self.engine.toggle_pause();
        } else if let Some((title, events)) = self.config.songs.get(self.selected_idx).cloned() {
            // Tăng thống kê lượt phát (Play Counter)
            *self.config.settings.play_counts.entry(title.clone()).or_insert(0) += 1;
            let _ = self.config.save(&self.config_path);
            self.engine.start(title, events, &self.config);
        }
    }

    fn toggle_favorite(&mut self, title: &str) {
        if let Some(pos) = self.config.settings.favorites.iter().position(|t| t == title) {
            self.config.settings.favorites.remove(pos);
        } else {
            self.config.settings.favorites.push(title.to_string());
        }
        let _ = self.config.save(&self.config_path);
    }

    fn perform_delete_selected(&mut self, l: Lang) {
        if self.config.songs.is_empty() || self.selected_idx >= self.config.songs.len() {
            return;
        }
        self.audio.stop();
        if self.engine.is_active() {
            self.engine.stop(l.t("Đã dừng để xóa bài", "Stopped to delete song"));
        }
        let idx = self.selected_idx;
        let (title, events) = self.config.songs.remove(idx);
        let was_fav = self.config.settings.favorites.contains(&title);
        self.config.settings.favorites.retain(|t| t != &title);
        let tag = self.config.settings.song_tags.remove(&title);

        if self.selected_idx >= self.config.songs.len() && !self.config.songs.is_empty() {
            self.selected_idx = self.config.songs.len() - 1;
        }
        let _ = self.config.save(&self.config_path);
        self.sync_selected_to_snapshot();

        // Lưu bộ đệm khôi phục trong 2 giây
        self.undo_deleted = Some(UndoDeleted {
            index: idx,
            title: title.clone(),
            events,
            was_fav,
            tag,
            deleted_at: Instant::now(),
        });
        self.toast_msg = Some(match l {
            Lang::Vi => format!("Đã xóa '{title}' — Bấm Hoàn tác trong 2s nếu đổi ý!"),
            Lang::En => format!("Deleted '{title}' — Click Undo within 2s!"),
        });
    }

    fn undo_delete(&mut self, l: Lang) {
        if let Some(u) = self.undo_deleted.take() {
            let pos = u.index.min(self.config.songs.len());
            self.config.songs.insert(pos, (u.title.clone(), u.events));
            if u.was_fav {
                self.config.settings.favorites.push(u.title.clone());
            }
            if let Some(tag) = u.tag {
                self.config.settings.song_tags.insert(u.title.clone(), tag);
            }
            self.selected_idx = pos;
            let _ = self.config.save(&self.config_path);
            self.sync_selected_to_snapshot();
            self.toast_msg = Some(match l {
                Lang::Vi => format!("Đã khôi phục bài '{}'!", u.title),
                Lang::En => format!("Restored '{}'!", u.title),
            });
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context, l: Lang) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        for path in dropped {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();
            if ext == "mid" || ext == "midi" {
                match midi::list_midi_tracks(&path) {
                    Ok(tracks) if tracks.len() > 1 => {
                        self.pending_midi = Some(PendingMidiImport { path, tracks });
                    }
                    _ => self.import_midi_with_track(&path, None, l),
                }
            }
        }
    }

    fn import_midi_with_track(&mut self, path: &PathBuf, track: Option<usize>, l: Lang) {
        match midi::parse_midi_file_opts(path, track, self.config.settings.arpeggio_mode) {
            Ok((title, events)) => {
                // Tự động phát hiện bài trùng tên
                if self.config.songs.iter().any(|(t, _)| t == &title) {
                    self.pending_dup = Some(PendingDuplicate { title, events });
                } else {
                    let count = events.len();
                    self.upsert_song(title.clone(), events);
                    self.toast_msg = Some(match l {
                        Lang::Vi => format!("Đã nhập MIDI '{title}' ({count} nốt, đã Auto-Trim)"),
                        Lang::En => format!("Imported MIDI '{title}' ({count} notes, Auto-Trimmed)"),
                    });
                }
            }
            Err(err) => {
                self.toast_msg = Some(match l {
                    Lang::Vi => format!("Lỗi nhập MIDI: {err}"),
                    Lang::En => format!("MIDI import error: {err}"),
                });
            }
        }
    }

    fn upsert_song(&mut self, title: String, events: Vec<NoteEvent>) {
        if let Some(pos) = self.config.songs.iter().position(|(t, _)| t == &title) {
            self.config.songs[pos] = (title, events);
            self.selected_idx = pos;
        } else {
            self.config.songs.push((title, events));
            self.selected_idx = self.config.songs.len() - 1;
        }
        let _ = self.config.save(&self.config_path);
        self.sync_selected_to_snapshot();
    }

    fn render_language_gate(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG_OBSIDIAN).inner_margin(24.0))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(34.0);
                    if let Some(ref tex) = self.banner_tex {
                        ui.image((tex.id(), Vec2::new(280.0, 91.0)));
                    }
                    ui.add_space(18.0);
                    ui.label(RichText::new("DELTA FORCE HARMONICA").color(GOLD_BRIGHT).strong().size(22.0));
                    ui.add_space(4.0);
                    ui.label(RichText::new(format!("v{APP_VERSION}  ·  by {CREDIT}")).color(TEXT_MUTED).monospace().size(12.0));
                    ui.add_space(26.0);
                    ui.label(RichText::new("Chọn ngôn ngữ  /  Select Language").color(TEXT_CREAM).size(15.0));
                    ui.add_space(18.0);
                    ui.allocate_ui(Vec2::new(420.0, 96.0), |ui| {
                        ui.columns(2, |cols| {
                            let vi_btn = egui::Button::new(RichText::new("Tiếng Việt\nGiao diện Tiếng Việt").color(BG_OBSIDIAN).strong().size(15.0))
                                .fill(GOLD_BRIGHT)
                                .stroke(Stroke::new(1.5_f32, COPPER_ACCENT))
                                .rounding(Rounding::same(10.0));
                            if cols[0].add_sized(Vec2::new(196.0, 76.0), vi_btn).clicked() {
                                self.set_language(Lang::Vi);
                            }
                            let en_btn = egui::Button::new(RichText::new("English\nEnglish Interface").color(TEXT_CREAM).strong().size(15.0))
                                .fill(BG_CARD)
                                .stroke(Stroke::new(1.5_f32, COPPER_ACCENT))
                                .rounding(Rounding::same(10.0));
                            if cols[1].add_sized(Vec2::new(196.0, 76.0), en_btn).clicked() {
                                self.set_language(Lang::En);
                            }
                        });
                    });
                });
            });
    }

    fn render_hud_overlay(&mut self, ctx: &egui::Context, snap: &crate::engine::PlaybackSnapshot, l: Lang) {
        if !self.show_hud {
            return;
        }
        {
            let (hx, hy) = *self.hud_pos_shared.lock().unwrap();
            if (hx - self.config.settings.hud_x).abs() > 1.0 || (hy - self.config.settings.hud_y).abs() > 1.0 {
                self.config.settings.hud_x = hx;
                self.config.settings.hud_y = hy;
                let _ = self.config.save(&self.config_path);
            }
        }

        let (title, total_sec) = if snap.state == PlayState::Idle {
            self.config
                .songs
                .get(self.selected_idx)
                .map(|(t, ev)| (t.clone(), AppConfig::total_duration(ev, self.config.settings.speed_multiplier)))
                .unwrap_or_else(|| (l.t("Chưa chọn bài", "No song selected").into(), 0.0))
        } else {
            (snap.song_title.clone(), snap.total_sec)
        };
        let state = snap.state.clone();
        let countdown = snap.countdown_sec;
        let elapsed = if snap.state == PlayState::Idle { 0.0 } else { snap.elapsed_sec };
        let progress = if total_sec > 0.0 {
            (elapsed / total_sec).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let time_str = if state == PlayState::Countdown && countdown > 0.05 {
            format!("⏱ {:.1}s", countdown)
        } else {
            format!("{} / {}", format_time(elapsed), format_time(total_sec))
        };
        let hud_id = egui::ViewportId::from_hash_of("obsidian_hud_overlay");
        let hud_pos = Pos2::new(self.config.settings.hud_x, self.config.settings.hud_y);
        let edit_mode = self.hud_edit_mode;
        let opacity = self.config.settings.hud_opacity.clamp(0.25, 1.0);
        let pos_shared = Arc::clone(&self.hud_pos_shared);
        let drag_hint = l.t("✋ KÉO THẢ ĐỂ CHỈNH VỊ TRÍ", "✋ DRAG TO MOVE HUD").to_string();
        let hud_h = if edit_mode { 72.0 } else { 54.0 };
        let now_t = ctx.input(|i| i.time);

        // Dùng show_viewport_immediate để HUD luôn vẽ đồng bộ theo main loop (không bao giờ bị ngủ đông khi mouse_passthrough = true)
        ctx.show_viewport_immediate(
            hud_id,
            egui::ViewportBuilder::default()
                .with_title("Harmonica HUD")
                .with_inner_size([320.0, hud_h])
                .with_position(hud_pos)
                .with_decorations(false)
                .with_always_on_top()
                .with_mouse_passthrough(!edit_mode)
                .with_transparent(true),
            |ctx, _| {
                // Bo tròn mượt thuần egui (không dùng SetWindowRgn nên không bao giờ treo)
                let border_col = if edit_mode { SUCCESS_GREEN } else { COPPER_ACCENT };
                let frame = egui::Frame::none()
                    .fill(Color32::from_rgb(15, 13, 11))
                    .stroke(Stroke::new(if edit_mode { 2.0_f32 } else { 1.5_f32 }, border_col))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(egui::Margin::symmetric(12.0, 8.0));

                egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
                    if edit_mode {
                        let resp = ui.interact(ui.max_rect(), egui::Id::new("hud_drag_area"), egui::Sense::drag());
                        if resp.drag_started() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }
                        if let Some(rect) = ctx.input(|i| i.viewport().outer_rect) {
                            *pos_shared.lock().unwrap() = (rect.min.x, rect.min.y);
                        }
                        ui.label(RichText::new(&drag_hint).color(SUCCESS_GREEN).strong().size(10.0));
                        ui.add_space(2.0);
                    }

                    // Tên bài chạy Marquee + thời lượng / đếm ngược cố định bên phải
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let t_col = if state == PlayState::Countdown { SUCCESS_GREEN } else { GOLD_BRIGHT };
                            ui.label(RichText::new(&time_str).color(t_col).monospace().strong().size(11.5));
                            ui.add_space(8.0);
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                let dot_color = match state {
                                    PlayState::Playing => SUCCESS_GREEN,
                                    PlayState::Paused | PlayState::Countdown => GOLD_BRIGHT,
                                    PlayState::Idle => TEXT_MUTED,
                                };
                                ui.label(RichText::new("●").color(dot_color).size(11.0));
                                let display_title = marquee_text(&title, 22, now_t);
                                ui.add(
                                    egui::Label::new(RichText::new(display_title).color(TEXT_CREAM).strong().size(12.5))
                                        .truncate(),
                                );
                            });
                        });
                    });
                    ui.add_space(6.0);
                    ui.add(egui::ProgressBar::new(progress).desired_height(5.0).fill(GOLD_BRIGHT));
                });
            },
        );
        // Chỉ gọi SetLayeredWindowAttributes khi opacity đổi (không spam mỗi frame)
        if (self.last_hud_opacity - opacity).abs() > 0.005 {
            if win32::apply_hud_opacity(opacity) {
                self.last_hud_opacity = opacity;
            }
        }
    }
}

impl eframe::App for HarmonicaApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // Thoát hẳn toàn bộ tiến trình khi ấn nút X (không chạy ngầm trong Task Manager)
        self.audio.stop();
        std::process::exit(0);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(16));

        // Hết 2 giây tự hủy nút Hoàn tác xóa
        if let Some(ref u) = self.undo_deleted {
            if u.deleted_at.elapsed().as_secs_f32() >= 2.5 {
                self.undo_deleted = None;
            }
        }

        let Some(l) = self.lang else {
            self.render_language_gate(ctx);
            return;
        };

        self.recorder.poll();
        self.poll_global_hotkeys(l);
        self.handle_dropped_files(ctx, l);

        // Kiểm tra Auto-Playlist / Shuffle khi bài hát vừa kết thúc tự nhiên
        let snap = {
            let mut s = self.engine.snapshot.lock().unwrap();
            let finished = s.finished_naturally;
            if finished {
                s.finished_naturally = false;
            }
            (s.clone(), finished)
        };
        if snap.1 && (self.config.settings.auto_playlist || self.config.settings.shuffle) && !self.config.songs.is_empty() {
            self.select_next();
            self.toggle_play_pause();
        }
        let snap = snap.0;

        self.render_hud_overlay(ctx, &snap, l);

        // Header
        egui::TopBottomPanel::top("header")
            .frame(
                egui::Frame::none()
                    .fill(BG_PANEL)
                    .stroke(Stroke::new(1.0_f32, COPPER_DIM))
                    .inner_margin(egui::Margin::symmetric(14.0, 9.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(ref tex) = self.banner_tex {
                        ui.image((tex.id(), Vec2::new(56.0, 18.0)));
                        ui.add_space(6.0);
                    }
                    ui.label(RichText::new("DELTA FORCE HARMONICA").color(GOLD_BRIGHT).strong().size(15.0));
                    ui.label(RichText::new(format!("v{APP_VERSION} · {CREDIT}")).color(TEXT_MUTED).monospace().size(11.5));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Nút ? (Hướng dẫn nhanh)
                        if ui
                            .add(egui::Button::new(RichText::new("?").color(GOLD_BRIGHT).strong()).fill(BG_SURFACE).rounding(Rounding::same(6.0)))
                            .clicked()
                        {
                            self.show_guide_modal = !self.show_guide_modal;
                        }
                        ui.add_space(4.0);
                        // Nút Cài đặt nâng cao (Phím tắt, Only-in-game, Humanize, Panic Stop...)
                        if ui
                            .add(egui::Button::new(RichText::new("⚙").color(TEXT_CREAM)).fill(BG_SURFACE).rounding(Rounding::same(6.0)))
                            .clicked()
                        {
                            self.show_settings_modal = !self.show_settings_modal;
                        }
                        ui.add_space(4.0);
                        // Thu gọn xuống khay hệ thống (click icon kèn dưới khay là mở lại ngay)
                        if ui
                            .add(egui::Button::new(RichText::new(l.t("⬇ Khay", "⬇ Tray")).color(TEXT_CREAM).size(11.5)).fill(BG_SURFACE).rounding(Rounding::same(6.0)))
                            .clicked()
                        {
                            let hwnd = win32::hide_window_by_title("Delta Force Harmonica v2.1");
                            self.tray.show_tray_icon(hwnd);
                        }
                        ui.add_space(4.0);
                        // Ngôn ngữ VI/EN
                        if ui
                            .add(egui::Button::new(RichText::new(match l { Lang::Vi => "VI", Lang::En => "EN" }).color(GOLD_BRIGHT).strong().size(11.5)).fill(BG_SURFACE).rounding(Rounding::same(6.0)))
                            .clicked()
                        {
                            self.set_language(match l { Lang::Vi => Lang::En, Lang::En => Lang::Vi });
                        }
                        ui.add_space(4.0);
                        // HUD bật/tắt
                        let hud_txt = if self.show_hud { l.t("HUD: BẬT", "HUD: ON") } else { l.t("HUD: TẮT", "HUD: OFF") };
                        if ui
                            .add(egui::Button::new(RichText::new(hud_txt).color(if self.show_hud { BG_OBSIDIAN } else { TEXT_CREAM }).strong().size(11.5)).fill(if self.show_hud { GOLD_BRIGHT } else { BG_SURFACE }).rounding(Rounding::same(6.0)))
                            .clicked()
                        {
                            self.show_hud = !self.show_hud;
                            self.last_hud_opacity = -1.0;
                            if !self.show_hud { self.hud_edit_mode = false; }
                        }

                        let upd = self.update_info.lock().unwrap().clone();
                        if let Some(info) = upd {
                            ui.add_space(4.0);
                            if ui
                                .add(egui::Button::new(RichText::new(format!("⬆ {}", info.version)).color(BG_OBSIDIAN).strong().size(11.5)).fill(SUCCESS_GREEN).rounding(Rounding::same(6.0)))
                                .clicked()
                            {
                                match updater::perform_self_update(&info) {
                                    Ok(m) => self.toast_msg = Some(m),
                                    Err(e) => self.toast_msg = Some(e),
                                }
                            }
                        }
                    });
                });
            });

        // Cột trái: Thư viện bài hát + Tag + Ghim + Share Code + Live Recorder
        egui::SidePanel::left("song_library")
            .resizable(false)
            .exact_width(302.0)
            .frame(egui::Frame::none().fill(BG_PANEL).stroke(Stroke::new(1.0_f32, COPPER_DIM)).inner_margin(12.0))
            .show(ctx, |ui| {
                ui.set_max_width(278.0);
                ui.label(RichText::new(format!("{} ({})", l.t("THƯ VIỆN BÀI HÁT", "SONG LIBRARY"), self.config.songs.len())).color(COPPER_ACCENT).strong().size(11.0));
                ui.add_space(5.0);

                ui.add(egui::TextEdit::singleline(&mut self.search_query).hint_text(l.t("Tìm nhanh bài hát...", "Search songs...")).desired_width(f32::INFINITY));
                ui.add_space(5.0);

                // Bộ lọc Tag gọn
                ui.horizontal_wrapped(|ui| {
                    let all_sel = self.tag_filter.is_empty();
                    if ui.selectable_label(all_sel, RichText::new(l.t("Tất cả", "All")).size(10.5)).clicked() {
                        self.tag_filter.clear();
                    }
                    for tag in TAGS {
                        let sel = self.tag_filter == tag;
                        if ui.selectable_label(sel, RichText::new(tag).size(10.5)).clicked() {
                            self.tag_filter = if sel { String::new() } else { tag.to_string() };
                        }
                    }
                });
                ui.add_space(6.0);

                let mut indices: Vec<usize> = (0..self.config.songs.len()).collect();
                indices.sort_by_key(|&i| (!self.config.settings.favorites.contains(&self.config.songs[i].0), i));

                let q = self.search_query.to_lowercase();
                let notes_unit = l.t("nốt", "notes");
                let mut fav_to_toggle: Option<String> = None;
                let mut clicked_idx: Option<usize> = None;

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .max_height(ui.available_height() - 88.0)
                    .show(ui, |ui| {
                        for idx in indices {
                            let (title, events) = &self.config.songs[idx];
                            if !q.is_empty() && !title.to_lowercase().contains(&q) {
                                continue;
                            }
                            if !self.tag_filter.is_empty() {
                                let t_tag = self.config.settings.song_tags.get(title).map(|s| s.as_str()).unwrap_or("");
                                if t_tag != self.tag_filter {
                                    continue;
                                }
                            }
                            let selected = idx == self.selected_idx;
                            let is_fav = self.config.settings.favorites.contains(title);
                            let fill = if selected { BG_CARD } else { Color32::TRANSPARENT };
                            let stroke = if selected { Stroke::new(1.2_f32, GOLD_BRIGHT) } else { Stroke::NONE };
                            // Đặt nút ghim ☆/★ bên trái (ngoài Frame chọn bài) để bấm ăn 100%
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(if is_fav { "★" } else { "☆" })
                                                .color(if is_fav { GOLD_BRIGHT } else { TEXT_MUTED })
                                                .size(15.0),
                                        )
                                        .frame(false),
                                    )
                                    .clicked()
                                {
                                    fav_to_toggle = Some(title.clone());
                                }
                                let resp = egui::Frame::none()
                                    .fill(fill)
                                    .stroke(stroke)
                                    .rounding(Rounding::same(7.0))
                                    .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            let badge = format!("{} {notes_unit}", events.len());
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                ui.label(RichText::new(badge).color(TEXT_MUTED).size(10.5));
                                                ui.add_space(4.0);
                                                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                    ui.add(egui::Label::new(RichText::new(title).color(if selected { GOLD_BRIGHT } else { TEXT_CREAM }).strong()).truncate());
                                                });
                                            });
                                        });
                                    })
                                    .response
                                    .interact(egui::Sense::click());
                                if resp.clicked() {
                                    clicked_idx = Some(idx);
                                }
                            });
                        }
                    });

                if let Some(ci) = clicked_idx {
                    self.selected_idx = ci;
                    self.renaming_buf = None;
                    self.sync_selected_to_snapshot();
                }
                if let Some(t) = fav_to_toggle {
                    self.toggle_favorite(&t);
                }

                ui.add_space(6.0);
                // 3 nút gọn: Copy mã · Dán mã · Ghi âm (Live Recorder)
                ui.horizontal(|ui| {
                    let w3 = (ui.available_width() - 10.0) / 3.0;
                    if ui.add_sized(Vec2::new(w3, 28.0), egui::Button::new(RichText::new(l.t("📋 Copy", "📋 Copy")).color(TEXT_CREAM).size(11.0)).fill(BG_SURFACE).rounding(Rounding::same(6.0))).clicked() {
                        if let Some((t, ev)) = self.config.songs.get(self.selected_idx) {
                            if let Ok(code) = share::encode_song(t, ev) {
                                ctx.copy_text(code);
                                self.toast_msg = Some(l.t("Đã copy mã chia sẻ DFH1:...", "Copied DFH1:... share code!").into());
                            }
                        }
                    }
                    if ui.add_sized(Vec2::new(w3, 28.0), egui::Button::new(RichText::new(l.t("📥 Dán", "📥 Paste")).color(GOLD_BRIGHT).size(11.0)).fill(BG_SURFACE).rounding(Rounding::same(6.0))).clicked() {
                        self.import_code_buf.clear();
                        self.show_import_modal = true;
                    }
                    let rec_txt = if self.recorder.active {
                        format!("⏹ ({})", self.recorder.recorded_count())
                    } else {
                        l.t("🔴 Ghi", "🔴 Rec").to_string()
                    };
                    if ui.add_sized(Vec2::new(w3, 28.0), egui::Button::new(RichText::new(rec_txt).color(if self.recorder.active { BG_OBSIDIAN } else { DANGER_RED }).strong().size(11.0)).fill(if self.recorder.active { DANGER_RED } else { BG_SURFACE }).rounding(Rounding::same(6.0))).clicked() {
                        if self.recorder.active {
                            let ev = self.recorder.stop_and_take();
                            if !ev.is_empty() {
                                let name = format!("Recorded #{}", self.config.songs.len() + 1);
                                let cnt = ev.len();
                                self.upsert_song(name.clone(), ev);
                                self.toast_msg = Some(format!("Đã lưu bản ghi '{name}' ({cnt} nốt)!"));
                            }
                        } else {
                            self.recorder.start();
                            self.toast_msg = Some(l.t("Đang ghi tay bạn thổi (phím z..m,, + chuột)...", "Recording live keys (z..m,, + mouse)...").into());
                        }
                    }
                });

                ui.add_space(5.0);
                egui::Frame::none().fill(BG_CARD).stroke(Stroke::new(1.0_f32, COPPER_DIM)).rounding(Rounding::same(6.0)).inner_margin(5.0).show(ui, |ui| {
                    ui.centered_and_justified(|ui| {
                        ui.label(RichText::new(l.t("Kéo-thả file .mid vào đây", "Drag & drop .mid here")).color(TEXT_MUTED).size(10.5));
                    });
                });
            });

        // Cột phải: Bảng điều khiển chính
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG_OBSIDIAN).inner_margin(16.0))
            .show(ctx, |ui| {
                let current_song = self.config.songs.get(self.selected_idx).cloned();
                let title = current_song.as_ref().map(|(t, _)| t.clone()).unwrap_or_else(|| l.t("Chưa có bài hát", "No songs loaded").into());
                let total = current_song.as_ref().map(|(_, ev)| AppConfig::total_duration(ev, self.config.settings.speed_multiplier)).unwrap_or(0.0);
                let plays = *self.config.settings.play_counts.get(&title).unwrap_or(&0);

                // Card bài đang chọn
                egui::Frame::none()
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.2_f32, COPPER_DIM))
                    .rounding(Rounding::same(12.0))
                    .inner_margin(14.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("{} · ▶ {} {}", l.t("BÀI ĐANG CHỌN", "SELECTED"), plays, l.t("lượt", "plays"))).color(COPPER_ACCENT).strong().size(11.0));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if !self.config.songs.is_empty() {
                                    if ui.add(egui::Button::new(RichText::new(l.t("🗑 Xóa", "🗑 Del")).color(TEXT_CREAM).size(11.0)).fill(DANGER_RED).rounding(Rounding::same(5.0))).clicked() {
                                        self.confirm_delete_title = Some(title.clone());
                                    }
                                    ui.add_space(4.0);
                                    if ui.add(egui::Button::new(RichText::new(l.t("🎼 Sửa nốt", "🎼 Notes")).color(TEXT_CREAM).size(11.0)).fill(BG_SURFACE).rounding(Rounding::same(5.0))).clicked() {
                                        self.show_editor_modal = true;
                                    }
                                    ui.add_space(4.0);
                                    if ui.add(egui::Button::new(RichText::new(l.t("✏ Đổi tên", "✏ Rename")).color(TEXT_CREAM).size(11.0)).fill(BG_SURFACE).rounding(Rounding::same(5.0))).clicked() {
                                        self.renaming_buf = Some(title.clone());
                                    }
                                    ui.add_space(4.0);
                                }
                                let previewing = self.audio.is_playing();
                                let p_txt = if previewing { l.t("🔇 Dừng", "🔇 Stop") } else { l.t("🔊 Nghe thử", "🔊 Preview") };
                                if ui.add(egui::Button::new(RichText::new(p_txt).color(if previewing { BG_OBSIDIAN } else { GOLD_BRIGHT }).strong().size(11.0)).fill(if previewing { GOLD_BRIGHT } else { BG_SURFACE }).rounding(Rounding::same(5.0))).clicked() {
                                    if previewing {
                                        self.audio.stop();
                                    } else if let Some((_, ref ev)) = current_song {
                                        self.audio.start(ev.clone(), self.config.settings.speed_multiplier);
                                    }
                                }
                            });
                        });

                        ui.add_space(4.0);
                        // Đổi tên bài trực tiếp trên UI
                        if let Some(mut buf) = self.renaming_buf.take() {
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut buf).desired_width(260.0));
                                if ui.button(l.t("Lưu", "Save")).clicked() {
                                    let new_name = buf.trim().to_string();
                                    if !new_name.is_empty() && self.selected_idx < self.config.songs.len() {
                                        let old = self.config.songs[self.selected_idx].0.clone();
                                        self.config.songs[self.selected_idx].0 = new_name.clone();
                                        if let Some(tag) = self.config.settings.song_tags.remove(&old) {
                                            self.config.settings.song_tags.insert(new_name.clone(), tag);
                                        }
                                        if let Some(cnt) = self.config.settings.play_counts.remove(&old) {
                                            self.config.settings.play_counts.insert(new_name.clone(), cnt);
                                        }
                                        if let Some(tr) = self.config.settings.song_transpose.remove(&old) {
                                            self.config.settings.song_transpose.insert(new_name.clone(), tr);
                                        }
                                        for f in &mut self.config.settings.favorites {
                                            if *f == old { *f = new_name.clone(); }
                                        }
                                        let _ = self.config.save(&self.config_path);
                                        self.sync_selected_to_snapshot();
                                    }
                                } else if !ui.button(l.t("Hủy", "Cancel")).clicked() {
                                    self.renaming_buf = Some(buf);
                                }
                            });
                        } else {
                            ui.add(egui::Label::new(RichText::new(&title).color(TEXT_CREAM).strong().size(19.0)).truncate());
                        }

                        // Gán Tag + Dịch tông riêng (-12..+12) cho bài đang chọn
                        if !self.config.songs.is_empty() {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Tag:").color(TEXT_MUTED).size(11.0));
                                let cur_tag = self.config.settings.song_tags.get(&title).cloned().unwrap_or_default();
                                for tg in TAGS {
                                    let active = cur_tag == tg;
                                    if ui.selectable_label(active, RichText::new(tg).size(10.5)).clicked() {
                                        if active {
                                            self.config.settings.song_tags.remove(&title);
                                        } else {
                                            self.config.settings.song_tags.insert(title.clone(), tg.to_string());
                                        }
                                        let _ = self.config.save(&self.config_path);
                                    }
                                }
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let mut tr = *self.config.settings.song_transpose.get(&title).unwrap_or(&0);
                                    if ui.add(egui::DragValue::new(&mut tr).range(-12..=12).prefix("Tông: ")).changed() {
                                        self.config.settings.song_transpose.insert(title.clone(), tr);
                                        let _ = self.config.save(&self.config_path);
                                    }
                                });
                            });
                        }

                        ui.add_space(8.0);
                        draw_gold_visualizer(ui, snap.state == PlayState::Playing || self.audio.is_playing(), ctx.input(|i| i.time));
                        ui.add_space(6.0);

                        let progress = if total > 0.0 { (snap.elapsed_sec / total).clamp(0.0, 1.0) as f32 } else { 0.0 };
                        ui.add(egui::ProgressBar::new(progress).desired_height(6.0).fill(GOLD_BRIGHT));
                        ui.add_space(3.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format_time(snap.elapsed_sec)).color(GOLD_BRIGHT).monospace().size(11.0));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(format_time(total)).color(TEXT_MUTED).monospace().size(11.0));
                            });
                        });
                    });

                ui.add_space(10.0);

                // 4 nút điều khiển chính
                ui.horizontal(|ui| {
                    let avail = ui.available_width();
                    let gap = 8.0;
                    let side_w = ((avail - gap * 3.0) * 0.22).max(86.0);
                    let play_w = ((avail - gap * 3.0) * 0.34).max(135.0);
                    let stop_w = (avail - gap * 3.0 - side_w * 2.0 - play_w).max(86.0);
                    let h = 38.0;

                    if ui.add_sized(Vec2::new(side_w, h), egui::Button::new(RichText::new(format!("◀ ({})", self.config.hotkeys.prev_song)).color(TEXT_CREAM).strong()).fill(BG_SURFACE).stroke(Stroke::new(1.0_f32, COPPER_DIM)).rounding(Rounding::same(8.0))).clicked() {
                        self.select_prev();
                    }
                    let play_label = match snap.state {
                        PlayState::Playing => format!("⏸ {} ({})", l.t("Tạm dừng", "Pause"), self.config.hotkeys.play_pause),
                        PlayState::Paused => format!("▶ {} ({})", l.t("Tiếp tục", "Resume"), self.config.hotkeys.play_pause),
                        _ => format!("▶ {} ({})", l.t("Phát nhạc", "Play"), self.config.hotkeys.play_pause),
                    };
                    if ui.add_sized(Vec2::new(play_w, h), egui::Button::new(RichText::new(play_label).color(BG_OBSIDIAN).strong()).fill(GOLD_BRIGHT).rounding(Rounding::same(8.0))).clicked() {
                        self.toggle_play_pause();
                    }
                    if ui.add_sized(Vec2::new(stop_w, h), egui::Button::new(RichText::new(format!("■ {} ({})", l.t("Dừng", "Stop"), self.config.hotkeys.exit)).color(TEXT_CREAM).strong()).fill(DANGER_RED).rounding(Rounding::same(8.0))).clicked() {
                        self.audio.stop();
                        self.engine.stop(l.t("Đã dừng thủ công", "Stopped manually"));
                    }
                    if ui.add_sized(Vec2::new(side_w, h), egui::Button::new(RichText::new(format!("({}) ▶", self.config.hotkeys.next_song)).color(TEXT_CREAM).strong()).fill(BG_SURFACE).stroke(Stroke::new(1.0_f32, COPPER_DIM)).rounding(Rounding::same(8.0))).clicked() {
                        self.select_next();
                    }
                });

                ui.add_space(10.0);

                // Card Cài đặt nhanh
                egui::Frame::none()
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.0_f32, COPPER_DIM))
                    .rounding(Rounding::same(12.0))
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        let mut changed = false;
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(l.t("Tốc độ:", "Speed:")).color(TEXT_CREAM));
                            if ui.add(egui::Slider::new(&mut self.config.settings.speed_multiplier, 0.5..=2.0).step_by(0.05).suffix("x")).changed() {
                                changed = true;
                            }
                            ui.add_space(10.0);
                            ui.label(RichText::new(l.t("Độ trễ:", "Delay:")).color(TEXT_CREAM));
                            if ui.add(egui::Slider::new(&mut self.config.settings.startup_delay_seconds, 0.0..=5.0).step_by(0.5).suffix("s")).changed() {
                                changed = true;
                            }
                        });
                        ui.add_space(5.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui.checkbox(&mut self.config.settings.loop_song, RichText::new("Loop").color(TEXT_CREAM)).changed() { changed = true; }
                            if ui.checkbox(&mut self.config.settings.shuffle, RichText::new("Shuffle").color(TEXT_CREAM)).changed() { changed = true; }
                            if ui.checkbox(&mut self.config.settings.auto_playlist, RichText::new("Auto-Next").color(TEXT_CREAM)).changed() { changed = true; }
                            if ui.checkbox(&mut self.config.settings.stop_on_focus_change, RichText::new("Alt+Tab Stop").color(TEXT_CREAM)).changed() { changed = true; }
                        });

                        if self.show_hud {
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                let edit_txt = if self.hud_edit_mode { l.t("🔒 Khóa HUD", "🔒 Lock HUD") } else { l.t("✋ Kéo chỉnh HUD", "✋ Move HUD") };
                                if ui.add(egui::Button::new(RichText::new(edit_txt).color(if self.hud_edit_mode { BG_OBSIDIAN } else { GOLD_BRIGHT }).strong().size(11.5)).fill(if self.hud_edit_mode { SUCCESS_GREEN } else { BG_SURFACE }).rounding(Rounding::same(6.0))).clicked() {
                                    self.hud_edit_mode = !self.hud_edit_mode;
                                    let hud_id = egui::ViewportId::from_hash_of("obsidian_hud_overlay");
                                    ctx.send_viewport_cmd_to(hud_id, egui::ViewportCommand::MousePassthrough(!self.hud_edit_mode));
                                }
                                ui.add_space(10.0);
                                ui.label(RichText::new(l.t("Độ mờ HUD:", "Opacity:")).color(TEXT_CREAM));
                                if ui.add(egui::Slider::new(&mut self.config.settings.hud_opacity, 0.25..=1.0).step_by(0.05)).changed() {
                                    changed = true;
                                }
                            });
                        }

                        if changed {
                            let _ = self.config.save(&self.config_path);
                        }
                    });

                // Thanh thông báo + Nút Hoàn tác xóa trong 2s
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if let Some(ref msg) = self.toast_msg {
                        ui.label(RichText::new(msg).color(GOLD_BRIGHT).size(11.5));
                    }
                    if self.undo_deleted.is_some() {
                        if ui.add(egui::Button::new(RichText::new(l.t("↩ Hoàn tác", "↩ Undo")).color(BG_OBSIDIAN).strong().size(11.5)).fill(SUCCESS_GREEN).rounding(Rounding::same(5.0))).clicked() {
                            self.undo_delete(l);
                        }
                    }
                });
            });

        // === CÁC POPUP GỌN GÀNG ===

        // 1. Xác nhận xóa bài hát
        if let Some(del_title) = self.confirm_delete_title.clone() {
            egui::Window::new(l.t("Xác nhận xóa bài hát", "Confirm Delete"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(format!("{} '{}'?", l.t("Bạn có chắc muốn xóa bài", "Delete song"), del_title));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new(RichText::new(l.t("Xóa ngay", "Delete")).color(TEXT_CREAM).strong()).fill(DANGER_RED)).clicked() {
                            self.confirm_delete_title = None;
                            self.perform_delete_selected(l);
                        }
                        if ui.button(l.t("Hủy", "Cancel")).clicked() {
                            self.confirm_delete_title = None;
                        }
                    });
                });
        }

        // 2. Chọn Track khi nhập file .mid nhiều nhạc cụ
        if let Some(pm) = self.pending_midi.clone() {
            egui::Window::new(l.t("Chọn Track nhạc cụ (.mid)", "Select MIDI Track"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(l.t("File MIDI có nhiều nhạc cụ. Chọn track muốn lấy:", "Multiple tracks found. Pick one:"));
                    ui.add_space(6.0);
                    if ui.button(l.t("Gộp tất cả các Track", "Merge All Tracks")).clicked() {
                        self.pending_midi = None;
                        self.import_midi_with_track(&pm.path, None, l);
                    }
                    for trk in &pm.tracks {
                        if ui.button(format!("#{} {} ({} nốt)", trk.index + 1, trk.name, trk.note_count)).clicked() {
                            self.pending_midi = None;
                            self.import_midi_with_track(&pm.path, Some(trk.index), l);
                        }
                    }
                    if ui.button(l.t("Hủy", "Cancel")).clicked() {
                        self.pending_midi = None;
                    }
                });
        }

        // 3. Tự động phát hiện bài trùng khi nhập MIDI
        if let Some(dup) = self.pending_dup.clone() {
            egui::Window::new(l.t("Phát hiện bài hát trùng tên", "Duplicate Song Detected"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(format!("{} '{}'.", l.t("Đã có bài tên", "Song already exists:"), dup.title));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new(RichText::new(l.t("Ghi đè", "Overwrite")).color(BG_OBSIDIAN).strong()).fill(GOLD_BRIGHT)).clicked() {
                            self.pending_dup = None;
                            self.upsert_song(dup.title.clone(), dup.events.clone());
                        }
                        if ui.button(l.t("Lưu bản mới", "Save as New")).clicked() {
                            self.pending_dup = None;
                            let mut n = 2;
                            let mut new_name = format!("{} ({n})", dup.title);
                            while self.config.songs.iter().any(|(t, _)| t == &new_name) {
                                n += 1;
                                new_name = format!("{} ({n})", dup.title);
                            }
                            self.upsert_song(new_name, dup.events);
                        }
                        if ui.button(l.t("Hủy", "Cancel")).clicked() {
                            self.pending_dup = None;
                        }
                    });
                });
        }

        // 4. Popup Dán mã chia sẻ (Share Code)
        if self.show_import_modal {
            egui::Window::new(l.t("Nhập bài từ mã chia sẻ", "Import Share Code"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.add(egui::TextEdit::multiline(&mut self.import_code_buf).desired_rows(3).desired_width(350.0));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new(RichText::new(l.t("Nhập ngay", "Import")).color(BG_OBSIDIAN).strong()).fill(GOLD_BRIGHT)).clicked() {
                            match share::decode_song(&self.import_code_buf) {
                                Ok((t, ev)) => {
                                    self.upsert_song(t, ev);
                                    self.show_import_modal = false;
                                }
                                Err(e) => self.toast_msg = Some(e),
                            }
                        }
                        if ui.button(l.t("Đóng", "Cancel")).clicked() {
                            self.show_import_modal = false;
                        }
                    });
                });
        }

        // 5. Popup Cài đặt nâng cao (Phím tắt, Only-in-game, Humanize, Combat Panic, Beep, Arpeggio)
        if self.show_settings_modal {
            let mut open = true;
            egui::Window::new(l.t("⚙ Cài đặt nâng cao & Phím tắt", "⚙ Advanced Settings & Hotkeys"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    let mut ch = false;
                    ui.label(RichText::new(l.t("Chế độ thông minh", "Smart Modes")).color(GOLD_BRIGHT).strong());
                    ch |= ui.checkbox(&mut self.config.settings.only_in_game, l.t("Chỉ bật phím tắt khi đang trong game Delta Force", "Only enable hotkeys inside Delta Force")).changed();
                    ch |= ui.checkbox(&mut self.config.settings.combat_panic_stop, l.t("Dừng khẩn cấp khi bấm phím đổi súng 1/2/3 (Combat Panic)", "Combat Panic Stop on keys 1/2/3")).changed();
                    ch |= ui.checkbox(&mut self.config.settings.humanize, l.t("Chế độ thổi tự nhiên (Humanize ±10ms)", "Humanize timing (±10ms)")).changed();
                    ch |= ui.checkbox(&mut self.config.settings.hotkey_beep, l.t("Âm thanh 'tít' nhỏ khi bấm phím tắt", "Beep feedback on hotkey")).changed();
                    ch |= ui.checkbox(&mut self.config.settings.arpeggio_mode, l.t("Rải hợp âm 15ms khi nhập file .mid (Arpeggio Mode)", "Arpeggio Mode (15ms) on MIDI import")).changed();

                    ui.add_space(8.0);
                    ui.label(RichText::new(l.t("Đổi phím tắt (F1-F12)", "Customize Hotkeys (F1-F12)")).color(GOLD_BRIGHT).strong());
                    ui.horizontal(|ui| {
                        ui.label(l.t("Bài trước:", "Prev:"));
                        ch |= ui.add(egui::TextEdit::singleline(&mut self.config.hotkeys.prev_song).desired_width(48.0)).changed();
                        ui.label(l.t("Bài sau:", "Next:"));
                        ch |= ui.add(egui::TextEdit::singleline(&mut self.config.hotkeys.next_song).desired_width(48.0)).changed();
                    });
                    ui.horizontal(|ui| {
                        ui.label(l.t("Phát/Dừng:", "Play:"));
                        ch |= ui.add(egui::TextEdit::singleline(&mut self.config.hotkeys.play_pause).desired_width(48.0)).changed();
                        ui.label(l.t("Dừng gấp:", "Stop:"));
                        ch |= ui.add(egui::TextEdit::singleline(&mut self.config.hotkeys.exit).desired_width(48.0)).changed();
                    });
                    if ch {
                        let _ = self.config.save(&self.config_path);
                    }
                    ui.add_space(8.0);
                    if ui.add(egui::Button::new(RichText::new(l.t("↺ Đặt lại tất cả thống kê lượt phát", "↺ Reset all play counts")).color(TEXT_CREAM)).fill(BG_SURFACE)).clicked() {
                        self.config.settings.play_counts.clear();
                        let _ = self.config.save(&self.config_path);
                        self.toast_msg = Some(l.t("Đã đặt lại toàn bộ lượt phát về 0", "Reset all play counts to 0").into());
                    }
                });
            if !open { self.show_settings_modal = false; }
        }

        // 6. Popup Trình sửa nốt mini (Quick Editor)
        if self.show_editor_modal {
            let mut open = true;
            let mut edited = false;
            egui::Window::new(l.t("🎼 Trình sửa nốt mini (Quick Editor)", "🎼 Quick Note Editor"))
                .open(&mut open)
                .collapsible(false)
                .default_size([420.0, 320.0])
                .show(ctx, |ui| {
                    if let Some((_, ref mut events)) = self.config.songs.get_mut(self.selected_idx) {
                        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                            let mut remove_idx: Option<usize> = None;
                            for (i, ev) in events.iter_mut().take(120).enumerate() {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(format!("#{:03}", i + 1)).color(TEXT_MUTED).monospace());
                                    edited |= ui.add(egui::TextEdit::singleline(&mut ev.0).desired_width(46.0)).changed();
                                    edited |= ui.add(egui::DragValue::new(&mut ev.1).speed(0.01).range(0.01..=5.0).prefix("Hold: ").suffix("s")).changed();
                                    edited |= ui.add(egui::DragValue::new(&mut ev.2).speed(0.01).range(0.0..=5.0).prefix("Gap: ").suffix("s")).changed();
                                    if ui.small_button("✕").clicked() {
                                        remove_idx = Some(i);
                                    }
                                });
                            }
                            if let Some(ri) = remove_idx {
                                events.remove(ri);
                                edited = true;
                            }
                        });
                    }
                });
            if edited {
                let _ = self.config.save(&self.config_path);
            }
            if !open { self.show_editor_modal = false; }
        }

        // 7. Popup Hướng dẫn nhanh (Quick Guide ?) — tiêu đề vàng đồng sắc nét
        if self.show_guide_modal {
            let mut open = true;
            egui::Window::new(RichText::new(l.t("❓ Hướng dẫn nhanh", "❓ Quick Guide")).color(GOLD_BRIGHT).strong())
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    let guide = l.t(
                        "• F8: Phát / Tạm dừng bài đang chọn\n• F6 / F7: Chuyển bài trước / bài sau (đồng bộ HUD)\n• F9 hoặc phím 1/2/3: Dừng khẩn cấp khi gặp địch\n• Kéo-thả file .mid vào cửa sổ để thêm nhạc mới (tự Auto-Trim)\n• Bật HUD -> bấm '✋ Kéo chỉnh HUD' để kéo đến góc đẹp rồi bấm '🔒 Khóa HUD'\n• Bấm '📋 Copy' gửi mã DFH1:... qua Discord cho đồng đội dán vào dùng ngay!",
                        "• F8: Play / Pause selected song\n• F6 / F7: Previous / Next song (synced with HUD)\n• F9 or keys 1/2/3: Emergency stop in combat\n• Drag & drop .mid files to import (Auto-Trimmed)\n• Enable HUD -> click '✋ Move HUD' to drag, then '🔒 Lock HUD'\n• Click '📋 Copy' to share DFH1:... song codes via Discord!",
                    );
                    ui.label(RichText::new(guide).color(TEXT_CREAM).size(13.0));
                });
            if !open { self.show_guide_modal = false; }
        }
    }
}

/// Tạo hiệu ứng chữ chạy (Marquee) nhẹ và ổn định cho HUD
fn marquee_text(text: &str, max_chars: usize, time_sec: f64) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        return text.to_string();
    }
    let sep: Vec<char> = "   ·   ".chars().collect();
    let mut ring = chars;
    ring.extend_from_slice(&sep);
    let len = ring.len();
    let offset = ((time_sec * 4.5) as usize) % len;
    (0..max_chars).map(|i| ring[(offset + i) % len]).collect()
}

fn draw_gold_visualizer(ui: &mut egui::Ui, playing: bool, time: f64) {
    let desired = Vec2::new(ui.available_width(), 28.0);
    let (rect, _) = ui.allocate_exact_size(desired, egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(6.0), BG_OBSIDIAN);

    let bars = 32;
    let pad = 8.0;
    let inner_w = (rect.width() - pad * 2.0).max(10.0);
    let step = inner_w / bars as f32;
    let bar_w = (step * 0.58).max(2.0);
    let mid_y = rect.center().y;

    for i in 0..bars {
        let phase = i as f64 * 0.45;
        let amp = if playing {
            let w1 = (time * 6.5 + phase).sin().abs();
            let w2 = (time * 11.0 - phase * 1.3).cos().abs();
            (0.2 + 0.8 * (w1 * 0.65 + w2 * 0.35)) as f32
        } else {
            0.14
        };
        let half_h = (rect.height() * 0.42 * amp).max(2.0);
        let x = rect.left() + pad + i as f32 * step;
        let col = if playing { GOLD_BRIGHT } else { COPPER_DIM };
        let bar_rect = Rect::from_min_max(Pos2::new(x, mid_y - half_h), Pos2::new(x + bar_w, mid_y + half_h));
        p.rect_filled(bar_rect, Rounding::same(1.5), col);
    }
}

fn load_banner_texture(ctx: &egui::Context) -> Option<TextureHandle> {
    let img = image::load_from_memory(BANNER_PNG).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_img = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture("harmonica_banner", color_img, egui::TextureOptions::LINEAR))
}

fn format_time(sec: f64) -> String {
    let s = sec.max(0.0) as u64;
    format!("{:02}:{:02}", s / 60, s % 60)
}

fn apply_obsidian_gold_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_CARD;
    visuals.window_stroke = Stroke::new(1.2_f32, COPPER_ACCENT);
    visuals.window_rounding = Rounding::same(10.0);
    visuals.panel_fill = BG_OBSIDIAN;
    visuals.extreme_bg_color = BG_OBSIDIAN;
    visuals.faint_bg_color = BG_SURFACE;
    visuals.override_text_color = Some(TEXT_CREAM);
    visuals.selection.bg_fill = GOLD_BRIGHT;
    visuals.selection.stroke = Stroke::new(1.0_f32, BG_OBSIDIAN);
    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_CREAM);
    visuals.widgets.inactive.bg_fill = BG_SURFACE;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_CREAM);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x36, 0x2C, 0x24);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, GOLD_BRIGHT);
    visuals.widgets.open.bg_fill = BG_SURFACE;
    ctx.set_visuals(visuals);
}

fn setup_vietnamese_fonts(ctx: &egui::Context) {
    let candidates = [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        r"C:\Windows\Fonts\tahoma.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert("vn_sys".to_owned(), egui::FontData::from_owned(bytes).into());
            fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "vn_sys".to_owned());
            ctx.set_fonts(fonts);
            break;
        }
    }
}
