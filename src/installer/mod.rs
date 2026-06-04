pub mod claude;
pub mod openclaw;
pub mod rule_writer;

use std::fs;
use std::path::{Path, PathBuf};
use std::io;
use crate::config::get_home_dir;
use crate::detector::has_cmd;

// Embed Claude Code hook files at compile time
pub const HOOK_PACKAGE_JSON: &str = include_str!("../../../caveman/src/hooks/package.json");
pub const HOOK_CONFIG_JS: &str = include_str!("../../../caveman/src/hooks/caveman-config.js");
pub const HOOK_ACTIVATE_JS: &str = include_str!("../../../caveman/src/hooks/caveman-activate.js");
pub const HOOK_TRACKER_JS: &str = include_str!("../../../caveman/src/hooks/caveman-mode-tracker.js");
pub const HOOK_STATS_JS: &str = include_str!("../../../caveman/src/hooks/caveman-stats.js");
pub const HOOK_STATUSLINE_SH: &str = include_str!("../../../caveman/src/hooks/caveman-statusline.sh");
pub const HOOK_STATUSLINE_PS1: &str = include_str!("../../../caveman/src/hooks/caveman-statusline.ps1");

// Embed other skills/assets
pub const CAVEMAN_SKILL_MD: &str = include_str!("../../../caveman/skills/caveman/SKILL.md");
pub const RULE_ACTIVATE_MD: &str = include_str!("../../../caveman/src/rules/caveman-activate.md");
pub const OPENCLAW_BOOTSTRAP_MD: &str = include_str!("../../../caveman/src/rules/caveman-openclaw-bootstrap.md");

pub struct Provider {
    pub id: &'static str,
    pub label: &'static str,
    pub mech: &'static str,
    pub detect: &'static str,
    pub profile: Option<&'static str>,
    pub soft: bool,
}

