# Code Structure & Modules Reference

This document explains the organization of `caveman-rs` source code, modules, dependencies, and functions.

---

## 1. Crate Dependencies (`Cargo.toml`)

Key crates used in the project:
* **`clap`** (v4.5, features: `derive`): Declares the command-line options and subcommands.
* **`serde` & `serde_json`** (v1.0): Serializes and deserializes configurations, JSON structures, and telemetry stats.
* **`json_comments`** (v0.2): Strips comments from Claude Code's settings JSONC file.
* **`pulldown-cmark`** (v0.11): Traverses the Markdown AST and captures text offsets.
* **`walkdir`** (v2.5): Performs filesystem walks to check directories.
* **`crossterm`** (v0.28): Provides cross-platform colored terminal logs.
* **`tokio`** (v1.38, features: `full`): Provides the asynchronous runtime environment.
* **`reqwest`** (v0.12, features: `json`, `rustls-tls`): High-performance async HTTP client. We disabled native TLS features and enabled `rustls-tls` to avoid compile-time dependencies on system OpenSSL libraries.
* **`libc`** (v0.2): Accesses system APIs to retrieve `uid` for Unix directory validation.

---

## 2. Module Implementations

### `src/cli.rs`
Contains the `Cli` struct and `Commands` enum. It uses `clap` derive attributes to define options like `--dry-run`, `--force`, and `--config-dir`, as well as subcommands like `install` and `compress`.

### `src/config.rs`
Handles configuration directories and active mode flag files.
* **`read_flag(flag_path)`**: Reads the `.caveman-active` file. Rejects the read if the file is a symlink or is larger than 64 bytes.
* **`read_history(file_path)`**: Reads history telemetry entries.
* **`get_home_dir()`**: Cross-platform wrapper to resolve the user's home directory.

### `src/detector.rs`
Contains agent discovery logic.
* **`has_cmd(cmd)`**: Scans the environment's `PATH` variable to find matching executables.
* **`vscode_ext_present(needle)`**: Probes VS Code/Cursor/Windsurf extension folders.
* **`jetbrains_plugin_present(needle)`**: Performs a recursive folder search up to a depth of 4 directories to discover JetBrains plugins.
* **`detect_match(spec)`**: Resolves a query string containing rules joined by `||`.

### `src/compressor/mod.rs`
Manages file compression.
* **`is_sensitive_path(path)`**: Prevents secrets (like `.env`, SSH keys, private certificates, passwords) from being processed.
* **`extract_prose_nodes(markdown)`**: Scans the AST to find text events that sit outside code blocks, tables, headings, and links.
* **`call_claude(prompt)`**: Sends requests to Anthropic's Messages API (if `ANTHROPIC_API_KEY` is set) or falls back to piping the prompt to `claude --print`.
* **`compress_markdown_file(file_path)`**: Manages the replacement of prose text events in reverse order.

### `src/installer/mod.rs`
Acts as the central installer hub.
* **`PROVIDERS`**: Holds metadata (detection spec, label, mechanical process) for all 30+ supported agents.
* **`install_hooks_to_claude()`**: Copies compile-time embedded hooks to the Claude Code configuration folder and registers hooks in `settings.json`.

### `src/installer/claude.rs`
Implements comment stripping, trailing comma cleanups, and Zod schema-compliant modifications for Claude's hook array configuration.

### `src/installer/openclaw.rs`
Handles merging YAML frontmatter (adding `version` and `always` keys) and injecting/stripping snippets from `SOUL.md` safely.

### `src/installer/rule_writer.rs`
Writes rule files (Cursor, Windsurf, Cline, Copilot, opencode) into target directories.
