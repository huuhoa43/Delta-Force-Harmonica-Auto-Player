use crate::config::NoteEvent;
use std::fs;
use std::path::Path;

const MIN_OFFSET: i32 = -12;
const MAX_OFFSET: i32 = 25;
const RETRIGGER_GAP: f64 = 0.014;

/// Ánh xạ độ cao (0..11 trong 1 quãng tám) sang (số nốt 1..7, cần giữ chuột giữa)
fn degree_to_note(semitone: i32) -> (&'static str, bool) {
    match semitone.rem_euclid(12) {
        0 => ("1", false),
        1 => ("1", true),
        2 => ("2", false),
        3 => ("2", true),
        4 => ("3", false),
        5 => ("4", false),
        6 => ("4", true),
        7 => ("5", false),
        8 => ("5", true),
        9 => ("6", false),
        10 => ("6", true),
        _ => ("7", false),
    }
}

fn read_vlq(data: &[u8], pos: &mut usize) -> Result<u32, String> {
    let mut val: u32 = 0;
    for _ in 0..4 {
        if *pos >= data.len() {
            return Err("MIDI VLQ bị cắt cụt".into());
        }
        let b = data[*pos];
        *pos += 1;
        val = (val << 7) | (b & 0x7F) as u32;
        if b & 0x80 == 0 {
            return Ok(val);
        }
    }
    Err("MIDI VLQ không hợp lệ".into())
}

#[derive(Debug, Clone)]
struct RawNote {
    start_sec: f64,
    end_sec: f64,
    pitch: i32,
}

/// Thông tin 1 track trong file MIDI (để người dùng chọn khi có nhiều nhạc cụ)
#[derive(Debug, Clone)]
pub struct MidiTrackInfo {
    pub index: usize,
    pub name: String,
    pub note_count: usize,
}

/// Đọc danh sách các track có nốt trong file MIDI
pub fn list_midi_tracks(path: &Path) -> Result<Vec<MidiTrackInfo>, String> {
    let bytes = fs::read(path).map_err(|e| format!("Không đọc được file MIDI: {e}"))?;
    list_midi_tracks_bytes(&bytes)
}

pub fn list_midi_tracks_bytes(data: &[u8]) -> Result<Vec<MidiTrackInfo>, String> {
    if data.len() < 14 || &data[0..4] != b"MThd" {
        return Err("File không phải định dạng MIDI".into());
    }
    let header_len = u32::from_be_bytes([data[4], data[5], data[6], data[7]]) as usize;
    let mut pos = 8 + header_len;
    let mut tracks = Vec::new();
    let mut trk_idx = 0usize;

    while pos + 8 <= data.len() {
        let tag = &data[pos..pos + 4];
        let chunk_len = u32::from_be_bytes([data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7]]) as usize;
        pos += 8;
        let end = (pos + chunk_len).min(data.len());
        if tag == b"MTrk" {
            let mut tpos = pos;
            let mut running_status: u8 = 0;
            let mut name = format!("Track {}", trk_idx + 1);
            let mut count = 0usize;
            while tpos < end {
                let _ = read_vlq(data, &mut tpos)?;
                if tpos >= end { break; }
                let mut status = data[tpos];
                if status & 0x80 != 0 {
                    tpos += 1;
                    if status < 0xF0 { running_status = status; }
                } else {
                    status = running_status;
                }
                match status {
                    0xFF => {
                        if tpos >= end { break; }
                        let mt = data[tpos]; tpos += 1;
                        let ml = read_vlq(data, &mut tpos)? as usize;
                        if mt == 0x03 && tpos + ml <= end {
                            let s = String::from_utf8_lossy(&data[tpos..tpos + ml]).trim().to_string();
                            if !s.is_empty() { name = s; }
                        }
                        tpos = (tpos + ml).min(end);
                    }
                    0xF0 | 0xF7 => {
                        let sl = read_vlq(data, &mut tpos)? as usize;
                        tpos = (tpos + sl).min(end);
                    }
                    0x80..=0xEF => {
                        let kind = status & 0xF0;
                        let ch = status & 0x0F;
                        let dlen = if kind == 0xC0 || kind == 0xD0 { 1 } else { 2 };
                        if tpos + dlen > end { break; }
                        let d2 = if dlen == 2 { data[tpos + 1] } else { 0 };
                        tpos += dlen;
                        if ch != 9 && kind == 0x90 && d2 > 0 {
                            count += 1;
                        }
                    }
                    _ => break,
                }
            }
            if count > 0 {
                tracks.push(MidiTrackInfo { index: trk_idx, name, note_count: count });
            }
            trk_idx += 1;
        }
        pos = end;
    }
    Ok(tracks)
}

