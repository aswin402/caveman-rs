use std::fs::{self, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};

pub const VALID_MODES: &[&str] = &[
    "off", "lite", "full", "ultra",
    "wenyan-lite", "wenyan", "wenyan-full", "wenyan-ultra",
    "commit", "review", "compress",
];

const MAX_FLAG_BYTES: u64 = 64;

pub fn get_home_dir() -> PathBuf {
    #[allow(deprecated)]
    std::env::home_dir().unwrap_or_else(|| PathBuf::from("."))
}

/// Symlink-safe, size-capped read of active mode flag file.
pub fn read_flag(flag_path: &Path) -> Option<String> {
    let st = fs::symlink_metadata(flag_path).ok()?;
    if st.file_type().is_symlink() || !st.is_file() {
        return None;
    }
    if st.len() > MAX_FLAG_BYTES {
        return None;
    }

    let mut open_opts = OpenOptions::new();
    open_opts.read(true);

    let mut file = open_opts.open(flag_path).ok()?;
    let mut buf = vec![0; MAX_FLAG_BYTES as usize];
    let n = file.read(&mut buf).ok()?;
    let content = String::from_utf8(buf[..n].to_vec()).ok()?;

    let raw = content.trim().to_lowercase();
    if VALID_MODES.contains(&raw.as_str()) {
        Some(raw)
    } else {
        None
    }
}

/// Symlink-safe read of file history lines.
pub fn read_history(file_path: &Path) -> Vec<String> {
    let Ok(st) = fs::symlink_metadata(file_path) else { return vec![]; };
    if st.file_type().is_symlink() || !st.is_file() {
        return vec![];
    }

    let mut open_opts = OpenOptions::new();
    open_opts.read(true);
    let Ok(mut file) = open_opts.open(file_path) else { return vec![]; };
    
    let mut content = String::new();
    if file.read_to_string(&mut content).is_err() {
        return vec![];
    }

    content
        .split('\n')
        .map(|s| s.to_string())
        .filter(|s| !s.trim().is_empty())
        .collect()
}
