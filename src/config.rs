//! Definições (~/.config/searchlight.json) e caminhos XDG.

use serde_json::{json, Map, Value};
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

pub type Config = Map<String, Value>;

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

fn xdg(var: &str, fallback: &str) -> PathBuf {
    match std::env::var_os(var) {
        Some(v) if !v.is_empty() => PathBuf::from(v),
        _ => home().join(fallback),
    }
}

pub fn config_file() -> PathBuf {
    xdg("XDG_CONFIG_HOME", ".config").join("searchlight.json")
}

pub fn data_dir() -> PathBuf {
    xdg("XDG_DATA_HOME", ".local/share").join("searchlight")
}

pub fn usage_file() -> PathBuf {
    data_dir().join("usage.json")
}

pub fn defaults() -> Config {
    let v = json!({
        "width": 680,               // largura da caixa (px)
        "top": 0.22,                // distância ao topo (fração do ecrã)
        "max_results": 8,
        "max_visible_rows": 9,      // linhas visíveis (define a altura da lista)
        "follow_theme": true,       // usar as cores do tema do Plasma
        "dark": true,               // tema escuro ou claro (quando não segue o Plasma)
        "opacity": 0.72,            // opacidade da caixa (0–1)
        "dim": 0.35,                // quanto escurece o ecrã por trás (0–0.8)
        "radius": 18,               // raio dos cantos
        "follow_corners": true,     // usar o raio do efeito Rounded Corners do KWin, se estiver ativo
        "blur": true,               // desfoque do KWin por trás da caixa
        "animation": "fade",        // efeito ao abrir e fechar: "none", "fade", "scale" ou "slide"
        "animation_speed": "normal", // "fast", "normal" ou "slow"
        "file_search": true,        // usar o Baloo para ficheiros
        "suggest_new_apps": true,   // sugerir apps acabadas de instalar ao abrir
        "group_results": true,      // separar os resultados por tipo, com cabeçalhos
        "web_search": "https://duckduckgo.com/?q={}",
        "replace_krunner": false,   // responder no lugar do KRunner
        "language": "system"        // idioma da interface: "system" (o do Plasma) ou "en"
    });
    match v {
        Value::Object(m) => m,
        _ => unreachable!(),
    }
}

pub fn load() -> Config {
    let mut cfg = defaults();
    match fs::read_to_string(config_file()) {
        Ok(s) => match serde_json::from_str::<Config>(&s) {
            Ok(m) => cfg.extend(m),
            Err(e) => eprintln!("searchlight: config inválida: {e}"),
        },
        Err(e) if e.kind() == ErrorKind::NotFound => save(&cfg),
        Err(e) => eprintln!("searchlight: não foi possível ler a config: {e}"),
    }
    // até à 1.6.0 também se podia fixar "pt"; agora só o inglês se fixa, o resto segue o sistema
    if get_str(&cfg, "language") != "en" {
        cfg.insert("language".into(), "system".into());
    }
    cfg
}

pub fn save(cfg: &Config) {
    let path = config_file();
    let res = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|_| fs::write(&path, serde_json::to_string_pretty(cfg).unwrap_or_default()));
    if let Err(e) = res {
        eprintln!("searchlight: não foi possível gravar a config: {e}");
    }
}

pub fn get_bool(cfg: &Config, key: &str) -> bool {
    match cfg.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0) != 0.0,
        Some(Value::String(s)) => !s.is_empty(),
        _ => false,
    }
}

pub fn get_usize(cfg: &Config, key: &str, default: usize) -> usize {
    cfg.get(key)
        .and_then(Value::as_f64)
        .map(|v| v.max(0.0) as usize)
        .unwrap_or(default)
}

pub fn get_str(cfg: &Config, key: &str) -> String {
    cfg.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}
