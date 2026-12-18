//! Idioma da interface: português ou inglês.
//!
//! Opção `language`: "system" (por omissão) segue o idioma do Plasma, "pt" ou "en" fixam um.
//! O idioma do sistema vem de `[Translations] LANGUAGE` no `plasma-localerc` (muda sem reiniciar
//! a sessão) e, se não houver, das variáveis LANGUAGE, LC_ALL, LC_MESSAGES e LANG.
//! Qualquer idioma que não seja português mostra a interface em inglês.

use std::sync::atomic::{AtomicBool, Ordering};

static EN: AtomicBool = AtomicBool::new(false);

pub fn en() -> bool {
    EN.load(Ordering::Relaxed)
}

/// Código do idioma em uso, para o QML ("pt" ou "en").
pub fn code() -> &'static str {
    if en() { "en" } else { "pt" }
}

/// Escolhe o texto no idioma em uso.
pub fn tr(pt: &'static str, en_text: &'static str) -> &'static str {
    if en() { en_text } else { pt }
}

/// Aplica a opção `language`; devolve true se o idioma mudou.
pub fn apply(setting: &str) -> bool {
    let en = match setting {
        "pt" => false,
        "en" => true,
        _ => !system_language().starts_with("pt"),
    };
    EN.swap(en, Ordering::Relaxed) != en
}

fn first(list: &str) -> Option<String> {
    list.split(':').map(str::trim).find(|s| !s.is_empty()).map(str::to_lowercase)
}

fn plasma_language() -> Option<String> {
    let dir = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(v) if !v.is_empty() => std::path::PathBuf::from(v),
        _ => std::path::PathBuf::from(std::env::var_os("HOME")?).join(".config"),
    };
    let text = std::fs::read_to_string(dir.join("plasma-localerc")).ok()?;
    let mut in_group = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_group = line == "[Translations]";
        } else if in_group {
            if let Some(v) = line.strip_prefix("LANGUAGE=") {
                return first(v);
            }
        }
    }
    None
}

fn system_language() -> String {
    plasma_language()
        .or_else(|| {
            ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"]
                .iter()
                .filter_map(|k| std::env::var(k).ok())
                .find_map(|v| first(&v))
        })
        .unwrap_or_default()
}
