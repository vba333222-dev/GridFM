//! Platform-independent logic of the Windows provider, kept free of OS calls and
//! `unsafe` so that it is also tested on other hosts.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::Error;

pub const ATTRIBUTE_DIRECTORY: u32 = 0x10;
pub const ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

const NAME_SURROGATE_BIT: u32 = 0x2000_0000;
/// The cloud family is `0x9000_001A` to `0x9000_F01A`; only this nibble varies.
pub const CLOUD_TAG: u32 = 0x9000_001A;
pub const CLOUD_TAG_VARIANT_MASK: u32 = 0x0000_F000;

/// Layout of `FILE_ID_EXTD_DIR_INFO`; `windows.rs` asserts it against the SDK.
pub const RECORD_NAME_OFFSET: usize = 88;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reparse {
    None,
    /// Names another object: a symbolic link, junction or mount point.
    Surrogate,
    Cloud,
    /// Unrecognized or unsupported; never opened as a directory.
    Other,
}

/// `tag` is meaningful only when the reparse attribute is set.
pub fn classify(attributes: u32, tag: u32) -> Reparse {
    if attributes & ATTRIBUTE_REPARSE_POINT == 0 {
        Reparse::None
    } else if tag & NAME_SURROGATE_BIT != 0 {
        Reparse::Surrogate
    } else if tag & !CLOUD_TAG_VARIANT_MASK == CLOUD_TAG {
        Reparse::Cloud
    } else {
        Reparse::Other
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identity {
    pub volume: u64,
    pub file_id: [u8; 16],
}

impl Identity {
    /// `None` for the placeholder values filesystems use when they have no ID.
    pub fn new(volume: u64, file_id: [u8; 16]) -> Option<Self> {
        let placeholder = file_id == [0; 16] || file_id == [0xFF; 16];
        (!placeholder).then_some(Self { volume, file_id })
    }
}

/// Rejects anything but a single path component. `:` would address an alternate
/// data stream.
pub fn valid_child_name(name: &[u16]) -> bool {
    const DOT: u16 = b'.' as u16;
    // `UNICODE_STRING` stores the length in bytes in a `u16`.
    const MAX_UNITS: usize = u16::MAX as usize / 2;
    !name.is_empty()
        && name.len() <= MAX_UNITS
        && name != [DOT]
        && name != [DOT, DOT]
        && !name
            .iter()
            .any(|&unit| [0, b'/' as u16, b'\\' as u16, b':' as u16].contains(&unit))
}

/// Categorizes a Win32 error code.
pub fn error_from_code(code: u32) -> Error {
    match code {
        // File or path not found, delete pending.
        2 | 3 | 303 => Error::NotFound,
        // `ERROR_FILE_EXISTS` and `ERROR_ALREADY_EXISTS`.
        80 | 183 => Error::Exists,
        5 => Error::PermissionDenied,
        // `ERROR_DIRECTORY`.
        267 => Error::NotADirectory,
        // `ERROR_INVALID_NAME`.
        123 => Error::InvalidName,
        // Sharing and lock violations.
        32 | 33 => Error::Locked,
        // Not ready, device or network gone or unreachable.
        21 | 53 | 55 | 59 | 64 | 67 | 1167 | 1231 => Error::Unavailable,
        _ => Error::Io(std::io::Error::from_raw_os_error(code as i32)),
    }
}

/// Converts 100 ns ticks since 1601. Zero means the filesystem has no value.
pub fn system_time(ticks: i64) -> Option<SystemTime> {
    const UNIX_EPOCH_TICKS: i64 = 116_444_736_000_000_000;
    if ticks <= 0 {
        return None;
    }
    let offset = ticks - UNIX_EPOCH_TICKS;
    let magnitude = offset.unsigned_abs();
    let duration = Duration::new(
        magnitude / 10_000_000,
        (magnitude % 10_000_000) as u32 * 100,
    );
    if offset < 0 {
        UNIX_EPOCH.checked_sub(duration)
    } else {
        UNIX_EPOCH.checked_add(duration)
    }
}

/// One directory entry as returned by the filesystem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub name: Vec<u16>,
    pub attributes: u32,
    /// Only when the reparse attribute is set.
    pub reparse_tag: Option<u32>,
    pub size: Option<u64>,
    pub created: i64,
    pub modified: i64,
    pub file_id: [u8; 16],
}

#[derive(Debug, PartialEq, Eq)]
pub struct Malformed;

fn field<const N: usize>(buffer: &[u8], offset: usize) -> Result<[u8; N], Malformed> {
    buffer
        .get(offset..)
        .and_then(|rest| rest.first_chunk::<N>())
        .copied()
        .ok_or(Malformed)
}

/// Parses a buffer of chained `FILE_ID_EXTD_DIR_INFO` records, omitting `.` and
/// `..`. The contents may come from a driver or file server and are untrusted.
pub fn parse_records(buffer: &[u8]) -> Result<Vec<Record>, Malformed> {
    let u32_at = |offset| field(buffer, offset).map(u32::from_le_bytes);
    let i64_at = |offset| field(buffer, offset).map(i64::from_le_bytes);

    let mut records = Vec::new();
    let mut start = 0;
    loop {
        let next = u32_at(start)? as usize;
        let name_bytes = u32_at(start + 60)? as usize;
        if name_bytes == 0 || name_bytes % 2 != 0 {
            return Err(Malformed);
        }
        let record_length = RECORD_NAME_OFFSET
            .checked_add(name_bytes)
            .ok_or(Malformed)?;
        // A non-zero link must move past this record, so the walk terminates.
        if next != 0 && next < record_length {
            return Err(Malformed);
        }
        let end = start.checked_add(record_length).ok_or(Malformed)?;
        let name: Vec<u16> = buffer
            .get(start + RECORD_NAME_OFFSET..end)
            .ok_or(Malformed)?
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        if name
            .iter()
            .any(|&unit| [0, b'/' as u16, b'\\' as u16].contains(&unit))
        {
            return Err(Malformed);
        }

        let attributes = u32_at(start + 56)?;
        let dot = b'.' as u16;
        if name != [dot] && name != [dot, dot] {
            records.push(Record {
                name,
                attributes,
                reparse_tag: (attributes & ATTRIBUTE_REPARSE_POINT != 0)
                    .then_some(u32_at(start + 68)?),
                size: u64::try_from(i64_at(start + 40)?).ok(),
                created: i64_at(start + 8)?,
                modified: i64_at(start + 24)?,
                file_id: field(buffer, start + 72)?,
            });
        }

        if next == 0 {
            return Ok(records);
        }
        start = start.checked_add(next).ok_or(Malformed)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    fn record(name: &[u16], attributes: u32, tag: u32) -> Vec<u8> {
        let mut bytes = vec![0; RECORD_NAME_OFFSET];
        bytes[8..16].copy_from_slice(&11_i64.to_le_bytes());
        bytes[24..32].copy_from_slice(&22_i64.to_le_bytes());
        bytes[40..48].copy_from_slice(&33_i64.to_le_bytes());
        bytes[56..60].copy_from_slice(&attributes.to_le_bytes());
        bytes[60..64].copy_from_slice(&(name.len() as u32 * 2).to_le_bytes());
        bytes[68..72].copy_from_slice(&tag.to_le_bytes());
        bytes[72..88].copy_from_slice(&[7; 16]);
        bytes.extend(name.iter().flat_map(|unit| unit.to_le_bytes()));
        bytes
    }

    /// Links records with 8-byte alignment, as the kernel does.
    fn chain(records: &[Vec<u8>]) -> Vec<u8> {
        let mut buffer = Vec::new();
        for (index, record) in records.iter().enumerate() {
            let mut record = record.clone();
            if index + 1 < records.len() {
                record.resize(record.len().next_multiple_of(8), 0);
                let next = record.len() as u32;
                record[..4].copy_from_slice(&next.to_le_bytes());
            }
            buffer.extend(record);
        }
        buffer
    }

    #[test]
    fn parses_chained_records_and_skips_dot_entries() {
        let lone_surrogate = [b'a' as u16, 0xD800];
        let mut buffer = chain(&[
            record(&wide("."), ATTRIBUTE_DIRECTORY, 0),
            record(&wide(".."), ATTRIBUTE_DIRECTORY, 0),
            record(&wide("file"), 0, 0xDEAD),
            record(&lone_surrogate, ATTRIBUTE_REPARSE_POINT, CLOUD_TAG),
        ]);
        // The API fills a larger buffer; trailing bytes must be ignored.
        buffer.resize(buffer.len() + 64, 0xAA);

        let records = parse_records(&buffer).unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(
            records[0],
            Record {
                name: wide("file"),
                attributes: 0,
                reparse_tag: None,
                size: Some(33),
                created: 11,
                modified: 22,
                file_id: [7; 16],
            }
        );
        assert_eq!(records[1].name, lone_surrogate);
        assert_eq!(records[1].reparse_tag, Some(CLOUD_TAG));
    }

    #[test]
    fn rejects_malformed_buffers() {
        let good = record(&wide("name"), 0, 0);
        let patched = |offset: usize, value: u32| {
            let mut bytes = good.clone();
            bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
            bytes
        };
        for (label, buffer) in [
            ("empty", Vec::new()),
            ("short header", good[..40].to_vec()),
            ("truncated name", good[..good.len() - 1].to_vec()),
            ("zero name", patched(60, 0)),
            ("odd name", patched(60, 7)),
            ("huge name", patched(60, u32::MAX - 1)),
            ("link into itself", patched(0, 8)),
            ("link past end", patched(0, 4096)),
            ("huge link", patched(0, u32::MAX)),
            ("separator", record(&wide(r"a\b"), 0, 0)),
            ("forward slash", record(&wide("a/b"), 0, 0)),
            ("NUL", record(&[b'a' as u16, 0], 0, 0)),
        ] {
            assert_eq!(parse_records(&buffer), Err(Malformed), "{label}");
        }
    }

    #[test]
    fn arbitrary_bytes_never_panic() {
        let good = chain(&[record(&wide("a"), 0, 0), record(&wide("b"), 0, 0)]);
        for length in 0..=good.len() {
            let _ = parse_records(&good[..length]);
        }
        for offset in 0..good.len() {
            for value in [0, 1, 0x7F, 0x80, 0xFF] {
                let mut bytes = good.clone();
                bytes[offset] = value;
                let _ = parse_records(&bytes);
            }
        }
    }

    #[test]
    fn classifies_reparse_points_conservatively() {
        let on = ATTRIBUTE_REPARSE_POINT;
        // Without the attribute the tag field is garbage.
        assert_eq!(classify(0, 0xA000_000C), Reparse::None);
        // Symbolic link, junction or mount point, WSL link.
        for tag in [0xA000_000C, 0xA000_0003, 0xA000_001D] {
            assert_eq!(classify(on, tag), Reparse::Surrogate, "{tag:#x}");
        }
        for variant in 0..16 {
            assert_eq!(classify(on, CLOUD_TAG | variant << 12), Reparse::Cloud);
        }
        // Unknown, deduplication, near misses of the cloud family.
        for tag in [0, 0x8000_0013, 0x9000_001B, 0x9001_001A, 0x8000_001A] {
            assert_eq!(classify(on, tag), Reparse::Other, "{tag:#x}");
        }
        // A surrogate bit wins even inside the cloud numbering.
        assert_eq!(classify(on, CLOUD_TAG | 0x2000_0000), Reparse::Surrogate);
    }

    #[test]
    fn identity_rejects_placeholders() {
        assert!(Identity::new(1, [0; 16]).is_none());
        assert!(Identity::new(1, [0xFF; 16]).is_none());
        assert_ne!(Identity::new(1, [2; 16]), Identity::new(3, [2; 16]));
        assert_ne!(Identity::new(1, [2; 16]), Identity::new(1, [3; 16]));
    }

    #[test]
    fn child_names_must_be_a_single_component() {
        for name in [
            "", ".", "..", r"a\b", "a/b", r"\", "f:stream", "::$DATA", "a\0",
        ] {
            assert!(!valid_child_name(&wide(name)), "{name:?}");
        }
        // Legal on the filesystem even where Win32 paths would mangle them.
        for name in ["a", "...", "CON", "trailing.", "trailing ", ".hidden"] {
            assert!(valid_child_name(&wide(name)), "{name:?}");
        }
        assert!(valid_child_name(&[0xD800]));
        assert!(valid_child_name(&vec![b'a' as u16; 32_767]));
        assert!(!valid_child_name(&vec![b'a' as u16; 32_768]));
    }

    #[test]
    fn categorizes_error_codes() {
        assert!(matches!(error_from_code(2), Error::NotFound));
        assert!(matches!(error_from_code(303), Error::NotFound));
        assert!(matches!(error_from_code(80), Error::Exists));
        assert!(matches!(error_from_code(183), Error::Exists));
        assert!(matches!(error_from_code(5), Error::PermissionDenied));
        assert!(matches!(error_from_code(267), Error::NotADirectory));
        assert!(matches!(error_from_code(32), Error::Locked));
        assert!(matches!(error_from_code(53), Error::Unavailable));
        assert!(matches!(error_from_code(87), Error::Io(e) if e.raw_os_error() == Some(87)));
    }

    #[test]
    fn converts_file_times() {
        assert_eq!(system_time(0), None);
        assert_eq!(system_time(-1), None);
        assert_eq!(system_time(116_444_736_000_000_000), Some(UNIX_EPOCH));
        assert_eq!(
            system_time(116_444_736_000_000_000 + 15_000_001),
            Some(UNIX_EPOCH + Duration::new(1, 500_000_100))
        );
        assert_eq!(
            system_time(116_444_736_000_000_000 - 10_000_000),
            Some(UNIX_EPOCH - Duration::from_secs(1))
        );
    }
}
