//! A minimal zip writer: stored entries only (MIDI and JSON are small), no timestamps.

use std::io::{self, Write};

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg());
        }
    }
    !crc
}

fn too_big() -> io::Error {
    io::Error::other("too large for a zip file")
}

fn u16le(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn u32le(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

/// The fields a local header and a central directory entry share.
fn common(out: &mut Vec<u8>, crc: u32, size: u32, name_len: u16) {
    u16le(out, 20); // version needed
    u16le(out, 1 << 11); // names are UTF-8
    u16le(out, 0); // stored
    u16le(out, 0); // time
    u16le(out, 0x21); // date: 1980-01-01
    u32le(out, crc);
    u32le(out, size);
    u32le(out, size);
    u16le(out, name_len);
    u16le(out, 0); // extra field
}

/// Write `entries` (name, content) as a zip file.
pub fn write(out: &mut dyn Write, entries: &[(String, Vec<u8>)]) -> io::Result<()> {
    let count = u16::try_from(entries.len()).map_err(|_| too_big())?;
    let mut offset = 0u32;
    let mut central = Vec::new();
    for (name, data) in entries {
        let size = u32::try_from(data.len()).map_err(|_| too_big())?;
        let name_len = u16::try_from(name.len()).map_err(|_| too_big())?;
        let crc = crc32(data);
        let mut local = Vec::new();
        u32le(&mut local, 0x0403_4b50);
        common(&mut local, crc, size, name_len);
        local.extend_from_slice(name.as_bytes());
        out.write_all(&local)?;
        out.write_all(data)?;

        u32le(&mut central, 0x0201_4b50);
        u16le(&mut central, 20); // version made by
        common(&mut central, crc, size, name_len);
        u16le(&mut central, 0); // comment
        u16le(&mut central, 0); // disk
        u16le(&mut central, 0); // internal attributes
        u32le(&mut central, 0); // external attributes
        u32le(&mut central, offset);
        central.extend_from_slice(name.as_bytes());

        offset = u32::try_from(local.len())
            .ok()
            .and_then(|l| offset.checked_add(l))
            .and_then(|o| o.checked_add(size))
            .ok_or_else(too_big)?;
    }
    let central_len = u32::try_from(central.len()).map_err(|_| too_big())?;
    out.write_all(&central)?;
    let mut end = Vec::new();
    u32le(&mut end, 0x0605_4b50);
    u16le(&mut end, 0);
    u16le(&mut end, 0);
    u16le(&mut end, count);
    u16le(&mut end, count);
    u32le(&mut end, central_len);
    u32le(&mut end, offset);
    u16le(&mut end, 0);
    out.write_all(&end)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    fn le(b: &[u8], at: usize, n: usize) -> usize {
        b[at..at + n]
            .iter()
            .rev()
            .fold(0, |v, &x| (v << 8) | usize::from(x))
    }

    /// Read a stored-only zip through its central directory, checking every checksum.
    pub fn read(zip: &[u8]) -> Vec<(String, Vec<u8>)> {
        let end = zip.len() - 22;
        assert_eq!(le(zip, end, 4), 0x0605_4b50);
        let mut at = le(zip, end + 16, 4);
        (0..le(zip, end + 10, 2))
            .map(|_| {
                assert_eq!(le(zip, at, 4), 0x0201_4b50);
                let (crc, size) = (le(zip, at + 16, 4), le(zip, at + 24, 4));
                let name_len = le(zip, at + 28, 2);
                let local = le(zip, at + 42, 4);
                let name = String::from_utf8(zip[at + 46..at + 46 + name_len].to_vec()).unwrap();
                assert_eq!(le(zip, local, 4), 0x0403_4b50);
                let data_at = local + 30 + le(zip, local + 26, 2) + le(zip, local + 28, 2);
                let data = zip[data_at..data_at + size].to_vec();
                assert_eq!(crc32(&data) as usize, crc);
                at += 46 + name_len;
                (name, data)
            })
            .collect()
    }

    #[test]
    fn round_trips_and_checksums() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        let entries = vec![
            ("space.json".to_string(), b"{}".to_vec()),
            ("songs/a.mid".to_string(), vec![0u8; 1000]),
            ("songs/empty.mid".to_string(), Vec::new()),
        ];
        let mut out = Vec::new();
        write(&mut out, &entries).unwrap();
        assert_eq!(read(&out), entries);
    }
}
