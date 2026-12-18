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
    if effect_loaded() {
        exclude_searchlight();
        configured_size().max(0)
    } else {
        -1
    }
}

/// Põe o Searchlight na lista de exclusões do efeito (`[Round-Corners] Exclusions`), uma vez por
/// execução. A janela do Searchlight é normal e ocupa o ecrã inteiro: sem isto, o efeito desenhava
/// cantos arredondados e um contorno à volta do ecrã. Os cantos da caixa são desenhados pelo QML.
fn exclude_searchlight() {
    use std::process::Command;
    use std::sync::atomic::{AtomicBool, Ordering};
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::SeqCst) {
        return;
    }
    let Ok(out) = Command::new("kreadconfig6")
        .args(["--file", "kwinrc", "--group", "Round-Corners", "--key", "Exclusions"])
        .output()
    else {
        return;
    };
    let current = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if current.split(',').any(|e| e.trim().eq_ignore_ascii_case("searchlight")) {
        return;
    }
    let list = if current.is_empty() { "searchlight".to_string() } else { format!("{current},searchlight") };
    let written = Command::new("kwriteconfig6")
        .args(["--file", "kwinrc", "--group", "Round-Corners", "--key", "Exclusions", &list])
        .status()
        .is_ok_and(|s| s.success());
    if !written {
        return;
    }
    eprintln!("searchlight: acrescentado às exclusões do efeito Rounded Corners");
    let _ = zbus::block_on(async {
        let conn = zbus::Connection::session().await.ok()?;
        conn.call_method(Some("org.kde.KWin"), "/Effects", Some("org.kde.kwin.Effects"), "reconfigureEffect", &(EFFECT,))
            .await
            .ok()
    });
}
