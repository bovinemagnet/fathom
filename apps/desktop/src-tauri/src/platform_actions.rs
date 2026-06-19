use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeSummary {
    pub id: String,
    pub name: String,
    pub path: String,
    pub total_bytes: Option<u64>,
    pub available_bytes: Option<u64>,
    pub removable: Option<bool>,
    pub kind: Option<String>,
}

pub fn reveal_in_file_manager(path: &str) -> Result<(), String> {
    let path = existing_path(path)?;

    #[cfg(target_os = "macos")]
    {
        run(Command::new("open").arg("-R").arg(path))
    }
    #[cfg(target_os = "windows")]
    {
        run(Command::new("explorer").arg("/select,").arg(path))
    }
    #[cfg(target_os = "linux")]
    {
        let directory = path.parent().unwrap_or(path.as_path());
        run(Command::new("xdg-open").arg(directory))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        Err("reveal is not supported on this platform".into())
    }
}

pub fn choose_folder() -> Result<Option<String>, String> {
    #[cfg(target_os = "macos")]
    {
        let script = r#"POSIX path of (choose folder with prompt "Choose a folder to scan")"#;
        return optional_output(Command::new("osascript").arg("-e").arg(script));
    }

    #[cfg(target_os = "windows")]
    {
        let script = r#"
Add-Type -AssemblyName System.Windows.Forms
$dialog = New-Object System.Windows.Forms.FolderBrowserDialog
$dialog.Description = 'Choose a folder to scan'
if ($dialog.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {
  [Console]::Out.Write($dialog.SelectedPath)
}
"#;
        return optional_output(
            Command::new("powershell")
                .arg("-NoProfile")
                .arg("-Command")
                .arg(script),
        );
    }

    #[cfg(target_os = "linux")]
    {
        match optional_output(
            Command::new("zenity")
                .arg("--file-selection")
                .arg("--directory")
                .arg("--title=Choose a folder to scan"),
        ) {
            Ok(selection) => return Ok(selection),
            Err(_) => {
                return optional_output(
                    Command::new("kdialog")
                        .arg("--getexistingdirectory")
                        .arg(".")
                        .arg("--title")
                        .arg("Choose a folder to scan"),
                );
            }
        }
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        Err("folder picker is not supported on this platform".into())
    }
}

pub fn open_path(path: &str) -> Result<(), String> {
    let path = existing_path(path)?;

    #[cfg(target_os = "macos")]
    {
        run(Command::new("open").arg(path))
    }
    #[cfg(target_os = "windows")]
    {
        run(Command::new("explorer").arg(path))
    }
    #[cfg(target_os = "linux")]
    {
        run(Command::new("xdg-open").arg(path))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        Err("open is not supported on this platform".into())
    }
}

/// Prompts for a destination via the native save dialog and writes `contents`.
/// Returns the saved path, or `None` if the user cancelled.
pub fn save_file(default_name: &str, contents: &str) -> Result<Option<String>, String> {
    let target = match save_dialog(default_name)? {
        Some(path) => path,
        None => return Ok(None),
    };
    fs::write(&target, contents).map_err(|error| error.to_string())?;
    Ok(Some(target))
}

/// Restricts an export filename to a conservative allowlist before it is
/// interpolated into platform dialog scripts (osascript/PowerShell/zenity),
/// preventing command/AppleScript injection via a hostile `suggested_name`.
fn sanitize_export_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '-'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "fathom-scan".to_string()
    } else {
        cleaned
    }
}

fn save_dialog(default_name: &str) -> Result<Option<String>, String> {
    let safe_name = sanitize_export_name(default_name);

    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "try\nPOSIX path of (choose file name with prompt \"Export scan\" default name \"{safe_name}\")\non error number -128\nreturn \"\"\nend try"
        );
        return optional_output(Command::new("osascript").arg("-e").arg(&script));
    }

    #[cfg(target_os = "windows")]
    {
        let script = format!(
            r#"
Add-Type -AssemblyName System.Windows.Forms
$dialog = New-Object System.Windows.Forms.SaveFileDialog
$dialog.FileName = '{safe_name}'
if ($dialog.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{
  [Console]::Out.Write($dialog.FileName)
}}
"#
        );
        return optional_output(
            Command::new("powershell")
                .arg("-NoProfile")
                .arg("-Command")
                .arg(script),
        );
    }

    #[cfg(target_os = "linux")]
    {
        return optional_output(
            Command::new("zenity")
                .arg("--file-selection")
                .arg("--save")
                .arg("--confirm-overwrite")
                .arg(format!("--filename={safe_name}"))
                .arg("--title=Export scan"),
        );
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = safe_name;
        Err("save dialog is not supported on this platform".into())
    }
}

pub fn list_volumes() -> Vec<VolumeSummary> {
    volume_roots()
        .into_iter()
        .enumerate()
        .map(|(index, path)| VolumeSummary {
            id: format!("volume-{index}"),
            name: path.display().to_string(),
            path: path.display().to_string(),
            total_bytes: None,
            available_bytes: None,
            removable: None,
            kind: Some("filesystem".into()),
        })
        .collect()
}

fn existing_path(path: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(path);
    match fs::metadata(&path) {
        Ok(_) => Ok(path),
        Err(_) => Err(format!("path does not exist: {}", path.display())),
    }
}

fn run(command: &mut Command) -> Result<(), String> {
    command
        .status()
        .map_err(|error| error.to_string())
        .and_then(|status| {
            if status.success() {
                Ok(())
            } else {
                Err(format!("command exited with status: {status}"))
            }
        })
}

fn optional_output(command: &mut Command) -> Result<Option<String>, String> {
    command
        .output()
        .map_err(|error| error.to_string())
        .and_then(parse_optional_output)
}

fn parse_optional_output(output: Output) -> Result<Option<String>, String> {
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if output.status.success() {
        return Ok((!stdout.is_empty()).then_some(stdout));
    }

    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if stdout.is_empty() && stderr.is_empty() {
        Ok(None)
    } else {
        Err(if stderr.is_empty() {
            format!("folder picker exited with status: {}", output.status)
        } else {
            stderr
        })
    }
}

#[cfg(test)]
mod tests {
    use super::sanitize_export_name;

    #[test]
    fn export_name_allows_only_safe_characters() {
        // A clean name passes through unchanged.
        assert_eq!(sanitize_export_name("fathom-root.json"), "fathom-root.json");
        // Shell/AppleScript metacharacters are stripped to dashes.
        let hostile = sanitize_export_name("a\"; rm -rf / #.json");
        assert!(
            hostile
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')),
            "unexpected character in {hostile}"
        );
        // An empty/all-stripped name falls back to a default.
        assert_eq!(sanitize_export_name(""), "fathom-scan");
    }
}

fn volume_roots() -> Vec<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let mut roots = Vec::new();
        for letter in b'A'..=b'Z' {
            let candidate = PathBuf::from(format!("{}:\\", letter as char));
            if candidate.exists() {
                roots.push(candidate);
            }
        }
        return roots;
    }

    #[cfg(not(target_os = "windows"))]
    {
        vec![Path::new("/").to_path_buf()]
    }
}
