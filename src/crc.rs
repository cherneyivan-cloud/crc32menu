//! Расчёт CRC-32 (IEEE 802.3) без внешних крейтов.
//! Потоковый (файл читается кусками) + быстрый метод "slice-by-8".

use std::fs::File;
use std::io::{self, Read};
use std::sync::OnceLock;

const POLY: u32 = 0xEDB8_8320;

fn make_tables() -> [[u32; 256]; 8] {
    let mut t = [[0u32; 256]; 8];
    for i in 0..256u32 {
        let mut c = i;
        for _ in 0..8 {
            c = if c & 1 != 0 { POLY ^ (c >> 1) } else { c >> 1 };
        }
        t[0][i as usize] = c;
    }
    for k in 1..8 {
        for i in 0..256usize {
            let c = t[k - 1][i];
            t[k][i] = (c >> 8) ^ t[0][(c & 0xFF) as usize];
        }
    }
    t
}

fn tables() -> &'static [[u32; 256]; 8] {
    static T: OnceLock<[[u32; 256]; 8]> = OnceLock::new();
    T.get_or_init(make_tables)
}

fn update(mut crc: u32, data: &[u8]) -> u32 {
    let t = tables();
    let mut i = 0;
    while i + 8 <= data.len() {
        let v1 = u32::from_le_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]);
        let v2 = u32::from_le_bytes([data[i + 4], data[i + 5], data[i + 6], data[i + 7]]);
        crc ^= v1;
        crc = t[7][(crc & 0xFF) as usize]
            ^ t[6][((crc >> 8) & 0xFF) as usize]
            ^ t[5][((crc >> 16) & 0xFF) as usize]
            ^ t[4][(crc >> 24) as usize]
            ^ t[3][(v2 & 0xFF) as usize]
            ^ t[2][((v2 >> 8) & 0xFF) as usize]
            ^ t[1][((v2 >> 16) & 0xFF) as usize]
            ^ t[0][(v2 >> 24) as usize];
        i += 8;
    }
    for &b in &data[i..] {
        crc = t[0][((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc
}

/// CRC-32 произвольного блока байт (init/xor наружные).
pub fn crc32_bytes(data: &[u8]) -> u32 {
    update(0xFFFF_FFFF, data) ^ 0xFFFF_FFFF
}

/// CRC-32 файла, читая его потоково (подходит для больших файлов).
pub fn crc32_file(path: &str) -> io::Result<u32> {
    let mut f = File::open(path)?;
    let mut buf = vec![0u8; 1 << 16];
    let mut crc: u32 = 0xFFFF_FFFF;
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        crc = update(crc, &buf[..n]);
    }
    Ok(crc ^ 0xFFFF_FFFF)
}

/// Человекочитаемый вид: 8 шестнадцатеричных цифр в верхнем регистре.
pub fn fmt(crc: u32) -> String {
    format!("{:08X}", crc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_vectors() {
        assert_eq!(crc32_bytes(b""), 0x0000_0000);
        assert_eq!(crc32_bytes(b"a"), 0xE8B7_BE43);
        assert_eq!(crc32_bytes(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32_bytes(b"The quick brown fox jumps over the lazy dog"), 0x414F_A339);
    }

    #[test]
    fn empty_and_repeat() {
        assert_eq!(crc32_bytes(b"aaaa"), 0xAD98_E545);
        assert_eq!(crc32_bytes(b"aaaaaaaaaaaaaaaa"), 0xCFD6_68D5);
    }
}