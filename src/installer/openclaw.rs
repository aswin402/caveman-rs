use std::fs;
use std::path::{Path, PathBuf};
use std::io;
use crate::config::get_home_dir;

const SKILL_NAME: &str = "caveman";
const SKILL_VERSION: &str = "1.0.0";
const MARK_BEGIN: &str = "<!-- caveman-begin -->";
const MARK_END: &str = "<!-- caveman-end -->";

pub fn resolve_workspace() -> PathBuf {
    if let Ok(env_ws) = std::env::var("OPENCLAW_WORKSPACE") {
        if !env_ws.is_empty() {
            return PathBuf::from(env_ws);
        }
    }
    get_home_dir().join(".openclaw").join("workspace")
}


fn frontmatter_has_key(fm: &str, key: &str) -> bool {
    let target = format!("{}:", key);
    fm.lines().any(|line| {
        let trimmed = line.trim();
        trimmed.to_lowercase().starts_with(&target)
    })
}

pub fn merge_openclaw_frontmatter(src: &str) -> String {
    if !src.starts_with("---\n") && !src.starts_with("---\r\n") {
        return format!(
            "---\nname: {}\nversion: {}\nalways: true\n---\n{}",
            SKILL_NAME, SKILL_VERSION, src
        );
    }
    
    // Find the ending ---
    let after_start = &src[4..];
    let end_idx = match after_start.find("\n---") {
        Some(idx) => idx,
        None => return src.to_string(),
    };
    
    let frontmatter = &after_start[..end_idx];
    let body = &after_start[end_idx + 4..]; // skip "\n---"
    
    let mut additions = Vec::new();
    if !frontmatter_has_key(frontmatter, "name") {
        additions.push(format!("name: {}", SKILL_NAME));
    }
    if !frontmatter_has_key(frontmatter, "version") {
        additions.push(format!("version: {}", SKILL_VERSION));
    }
    if !frontmatter_has_key(frontmatter, "always") {
        additions.push("always: true".to_string());
    }
    
    if additions.is_empty() {
        return src.to_string();
    }
    
    let fm_body = format!(
        "{}{}\n",
        if frontmatter.trim_end().is_empty() { "".to_string() } else { format!("{}\n", frontmatter.trim_end()) },
        additions.join("\n")
    );
    
    format!("---\n{}---\n{}", fm_body, body)
}

pub fn install_openclaw(
    workspace_path: &Path,
    skill_content: &str,
    bootstrap_snippet: &str,
    force: bool,
    dry_run: bool,
) -> io::Result<String> {
    let skills_dir = workspace_path.join("skills").join(SKILL_NAME);
    let skill_file_path = skills_dir.join("SKILL.md");
    let soul_file_path = workspace_path.join("SOUL.md");
    
    if dry_run {
        return Ok(format!(
            "Would write skill to {} and append SOUL bootstrap snippet to {}",
            skill_file_path.display(),
            soul_file_path.display()
        ));
    }
    
    // 1. Install workspace skill
    fs::create_dir_all(&skills_dir)?;
    let merged_skill = merge_openclaw_frontmatter(skill_content);
    if skill_file_path.exists() && !force {
        // skill exists, skip writing
    } else {
        fs::write(&skill_file_path, merged_skill)?;
    }
    
    // 2. Append bootstrap snippet to SOUL.md
    let existing_soul = if soul_file_path.exists() {
        fs::read_to_string(&soul_file_path)?
    } else {
        "".to_string()
    };
    
    if existing_soul.contains(MARK_BEGIN) && existing_soul.contains(MARK_END) {
        return Ok("OpenClaw already installed".to_string());
    }
    
    let mut next_soul = existing_soul;
    if !next_soul.is_empty() {
        let sep = if next_soul.ends_with("\n\n") {
            ""
        } else if next_soul.ends_with('\n') {
            "\n"
        } else {
            "\n\n"
        };
        next_soul.push_str(sep);
    }
    next_soul.push_str(bootstrap_snippet);
    
    fs::write(&soul_file_path, next_soul)?;
    
    Ok("Installed".to_string())
}

pub fn uninstall_openclaw(workspace_path: &Path, dry_run: bool) -> io::Result<String> {
    let skills_dir = workspace_path.join("skills").join(SKILL_NAME);
    let soul_file_path = workspace_path.join("SOUL.md");
    
    if dry_run {
        return Ok("Would remove skill dir and strip SOUL bootstrap snippet".to_string());
    }
    
    // 1. Remove skills folder
    if skills_dir.exists() {
        fs::remove_dir_all(&skills_dir)?;
    }
    
    // 2. Strip from SOUL.md
    if soul_file_path.exists() {
        let soul_content = fs::read_to_string(&soul_file_path)?;
        let begin = soul_content.find(MARK_BEGIN);
        let end = soul_content.find(MARK_END);
        
        if let (Some(b_idx), Some(e_idx)) = (begin, end) {
            if e_idx > b_idx {
                let before = &soul_content[..b_idx];
                let after = &soul_content[e_idx + MARK_END.len()..];
                
                // Cleanup newlines
                let after_part = if after.trim_start().is_empty() {
                    "".to_string()
                } else {
                    format!("\n\n{}", after.trim_start())
                };
                let mut clean_soul = format!(
                    "{}{}",
                    before.trim_end(),
                    after_part
                );
                if !clean_soul.is_empty() {
                    clean_soul.push('\n');
                }
                
                if clean_soul.trim().is_empty() {
                    let _ = fs::remove_file(&soul_file_path);
                } else {
                    fs::write(&soul_file_path, clean_soul)?;
                }
            }
        }
    }
    
    Ok("Uninstalled".to_string())
}
