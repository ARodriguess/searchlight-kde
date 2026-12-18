//! Raio dos cantos do efeito "Rounded Corners" do KWin (kwin4_effect_shapecorners),
//! para a caixa ficar com os mesmos cantos que as janelas.

use std::path::PathBuf;

const EFFECT: &str = "kwin4_effect_shapecorners";
const DEFAULT_SIZE: i32 = 10; // valor por omissão do efeito

fn kwinrc() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    base.join("kwinrc")
}

/// Lê `[Round-Corners] Size` do kwinrc.
fn configured_size() -> i32 {
    let Ok(text) = std::fs::read_to_string(kwinrc()) else { return DEFAULT_SIZE };
    let mut inside = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == "[Round-Corners]";
        } else if inside {
            if let Some(v) = line.strip_prefix("Size=") {
                return v.trim().parse::<f64>().map(|f| f.round() as i32).unwrap_or(DEFAULT_SIZE);
            }
        }
    }
    DEFAULT_SIZE
}

/// Pergunta ao KWin se o efeito está carregado (instalado e ligado).
fn effect_loaded() -> bool {
    zbus::block_on(async {
        let conn = zbus::Connection::session().await.ok()?;
        let reply = conn
            .call_method(
                Some("org.kde.KWin"),
                "/Effects",
                Some("org.kde.kwin.Effects"),
                "isEffectLoaded",
                &(EFFECT,),
            )
            .await
            .ok()?;
        reply.body().deserialize::<bool>().ok()
    })
    .unwrap_or(false)
}

/// Raio do efeito, ou -1 se o efeito não estiver ativo.
pub fn kwin_radius() -> i32 {
    if effect_loaded() { configured_size().max(0) } else { -1 }
}
