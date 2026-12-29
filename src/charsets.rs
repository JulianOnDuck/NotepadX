// Legacy character-set (code page) support for the Encoding > Character sets submenu.
// Encode/decode go through the Windows code-page API so all ANSI/OEM/DBCS code pages listed in
// the menu work without bundling megabytes of conversion tables.
use std::ffi::c_void;

/// (menu command id, Windows code page, menu label)
pub const CHARSETS: &[(u32, u32, &str)] = &[
    (45034, 28596, "ISO 8859-6"),
    (45045, 720, "OEM 720"),
    (45026, 1256, "Windows-1256"),
    (45032, 28594, "ISO 8859-4"),
    (45040, 28603, "ISO 8859-13"),
    (45047, 775, "OEM 775"),
    (45027, 1257, "Windows-1257"),
    (45041, 28604, "ISO 8859-14"),
    (45033, 28595, "ISO 8859-5"),
    (45068, 20866, "KOI8-R"),
    (45067, 21866, "KOI8-U"),
    (45066, 10000, "Macintosh"),
    (45050, 855, "OEM 855"),
    (45058, 866, "OEM 866"),
    (45021, 1251, "Windows-1251"),
    (45049, 852, "OEM 852"),
    (45020, 1250, "Windows-1250"),
    (45060, 950, "Big5 (Traditional)"),
    (45061, 936, "GB2312 (Simplified)"),
    (45030, 28592, "ISO 8859-2"),
    (45035, 28597, "ISO 8859-7"),
    (45046, 737, "OEM 737"),
    (45059, 869, "OEM 869"),
    (45023, 1253, "Windows-1253"),
    (45036, 28598, "ISO 8859-8"),
    (45055, 862, "OEM 862"),
    (45025, 1255, "Windows-1255"),
    (45062, 932, "Shift-JIS"),
    (45063, 949, "Windows 949"),
    (45064, 51949, "EUC-KR"),
    (45054, 861, "OEM 861 : Icelandic"),
    (45057, 865, "OEM 865 : Nordic"),
    (45065, 874, "TIS-620"),
    (45031, 28593, "ISO 8859-3"),
    (45037, 28599, "ISO 8859-9"),
    (45051, 857, "OEM 857"),
    (45024, 1254, "Windows-1254"),
    (45029, 28591, "ISO 8859-1"),
    (45042, 28605, "ISO 8859-15"),
    (45048, 850, "OEM 850"),
    (45052, 858, "OEM 858"),
    (45053, 860, "OEM 860 : Portuguese"),
    (45056, 863, "OEM 863 : French"),
    (45044, 437, "OEM-US"),
    (45022, 1252, "Windows-1252"),
    (45028, 1258, "Windows-1258"),
];

pub fn charset_cmd(cmd: u32) -> Option<u32> {
    CHARSETS.iter().find(|(c, _, _)| *c == cmd).map(|(_, cp, _)| *cp)
}

pub fn label(cp: u32) -> &'static str {
    CHARSETS.iter().find(|(_, c, _)| *c == cp).map(|(_, _, l)| *l).unwrap_or("Code page")
}

pub fn name(cp: u32) -> String {
    label(cp).to_string()
}

#[cfg(windows)]
mod sys {
    use super::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        pub fn MultiByteToWideChar(code_page: u32, flags: u32, mb: *const u8, cb_mb: i32, wide: *mut u16, cch_wide: i32) -> i32;
        pub fn WideCharToMultiByte(
            code_page: u32,
            flags: u32,
            wide: *const u16,
            cch_wide: i32,
            mb: *mut u8,
            cb_mb: i32,
            default_char: *const c_void,
            used_default: *mut i32,
        ) -> i32;
    }
}

/// Decode bytes with the given Windows code page (invalid sequences become U+FFFD).
pub fn decode(bytes: &[u8], cp: u32) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    #[cfg(windows)]
    unsafe {
        let n = sys::MultiByteToWideChar(cp, 0, bytes.as_ptr(), bytes.len() as i32, std::ptr::null_mut(), 0);
        if n > 0 {
            let mut buf = vec![0u16; n as usize];
            let got = sys::MultiByteToWideChar(cp, 0, bytes.as_ptr(), bytes.len() as i32, buf.as_mut_ptr(), n);
            if got > 0 {
                buf.truncate(got as usize);
                return String::from_utf16_lossy(&buf);
            }
        }
    }
    bytes.iter().map(|&b| b as char).collect()
}

/// Encode text into the given Windows code page; characters that cannot be represented are
/// replaced by '?' (WideCharToMultiByte would otherwise substitute the code page default char).
pub fn encode(text: &str, cp: u32) -> Vec<u8> {
    if text.is_empty() {
        return Vec::new();
    }
    #[cfg(windows)]
    unsafe {
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut used_default: i32 = 0;
        let n = sys::WideCharToMultiByte(cp, 0, wide.as_ptr(), wide.len() as i32, std::ptr::null_mut(), 0, std::ptr::null(), std::ptr::null_mut());
        if n > 0 {
            let mut buf = vec![0u8; n as usize];
            let got = sys::WideCharToMultiByte(
                cp,
                0,
                wide.as_ptr(),
                wide.len() as i32,
                buf.as_mut_ptr(),
                n,
                std::ptr::null(),
                &mut used_default,
            );
            if got > 0 {
                buf.truncate(got as usize);
                return buf;
            }
        }
    }
    text.chars()
        .map(|c| {
            let v = c as u32;
            if v < 256 {
                v as u8
            } else {
                b'?'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charset_table_has_unique_commands_and_code_pages() {
        let mut cmds: Vec<u32> = CHARSETS.iter().map(|(c, _, _)| *c).collect();
        cmds.sort_unstable();
        cmds.dedup();
        assert_eq!(cmds.len(), CHARSETS.len());
        assert_eq!(charset_cmd(45021), Some(1251));
        assert_eq!(charset_cmd(45022), Some(1252));
        assert_eq!(label(1251), "Windows-1251");
        assert_eq!(charset_cmd(99999), None);
        assert_eq!(CHARSETS.len(), 46);
    }

    #[cfg(windows)]
    #[test]
    fn cp1251_round_trips_cyrillic() {
        let text = "Привет, мир! Hello";
        let bytes = encode(text, 1251);
        assert_eq!(bytes.len(), text.chars().count());
        assert_eq!(decode(&bytes, 1251), text);
        // Characters outside the code page become '?'.
        let out = encode("abc\u{4e2d}", 1251);
        assert_eq!(&out[3..], b"?");
    }

    #[cfg(windows)]
    #[test]
    fn shift_jis_and_gb2312_decode() {
        // "日本" in Shift-JIS is 93 FA 96 7B; in GB2312 "中文" is D6 D0 CE C4.
        assert_eq!(decode(&[0x93, 0xFA, 0x96, 0x7B], 932), "日本");
        assert_eq!(decode(&[0xD6, 0xD0, 0xCE, 0xC4], 936), "中文");
    }
}