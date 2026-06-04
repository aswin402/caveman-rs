use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;
use json_comments::StripComments;
use serde_json::{json, Value};

pub fn read_settings(path: &Path) -> Option<Value> {
    if !path.exists() {
        return Some(json!({}));
    }
    let raw = fs::read_to_string(path).ok()?;
    if raw.trim().is_empty() {
        return Some(json!({}));
    }

    // Try strict JSON first
    if let Ok(val) = serde_json::from_str::<Value>(&raw) {
        return Some(val);
    }

    // Strip comments
    let mut clean_json = String::new();
    let mut stripper = StripComments::new(raw.as_bytes());
    if stripper.read_to_string(&mut clean_json).is_err() {
        return None;
    }

    // Strip trailing commas outside of strings (basic replacement matching JS: /,\s*([}\]])/g)
    // We can do a simple character-by-character filter or standard state machine.
    let mut comma_stripped = String::new();
    let mut in_string = false;
    let mut chars = clean_json.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            in_string = !in_string;
            comma_stripped.push(c);
        } else if c == '\\' && in_string {
            comma_stripped.push(c);
            if let Some(next_c) = chars.next() {
                comma_stripped.push(next_c);
            }
        } else if c == ',' && !in_string {
            // Peek ahead to see if the next non-whitespace char is } or ]
            let mut is_trailing = false;
            let mut temp_chars = chars.clone();
            while let Some(tc) = temp_chars.next() {
                if tc.is_whitespace() {
                    continue;
                }
                if tc == '}' || tc == ']' {
                    is_trailing = true;
                }
                break;
            }
            if !is_trailing {
                comma_stripped.push(c);
            }
        } else {
            comma_stripped.push(c);
        }
    }

    serde_json::from_str::<Value>(&comma_stripped).ok()
}

pub fn write_settings(path: &Path, settings: &Value) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    
    // Write atomically
    let temp_name = format!(".{}.{}.tmp", path.file_name().unwrap().to_string_lossy(), std::process::id());
    let temp_path = path.parent().unwrap().join(temp_name);
    
    let mut open_opts = OpenOptions::new();
    open_opts.write(true).create_new(true);
    
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        open_opts.mode(0o600);
    }
    
    {
        let mut file = open_opts.open(&temp_path)?;
        let formatted = serde_json::to_string_pretty(settings)?;
        file.write_all(formatted.as_bytes())?;
        file.write_all(b"\n")?;
    }
    
    fs::rename(&temp_path, path)?;
    Ok(())
}

pub fn validate_hook_fields(settings: &mut Value) {
    let hooks = match settings.get_mut("hooks") {
        Some(h) => h,
        None => return,
    };
    
    let hooks_obj = match hooks.as_object_mut() {
        Some(o) => o,
        None => {
            *hooks = Value::Null;
            return;
        }
    };
    
    let mut to_remove = Vec::new();
    for (ev, val) in hooks_obj.iter_mut() {
        let arr = match val.as_array_mut() {
            Some(a) => a,
            None => {
                to_remove.push(ev.clone());
                continue;
            }
        };
        
        arr.retain(|entry| {
            let entry_obj = match entry.as_object() {
                Some(o) => o,
                None => return false,
            };
            let entry_hooks = match entry_obj.get("hooks") {
                Some(h) => match h.as_array() {
                    Some(a) => a,
                    None => return false,
                },
                None => return false,
            };
            
            // Check that hooks inside entry is not empty and is valid
            let valid_hooks = entry_hooks.iter().any(|h| {
                let h_obj = match h.as_object() {
                    Some(o) => o,
                    None => return false,
                };
                let h_type = match h_obj.get("type").and_then(|t| t.as_str()) {
                    Some(t) => t,
                    None => return false,
                };
                if h_type == "command" {
                    h_obj.get("command").and_then(|c| c.as_str()).map(|c| !c.is_empty()).unwrap_or(false)
                } else if h_type == "agent" {
                    h_obj.get("prompt").and_then(|p| p.as_str()).map(|p| !p.is_empty()).unwrap_or(false)
                } else {
                    false
                }
            });
            
            valid_hooks
        });
        
        if arr.is_empty() {
            to_remove.push(ev.clone());
        }
    }
    
    for r in to_remove {
        hooks_obj.remove(&r);
    }
    
    if hooks_obj.is_empty() {
        settings.as_object_mut().unwrap().remove("hooks");
    }
}

pub fn has_caveman_hook(settings: &Value, event: &str, marker: &str) -> bool {
    let arr = match settings.get("hooks").and_then(|h| h.get(event)).and_then(|e| e.as_array()) {
        Some(a) => a,
        None => return false,
    };
    
    arr.iter().any(|entry| {
        entry.get("hooks")
            .and_then(|h| h.as_array())
            .map(|hooks| {
                hooks.iter().any(|h| {
                    h.get("command")
                        .and_then(|c| c.as_str())
                        .map(|c| c.contains(marker))
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false)
    })
}

pub fn add_command_hook(
    settings: &mut Value,
    event: &str,
    command: &str,
    marker: &str,
    timeout: Option<u64>,
    status_message: Option<&str>,
) -> bool {
    if has_caveman_hook(settings, event, marker) {
        return false;
    }

    if !settings.is_object() {
        *settings = json!({});
    }
    
    let settings_obj = settings.as_object_mut().unwrap();
    if !settings_obj.contains_key("hooks") {
        settings_obj.insert("hooks".to_string(), json!({}));
    }
    
    let hooks_obj = settings_obj.get_mut("hooks").unwrap().as_object_mut().unwrap();
    if !hooks_obj.contains_key(event) {
        hooks_obj.insert(event.to_string(), json!([]));
    }
    
    let mut hook = json!({
        "type": "command",
        "command": command
    });
    
    let hook_obj = hook.as_object_mut().unwrap();
    if let Some(t) = timeout {
        hook_obj.insert("timeout".to_string(), json!(t));
    }
    if let Some(msg) = status_message {
        hook_obj.insert("statusMessage".to_string(), json!(msg));
    }
    
    let new_hook_group = json!({
        "hooks": [hook]
    });
    
    hooks_obj.get_mut(event).unwrap().as_array_mut().unwrap().push(new_hook_group);
    true
}

pub fn remove_caveman_hooks(settings: &mut Value, marker: &str) -> usize {
    let hooks = match settings.get_mut("hooks") {
        Some(h) => h,
        None => return 0,
    };
    
    let hooks_obj = match hooks.as_object_mut() {
        Some(o) => o,
        None => return 0,
    };
    
    let mut count = 0;
    for (_ev, val) in hooks_obj.iter_mut() {
        let arr = match val.as_array_mut() {
            Some(a) => a,
            None => continue,
        };
        
        let before = arr.len();
        arr.retain(|entry| {
            let entry_hooks = match entry.get("hooks").and_then(|h| h.as_array()) {
                Some(a) => a,
                None => return true,
            };
            let contains_caveman = entry_hooks.iter().any(|h| {
                h.get("command")
                    .and_then(|c| c.as_str())
                    .map(|c| c.contains(marker))
                    .unwrap_or(false)
            });
            !contains_caveman
        });
        count += before - arr.len();
    }
    
    validate_hook_fields(settings);
    count
}