pub const PROVIDERS: &[Provider] = &[
    Provider { id: "claude",     label: "Claude Code",         mech: "claude plugin install",         detect: "command:claude", r#profile: None, soft: false },
    Provider { id: "gemini",     label: "Gemini CLI",          mech: "gemini extensions install",     detect: "command:gemini", r#profile: None, soft: false },
    Provider { id: "opencode",   label: "opencode",            mech: "native opencode plugin",        detect: "command:opencode", r#profile: None, soft: false },
    Provider { id: "openclaw",   label: "OpenClaw",            mech: "workspace skill + SOUL.md",     detect: "command:openclaw||dir:$HOME/.openclaw/workspace", r#profile: None, soft: false },
    Provider { id: "codex",      label: "Codex CLI",           mech: "npx skills add (codex)",        detect: "command:codex",           profile: Some("codex"), soft: false },

    // IDE agents
    Provider { id: "cursor",     label: "Cursor",              mech: "npx skills add (cursor)",       detect: "command:cursor||macapp:Cursor", profile: Some("cursor"), soft: false },
    Provider { id: "windsurf",   label: "Windsurf",            mech: "npx skills add (windsurf)",     detect: "command:windsurf||macapp:Windsurf", profile: Some("windsurf"), soft: false },
    Provider { id: "cline",      label: "Cline",               mech: "npx skills add (cline)",        detect: "vscode-ext:cline",        profile: Some("cline"), soft: false },
    Provider { id: "continue",   label: "Continue",            mech: "npx skills add (continue)",     detect: "vscode-ext:continue.continue||vscode-ext:continue", profile: Some("continue"), soft: false },
    Provider { id: "kilo",       label: "Kilo Code",           mech: "npx skills add (kilo)",         detect: "vscode-ext:kilocode", profile: Some("kilo"), soft: false },
    Provider { id: "roo",        label: "Roo Code",            mech: "npx skills add (roo)",          detect: "vscode-ext:roo||vscode-ext:rooveterinaryinc.roo-cline||cursor-ext:roo", profile: Some("roo"), soft: false },
    Provider { id: "augment",    label: "Augment Code",        mech: "npx skills add (augment)",      detect: "vscode-ext:augment||jetbrains-plugin:augment", profile: Some("augment"), soft: false },

    // Soft / Opt-in agents
    Provider { id: "copilot",    label: "GitHub Copilot",      mech: "npx skills add (github-copilot)", detect: "command:copilot", profile: Some("github-copilot"), soft: true },
    Provider { id: "aider-desk", label: "Aider Desk",          mech: "npx skills add (aider-desk)",   detect: "command:aider", profile: Some("aider-desk"), soft: false },
    Provider { id: "amp",        label: "Sourcegraph Amp",     mech: "npx skills add (amp)",          detect: "command:amp",             profile: Some("amp"), soft: false },
    Provider { id: "bob",        label: "IBM Bob",             mech: "npx skills add (bob)",          detect: "command:bob", profile: Some("bob"), soft: false },
    Provider { id: "crush",      label: "Crush",               mech: "npx skills add (crush)",        detect: "command:crush", profile: Some("crush"), soft: false },
    Provider { id: "devin",      label: "Devin (terminal)",    mech: "npx skills add (devin)",        detect: "command:devin", profile: Some("devin"), soft: false },
    Provider { id: "droid",      label: "Droid (Factory)",     mech: "npx skills add (droid)",        detect: "command:droid", profile: Some("droid"), soft: false },
    Provider { id: "forgecode",  label: "ForgeCode",           mech: "npx skills add (forgecode)",    detect: "command:forge", profile: Some("forgecode"), soft: false },
    Provider { id: "goose",      label: "Block Goose",         mech: "npx skills add (goose)",        detect: "command:goose", profile: Some("goose"), soft: false },
    Provider { id: "iflow",      label: "iFlow CLI",           mech: "npx skills add (iflow-cli)",    detect: "command:iflow", profile: Some("iflow-cli"), soft: false },
    Provider { id: "kiro",       label: "Kiro CLI",            mech: "npx skills add (kiro-cli)",     detect: "command:kiro", profile: Some("kiro-cli"), soft: false },
    Provider { id: "mistral",    label: "Mistral Vibe",        mech: "npx skills add (mistral-vibe)", detect: "command:mistral", profile: Some("mistral-vibe"), soft: false },
    Provider { id: "openhands",  label: "OpenHands",           mech: "npx skills add (openhands)",    detect: "command:openhands", profile: Some("openhands"), soft: false },
    Provider { id: "qwen",       label: "Qwen Code",           mech: "npx skills add (qwen-code)",    detect: "command:qwen", profile: Some("qwen-code"), soft: false },
    Provider { id: "rovodev",    label: "Atlassian Rovo Dev",  mech: "npx skills add (rovodev)",      detect: "command:rovodev", profile: Some("rovodev"), soft: false },
    Provider { id: "tabnine",    label: "Tabnine CLI",         mech: "npx skills add (tabnine-cli)",  detect: "command:tabnine", profile: Some("tabnine-cli"), soft: false },
    Provider { id: "trae",       label: "Trae",                mech: "npx skills add (trae)",         detect: "command:trae", profile: Some("trae"), soft: false },
    Provider { id: "warp",       label: "Warp",                mech: "npx skills add (warp)",         detect: "command:warp", profile: Some("warp"), soft: false },
    Provider { id: "replit",     label: "Replit Agent",        mech: "npx skills add (replit)",       detect: "command:replit", profile: Some("replit"), soft: false },

    Provider { id: "junie",      label: "JetBrains Junie",     mech: "npx skills add (junie)",        detect: "jetbrains-plugin:junie", profile: Some("junie"), soft: true },
    Provider { id: "qoder",      label: "Qoder",               mech: "npx skills add (qoder)",        detect: "dir:$HOME/.qoder", profile: Some("qoder"), soft: true },
    Provider { id: "antigravity",label: "Google Antigravity",  mech: "npx skills add (antigravity)",  detect: "dir:$HOME/.gemini/antigravity", profile: Some("antigravity"), soft: true },
];

pub fn get_claude_config_dir(custom_path: Option<&str>) -> PathBuf {
    if let Some(custom) = custom_path {
        return PathBuf::from(custom);
    }
    if let Ok(env_dir) = std::env::var("CLAUDE_CONFIG_DIR") {
        if !env_dir.is_empty() {
            return PathBuf::from(env_dir);
        }
    }
    get_home_dir().join(".claude")
}

pub fn install_hooks_to_claude(
    config_dir: &Path,
    dry_run: bool,
    _force: bool,
) -> io::Result<String> {
    let hooks_dir = config_dir.join("hooks");
    let settings_path = config_dir.join("settings.json");

    if dry_run {
        println!("  [dry-run] would create hooks directory at {}", hooks_dir.display());
        for f in &["package.json", "caveman-config.js", "caveman-activate.js", "caveman-mode-tracker.js", "caveman-stats.js", "caveman-statusline.sh", "caveman-statusline.ps1"] {
            println!("  [dry-run] would write {}", hooks_dir.join(f).display());
        }
        println!("  [dry-run] would merge command hooks into {}", settings_path.display());
        return Ok("dry-run-ok".to_string());
    }

    fs::create_dir_all(&hooks_dir)?;

    // Write all hook files
    fs::write(hooks_dir.join("package.json"), HOOK_PACKAGE_JSON)?;
    fs::write(hooks_dir.join("caveman-config.js"), HOOK_CONFIG_JS)?;
    fs::write(hooks_dir.join("caveman-activate.js"), HOOK_ACTIVATE_JS)?;
    fs::write(hooks_dir.join("caveman-mode-tracker.js"), HOOK_TRACKER_JS)?;
    fs::write(hooks_dir.join("caveman-stats.js"), HOOK_STATS_JS)?;
    fs::write(hooks_dir.join("caveman-statusline.sh"), HOOK_STATUSLINE_SH)?;
    fs::write(hooks_dir.join("caveman-statusline.ps1"), HOOK_STATUSLINE_PS1)?;

    // chmod statusline script on Unix
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(hooks_dir.join("caveman-statusline.sh"), fs::Permissions::from_mode(0o755));
    }

    // Merge into settings.json
    let mut settings = match claude::read_settings(&settings_path) {
        Some(s) => s,
        None => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "settings.json exists but is unparseable",
            ));
        }
    };

    // Backup if not exists
    let backup_path = settings_path.with_extension("json.bak");
    if settings_path.exists() && !backup_path.exists() {
        let _ = fs::copy(&settings_path, &backup_path);
    }

    // Find cargo binary path to use as node fallback, or just absolute node path.
    // Wait, the hook scripts are node scripts!
    // So the command hook needs to spawn node to run them. Let's find node path.
    let node_bin = if has_cmd("node") { "node" } else { "node" }; // we expect node to be present

    let activate_hook_path = hooks_dir.join("caveman-activate.js").to_string_lossy().to_string();
    let tracker_hook_path = hooks_dir.join("caveman-mode-tracker.js").to_string_lossy().to_string();
    let statusline_script_path = hooks_dir.join("caveman-statusline.sh").to_string_lossy().to_string();

    let activate_cmd = format!("\"{}\" \"{}\"", node_bin, activate_hook_path);
    let tracker_cmd = format!("\"{}\" \"{}\"", node_bin, tracker_hook_path);

    claude::add_command_hook(
        &mut settings,
        "SessionStart",
        &activate_cmd,
        "caveman-activate",
        Some(5),
        Some("Loading caveman mode..."),
    );

    claude::add_command_hook(
        &mut settings,
        "UserPromptSubmit",
        &tracker_cmd,
        "caveman-mode-tracker",
        Some(5),
        Some("Tracking caveman mode..."),
    );

    // Setup statusline badge
    let is_windows = cfg!(target_os = "windows");
    let sl_cmd = if is_windows {
        let ps_host = if has_cmd("pwsh") { "pwsh" } else { "powershell" };
        format!(
            "{} -NoProfile -ExecutionPolicy Bypass -File \"{}\"",
            ps_host,
            hooks_dir.join("caveman-statusline.ps1").to_string_lossy()
        )
    } else {
        format!("bash \"{}\"", statusline_script_path)
    };

    if settings.get("statusLine").is_none() {
        settings["statusLine"] = serde_json::json!({
            "type": "command",
            "command": sl_cmd
        });
        println!("  statusline badge configured.");
    } else {
        let existing = settings
            .get("statusLine")
            .and_then(|s| {
                if s.is_string() {
                    s.as_str()
                } else {
                    s.get("command").and_then(|c| c.as_str())
                }
            })
            .unwrap_or("");
        if existing.contains("caveman-statusline") {
            println!("  statusline badge already configured.");
        } else {
            println!("  NOTE: existing statusline detected — caveman badge NOT added.");
        }
    }

    claude::validate_hook_fields(&mut settings);
    claude::write_settings(&settings_path, &settings)?;

    Ok("hooks-wired".to_string())
}

