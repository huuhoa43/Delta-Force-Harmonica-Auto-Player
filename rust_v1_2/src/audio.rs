use crate::config::NoteEvent;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;

#[cfg(windows)]
use windows_sys::Win32::Media::Audio::{
    midiOutClose, midiOutOpen, midiOutReset, midiOutShortMsg, HMIDIOUT,
};

enum AudioCmd {
    Play {
        events: Vec<NoteEvent>,
        speed: f64,
        gen_id: u64,
    },
    Stop,
    Beep,
}

/// Phát nghe thử giai điệu bằng tiếng kèn Harmonica (GM Program 22).
/// Giữ sẵn 1 handle HMIDIOUT đã mở trước nên bấm phát là kêu ngay (0ms delay),
/// và bấm dừng là gọi midiOutReset tắt tiếng tức thì.
pub struct AudioPreview {
    tx: mpsc::Sender<AudioCmd>,
    gen: Arc<AtomicU64>,
    playing: Arc<AtomicBool>,
}

impl AudioPreview {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<AudioCmd>();
        let gen = Arc::new(AtomicU64::new(0));
        let playing = Arc::new(AtomicBool::new(false));

        let gen_bg = Arc::clone(&gen);
        let playing_bg = Arc::clone(&playing);

        thread::spawn(move || {
            #[cfg(windows)]
            unsafe {
                let mut hmidi: HMIDIOUT = std::ptr::null_mut();
                if midiOutOpen(&mut hmidi, u32::MAX, 0, 0, 0) != 0 {
                    return;
                }
                // Chọn nhạc cụ Harmonica (Program 22) trên kênh 0
                midiOutShortMsg(hmidi, 0x0000_16C0);

                while let Ok(cmd) = rx.recv() {
                    match cmd {
                        AudioCmd::Beep => {
                            // Tiếng "tít" nhỏ phản hồi phím tắt (kênh 1, nốt C6 ngắn 35ms)
                            midiOutShortMsg(hmidi, 0x0048_5491);
                            thread::sleep(Duration::from_millis(35));
                            midiOutShortMsg(hmidi, 0x0000_5481);
                        }
                        AudioCmd::Stop => {
                            midiOutReset(hmidi);
                            midiOutShortMsg(hmidi, 0x0000_16C0);
                            playing_bg.store(false, Ordering::SeqCst);
                        }
                        AudioCmd::Play {
                            events,
                            speed,
                            gen_id,
                        } => {
                            if gen_bg.load(Ordering::SeqCst) != gen_id {
                                continue;
                            }
                            midiOutReset(hmidi);
                            midiOutShortMsg(hmidi, 0x0000_16C0);
                            playing_bg.store(true, Ordering::SeqCst);
                            let spd = speed.clamp(0.25, 4.0);

                            for ev in &events {
                                if gen_bg.load(Ordering::SeqCst) != gen_id {
                                    break;
                                }
                                let hold = (ev.1 / spd).max(0.02);
                                let gap = (ev.2 / spd).max(0.0);
                                let pitch = note_to_midi_pitch(&ev.0, &ev.3);

                                if let Some(p) = pitch {
                                    midiOutShortMsg(hmidi, 0x0069_0090u32 | ((p as u32) << 8));
                                }

                                if !sleep_until_gen(hold, &gen_bg, gen_id) {
                                    break;
                                }

                                if let Some(p) = pitch {
                                    midiOutShortMsg(hmidi, 0x0000_0080u32 | ((p as u32) << 8));
                                }

                                if gap > 0.0 && !sleep_until_gen(gap, &gen_bg, gen_id) {
                                    break;
                                }
                            }

                            midiOutReset(hmidi);
                            midiOutShortMsg(hmidi, 0x0000_16C0);
                            if gen_bg.load(Ordering::SeqCst) == gen_id {
                                playing_bg.store(false, Ordering::SeqCst);
                            }
                        }
                    }
                }

                midiOutReset(hmidi);
                midiOutClose(hmidi);
            }
            #[cfg(not(windows))]
            {
                let _ = (rx, gen_bg, playing_bg);
            }
        });

        Self { tx, gen, playing }
    }

    pub fn is_playing(&self) -> bool {
        self.playing.load(Ordering::SeqCst)
    }

    pub fn beep(&self) {
        let _ = self.tx.send(AudioCmd::Beep);
    }

    pub fn stop(&self) {
        self.gen.fetch_add(1, Ordering::SeqCst);
        self.playing.store(false, Ordering::SeqCst);
        let _ = self.tx.send(AudioCmd::Stop);
    }

    pub fn start(&self, events: Vec<NoteEvent>, speed: f64) {
        let gen_id = self.gen.fetch_add(1, Ordering::SeqCst) + 1;
        self.playing.store(true, Ordering::SeqCst);
        let _ = self.tx.send(AudioCmd::Play {
            events,
            speed,
            gen_id,
        });
    }
}

fn sleep_until_gen(sec: f64, gen: &AtomicU64, expected: u64) -> bool {
    let steps = ((sec / 0.01).ceil() as usize).max(1);
    let step_dur = Duration::from_secs_f64(sec / steps as f64);
    for _ in 0..steps {
        if gen.load(Ordering::SeqCst) != expected {
            return false;
        }
        thread::sleep(step_dur);
    }
    true
}

fn note_to_midi_pitch(note: &str, buttons: &[String]) -> Option<u8> {
    if note.eq_ignore_ascii_case("REST") {
        return None;
    }
    let base: i32 = match note.trim().to_lowercase().as_str() {
        "1" | "z" => 60,
        "2" | "x" => 62,
        "3" | "c" => 64,
        "4" | "v" => 65,
        "5" | "b" => 67,
        "6" | "n" => 69,
        "7" | "m" => 71,
        "8" | "," => 72,
        _ => return None,
    };
    let mut p = base;
    for b in buttons {
        match b.to_uppercase().as_str() {
            "LEFT" => p -= 12,
            "RIGHT" => p += 12,
            "MIDDLE" => p += 1,
            _ => {}
        }
    }
    Some(p.clamp(24, 108) as u8)
}
