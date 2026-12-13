use crate::config::NoteEvent;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::io::{Read, Write};

const PREFIX: &str = "DFH1:";
const B64_CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn b64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_CHARS[((n >> 18) & 63) as usize] as char);
        out.push(B64_CHARS[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { B64_CHARS[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { B64_CHARS[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn b64_decode(input: &str) -> Result<Vec<u8>, String> {
    let mut table = [255u8; 128];
    for (i, &c) in B64_CHARS.iter().enumerate() {
        table[c as usize] = i as u8;
    }
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if clean.len() % 4 != 0 {
        return Err("Mã chia sẻ bị thiếu ký tự".into());
    }
    let mut out = Vec::with_capacity(clean.len() / 4 * 3);
    for chunk in clean.chunks(4) {
        let mut vals = [0u32; 4];
        let mut pad = 0;
        for (i, &b) in chunk.iter().enumerate() {
            if b == b'=' {
                pad += 1;
                vals[i] = 0;
            } else if (b as usize) < 128 && table[b as usize] != 255 {
                vals[i] = table[b as usize] as u32;
            } else {
                return Err("Mã chia sẻ chứa ký tự không hợp lệ".into());
            }
        }
        let n = (vals[0] << 18) | (vals[1] << 12) | (vals[2] << 6) | vals[3];
        out.push(((n >> 16) & 255) as u8);
        if pad < 2 {
            out.push(((n >> 8) & 255) as u8);
        }
        if pad < 1 {
            out.push((n & 255) as u8);
        }
    }
    Ok(out)
}

/// Mã hóa tên bài + danh sách nốt thành 1 dòng mã DFH1:...
pub fn encode_song(title: &str, events: &[NoteEvent]) -> Result<String, String> {
    let json = serde_json::to_vec(&(title, events)).map_err(|e| e.to_string())?;
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::best());
    enc.write_all(&json).map_err(|e| e.to_string())?;
    let compressed = enc.finish().map_err(|e| e.to_string())?;
    Ok(format!("{PREFIX}{}", b64_encode(&compressed)))
}

/// Giải mã chuỗi DFH1:... thành (tên bài, danh sách nốt)
pub fn decode_song(code: &str) -> Result<(String, Vec<NoteEvent>), String> {
    let trimmed = code.trim();
    let body = trimmed
        .strip_prefix(PREFIX)
        .ok_or("Mã không đúng định dạng (phải bắt đầu bằng DFH1:)")?;
    let compressed = b64_decode(body)?;
    let mut dec = ZlibDecoder::new(&compressed[..]);
    let mut json = Vec::new();
    dec.read_to_end(&mut json)
        .map_err(|_| "Không giải nén được mã bài hát (mã bị lỗi hoặc cắt cụt)".to_string())?;
    let (title, events): (String, Vec<NoteEvent>) =
        serde_json::from_slice(&json).map_err(|e| format!("Dữ liệu bài hát không hợp lệ: {e}"))?;
    if title.trim().is_empty() || events.is_empty() {
        return Err("Bài hát trong mã bị rỗng".into());
    }
    Ok((title, events))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_share_code_roundtrip() {
        let ev = vec![
            NoteEvent("1".into(), 0.25, 0.05, vec![]),
            NoteEvent("5".into(), 0.30, 0.05, vec!["RIGHT".into()]),
        ];
        let code = encode_song("Test Song", &ev).unwrap();
        assert!(code.starts_with("DFH1:"));
        let (t, decoded) = decode_song(&code).unwrap();
        assert_eq!(t, "Test Song");
        assert_eq!(decoded.len(), 2);
        assert_eq!(decoded[1].3, vec!["RIGHT"]);
    }
}
