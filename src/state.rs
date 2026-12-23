// Что калькулятор помнит между запусками: режим, страница клавиш, угол, вид чисел, знаки.
// Файл личный (режим 0600) и лежит в папке состояния пользователя.

use crate::calc::{Angle, FmtMode};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub math: bool,
    /// страница научных клавиш (KPage::id)
    pub kpage: u8,
    pub angle: Angle,
    pub fmt: FmtMode,
    pub digits: u8,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { math: false, kpage: 0, angle: Angle::Deg, fmt: FmtMode::Auto, digits: 12 }
    }
}

pub fn file() -> PathBuf {
    neri_px::paths::state_dir().join("calc-settings.json")
}

fn angle_id(a: Angle) -> &'static str {
    match a {
        Angle::Deg => "deg",
        Angle::Rad => "rad",
        Angle::Grad => "grad",
    }
}

pub fn to_json(s: &Settings) -> String {
    serde_json::to_string_pretty(&json!({
        "mode": if s.math { "math" } else { "normal" },
        "keys": s.kpage,
        "angle": angle_id(s.angle),
        "format": s.fmt.id(),
        "digits": s.digits,
    }))
    .unwrap_or_default()
}

pub fn from_json(text: &str) -> Settings {
    let d = Settings::default();
    let Ok(v) = serde_json::from_str::<Value>(text) else { return d };
    Settings {
        math: v.get("mode").and_then(|x| x.as_str()) == Some("math"),
        kpage: v.get("keys").and_then(|x| x.as_u64()).map(|n| n.min(8) as u8).unwrap_or(d.kpage),
        angle: match v.get("angle").and_then(|x| x.as_str()) {
            Some("rad") => Angle::Rad,
            Some("grad") => Angle::Grad,
            _ => Angle::Deg,
        },
        fmt: FmtMode::from_id(v.get("format").and_then(|x| x.as_u64()).map(|n| n.min(99) as u8).unwrap_or(0)),
        digits: v.get("digits").and_then(|x| x.as_u64()).map(|n| n.clamp(1, 15) as u8).unwrap_or(d.digits),
    }
}

pub fn load_from(p: &Path) -> Settings {
    neri_px::paths::read_capped(p, 1 << 16).map(|b| from_json(&String::from_utf8_lossy(&b))).unwrap_or_default()
}

pub fn save_to(p: &Path, s: &Settings) -> std::io::Result<()> {
    crate::hist::write_private(p, &to_json(s))
}

pub fn load() -> Settings {
    load_from(&file())
}

pub fn save(s: &Settings) -> std::io::Result<()> {
    save_to(&file(), s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("neri-calc-state-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("tmp");
        d
    }

    #[test]
    fn default_is_normal_mode() {
        assert!(!Settings::default().math);
        assert_eq!(Settings::default().digits, 12);
    }
    #[test]
    fn round_trip() {
        let s = Settings { math: true, kpage: 2, angle: Angle::Grad, fmt: FmtMode::Eng, digits: 7 };
        assert_eq!(from_json(&to_json(&s)), s);
    }
    #[test]
    fn broken_file_gives_defaults() {
        assert_eq!(from_json("nope"), Settings::default());
        assert_eq!(from_json("{}"), Settings::default());
    }
    #[test]
    fn digits_are_clamped() {
        assert_eq!(from_json("{\"digits\": 99}").digits, 15);
        assert_eq!(from_json("{\"digits\": 0}").digits, 1);
    }
    #[test]
    fn unknown_angle_is_degrees() {
        assert_eq!(from_json("{\"angle\":\"zzz\"}").angle, Angle::Deg);
        assert_eq!(from_json("{\"angle\":\"rad\"}").angle, Angle::Rad);
    }
    #[test]
    fn unknown_format_is_auto() {
        assert_eq!(from_json("{\"format\": 77}").fmt, FmtMode::Auto);
    }
    #[test]
    fn mode_text_decides_math() {
        assert!(from_json("{\"mode\":\"math\"}").math);
        assert!(!from_json("{\"mode\":\"other\"}").math);
    }
    #[test]
    fn saved_file_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let d = tmp("mode");
        let p = d.join("calc-settings.json");
        save_to(&p, &Settings { math: true, ..Settings::default() }).expect("save");
        assert_eq!(std::fs::metadata(&p).expect("meta").permissions().mode() & 0o777, 0o600);
        assert!(load_from(&p).math);
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn missing_file_is_default() {
        assert_eq!(load_from(Path::new("/nonexistent/x.json")), Settings::default());
    }
}
