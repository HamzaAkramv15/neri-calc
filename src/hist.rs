// История вычислений: личная (режим 0600), в папке состояния пользователя, можно очистить.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub const MAX: usize = 200;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub expr: String,
    pub result: String,
}

pub fn file() -> PathBuf {
    neri_px::paths::state_dir().join("calc-history.json")
}

/// добавить в начало; такая же запись подряд не повторяется; лишнее старое отрезается
pub fn push(list: &mut Vec<Entry>, expr: &str, result: &str) {
    if expr.trim().is_empty() {
        return;
    }
    if list.first().map(|e| e.expr == expr && e.result == result).unwrap_or(false) {
        return;
    }
    list.insert(0, Entry { expr: expr.to_string(), result: result.to_string() });
    list.truncate(MAX);
}

pub fn to_json(list: &[Entry]) -> String {
    let rows: Vec<Value> = list.iter().map(|e| json!({"expr": e.expr, "result": e.result})).collect();
    serde_json::to_string_pretty(&json!({ "history": rows })).unwrap_or_default()
}

pub fn from_json(text: &str) -> Vec<Entry> {
    let Ok(v) = serde_json::from_str::<Value>(text) else { return vec![] };
    let Some(rows) = v.get("history").and_then(|h| h.as_array()) else { return vec![] };
    rows.iter()
        .filter_map(|r| {
            let (e, s) = (r.get("expr")?.as_str()?, r.get("result")?.as_str()?);
            // длинное и странное не берём: файл могли испортить
            (e.chars().count() <= 400 && s.chars().count() <= 64).then(|| Entry { expr: e.to_string(), result: s.to_string() })
        })
        .take(MAX)
        .collect()
}

pub fn load_from(p: &Path) -> Vec<Entry> {
    // файл больше мегабайта — не наш
    neri_px::paths::read_capped(p, 1 << 20).map(|b| from_json(&String::from_utf8_lossy(&b))).unwrap_or_default()
}

pub fn save_to(p: &Path, list: &[Entry]) -> std::io::Result<()> {
    write_private(p, &to_json(list))
}

/// temp file with mode 0600, fsync, then rename; a wider existing file is tightened
pub fn write_private(p: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = p.with_extension(format!("tmp{}", std::process::id()));
    let r = (|| {
        let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))?;
        std::fs::rename(&tmp, p)
    })();
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r
}

pub fn load() -> Vec<Entry> {
    load_from(&file())
}

pub fn save(list: &[Entry]) -> std::io::Result<()> {
    save_to(&file(), list)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("neri-calc-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("tmp");
        d
    }

    #[test]
    fn push_puts_newest_first() {
        let mut l = vec![];
        push(&mut l, "1+1", "2");
        push(&mut l, "2+2", "4");
        assert_eq!(l[0].expr, "2+2");
        assert_eq!(l.len(), 2);
    }
    #[test]
    fn push_skips_an_immediate_repeat() {
        let mut l = vec![];
        push(&mut l, "1+1", "2");
        push(&mut l, "1+1", "2");
        assert_eq!(l.len(), 1);
        push(&mut l, "3", "3");
        push(&mut l, "1+1", "2");
        assert_eq!(l.len(), 3);
    }
    #[test]
    fn push_ignores_empty() {
        let mut l = vec![];
        push(&mut l, "  ", "0");
        assert!(l.is_empty());
    }
    #[test]
    fn push_keeps_at_most_max() {
        let mut l = vec![];
        for i in 0..MAX + 50 {
            push(&mut l, &format!("{i}+1"), "x");
        }
        assert_eq!(l.len(), MAX);
        assert_eq!(l[0].expr, format!("{}+1", MAX + 49));
    }
    #[test]
    fn json_round_trip() {
        let mut l = vec![];
        push(&mut l, "2×3", "6");
        push(&mut l, "√16", "4");
        assert_eq!(from_json(&to_json(&l)), l);
    }
    #[test]
    fn broken_json_gives_an_empty_list() {
        assert!(from_json("not json").is_empty());
        assert!(from_json("{}").is_empty());
        assert!(from_json("{\"history\": 5}").is_empty());
    }
    #[test]
    fn rows_with_wrong_types_are_dropped() {
        let l = from_json("{\"history\":[{\"expr\":1,\"result\":\"2\"},{\"expr\":\"1+1\",\"result\":\"2\"},{\"expr\":\"x\"}]}");
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].result, "2");
    }
    #[test]
    fn absurdly_long_rows_are_dropped() {
        let long = "1+".repeat(500);
        let t = format!("{{\"history\":[{{\"expr\":\"{long}\",\"result\":\"2\"}}]}}");
        assert!(from_json(&t).is_empty());
    }
    #[test]
    fn saved_file_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let d = tmp("mode");
        let p = d.join("calc-history.json");
        let mut l = vec![];
        push(&mut l, "1+2", "3");
        save_to(&p, &l).expect("save");
        let mode = std::fs::metadata(&p).expect("meta").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        assert_eq!(load_from(&p), l);
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn a_wide_file_is_tightened_on_save() {
        use std::os::unix::fs::PermissionsExt;
        let d = tmp("wide");
        let p = d.join("calc-history.json");
        std::fs::write(&p, "{}").expect("w");
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o644)).expect("chmod");
        let mut l = vec![];
        push(&mut l, "1", "1");
        save_to(&p, &l).expect("save");
        assert_eq!(std::fs::metadata(&p).expect("meta").permissions().mode() & 0o777, 0o600);
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn clearing_saves_an_empty_list() {
        let d = tmp("clear");
        let p = d.join("calc-history.json");
        let mut l = vec![];
        push(&mut l, "1", "1");
        save_to(&p, &l).expect("save");
        save_to(&p, &[]).expect("save");
        assert!(load_from(&p).is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn missing_file_is_an_empty_history() {
        assert!(load_from(Path::new("/nonexistent/neri/calc.json")).is_empty());
    }
}
