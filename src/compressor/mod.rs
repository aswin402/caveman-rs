use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::io::Write;
use pulldown_cmark::{Event, Parser, Tag};
use serde_json::json;

pub fn is_sensitive_path(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
    
    // Sensitive patterns (credentials, env, etc.)
    if name.starts_with(".env") 
        || name == ".netrc" 
        || name.contains("credential") 
        || name.contains("secret") 
        || name.contains("password") 
        || name.contains("passwd") 
        || name.contains("apikey") 
        || name.contains("accesskey") 
        || name.contains("token") 
        || name.contains("privatekey")
        || name.starts_with("id_rsa") 
        || name.starts_with("id_dsa") 
        || name.starts_with("id_ecdsa") 
        || name.starts_with("id_ed25519")
        || name == "authorized_keys" 
        || name == "known_hosts" 
    {
        return true;
    }
    
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        let ext = ext.to_lowercase();
        if vec!["pem", "key", "p12", "pfx", "crt", "cer", "jks", "keystore", "asc", "gpg"].contains(&ext.as_str()) {
            return true;
        }
    }
    
    for part in path.components() {
        let p = part.as_os_str().to_string_lossy().to_lowercase();
        if vec![".ssh", ".aws", ".gnupg", ".kube", ".docker"].contains(&p.as_str()) {
            return true;
        }
    }
    
    false
}

#[derive(Debug)]
pub struct ProseNode {
    pub original: String,
    pub start: usize,
    pub end: usize,
}

pub fn extract_prose_nodes(markdown: &str) -> Vec<ProseNode> {
    let mut parser = Parser::new(markdown).into_offset_iter();
    let mut nodes = Vec::new();
    
    let mut in_heading = false;
    let mut in_code_block = false;
    let mut in_link = false;
    let mut in_table = false;
    
    while let Some((event, range)) = parser.next() {
        match event {
            Event::Start(tag) => match tag {
                Tag::Heading { .. } => in_heading = true,
                Tag::CodeBlock(..) => in_code_block = true,
                Tag::Link { .. } => in_link = true,
                Tag::Table(..) => in_table = true,
                _ => {}
            },
            Event::End(tag) => match tag {
                pulldown_cmark::TagEnd::Heading(_) => in_heading = false,
                pulldown_cmark::TagEnd::CodeBlock => in_code_block = false,
                pulldown_cmark::TagEnd::Link => in_link = false,
                pulldown_cmark::TagEnd::Table => in_table = false,
                _ => {}
            },
            Event::Text(text) => {
                if !in_heading && !in_code_block && !in_link && !in_table {
                    // This is prose. Skip if it is whitespace only
                    if !text.trim().is_empty() {
                        nodes.push(ProseNode {
                            original: text.to_string(),
                            start: range.start,
                            end: range.end,
                        });
                    }
                }
            }
            _ => {}
        }
    }
    
    nodes
}

async fn call_anthropic_api(prompt: &str, api_key: &str) -> Result<String, String> {
    let client = reqwest::Client::new();
    let model = env::var("CAVEMAN_MODEL").unwrap_or_else(|_| "claude-3-5-sonnet-latest".to_string());
    
    let body = json!({
        "model": model,
        "max_tokens": 8192,
        "messages": [
            {
                "role": "user",
                "content": prompt
            }
        ]
    });
    
    let res = client.post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;
        
    if !res.status().is_success() {
        let status = res.status();
        let err_text = res.text().await.unwrap_or_default();
        return Err(format!("Anthropic API returned error {}: {}", status, err_text));
    }
    
    let res_json: serde_json::Value = res.json()
        .await
        .map_err(|e| format!("Failed to parse response JSON: {}", e))?;
        
    let text = res_json.pointer("/content/0/text")
        .and_then(|t| t.as_str())
        .ok_or_else(|| "Could not find text in response".to_string())?;
        
    Ok(text.to_string())
}

