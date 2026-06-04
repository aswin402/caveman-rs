use std::fs;
use std::path::{Path, PathBuf};
use crate::config::get_home_dir;

pub fn has_cmd(cmd: &str) -> bool {
    let cmd_name = if cfg!(target_os = "windows") {
        if cmd.ends_with(".exe") || cmd.ends_with(".cmd") || cmd.ends_with(".bat") {
            cmd.to_string()
        } else {
            format!("{}.exe", cmd)
        }
    } else {
        cmd.to_string()
    };

    let path = Path::new(&cmd_name);
    if path.is_absolute() {
        return path.is_file();
    }

    if let Some(paths) = std::env::var_os("PATH") {
        for p in std::env::split_paths(&paths) {
            let full_path = p.join(&cmd_name);
            if full_path.is_file() {
                return true;
            }
            if cfg!(target_os = "windows") {
                if p.join(format!("{}.cmd", cmd)).is_file() {
                    return true;
                }
                if p.join(format!("{}.bat", cmd)).is_file() {
                    return true;
                }
            }
        }
    }
    false
}

pub fn vscode_ext_present(needle: &str) -> bool {
    let home = get_home_dir();
    let roots = [
        home.join(".vscode/extensions"),
        home.join(".vscode-server/extensions"),
        home.join(".cursor/extensions"),
        home.join(".windsurf/extensions"),
    ];

    let needle_lower = needle.to_lowercase();
    for r in &roots {
        if !r.exists() {
            continue;
        }
        if let Ok(entries) = fs::read_dir(r) {
            for entry in entries.flatten() {
                if let Ok(file_type) = entry.file_type() {
                    if file_type.is_dir() {
                        let name = entry.file_name().to_string_lossy().to_lowercase();
                        if name.contains(&needle_lower) {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

pub fn cursor_ext_present(needle: &str) -> bool {
    let dir = get_home_dir().join(".cursor/extensions");
    if !dir.exists() {
        return false;
    }
    let needle_lower = needle.to_lowercase();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            if let Ok(file_type) = entry.file_type() {
                if file_type.is_dir() {
                    let name = entry.file_name().to_string_lossy().to_lowercase();
                    if name.contains(&needle_lower) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

pub fn jetbrains_present() -> bool {
    let home = get_home_dir();
    home.join("Library/Application Support/JetBrains").exists()
        || home.join(".config/JetBrains").exists()
}

pub fn jetbrains_plugin_present(needle: &str) -> bool {
    let home = get_home_dir();
    let roots = [
        home.join("Library/Application Support/JetBrains"),
        home.join(".config/JetBrains"),
    ];
    let needle_lower = needle.to_lowercase();
    for r in &roots {
        if !r.exists() {
            continue;
        }
        // Walk up to depth 4
        if walk_dir_depth(r, 4, &needle_lower) {
            return true;
        }
    }
    false
}

fn walk_dir_depth(dir: &Path, depth: usize, needle_lower: &str) -> bool {
    if depth == 0 {
        return false;
    }
    let Ok(entries) = fs::read_dir(dir) else { return false; };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if name.contains(needle_lower) {
                return true;
            }
            if walk_dir_depth(&path, depth - 1, needle_lower) {
                return true;
            }
        }
    }
    false
}

pub fn mac_app_present(name: &str) -> bool {
    if !cfg!(target_os = "macos") {
        return false;
    }
    let candidates = [
        PathBuf::from(format!("/Applications/{}.app", name)),
        get_home_dir().join("Applications").join(format!("{}.app", name)),
    ];
    candidates.iter().any(|p| p.exists())
}

fn expand_home(p: &str) -> PathBuf {
    let home = get_home_dir();
    let path_str = p.replace("$HOME", &home.to_string_lossy())
                    .replace("~", &home.to_string_lossy());
    PathBuf::from(path_str)
}

pub fn detect_match(spec: &str) -> bool {
    if spec.is_empty() {
        return false;
    }
    for clause in spec.split("||") {
        let c = clause.trim();
        if c.is_empty() {
            continue;
        }
        let (kind, val) = match c.find(':') {
            Some(idx) => (&c[..idx], c[idx + 1..].trim()),
            None => (c, ""),
        };
        let expanded_val = expand_home(val);

        let ok = match kind {
            "command" => has_cmd(val),
            "dir" => expanded_val.is_dir(),
            "file" => expanded_val.is_file(),
            "macapp" => mac_app_present(val),
            "vscode-ext" => vscode_ext_present(val),
            "cursor-ext" => cursor_ext_present(val),
            "jetbrains-config" => jetbrains_present(),
            "jetbrains-plugin" => jetbrains_plugin_present(val),
            _ => false,
        };
        if ok {
            return true;
        }
    }
    false
}
