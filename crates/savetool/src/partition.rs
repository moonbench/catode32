//! ESP-IDF partition table parsing, to find the save partition on a device.
//!
//! The table sits at flash 0x8000 as 32-byte entries:
//!
//! ```text
//! magic 0xAA 0x50 | type u8 | subtype u8 | offset u32 LE | size u32 LE |
//! label [u8; 16] (NUL padded) | flags u32 LE
//! ```
//!
//! It ends at an MD5 entry (magic 0xEB 0xEB) or at erased flash (0xFF).

/// Where the bootloader keeps the partition table.
pub const TABLE_ADDR: u32 = 0x8000;
/// Bytes to read for the table (ESP-IDF's maximum).
pub const TABLE_LEN: u32 = 0xC00;

const ENTRY_LEN: usize = 32;
const TYPE_DATA: u8 = 0x01;
const SUBTYPE_NVS: u8 = 0x02;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub label: String,
    pub ty: u8,
    pub subtype: u8,
    pub offset: u32,
    pub size: u32,
}

/// Parse a partition table. Errors if it doesn't start with a valid entry.
pub fn parse(bytes: &[u8]) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    for e in bytes.chunks_exact(ENTRY_LEN) {
        if e[0] != 0xAA || e[1] != 0x50 {
            break;
        }
        let u32_at = |i: usize| u32::from_le_bytes([e[i], e[i + 1], e[i + 2], e[i + 3]]);
        let label = &e[12..28];
        let end = label.iter().position(|&b| b == 0).unwrap_or(label.len());
        out.push(Entry {
            label: String::from_utf8_lossy(&label[..end]).into_owned(),
            ty: e[2],
            subtype: e[3],
            offset: u32_at(4),
            size: u32_at(8),
        });
    }
    if out.is_empty() {
        return Err("no partition table found at 0x8000".into());
    }
    Ok(out)
}

/// The save partition: the first data/nvs entry, as the firmware picks it.
pub fn find_nvs(entries: &[Entry]) -> Option<&Entry> {
    entries.iter().find(|e| e.ty == TYPE_DATA && e.subtype == SUBTYPE_NVS)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(ty: u8, subtype: u8, offset: u32, size: u32, label: &str) -> [u8; 32] {
        let mut e = [0u8; 32];
        e[0] = 0xAA;
        e[1] = 0x50;
        e[2] = ty;
        e[3] = subtype;
        e[4..8].copy_from_slice(&offset.to_le_bytes());
        e[8..12].copy_from_slice(&size.to_le_bytes());
        e[12..12 + label.len()].copy_from_slice(label.as_bytes());
        e
    }

    /// The default table espflash writes: nvs, phy_init, factory app.
    fn default_table() -> Vec<u8> {
        let mut t = Vec::new();
        t.extend(entry(0x01, 0x02, 0x9000, 0x6000, "nvs"));
        t.extend(entry(0x01, 0x01, 0xF000, 0x1000, "phy_init"));
        t.extend(entry(0x00, 0x00, 0x10000, 0x3F0000, "factory"));
        let mut md5 = [0xFFu8; 32];
        md5[0] = 0xEB;
        md5[1] = 0xEB;
        t.extend(md5);
        t.resize(TABLE_LEN as usize, 0xFF);
        t
    }

    #[test]
    fn finds_nvs_in_the_default_table() {
        let entries = parse(&default_table()).unwrap();
        assert_eq!(entries.len(), 3);
        let nvs = find_nvs(&entries).unwrap();
        assert_eq!((nvs.offset, nvs.size, nvs.label.as_str()), (0x9000, 0x6000, "nvs"));
    }

    #[test]
    fn table_without_nvs_has_no_save_partition() {
        let mut t = Vec::new();
        t.extend(entry(0x00, 0x00, 0x10000, 0x100000, "factory"));
        t.resize(TABLE_LEN as usize, 0xFF);
        assert!(find_nvs(&parse(&t).unwrap()).is_none());
    }

    #[test]
    fn erased_flash_is_not_a_table() {
        assert!(parse(&[0xFF; TABLE_LEN as usize]).is_err());
    }
}