fn call_claude_cli(prompt: &str) -> Result<String, String> {
    let mut child = Command::new("claude")
        .arg("--print")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn 'claude' command: {}. Make sure 'claude' CLI is installed.", e))?;
        
    {
        let stdin = child.stdin.as_mut().ok_or("Failed to open stdin for claude command")?;
        stdin.write_all(prompt.as_bytes()).map_err(|e| format!("Failed to write to claude stdin: {}", e))?;
    }
    
    let output = child.wait_with_output().map_err(|e| format!("Failed to wait for claude: {}", e))?;
    if !output.status.success() {
        return Err(format!("claude command failed: {}", String::from_utf8_lossy(&output.stderr)));
    }
    
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub async fn call_claude(prompt: &str) -> Result<String, String> {
    if let Ok(key) = env::var("ANTHROPIC_API_KEY") {
        if !key.trim().is_empty() {
            return call_anthropic_api(prompt, &key).await;
        }
    }
    call_claude_cli(prompt)
}

pub fn build_compress_prompt(fragments: &[String]) -> String {
    let mut prompt = String::from(
        "Compress these text fragments into caveman style.\n\n\
        STRICT RULES:\n\
        - Return ONLY the compressed fragments, in the exact same order.\n\
        - Output format must be: `[index]: [compressed text]` (e.g. `0: New ref each render.`)\n\
        - Keep all code variables, function names, error strings, exact numbers, and filenames unchanged.\n\
        - Only drop articles (a/an/the), pleasantries, hedging, and filler words.\n\
        - Keep the output extremely brief.\n\
        - DO NOT wrap the output in code blocks.\n\n\
        FRAGMENTS TO COMPRESS:\n"
    );
    
    for (i, frag) in fragments.iter().enumerate() {
        prompt.push_str(&format!("{}: {}\n", i, frag));
    }
    
    prompt
}

pub fn parse_compressed_fragments(response: &str, count: usize) -> Vec<String> {
    let mut results = vec![String::new(); count];
    
    for line in response.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        
        if let Some(colon_idx) = line.find(':') {
            if let Ok(idx) = line[..colon_idx].trim().parse::<usize>() {
                if idx < count {
                    results[idx] = line[colon_idx + 1..].trim().to_string();
                }
            }
        }
    }
    
    results
}

pub async fn compress_markdown_file(file_path: &Path, dry_run: bool) -> Result<String, String> {
    if is_sensitive_path(file_path) {
        return Err("File path contains sensitive names or extensions. Refusing to process to protect secrets/PII.".to_string());
    }
    
    let original_content = fs::read_to_string(file_path)
        .map_err(|e| format!("Could not read file: {}", e))?;
        
    let prose_nodes = extract_prose_nodes(&original_content);
    if prose_nodes.is_empty() {
        return Ok("No prose found to compress.".to_string());
    }
    
    let original_fragments: Vec<String> = prose_nodes.iter().map(|n| n.original.clone()).collect();
    
    if dry_run {
        println!("Dry run: would compress {} prose blocks in {}", original_fragments.len(), file_path.display());
        for (i, frag) in original_fragments.iter().take(3).enumerate() {
            println!("  Prose Block {}: {}", i, frag);
        }
        if original_fragments.len() > 3 {
            println!("  ... and {} more blocks", original_fragments.len() - 3);
        }
        return Ok("Dry run completed.".to_string());
    }
    
    let prompt = build_compress_prompt(&original_fragments);
    println!("Sending {} prose blocks to Claude for compression...", original_fragments.len());
    let response = call_claude(&prompt).await?;
    
    let compressed_fragments = parse_compressed_fragments(&response, original_fragments.len());
    
    // Backup the file first
    let backup_path = file_path.with_extension("original.md");
    if !backup_path.exists() {
        fs::write(&backup_path, &original_content)
            .map_err(|e| format!("Could not create backup file: {}", e))?;
        println!("Backup saved to {}", backup_path.display());
    }
    
    // Reconstruct the file with AST replacements
    // Since we replaced substrings, we must replace them from last to first (reverse order)
    // so that the character indexes of preceding strings are not shifted!
    let mut reconstructed = original_content.clone();
    let mut replaced_count = 0;
    
    for (i, node) in prose_nodes.iter().enumerate().rev() {
        let compressed = &compressed_fragments[i];
        if !compressed.is_empty() {
            reconstructed.replace_range(node.start..node.end, compressed);
            replaced_count += 1;
        }
    }
    
    fs::write(file_path, &reconstructed)
        .map_err(|e| format!("Could not write compressed markdown: {}", e))?;
        
    Ok(format!("Successfully compressed {}/{} prose blocks in {}", replaced_count, prose_nodes.len(), file_path.display()))
}