/// Đọc file .mid/.midi chuẩn SMF (format 0/1) với tùy chọn track_filter & arpeggio_mode + Auto-Trim đầu/cuối.
pub fn parse_midi_file_opts(
    path: &Path,
    track_filter: Option<usize>,
    arpeggio_mode: bool,
) -> Result<(String, Vec<NoteEvent>), String> {
    let bytes = fs::read(path).map_err(|e| format!("Không đọc được file MIDI: {e}"))?;
    let events = parse_midi_bytes_opts(&bytes, track_filter, arpeggio_mode)?;
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Imported MIDI")
        .to_string();
    Ok((title, events))
}

pub fn parse_midi_bytes(data: &[u8]) -> Result<Vec<NoteEvent>, String> {
    parse_midi_bytes_opts(data, None, false)
}

pub fn parse_midi_bytes_opts(
    data: &[u8],
    track_filter: Option<usize>,
    arpeggio_mode: bool,
) -> Result<Vec<NoteEvent>, String> {
    if data.len() < 14 || &data[0..4] != b"MThd" {
        return Err("File không phải định dạng MIDI (thiếu header MThd)".into());
    }
    let header_len = u32::from_be_bytes([data[4], data[5], data[6], data[7]]) as usize;
    let division = u16::from_be_bytes([data[12], data[13]]);
    if division & 0x8000 != 0 || division == 0 {
        return Err("Không hỗ trợ định dạng SMPTE timecode".into());
    }
    let tpq = division as f64;

    let mut pos = 8 + header_len;
    let mut tempos: Vec<(u64, u32)> = vec![(0, 500_000)]; // mặc định 120 BPM
    let mut note_spans: Vec<(u64, u64, i32)> = Vec::new();
    let mut trk_idx = 0usize;

    while pos + 8 <= data.len() {
        let tag = &data[pos..pos + 4];
        let chunk_len = u32::from_be_bytes([data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7]]) as usize;
        pos += 8;
        let end = (pos + chunk_len).min(data.len());
        if tag == b"MTrk" {
            let keep_notes = track_filter.map(|f| f == trk_idx).unwrap_or(true);
            trk_idx += 1;
            let mut tpos = pos;
            let mut tick: u64 = 0;
            let mut running_status: u8 = 0;
            let mut active: Vec<(u8, i32, u64)> = Vec::new();

            while tpos < end {
                let delta = read_vlq(data, &mut tpos)? as u64;
                tick += delta;
                if tpos >= end {
                    break;
                }
                let mut status = data[tpos];
                if status & 0x80 != 0 {
                    tpos += 1;
                    if status < 0xF0 {
                        running_status = status;
                    }
                } else {
                    status = running_status;
                }

                match status {
                    0xFF => {
                        if tpos >= end {
                            break;
                        }
                        let meta_type = data[tpos];
                        tpos += 1;
                        let mlen = read_vlq(data, &mut tpos)? as usize;
                        if meta_type == 0x51 && mlen == 3 && tpos + 3 <= end {
                            let us = ((data[tpos] as u32) << 16)
                                | ((data[tpos + 1] as u32) << 8)
                                | (data[tpos + 2] as u32);
                            tempos.push((tick, us.max(1)));
                        }
                        tpos = (tpos + mlen).min(end);
                    }
                    0xF0 | 0xF7 => {
                        let slen = read_vlq(data, &mut tpos)? as usize;
                        tpos = (tpos + slen).min(end);
                    }
                    0x80..=0xEF => {
                        let kind = status & 0xF0;
                        let ch = status & 0x0F;
                        let dlen = if kind == 0xC0 || kind == 0xD0 { 1 } else { 2 };
                        if tpos + dlen > end {
                            break;
                        }
                        let d1 = data[tpos];
                        let d2 = if dlen == 2 { data[tpos + 1] } else { 0 };
                        tpos += dlen;

                        // Bỏ qua kênh trống (channel 9) hoặc track không được chọn
                        if ch == 9 || !keep_notes {
                            continue;
                        }
                        if kind == 0x90 && d2 > 0 {
                            active.push((ch, d1 as i32, tick));
                        } else if kind == 0x80 || (kind == 0x90 && d2 == 0) {
                            if let Some(idx) = active.iter().position(|(c, p, _)| *c == ch && *p == d1 as i32) {
                                let (_, pitch, start_tick) = active.remove(idx);
                                if tick > start_tick {
                                    note_spans.push((start_tick, tick, pitch));
                                }
                            }
                        }
                    }
                    _ => break,
                }
            }
        }
        pos = end;
    }

    if note_spans.is_empty() {
        return Err("File MIDI không có nốt nhạc nào (hoặc chỉ có kênh trống)".into());
    }

    tempos.sort_by_key(|(t, _)| *t);
    let tick_to_sec = |target: u64| -> f64 {
        let mut sec = 0.0;
        let mut last_tick = 0u64;
        let mut cur_tempo = 500_000u32;
        for &(t, us) in &tempos {
            if t >= target {
                break;
            }
            if t > last_tick {
                sec += ((t - last_tick) as f64 / tpq) * (cur_tempo as f64 / 1_000_000.0);
                last_tick = t;
            }
            cur_tempo = us;
        }
        if target > last_tick {
            sec += ((target - last_tick) as f64 / tpq) * (cur_tempo as f64 / 1_000_000.0);
        }
        sec
    };

    // Chuyển sang giây & giữ nốt cao nhất nếu trùng thời điểm (monophonic harmonica)
    let mut notes: Vec<RawNote> = note_spans
        .into_iter()
        .map(|(s, e, p)| RawNote {
            start_sec: tick_to_sec(s),
            end_sec: tick_to_sec(e),
            pitch: p,
        })
        .collect();
    notes.sort_by(|a, b| {
        a.start_sec
            .total_cmp(&b.start_sec)
            .then_with(|| b.pitch.cmp(&a.pitch))
    });

    // Arpeggio Mode: nếu nhiều nốt cùng thời điểm (hợp âm), rải cách nhau 15ms từ thấp lên cao
    if arpeggio_mode {
        let mut i = 0;
        while i < notes.len() {
            let t0 = notes[i].start_sec;
            let mut j = i + 1;
            while j < notes.len() && (notes[j].start_sec - t0).abs() < 0.012 {
                j += 1;
            }
            if j - i > 1 {
                notes[i..j].sort_by_key(|n| n.pitch);
                for (k, n) in notes[i..j].iter_mut().enumerate() {
                    n.start_sec += k as f64 * 0.015;
                }
            }
            i = j;
        }
        notes.sort_by(|a, b| a.start_sec.total_cmp(&b.start_sec));
    }

    // Tự động dịch tông về dải 38 bán âm [-12..25] quanh C4 (MIDI 60)
    let mut pitches: Vec<i32> = notes.iter().map(|n| n.pitch).collect();
    pitches.sort();
    let median = pitches[pitches.len() / 2];
    let shift = 66 - median; // tâm dải harmonica ~ F#4

    let mut events = Vec::new();
    let base_start = notes[0].start_sec;
    let mut cursor = 0.0f64;

    for (i, n) in notes.iter().enumerate() {
        let start = (n.start_sec - base_start).max(0.0);
        if start < cursor - 0.005 {
            continue;
        }
        if start > cursor + 0.02 {
            events.push(NoteEvent("REST".into(), (start - cursor).min(4.0), 0.0, vec![]));
        }

        let next_start = notes.get(i + 1).map(|nx| (nx.start_sec - base_start).max(start));
        let mut hold = (n.end_sec - n.start_sec).clamp(0.04, 3.0);
        if let Some(ns) = next_start {
            if ns > start && start + hold + RETRIGGER_GAP > ns {
                hold = (ns - start - RETRIGGER_GAP).max(0.03);
            }
        }

        let mut offset = n.pitch + shift - 60;
        while offset < MIN_OFFSET {
            offset += 12;
        }
        while offset > MAX_OFFSET {
            offset -= 12;
        }

        let (note_str, mid) = if offset == 25 {
            ("8", true)
        } else if offset == 24 {
            ("8", false)
        } else {
            degree_to_note(offset)
        };

        let mut buttons = Vec::new();
        if offset < 0 {
            buttons.push("LEFT".to_string());
        } else if offset >= 12 {
            buttons.push("RIGHT".to_string());
        }
        if mid {
            buttons.push("MIDDLE".to_string());
        }

        events.push(NoteEvent(note_str.to_string(), hold, RETRIGGER_GAP, buttons));
        cursor = start + hold + RETRIGGER_GAP;
    }

    // Auto-Trim: bỏ các REST thừa ở đầu và cuối bài
    while events.first().map(|e| e.0.eq_ignore_ascii_case("REST")).unwrap_or(false) {
        events.remove(0);
    }
    while events.last().map(|e| e.0.eq_ignore_ascii_case("REST")).unwrap_or(false) {
        events.pop();
    }

    Ok(events)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_minimal_midi() {
        // File MIDI tối giản: 1 track, 2 nốt C4 (60) và G4 (67)
        let mut midi: Vec<u8> = Vec::new();
        midi.extend_from_slice(b"MThd");
        midi.extend_from_slice(&6u32.to_be_bytes());
        midi.extend_from_slice(&0u16.to_be_bytes()); // format 0
        midi.extend_from_slice(&1u16.to_be_bytes()); // 1 track
        midi.extend_from_slice(&480u16.to_be_bytes()); // 480 TPQ

        let track: Vec<u8> = vec![
            0x00, 0x90, 60, 100, // Note On C4
            0x83, 0x60, 0x80, 60, 0, // Delta 480, Note Off C4
            0x00, 0x90, 67, 100, // Note On G4
            0x83, 0x60, 0x80, 67, 0, // Delta 480, Note Off G4
            0x00, 0xFF, 0x2F, 0x00, // End of track
        ];
        midi.extend_from_slice(b"MTrk");
        midi.extend_from_slice(&(track.len() as u32).to_be_bytes());
        midi.extend_from_slice(&track);

        let events = parse_midi_bytes(&midi).expect("Parse MIDI thành công");
        assert_eq!(events.len(), 2);
        assert!(events[0].1 > 0.3);
    }
}