pub fn uninstall_hooks_from_claude(config_dir: &Path, dry_run: bool) -> io::Result<()> {
    let hooks_dir = config_dir.join("hooks");
    let settings_path = config_dir.join("settings.json");

    if dry_run {
        println!("  [dry-run] would remove hook files and strip hooks in settings.json");
        return Ok(());
    }

    if settings_path.exists() {
        if let Some(mut settings) = claude::read_settings(&settings_path) {
            let removed = claude::remove_caveman_hooks(&mut settings, "caveman");
            
            // Remove statusLine if it points to us
            if let Some(sl) = settings.get("statusLine") {
                let cmd = if sl.is_string() {
                    sl.as_str().unwrap_or("")
                } else {
                    sl.get("command").and_then(|c| c.as_str()).unwrap_or("")
                };
                if cmd.contains("caveman-statusline") {
                    settings.as_object_mut().unwrap().remove("statusLine");
                }
            }
            
            claude::validate_hook_fields(&mut settings);
            claude::write_settings(&settings_path, &settings)?;
            println!("  removed {} caveman hooks from settings.json", removed);
        }
    }

    // Remove hook files
    let files_to_delete = [
        "package.json",
        "caveman-config.js",
        "caveman-activate.js",
        "caveman-mode-tracker.js",
        "caveman-stats.js",
        "caveman-statusline.sh",
        "caveman-statusline.ps1",
    ];
    for f in &files_to_delete {
        let p = hooks_dir.join(f);
        if p.exists() {
            let _ = fs::remove_file(p);
        }
    }
    
    // Remove hooks folder if empty
    if hooks_dir.exists() {
        if let Ok(entries) = fs::read_dir(&hooks_dir) {
            if entries.count() == 0 {
                let _ = fs::remove_dir(hooks_dir);
            }
        }
    }

    Ok(())
}
