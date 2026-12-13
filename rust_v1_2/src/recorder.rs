use crate::config::NoteEvent;
use crate::win32;
use std::time::Instant;

const NOTE_KEYS: [(&str, &str); 8] = [
    ("1", "z"),
    ("2", "x"),
    ("3", "c"),
    ("4", "v"),
    ("5", "b"),
    ("6", "n"),
    ("7", "m"),
    ("8", ","),
];

/// Ghi lại thao tác tay người dùng tự thổi kèn (phím z..m,, + chuột trái/giữa/phải).
pub struct LiveRecorder {
    pub active: bool,
    events: Vec<NoteEvent>,
    current_note: Option<(String, Vec<String>, Instant)>,
    last_release: Option<Instant>,
}

impl LiveRecorder {
    pub fn new() -> Self {
        Self {
            active: false,
            events: Vec::new(),
            current_note: None,
            last_release: None,
        }
    }

    pub fn start(&mut self) {
        self.active = true;
        self.events.clear();
        self.current_note = None;
        self.last_release = None;
    }

    pub fn stop_and_take(&mut self) -> Vec<NoteEvent> {
        self.finish_current();
        self.active = false;
        std::mem::take(&mut self.events)
    }

    pub fn recorded_count(&self) -> usize {
        self.events.len()
    }

    pub fn poll(&mut self) {
        if !self.active {
            return;
        }
        let mut pressed_note: Option<&str> = None;
        for &(note, key) in &NOTE_KEYS {
            if let Some(vk) = win32::parse_vk(key) {
                if win32::is_key_down(vk) {
                    pressed_note = Some(note);
                    break;
                }
            }
        }

        match (&self.current_note, pressed_note) {
            (None, Some(n)) => {
                if let Some(lr) = self.last_release {
                    let gap = lr.elapsed().as_secs_f64();
                    if gap > 0.05 {
                        self.events.push(NoteEvent("REST".into(), gap.min(4.0), 0.0, vec![]));
                    }
                }
                let mut btns = Vec::new();
                if win32::is_key_down(0x01) { btns.push("LEFT".into()); }
                if win32::is_key_down(0x02) { btns.push("RIGHT".into()); }
                if win32::is_key_down(0x04) { btns.push("MIDDLE".into()); }
                self.current_note = Some((n.to_string(), btns, Instant::now()));
            }
            (Some((cur, _, _)), Some(n)) if cur != n => {
                self.finish_current();
                let mut btns = Vec::new();
                if win32::is_key_down(0x01) { btns.push("LEFT".into()); }
                if win32::is_key_down(0x02) { btns.push("RIGHT".into()); }
                if win32::is_key_down(0x04) { btns.push("MIDDLE".into()); }
                self.current_note = Some((n.to_string(), btns, Instant::now()));
            }
            (Some(_), None) => {
                self.finish_current();
            }
            _ => {}
        }
    }

    fn finish_current(&mut self) {
        if let Some((n, btns, started)) = self.current_note.take() {
            let hold = started.elapsed().as_secs_f64().clamp(0.03, 5.0);
            self.events.push(NoteEvent(n, hold, 0.014, btns));
            self.last_release = Some(Instant::now());
        }
    }
}
