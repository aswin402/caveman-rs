mod cli;
mod config;
mod detector;
mod installer;
mod compressor;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use clap::Parser;
use cli::{Cli, Commands};
use installer::{PROVIDERS, get_claude_config_dir, install_hooks_to_claude, uninstall_hooks_from_claude, rule_writer, openclaw};
use config::read_flag;
use detector::detect_match;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Cli::parse();
    let dry_run = args.dry_run;
    let force = args.force;
    let config_dir = get_claude_config_dir(args.config_dir.as_deref());
    
    match &args.command {
        Some(Commands::List) => {
            println!("Supported providers and detection spec:");
            println!("------------------------------------------------");
            for p in PROVIDERS {
                let soft_label = if p.soft { " (soft)" } else { "" };
                println!("{:<15} | {:<20}{} | Mech: {}", p.id, p.label, soft_label, p.mech);
            }
        }
        Some(Commands::Init { target_dir, only }) => {
            let target_path = PathBuf::from(target_dir);
            println!("Writing agent rule files to repository: {}", target_path.display());
            
            let results = rule_writer::write_rules(
                &target_path,
                installer::RULE_ACTIVATE_MD,
                only.as_deref(),
                force,
                dry_run,
            )?;
            
            for (id, status) in results {
                println!("  {:<12} : {}", id, status);
            }
        }
        Some(Commands::Status) => {
            let flag_path = config_dir.join(".caveman-active");
            let mode = read_flag(&flag_path).unwrap_or_else(|| "off".to_string());
            
            if mode == "off" {
                // Return nothing or empty if off
                return Ok(());
            }
            
            // Format badge: orange text using ANSI escape code \x1b[38;5;172m
            let badge = if mode == "full" || mode.is_empty() {
                "\x1b[38;5;172m[CAVEMAN]\x1b[0m".to_string()
            } else {
                format!("\x1b[38;5;172m[CAVEMAN:{}]\x1b[0m", mode.to_uppercase())
            };
            
            // Suffix check
            let suffix_path = config_dir.join(".caveman-statusline-suffix");
            let suffix = if suffix_path.exists() {
                fs::read_to_string(&suffix_path).unwrap_or_default().trim().to_string()
            } else {
                "".to_string()
            };
            
            if suffix.is_empty() {
                println!("{}", badge);
            } else {
                println!("{} {}", badge, suffix);
            }
        }
        Some(Commands::Compress { file_path }) => {
            let path = PathBuf::from(file_path);
            println!("Compressing markdown file: {}", path.display());
            
            match compressor::compress_markdown_file(&path, dry_run).await {
                Ok(msg) => println!("{}", msg),
                Err(err) => eprintln!("Error: {}", err),
            }
        }
        Some(Commands::Stats { share }) => {
            let history_path = config_dir.join(".caveman-history.jsonl");
            let lines = config::read_history(&history_path);
            
            if lines.is_empty() {
                println!("\nCaveman Stats — Lifetime");
                println!("──────────────────────────────────");
                println!("No sessions logged yet — run /caveman-stats inside any session to start tracking.");
                println!("──────────────────────────────────\n");
                return Ok(());
            }
            
            // A simple aggregation
            let mut total_output_tokens = 0;
            let mut total_est_saved_tokens = 0;
            let mut total_est_saved_usd = 0.0;
            let mut sessions = std::collections::HashSet::new();
            
            for line in lines {
                if let Ok(entry) = serde_json::from_str::<serde_json::Value>(&line) {
                    if let Some(id) = entry.get("session_id").and_then(|i| i.as_str()) {
                        sessions.insert(id.to_string());
                    }
                    total_output_tokens += entry.get("output_tokens").and_then(|t| t.as_u64()).unwrap_or(0);
                    total_est_saved_tokens += entry.get("est_saved_tokens").and_then(|t| t.as_u64()).unwrap_or(0);
                    total_est_saved_usd += entry.get("est_saved_usd").and_then(|u| u.as_f64()).unwrap_or(0.0);
                }
            }
            
            if *share {
                println!("🪨 Saved {} output tokens (~${:.2}) across {} sessions using caveman! — caveman.sh", 
                    total_est_saved_tokens, total_est_saved_usd, sessions.len());
            } else {
                println!("\nCaveman Stats — Lifetime");
                println!("──────────────────────────────────");
                println!("Sessions:              {}", sessions.len());
                println!("──────────────────────────────────");
                println!("Output tokens:         {}", total_output_tokens);
                println!("Est. tokens saved:     {}", total_est_saved_tokens);
                if total_est_saved_usd > 0.0 {
                    println!("Est. saved (USD):      ${:.2}", total_est_saved_usd);
                }
                println!("──────────────────────────────────\n");
            }
        }
        Some(Commands::Uninstall) => {
            println!("🪨 caveman uninstall");
            
            // 1. Uninstall Claude hooks
            if let Err(e) = uninstall_hooks_from_claude(&config_dir, dry_run) {
                eprintln!("  failed to uninstall Claude hooks: {}", e);
            } else {
                println!("  Successfully removed hooks from Claude config.");
            }
            
            // 2. Uninstall OpenClaw skill/soul
            let openclaw_ws = openclaw::resolve_workspace();
            match openclaw::uninstall_openclaw(&openclaw_ws, dry_run) {
                Ok(msg) => println!("  OpenClaw: {}", msg),
                Err(e) => eprintln!("  failed to uninstall OpenClaw: {}", e),
            }
            
            println!("Uninstall complete.");
        }
        Some(Commands::Install { only, no_hooks, with_init }) => {
            println!("🪨 caveman install");
            if dry_run {
                println!("  (dry run — no changes will be made)");
            }
            
            let mut detected_count = 0;
            let mut installed_list = Vec::new();
            let mut failed_list = Vec::new();
            
            for prov in PROVIDERS {
                if let Some(target_only) = only {
                    if prov.id != target_only {
                        continue;
                    }
                } else if prov.soft {
                    // Soft providers are only installed with explicit --only
                    continue;
                }
                
                let is_detected = detect_match(prov.detect);
                if is_detected || only.is_some() {
                    detected_count += 1;
                    println!("→ {} detected", prov.label);
                    
                    if prov.id == "claude" {
                        if *no_hooks {
                            println!("  skipped wiring hooks (--no-hooks)");
                        } else {
                            println!("  → installing hooks");
                            match install_hooks_to_claude(&config_dir, dry_run, force) {
                                Ok(msg) => {
                                    println!("  installed: {}", msg);
                                    installed_list.push(prov.id.to_string());
                                }
                                Err(e) => {
                                    eprintln!("  failed to install Claude hooks: {}", e);
                                    failed_list.push((prov.id.to_string(), e.to_string()));
                                }
                            }
                        }
                    } else if prov.id == "openclaw" {
                        let openclaw_ws = openclaw::resolve_workspace();
                        match openclaw::install_openclaw(&openclaw_ws, installer::CAVEMAN_SKILL_MD, installer::OPENCLAW_BOOTSTRAP_MD, force, dry_run) {
                            Ok(msg) => {
                                println!("  OpenClaw skill: {}", msg);
                                installed_list.push(prov.id.to_string());
                            }
                            Err(e) => {
                                eprintln!("  failed to install OpenClaw skill: {}", e);
                                failed_list.push((prov.id.to_string(), e.to_string()));
                            }
                        }
                    } else if prov.id == "opencode" {
                        println!("  → copying opencode native plugin");
                        // We instruct the user how to get opencode since we are running from a cargo package
                        // and might not have the source repo clone directly on the user path unless we look up relative paths.
                        // However, we can copy the plugin source which is compiled directly. Wait, we didn't embed all opencode commands/agents files.
                        // Let's guide the user or run npx skills.
                        if let Some(profile) = prov.profile {
                            if !dry_run {
                                println!("  $ npx -y skills add JuliusBrussee/caveman -a {} --yes --all", profile);
                                let status = Command::new("npx")
                                    .args(&["-y", "skills", "add", "JuliusBrussee/caveman", "-a", profile, "--yes", "--all"])
                                    .status();
                                if status.map(|s| s.success()).unwrap_or(false) {
                                    installed_list.push(prov.id.to_string());
                                } else {
                                    failed_list.push((prov.id.to_string(), "npx command failed".to_string()));
                                }
                            } else {
                                println!("  would run: npx -y skills add JuliusBrussee/caveman -a {} --yes --all", profile);
                            }
                        }
                    } else if let Some(profile) = prov.profile {
                        // General skills installation
                        if !dry_run {
                            println!("  $ npx -y skills add JuliusBrussee/caveman -a {} --yes --all", profile);
                            let status = Command::new("npx")
                                .args(&["-y", "skills", "add", "JuliusBrussee/caveman", "-a", profile, "--yes", "--all"])
                                .status();
                            if status.map(|s| s.success()).unwrap_or(false) {
                                installed_list.push(prov.id.to_string());
                            } else {
                                failed_list.push((prov.id.to_string(), "npx command failed".to_string()));
                            }
                        } else {
                            println!("  would run: npx -y skills add JuliusBrussee/caveman -a {} --yes --all", profile);
                        }
                    }
                }
            }
            
            if detected_count == 0 {
                println!("No supported AI agents detected. Specify an agent ID using --only <agent_id> or see 'caveman list'.");
            } else {
                println!("\nInstallation Summary:");
                println!("  Successfully installed: {:?}", installed_list);
                if !failed_list.is_empty() {
                    println!("  Failed: {:?}", failed_list);
                }
            }
            
            if *with_init {
                println!("\n→ Automatically running 'caveman init' in current workspace...");
                let results = rule_writer::write_rules(
                    Path::new("."),
                    installer::RULE_ACTIVATE_MD,
                    None,
                    force,
                    dry_run,
                )?;
                for (id, status) in results {
                    println!("  {:<12} : {}", id, status);
                }
            }
        }
        None => {
            println!("Caveman: Speak like smart caveman. Use 'caveman --help' for options.");
        }
    }
    
    Ok(())
}
