//! Lançar aplicações, ficheiros e comandos, desligados do Searchlight.

use crate::apps::App;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub fn which(cmd: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(cmd))
        .find(|p| p.is_file())
}

pub fn detach<S: AsRef<str>>(argv: &[S]) {
    let Some((prog, args)) = argv.split_first() else { return };
    let mut cmd = Command::new(prog.as_ref());
    cmd.args(args.iter().map(AsRef::as_ref))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    // o Searchlight corre via XWayland; as apps lançadas devem voltar a usar Wayland
    if std::env::var("QT_QPA_PLATFORM").as_deref() == Ok("xcb") && std::env::var_os("WAYLAND_DISPLAY").is_some() {
        cmd.env_remove("QT_QPA_PLATFORM");
    }
    match cmd.spawn() {
        // esperar numa thread à parte, para não deixar processos zombie
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
        Err(e) => eprintln!("searchlight: falhou {:?}: {e}", argv.iter().map(AsRef::as_ref).collect::<Vec<_>>()),
    }
}

pub fn launch_app(app: &App) {
    let path = app.path.to_string_lossy().to_string();
    let stem = app.id.strip_suffix(".desktop").unwrap_or(&app.id).to_string();
    // preferir o lançador do KDE (trata de Terminal=true, ativação, etc.)
    let tools: [Vec<String>; 4] = [
        vec!["kioclient".into(), "exec".into(), path.clone()],
        vec!["kioclient5".into(), "exec".into(), path.clone()],
        vec!["gtk-launch".into(), stem],
        vec!["gio".into(), "launch".into(), path],
    ];
    for t in &tools {
        if which(&t[0]).is_some() {
            detach(t);
            return;
        }
    }
    let mut exec = app.exec.clone();
    for code in ["%f", "%F", "%u", "%U", "%d", "%D", "%n", "%N", "%i", "%c", "%k", "%v", "%m"] {
        exec = exec.replace(code, "");
    }
    detach(&shell_split(exec.trim()));
}

/// Divide uma linha como a shell (aspas simples e duplas, barra invertida).
fn shell_split(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut has = false;
    let mut quote: Option<char> = None;
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some('"'), '\\') => {
                if let Some(n) = chars.next() {
                    cur.push(n);
                }
            }
            (Some(_), c) => cur.push(c),
            (None, '\'' | '"') => {
                quote = Some(c);
                has = true;
            }
            (None, '\\') => {
                if let Some(n) = chars.next() {
                    cur.push(n);
                    has = true;
                }
            }
            (None, c) if c.is_whitespace() => {
                if has || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                    has = false;
                }
            }
            (None, c) => cur.push(c),
        }
    }
    if has || !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Como o `urllib.parse.quote` do Python (mantém `/`).
pub fn url_quote(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"_.-~/".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn split() {
        assert_eq!(super::shell_split(r#"env A=1 "my app" --x='a b'"#), vec!["env", "A=1", "my app", "--x=a b"]);
    }
    #[test]
    fn quote() {
        assert_eq!(super::url_quote("olá mundo/x"), "ol%C3%A1%20mundo/x");
    }
}
