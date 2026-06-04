use std::fs;
use std::path::Path;
use std::io::Result;


pub const SENTINEL: &str = "Respond terse like smart caveman";

pub struct RuleAgentSpec {
    pub id: &'static str,
    pub file: &'static str,
    pub frontmatter: &'static str,
    pub append_mode: bool,
}

pub const RULE_AGENTS: &[RuleAgentSpec] = &[
    RuleAgentSpec {
        id: "cursor",
        file: ".cursor/rules/caveman.mdc",
        frontmatter: "---\ndescription: \"Caveman mode — terse communication, ~75% fewer tokens, full technical accuracy\"\nalwaysApply: true\n---\n\n",
        append_mode: false,
    },
    RuleAgentSpec {
        id: "windsurf",
        file: ".windsurf/rules/caveman.md",
        frontmatter: "---\ntrigger: always_on\n---\n\n",
        append_mode: false,
    },
    RuleAgentSpec {
        id: "cline",
        file: ".clinerules/caveman.md",
        frontmatter: "",
        append_mode: false,
    },
    RuleAgentSpec {
        id: "copilot",
        file: ".github/copilot-instructions.md",
        frontmatter: "",
        append_mode: true,
    },
    RuleAgentSpec {
        id: "opencode",
        file: ".opencode/AGENTS.md",
        frontmatter: "",
        append_mode: true,
    },
    RuleAgentSpec {
        id: "agents",
        file: "AGENTS.md",
        frontmatter: "",
        append_mode: true,
    },
];

pub fn write_rules(
    target_dir: &Path,
    rule_body: &str,
    only_agent: Option<&str>,
    force: bool,
    dry_run: bool,
) -> Result<Vec<(String, String)>> {
    let mut results = Vec::new();
    
    for agent in RULE_AGENTS {
        if let Some(only) = only_agent {
            if agent.id != only {
                continue;
            }
        }
        
        let full_path = target_dir.join(agent.file);
        let exists = full_path.exists();
        
        if !exists {
            if !dry_run {
                if let Some(parent) = full_path.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(&full_path, format!("{}{}", agent.frontmatter, rule_body))?;
            }
            results.push((agent.id.to_string(), "+ (added)".to_string()));
            continue;
        }
        
        let existing = fs::read_to_string(&full_path)?;
        if existing.contains(SENTINEL) {
            results.push((agent.id.to_string(), "= (already installed)".to_string()));
            continue;
        }
        
        if agent.append_mode {
            if !dry_run {
                let sep = if existing.ends_with("\n\n") {
                    ""
                } else if existing.ends_with('\n') {
                    "\n"
                } else {
                    "\n\n"
                };
                let next_content = format!("{}{}{}", existing, sep, rule_body);
                fs::write(&full_path, next_content)?;
            }
            results.push((agent.id.to_string(), "~ (appended)".to_string()));
        } else if force {
            if !dry_run {
                fs::write(&full_path, format!("{}{}", agent.frontmatter, rule_body))?;
            }
            results.push((agent.id.to_string(), "! (overwritten)".to_string()));
        } else {
            results.push((agent.id.to_string(), "? (skipped - exists)".to_string()));
        }
    }
    
    Ok(results)
}
