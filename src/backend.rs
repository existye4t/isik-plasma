use regex::Regex;
use std::process::Command;

#[derive(Clone, Debug)]
pub struct Display {
    pub name: String,
    pub brightness: Option<u8>,
    pub ddc: bool,
}

pub fn read() -> Result<Vec<Display>, String> {
    let result = Command::new("kscreen-doctor")
        .env("LC_ALL", "C")
        .arg("-o")
        .output()
        .map_err(|e| format!("Cannot run kscreen-doctor: {e}"))?;
    if !result.status.success() {
        return Err("KDE display service is unavailable".into());
    }
    let ansi = Regex::new(r"\x1b\[[0-9;]*[A-Za-z]").unwrap();
    let output = ansi
        .replace_all(&String::from_utf8_lossy(&result.stdout), "")
        .into_owned();
    let header = Regex::new(r"Output:\s*\d+\s+(\S+)").unwrap();
    let level = Regex::new(r"Brightness control:\s*supported, set to (\d+)%").unwrap();
    let mut displays: Vec<Display> = Vec::new();
    for line in output.lines() {
        if let Some(c) = header.captures(line) {
            displays.push(Display {
                name: c[1].into(),
                brightness: None,
                ddc: false,
            });
        } else if let Some(display) = displays.last_mut() {
            if let Some(c) = level.captures(line) {
                display.brightness = c[1].parse::<u8>().ok().map(|v| v.min(100));
            }
            if line.contains("DDC/CI:") {
                display.ddc = line.contains("allowed") && !line.contains("disallowed");
            }
        }
    }
    Ok(displays)
}

pub fn set(name: &str, level: u8) -> Result<(), String> {
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("Invalid display name".into());
    }
    let result = Command::new("kscreen-doctor")
        .env("LC_ALL", "C")
        .arg(format!("output.{name}.brightness.{}", level.min(100)))
        .output()
        .map_err(|e| e.to_string())?;
    if result.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&result.stderr).trim().to_string())
    }
}
