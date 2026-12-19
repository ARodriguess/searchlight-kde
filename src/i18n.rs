//! Idioma da interface.
//!
//! Os textos estão em inglês no código e são a chave das traduções em `i18n/<idioma>.json`
//! (embutidas no executável). Para juntar um idioma: criar o ficheiro e acrescentá-lo a `LANGS`.
//!
//! Opção `language`: "en" fixa o inglês; "system" (por omissão) segue o idioma do Plasma, e é a única
//! forma de ter os outros. Um idioma do sistema sem tradução mostra a interface em inglês.
//! O idioma do sistema vem de `[Translations] LANGUAGE` no `plasma-localerc` (muda sem reiniciar
//! a sessão) e, se não houver, das variáveis LANGUAGE, LC_ALL, LC_MESSAGES e LANG.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

/// Código e traduções de cada idioma; o primeiro é o de recurso (inglês, sem traduções).
const LANGS: [(&str, &str); 5] = [
    ("en", "{}"),
    ("pt", include_str!("../i18n/pt.json")),
    ("fr", include_str!("../i18n/fr.json")),
    ("de", include_str!("../i18n/de.json")),
    ("es", include_str!("../i18n/es.json")),
];

static CURRENT: AtomicUsize = AtomicUsize::new(0);

fn current() -> usize {
    CURRENT.load(Ordering::Relaxed)
}

pub fn en() -> bool {
    current() == 0
}

/// Traduções do idioma em uso, em JSON, para o QML.
pub fn strings() -> &'static str {
    LANGS[current()].1
}

fn tables() -> &'static Vec<HashMap<String, String>> {
    static TABLES: OnceLock<Vec<HashMap<String, String>>> = OnceLock::new();
    TABLES.get_or_init(|| LANGS.iter().map(|(_, json)| serde_json::from_str(json).unwrap_or_default()).collect())
}

/// Traduz um texto (em inglês) para o idioma em uso; sem tradução, fica em inglês.
pub fn tr(text: &'static str) -> &'static str {
    tables()[current()].get(text).map_or(text, String::as_str)
}

/// Palavras que, escritas na pesquisa, mostram as definições (além das portuguesas e inglesas).
pub fn settings_words() -> &'static [&'static str] {
    match LANGS[current()].0 {
        "fr" => &["paramètres", "parametres", "réglages", "reglages", "configurer"],
        "de" => &["einstellungen", "konfigurieren"],
        "es" => &["ajustes", "preferencias", "configuración", "configuracion"],
        _ => &[],
    }
}

fn resolve(setting: &str, system: impl FnOnce() -> String) -> usize {
    let wanted = match setting {
        "en" => setting.to_string(),
        _ => system(),
    };
    // "pt_PT.UTF-8", "de-AT", "es@…" → só o idioma
    let base = wanted.split(['_', '-', '.', '@']).next().unwrap_or("").to_lowercase();
    LANGS.iter().position(|(code, _)| *code == base).unwrap_or(0)
}

/// Aplica a opção `language`; devolve true se o idioma mudou.
pub fn apply(setting: &str) -> bool {
    let lang = resolve(setting, system_language);
    CURRENT.swap(lang, Ordering::Relaxed) != lang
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choose_language() {
        let code = |setting: &str, system: &str| LANGS[resolve(setting, || system.to_string())].0;
        for (system, want) in [
            ("pt_PT", "pt"), ("pt_BR.UTF-8", "pt"), ("fr_CA", "fr"), ("de-AT", "de"), ("es", "es"),
            ("en_US", "en"), ("it_IT", "en"), ("C", "en"), ("", "en"),
        ] {
            assert_eq!(code("system", system), want, "{system}");
        }
        // só o inglês escolhido à mão ganha ao sistema; os outros só vêm do sistema
        assert_eq!(code("pt", "de_DE"), "de");
        assert_eq!(code("pt", "en_US"), "en");
        assert_eq!(code("en", "fr_FR"), "en");
        assert_eq!(code("fr", "en_US"), "en");
    }

    /// Todos os textos do código têm tradução em todos os idiomas, e não há traduções a mais.
    #[test]
    fn translations_complete() {
        let mut used = std::collections::BTreeSet::new();
        for (source, call) in [
            (include_str!("backend.rs"), "tr(\""),
            (include_str!("krunner.rs"), "tr(\""),
            (include_str!("../qml/Searchlight.qml"), "win.t(\""),
        ] {
            for part in source.split(call).skip(1) {
                used.insert(part.split('"').next().unwrap().to_string());
            }
        }
        assert!(used.len() > 30);
        for (code, json) in &LANGS[1..] {
            let table: HashMap<String, String> = serde_json::from_str(json).expect(code);
            let keys: std::collections::BTreeSet<String> = table.keys().cloned().collect();
            assert_eq!(used, keys, "{code}");
            for (k, v) in &table {
                assert!(!v.is_empty() && k.contains("{}") == v.contains("{}"), "{code}: {k}");
            }
        }
    }
}
