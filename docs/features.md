# Technical Features & Capabilities

`caveman-rs` implements several high-performance features that replace, optimize, and expand on the capabilities of the original JS/Python version.

---

## 1. Heuristic-Safe AST Markdown Compression

The file compression engine (`caveman compress <file>`) uses Abstract Syntax Tree (AST) parsing instead of raw regex search-and-replace:

1. **AST Extraction**: `pulldown-cmark` parses the markdown into an event stream. It filters out formatting boundaries, code blocks, inline code segments, URLs, headings, and tables.
2. **Batching**: Only pure prose text fragments are extracted. They are numbered and batched into a single LLM translation query.
3. **Structured API Query**:
   ```
   Compress these text fragments into caveman style.
   FRAGMENTS TO COMPRESS:
   0: Explaining how a connection pool works...
   1: Next, we set up a postgres connection pool...
   ```
4. **Range Substitution**: The LLM output is parsed, matched to its original fragment index, and mapped back to the exact byte ranges (`Range<usize>`) in the original text document.
5. **Outcome**: The Markdown structure, spacing, link destinations, and code variables are guaranteed to remain **100% untouched**, removing formatting failure rates.

---

## 2. JSONC-Tolerant Settings Hook Merger

Claude Code's `settings.json` is a JSONC file (JSON with comments). Standard parsers like `JSON.parse` fail on it.
* `caveman-rs` uses `json_comments::StripComments` to remove block comments (`/* ... */`) and line comments (`// ...`) at the byte-reader level.
* It parses the result into a dynamic `serde_json::Value` object.
* It performs a character-by-character pass to strip trailing commas outside string literals to ensure strict compliance with standard JSON parsing before feeding it to Serde.
* After merging hooks, it runs Zod-aligned verification checks to ensure we do not write malformed command fields (which would cause Claude to discard settings).

---

## 3. Zero-Process PATH Binary Scanner

To detect agents installed on the PATH (like `claude`, `gemini`, `opencode`, `cursor`, `windsurf`), `caveman-rs` reads the host's `PATH` environment variable:
* It splits paths based on OS delimiters.
* It inspects each directory using `std::path::Path::is_file` to locate matches.
* Compared to spawning process calls (e.g. running `which` or `where` for each of the 30+ providers), this completes PATH checks instantly in **microseconds** without spawning sub-processes, reducing CPU overhead during setup.

---

## 4. Multi-Agent MDC & Rule Provisioning

When `caveman init [target_dir]` runs:
* It automatically creates `.cursor/rules/caveman.mdc` for Cursor with mandatory frontmatter metadata (`alwaysApply: true`).
* It creates `.windsurf/rules/caveman.md` for Windsurf with rule triggers (`always_on`).
* It drops `.clinerules/caveman.md` for Cline.
* It appends instructions to `.github/copilot-instructions.md` for GitHub Copilot.
* This provides a unified repository-level toggle that is automatically detected by IDE coding assistants.
