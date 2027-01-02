//! The preset headers of a sound bank.

use std::io::{Read, Seek, SeekFrom};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresetInfo {
    pub name: String,
    pub bank: u16,
    pub program: u16,
}

fn io_err(e: std::io::Error) -> String {
    e.to_string()
}

/// Reads only the `pdta/phdr` chunk of a RIFF `sfbk` file of `file_len` bytes.
pub fn read_presets_from<F: Read + Seek>(
    f: &mut F,
    file_len: u64,
) -> Result<Vec<PresetInfo>, String> {
    let mut head = [0u8; 12];
    f.read_exact(&mut head)
        .map_err(|_| "not a soundfont".to_string())?;
    if &head[0..4] != b"RIFF" || &head[8..12] != b"sfbk" {
        return Err("not a soundfont".into());
    }

    let mut pos = 12u64;
    while pos + 8 <= file_len {
        f.seek(SeekFrom::Start(pos)).map_err(io_err)?;
        let mut ch = [0u8; 12];
        let mut hdr = [0u8; 8];
        f.read_exact(&mut hdr).map_err(io_err)?;
        let size = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as u64;
        let next = pos + 8 + size + (size & 1);
        if &hdr[0..4] == b"LIST" && size >= 4 {
            f.read_exact(&mut ch[0..4]).map_err(io_err)?;
            if &ch[0..4] == b"pdta" {
                // A corrupt size must not reach past the file (it bounds later allocations).
                return read_pdta(f, pos + 12, (pos + 8 + size).min(file_len));
            }
        }
        pos = next;
    }
    Err("no preset headers found".into())
}

fn read_pdta<F: Read + Seek>(f: &mut F, mut pos: u64, end: u64) -> Result<Vec<PresetInfo>, String> {
    while pos + 8 <= end {
        f.seek(SeekFrom::Start(pos)).map_err(io_err)?;
        let mut hdr = [0u8; 8];
        f.read_exact(&mut hdr).map_err(io_err)?;
        let size = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as u64;
        if &hdr[0..4] == b"phdr" {
            if pos + 8 + size > end || !size.is_multiple_of(38) {
                return Err("corrupt preset header".into());
            }
            let mut buf = vec![0u8; size as usize];
            f.read_exact(&mut buf).map_err(io_err)?;
            let mut out = Vec::new();
            let count = buf.len() / 38;
            // The final record is the terminal "EOP" sentinel.
            for rec in buf.chunks_exact(38).take(count.saturating_sub(1)) {
                let name_end = rec[..20].iter().position(|&b| b == 0).unwrap_or(20);
                let name = String::from_utf8_lossy(&rec[..name_end]).trim().to_string();
                out.push(PresetInfo {
                    name,
                    program: u16::from_le_bytes([rec[20], rec[21]]),
                    bank: u16::from_le_bytes([rec[22], rec[23]]),
                });
            }
            return Ok(out);
        }
        pos += 8 + size + (size & 1);
    }
    Err("no preset headers found".into())
}
