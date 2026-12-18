//! Lista de aplicações (.desktop) e pontuação da pesquisa.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct App {
    pub id: String,
    pub path: PathBuf,
    pub name: String,
    pub subtitle: String,
    pub icon: String,
    pub exec: String,
    name_lc: String,
    name_words: Vec<String>,
    initials: String,
    haystack: String,
}

fn is_sep(c: char) -> bool {
    c.is_whitespace() || c == '-' || c == '_' || c == '.'
}

fn split_words(s: &str) -> Vec<String> {
    s.split(is_sep).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

fn locale_keys(key: &str) -> Vec<String> {
    let lang = std::env::var("LC_MESSAGES")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| std::env::var("LANG").ok())
        .unwrap_or_default();
    let lang = lang.split('.').next().unwrap_or("").to_string();
    let mut keys = Vec::new();
    if !lang.is_empty() {
        keys.push(format!("{key}[{lang}]"));
        if let Some((base, _)) = lang.split_once('_') {
            keys.push(format!("{key}[{base}]"));
        }
    }
    keys.push(key.to_string());
    keys
}

fn get_localized(sec: &HashMap<String, String>, key: &str) -> String {
    for k in locale_keys(key) {
        if let Some(v) = sec.get(&k) {
            if !v.trim().is_empty() {
                return v.trim().to_string();
            }
        }
    }
    String::new()
}

/// Lê só o grupo [Desktop Entry] de um ficheiro .desktop.
fn parse_desktop(path: &Path) -> Option<HashMap<String, String>> {
    let text = fs::read_to_string(path).ok()?;
    let mut sec = HashMap::new();
    let mut inside = false;
    let mut found = false;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') {
            inside = line == "[Desktop Entry]";
            found |= inside;
            continue;
        }
        if inside {
            if let Some((k, v)) = line.split_once('=') {
                sec.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }
    found.then_some(sec)
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        match e.file_type() {
            Ok(t) if t.is_dir() => walk(&p, out),
            Ok(_) if p.extension().is_some_and(|x| x == "desktop") => out.push(p),
            _ => {}
        }
    }
}

fn data_dirs() -> Vec<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let mut dirs = vec![std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/share"))];
    let sys = std::env::var("XDG_DATA_DIRS")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    dirs.extend(sys.split(':').filter(|s| !s.is_empty()).map(PathBuf::from));
    dirs.push(home.join(".local/share/flatpak/exports/share"));
    dirs.push("/var/lib/flatpak/exports/share".into());
    dirs
}

/// Pastas `applications` onde se procuram os .desktop (pela ordem de prioridade).
pub fn app_dirs() -> Vec<PathBuf> {
    data_dirs().into_iter().map(|d| d.join("applications")).collect()
}

fn list_contains(list: &str, wanted: &[String]) -> Option<bool> {
    let items: Vec<&str> = list.split(';').filter(|x| !x.is_empty()).collect();
    if items.is_empty() {
        return None;
    }
    Some(items.iter().any(|x| wanted.iter().any(|w| w == x)))
}

pub fn load_apps() -> Vec<App> {
    let desktop: Vec<String> = std::env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_else(|_| "KDE".into())
        .split(':')
        .map(str::to_string)
        .collect();
    let mut apps = Vec::new();
    let mut seen = HashSet::new();
    for base in app_dirs() {
        if !base.is_dir() {
            continue;
        }
        let mut files = Vec::new();
        walk(&base, &mut files);
        files.sort();
        for f in files {
            let Ok(rel) = f.strip_prefix(&base) else { continue };
            let id = rel.to_string_lossy().replace('/', "-");
            if !seen.insert(id.clone()) {
                continue; // o primeiro diretório tem prioridade
            }
            let Some(sec) = parse_desktop(&f) else { continue };
            let get = |k: &str| sec.get(k).map(String::as_str).unwrap_or("");
            if sec.get("Type").map_or("Application", |s| s.as_str()) != "Application" {
                continue;
            }
            if get("NoDisplay").eq_ignore_ascii_case("true") || get("Hidden").eq_ignore_ascii_case("true") {
                continue;
            }
            if list_contains(get("OnlyShowIn"), &desktop) == Some(false) {
                continue;
            }
            if list_contains(get("NotShowIn"), &desktop) == Some(true) {
                continue;
            }
            let name = get_localized(&sec, "Name");
            if name.is_empty() {
                continue;
            }
            let generic = get_localized(&sec, "GenericName");
            let comment = get_localized(&sec, "Comment");
            let keywords = get_localized(&sec, "Keywords");
            let name_lc = name.to_lowercase();
            let haystack = [
                name.as_str(),
                generic.as_str(),
                &keywords.replace(';', " "),
                id.strip_suffix(".desktop").unwrap_or(&id),
            ]
            .join(" ")
            .to_lowercase();
            let name_words = split_words(&name_lc);
            let initials = name_words.iter().filter_map(|w| w.chars().next()).collect();
            apps.push(App {
                path: f.clone(),
                subtitle: if generic.is_empty() { comment } else { generic },
                icon: sec.get("Icon").cloned().unwrap_or_else(|| "application-x-executable".into()),
                exec: get("Exec").to_string(),
                id,
                name,
                name_lc,
                name_words,
                initials,
                haystack,
            });
        }
    }
    apps
}

/// Mesma pontuação da versão em Python. `q` já vem em minúsculas.
pub fn score(app: &App, q: &str) -> i32 {
    let name = &app.name_lc;
    if name == q {
        return 100;
    }
    if name.starts_with(q) {
        return 80;
    }
    if app.name_words.iter().any(|w| w.starts_with(q)) {
        return 65;
    }
    if name.contains(q) {
        return 50;
    }
    if app.haystack.split_whitespace().any(|w| w.starts_with(q)) {
        return 40;
    }
    if app.haystack.contains(q) {
        return 25;
    }
    // iniciais: "vsc" -> "Visual Studio Code"
    if q.chars().count() >= 2 && app.initials.starts_with(q) {
        return 45;
    }
    0
}
