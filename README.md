<p align="center">
  <img src="https://em-content.zobj.net/source/apple/391/rock_1faa8.png" width="120" />
</p>

<h1 align="center">caveman-rs</h1>

<p align="center">
  <strong>why use many token when few do trick — Rust Edition</strong>
</p>

<p align="center">
  <strong>High-Performance • Zero Dependencies • Offline-First • AST Markdown Compression</strong>
</p>

---

## 1. Overview
`caveman-rs` is a complete port of the Caveman prompt-compression utility to Rust. It intercepts and optimizes AI coding agent outputs to reduce token consumption by **~75%** while retaining 100% technical substance. 

By rewriting the system in Rust, we have introduced several key **superpowers**:
* **Single Compiled Binary**: No Node.js $\ge 18$ or Python $\ge 3.10$ required on the host system.
* **100% Offline-First**: All hooks, prompt templates, and skills are embedded at compile time using `include_str!`. No runtime git cloning or downloading required.
* **AST-Based Markdown Compressor**: Parses markdown syntax trees to isolate and compress only text nodes. Headers, code blocks, tables, and links remain mathematically untouched—meaning zero syntax breakage and no validation retry loops.
* **Microsecond Statusline**: Instantly queries status flags in under 0.5 milliseconds (vs 50-100ms for shell/powershell spawning).

---

## 2. Architecture Diagram

The system compiles into a single executable consisting of distinct modules that interact with the host environment:

```mermaid
graph TD
    %% CLI Parsing & Modules
    CLI[main.rs / cli.rs] -->|Route Subcommands| SubCmds{Commands}
    
    SubCmds -->|install| Installer[installer/mod.rs]
    SubCmds -->|status| StatusBadge[config.rs]
    SubCmds -->|compress| Compressor[compressor/mod.rs]
    SubCmds -->|init| RuleWriter[installer/rule_writer.rs]
    
    %% Installer Logic
    Installer -->|Probe filesystem| Detector[detector.rs]
    Installer -->|settings.json JSONC merge| Claude[installer/claude.rs]
    Installer -->|soul.md injection| OpenClaw[installer/openclaw.rs]
    
    %% Compressor Logic
    Compressor -->|Parse Markdown AST| Parser[pulldown-cmark 0.11]
    Parser -->|Extract prose blocks| API[reqwest Client / claude CLI]
    API -->|Reconstruct Markdown| Writer[fs::write]
    
    %% Config & Status
    StatusBadge -->|Symlink-safe read| Flag[~/.claude/.caveman-active]
```

---

## 3. Core Workflow

The user installation, setup, and run-time execution flow is illustrated below:

```mermaid
sequenceDiagram
    autonumber
    actor User as Developer
    participant Bin as caveman-rs (Binary)
    participant Agent as Target Agent (e.g. Claude Code)
    participant Hooks as Session hooks
    participant LLM as Claude API
    
    User->>Bin: Run 'caveman-rs install'
    Bin->>Bin: Scan filesystem for active agents
    Bin->>User: Display list of detected agents
    Bin->>Agent: Inject hooks and rules (settings.json, soul.md)
    
    User->>Agent: Start session ('claude')
    Agent->>Hooks: Execute SessionStart hook
    Hooks->>Bin: Run 'caveman-rs status' (Badge print)
    Hooks->>Agent: Inject caveman rules as system prompt
    
    User->>Agent: Prompt: "Fix React component re-rendering"
    Agent->>LLM: Send context + ruleset
    LLM->>Agent: Reply in caveman-speak (~75% fewer tokens)
    Agent->>User: "Wrap inline obj prop in useMemo."
```

---

## 4. How It Works

### AST Markdown Compression
Unlike standard regex parsers that can break formatting, `caveman-rs` uses `pulldown-cmark` to traverse the Markdown AST. 
1. It identifies all `Event::Text` nodes that do *not* sit inside headings, links, code blocks, or tables.
2. It compiles these prose fragments into a single batch request and prompts the LLM to compress them.
3. It maps the compressed text blocks back onto their exact byte ranges in the original document, preserving all spacing, styling, headers, and code fences.

### Symlink-Safe File Manipulation
To prevent symlink-clobber attacks, all flag reads and writes evaluate parent directories and resolve real paths. On Unix systems, ownership is validated to match the current `uid` using `std::os::unix::fs::MetadataExt`, refusing to write if any directory path points to a symlink owned by another user.

---

## 5. Usage & Commands

### Compilation
To build the binary:
```bash
cargo build --release
```
The optimized executable will be generated at `target/release/caveman-rs`.

### Subcommands
* **`install`**: Automatically scans the system, detects target agents, copies hooks, and updates configuration files.
  ```bash
  caveman-rs install
  ```
* **`uninstall`**: Removes registered hooks, statusline modifications, and local skill configurations.
  ```bash
  caveman-rs uninstall
  ```
* **`status`**: Instantly prints the active caveman mode badge. Used directly by the Claude TUI statusline.
  ```bash
  caveman-rs status
  ```
* **`compress`**: Rewrites prose inside a memory file (e.g., `CLAUDE.md`) in caveman format.
  ```bash
  caveman-rs compress <file_path>
  ```
* **`init`**: Generates always-on rules files (`.cursor/rules/caveman.mdc`, `.windsurf/rules/caveman.md`, etc.) for the current repository workspace.
  ```bash
  caveman-rs init [target_dir]
  ```
* **`list`**: Prints all supported agents and their detection rules.
  ```bash
  caveman-rs list
  ```
* **`stats`**: Prints lifetime session token savings and estimated cost reduction in USD.
  ```bash
  caveman-rs stats
  ```
