use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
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
