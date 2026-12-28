//! The build number of an installed game, the way the Hub reads it: Battle.net
//! records it in `.build.info`, Steam only in the version of `D2R.exe`.
use std::path::Path;

pub(crate) fn read(root: &Path) -> Result<String, String> {
    if root.join("data/.build.config").is_file() || !root.join(".build.info").is_file() {
        return executable(&root.join("D2R.exe"));
    }
    std::fs::read_to_string(root.join(".build.info"))
        .ok()
        .as_deref()
        .and_then(build_info)
        .ok_or_else(unknown)
}

fn unknown() -> String {
    "无法识别当前游戏数据版本，已停止加入导航".into()
}

fn build_info(text: &str) -> Option<String> {
    let mut lines = text.lines();
    let headers = lines.next()?.split('|').collect::<Vec<_>>();
    let column = |name: &str| headers.iter().position(|header| header.starts_with(name));
    let (active, version) = (column("Active!")?, column("Version!")?);
    lines
        .map(|line| line.split('|').collect::<Vec<_>>())
        .filter(|cells| cells.get(active) == Some(&"1"))
        .find_map(|cells| build(cells.get(version)?.rsplit('.').next()?))
}

fn build(text: &str) -> Option<String> {
    let number = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    (number && !text.trim_start_matches('0').is_empty()).then(|| text.to_string())
}

/// D2R names its build in the version text; the numeric field is too small for it.
#[cfg(windows)]
fn executable(path: &Path) -> Result<String, String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
    };
    let file = path
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect::<Vec<_>>();
    let size = unsafe { GetFileVersionInfoSizeW(file.as_ptr(), std::ptr::null_mut()) };
    if size == 0 || size > 1024 * 1024 {
        return Err(unknown());
    }
    let mut data = vec![0u8; size as usize];
    if unsafe { GetFileVersionInfoW(file.as_ptr(), 0, size, data.as_mut_ptr().cast()) } == 0 {
        return Err(unknown());
    }
    // Text sizes are counted in characters, others in bytes.
    let query = |key: &str, width: usize| {
        let key = key.encode_utf16().chain([0]).collect::<Vec<_>>();
        let mut found = std::ptr::null_mut();
        let mut length = 0;
        let ok =
            unsafe { VerQueryValueW(data.as_ptr().cast(), key.as_ptr(), &mut found, &mut length) };
        let start = (found as usize).checked_sub(data.as_ptr() as usize)?;
        (ok != 0).then_some(())?;
        data.get(start..start.checked_add(length as usize * width)?)
    };
    let words = |bytes: &[u8]| {
        bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect::<Vec<_>>()
    };
    let languages = words(query(r"\VarFileInfo\Translation", 1).unwrap_or_default());
    languages
        .as_chunks::<2>()
        .0
        .iter()
        .find_map(|pair| {
            let key = format!(
                r"\StringFileInfo\{:04x}{:04x}\FileVersion",
                pair[0], pair[1]
            );
            let text = String::from_utf16_lossy(&words(query(&key, 2)?));
            let parts = text
                .trim_matches(|letter: char| letter == '\0' || letter.is_whitespace())
                .split('.')
                .collect::<Vec<_>>();
            let known = parts.len() == 3 || parts.len() == 4 && parts[3] == "0";
            known.then(|| build(parts[2])).flatten()
        })
        .ok_or_else(unknown)
}

#[cfg(not(windows))]
fn executable(_: &Path) -> Result<String, String> {
    Err(unknown())
}

/// Writes an executable that names this version, for tests only.
#[cfg(all(test, windows))]
pub(crate) fn write_sample(path: &Path, version: &str) {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::LibraryLoader::{
        BeginUpdateResourceW, EndUpdateResourceW, UpdateResourceW,
    };
    // Each block: total length, value length, kind, name, value, inner blocks.
    fn block(name: &str, kind: u16, value: &[u8], inner: &[Vec<u8>]) -> Vec<u8> {
        let align = |bytes: &mut Vec<u8>| bytes.resize(bytes.len().next_multiple_of(4), 0);
        let length = value.len() / if kind == 1 { 2 } else { 1 };
        let mut bytes = [0, length as u16, kind].map(u16::to_le_bytes).concat();
        bytes.extend(wide(name));
        align(&mut bytes);
        bytes.extend(value);
        for part in inner {
            align(&mut bytes);
            bytes.extend(part);
        }
        let total = (bytes.len() as u16).to_le_bytes();
        bytes[..2].copy_from_slice(&total);
        bytes
    }
    fn wide(text: &str) -> Vec<u8> {
        text.encode_utf16()
            .chain([0])
            .flat_map(u16::to_le_bytes)
            .collect()
    }
    let mut fixed = vec![0; 52];
    fixed[..4].copy_from_slice(&0xfeef_04bdu32.to_le_bytes());
    let text = block("FileVersion", 1, &wide(version), &[]);
    let strings = block(
        "StringFileInfo",
        1,
        &[],
        &[block("040904b0", 1, &[], &[text])],
    );
    let languages = block("Translation", 0, &[0x09, 0x04, 0xb0, 0x04], &[]);
    let languages = block("VarFileInfo", 1, &[], &[languages]);
    let info = block("VS_VERSION_INFO", 0, &fixed, &[strings, languages]);
    // Any program will do as the carrier of the resource.
    let carrier = Path::new(&std::env::var("SystemRoot").unwrap()).join("System32/where.exe");
    std::fs::copy(carrier, path).unwrap();
    let file = path
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect::<Vec<_>>();
    unsafe {
        let update = BeginUpdateResourceW(file.as_ptr(), 1);
        assert!(!update.is_null());
        let written = UpdateResourceW(
            update,
            16 as *const u16,
            std::ptr::without_provenance(1),
            0x0409,
            info.as_ptr().cast(),
            info.len() as u32,
        );
        assert!(written != 0 && EndUpdateResourceW(update, 0) != 0);
    }
}

#[cfg(windows)]
#[test]
fn reads_the_build_that_a_steam_executable_names() {
    let root = std::env::temp_dir().join(format!("game-version-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&root).unwrap();
    for (version, build) in [
        ("3.4.95032", Some("95032")),
        ("3.4.95032.0", Some("95032")),
        ("3.4", None),
        ("3.4.0", None),
        ("3.4.95032.7", None),
    ] {
        write_sample(&root.join("D2R.exe"), version);
        assert_eq!(read(&root).ok().as_deref(), build, "{version}");
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn reads_the_active_build_and_refuses_to_guess() {
    let info = "Branch!STRING:0|Active!DEC:1|Version!STRING:0\nus|0|3.4.90000\neu|1|3.4.95032\n";
    assert_eq!(build_info(info).as_deref(), Some("95032"));
    for broken in [
        "",
        "Branch!STRING:0|Active!DEC:1\nus|1",
        "Active!DEC:1|Version!STRING:0\n0|3.4.95032",
        "Active!DEC:1|Version!STRING:0\n1|3.4.x",
        "Active!DEC:1|Version!STRING:0\n1|",
    ] {
        assert_eq!(build_info(broken), None, "{broken}");
    }
    let empty = std::env::temp_dir().join(format!("no-game-{}", uuid::Uuid::new_v4()));
    assert!(read(&empty).unwrap_err().contains("无法识别"));
}
