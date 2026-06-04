# System Architecture

`caveman-rs` is a high-performance utility written in Rust. It consolidates functions that were previously handled by split Node.js installers, Python compression scripts, and shell/PowerShell hook scripts into a single, self-contained native binary.

---

## 1. Modular Architecture Overview

The system is organized into decoupled modules under `src/`:

```
src/
├── main.rs          # Subcommand routing and runtime setup
├── cli.rs           # Command line argument parser definitions (Clap)
├── config.rs        # Security-centric symlink validation and active mode flags
├── detector.rs      # High-performance agent detection using PATH/directory probing
├── compressor/      
│   └── mod.rs       # AST-based Markdown traversing and Claude API interface
└── installer/       
    ├── mod.rs       # Embedded hooks compilation assets and installers orchestrator
    ├── claude.rs    # Comment-tolerant JSONC read/write/validation for Claude hooks
    ├── openclaw.rs  # OpenClaw soul.md bootstrap injection
    └── rule_writer.rs # Repository rule file writer (.cursor, .windsurf, .cline)
```

---

## 2. Compile-Time Asset Embedding (Offline-First)

To achieve 100% offline installation capabilities, `caveman-rs` uses Rust's `include_str!` macro to bake prompt templates, rules, and JS hook scripts directly into the compiled binary:

```rust
// Wires hooks without requiring files on the host disk or git clones
pub const HOOK_PACKAGE_JSON: &str = include_str!("../../../caveman/src/hooks/package.json");
pub const HOOK_CONFIG_JS: &str = include_str!("../../../caveman/src/hooks/caveman-config.js");
pub const HOOK_ACTIVATE_JS: &str = include_str!("../../../caveman/src/hooks/caveman-activate.js");
pub const HOOK_TRACKER_JS: &str = include_str!("../../../caveman/src/hooks/caveman-mode-tracker.js");
pub const HOOK_STATS_JS: &str = include_str!("../../../caveman/src/hooks/caveman-stats.js");
pub const HOOK_STATUSLINE_SH: &str = include_str!("../../../caveman/src/hooks/caveman-statusline.sh");
pub const HOOK_STATUSLINE_PS1: &str = include_str!("../../../caveman/src/hooks/caveman-statusline.ps1");
```

---

## 3. Safe I/O Boundaries

The configuration reader and writer protect user systems from local symlink-clobber vulnerabilities:
1. **Target Check**: Before writing the active mode flag (`.caveman-active`), the target file path metadata is checked using `fs::symlink_metadata`. If it is a symlink, the write is rejected.
2. **Parent Check**: If the parent directory is a symbolic link, `caveman-rs` canonicalizes it and verifies that:
   * **On Unix**: The folder's owner (`uid`) matches the current user's `uid`.
   * **On Windows**: The folder sits inside the user's home directory.
3. **Atomic Commit**: All writes are committed by creating a `.caveman-active.[pid].[timestamp]` temporary file, writing the data, and performing an atomic rename. This prevents race conditions and corrupted writes.

---

## 4. Run-Time Data Flow

### Statusline Badge Retrieval
The Claude Code TUI statusline spawns `caveman-rs status` to render the active mode:

```
TUI Status Poll
       │
       ▼
caveman-rs status
       │
       ├───► Read ~/.claude/.caveman-active
       │           (Verify: size <= 64 bytes, not symlink)
       │
       ├───► Read ~/.claude/.caveman-statusline-suffix (Savings count)
       │
       ▼
Print colored ANSI badge (e.g. \x1b[38;5;172m[CAVEMAN] ⛏ 12.4k\x1b[0m)
```
Because this is written in Rust, execution completes in **$< 0.5$ ms**, saving CPU cycles and preventing sluggish UI rendering during typing.
