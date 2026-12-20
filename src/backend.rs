use zbus::blocking::{Connection, Proxy};

const SERVICE: &str = "org.kde.Solid.PowerManagement";
const ROOT: &str = "/org/kde/ScreenBrightness";
const DISPLAY: &str = "org.kde.ScreenBrightness.Display";

#[derive(Clone, Debug)]
pub struct Display {
    pub name: String,
    pub brightness: Option<u8>,
}

pub fn read() -> Result<Vec<Display>, String> {
    let connection = Connection::session().map_err(|e| e.to_string())?;
    let root = Proxy::new(&connection, SERVICE, ROOT, "org.kde.ScreenBrightness")
        .map_err(|e| e.to_string())?;
    let names: Vec<String> = root
        .get_property("DisplaysDBusNames")
        .map_err(|e| e.to_string())?;
    let mut displays = Vec::new();
    for name in names {
        let path = format!("{ROOT}/{name}");
        let proxy =
            Proxy::new(&connection, SERVICE, path.as_str(), DISPLAY).map_err(|e| e.to_string())?;
        let level: i32 = proxy
            .get_property("Brightness")
            .map_err(|e| e.to_string())?;
        let max: i32 = proxy
            .get_property("MaxBrightness")
            .map_err(|e| e.to_string())?;
        let brightness = if max > 0 {
            Some(((level as f64 / max as f64 * 100.0).round() as u8).min(100))
        } else {
            None
        };
        displays.push(Display {
            name,
            brightness,
        });
    }
    Ok(displays)
}

pub fn set(name: &str, level: u8) -> Result<(), String> {
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err("Invalid display identifier".into());
    }
    let connection = Connection::session().map_err(|e| e.to_string())?;
    let path = format!("{ROOT}/{name}");
    let proxy =
        Proxy::new(&connection, SERVICE, path.as_str(), DISPLAY).map_err(|e| e.to_string())?;
    let max: i32 = proxy
        .get_property("MaxBrightness")
        .map_err(|e| e.to_string())?;
    if max <= 0 {
        return Err("Brightness control unavailable".into());
    }
    let value = (i64::from(max) * i64::from(level.min(100)) / 100) as i32;
    proxy
        .call::<_, _, ()>("SetBrightness", &(value, 0u32))
        .map_err(|e| e.to_string())
}
