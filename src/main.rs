//! Searchlight para KDE Plasma — lançador centrado ao estilo do Search Light do GNOME.
//!
//! Uso:
//!   searchlight            abre/fecha a janela (se já estiver a correr, alterna)
//!   searchlight --daemon   arranca escondido (para o arranque automático)
//!   searchlight --version  mostra a versão
//!   searchlight --quit     fecha o Searchlight que estiver a correr

mod apps;
mod backend;
mod calc;
mod config;
mod corners;
mod i18n;
mod krunner;
mod launch;
mod newapps;
mod x11;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::time::Duration;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let has = |a: &str| args.iter().any(|x| x == a);
    if has("--version") || has("-V") {
        println!("searchlight-kde {VERSION}");
        return;
    }
    let quit = has("--quit");

    // instância única: se já estiver a correr, manda alternar (ou sair) e termina
    if let Ok(mut s) = UnixStream::connect(backend::socket_path()) {
        let _ = s.set_write_timeout(Some(Duration::from_millis(300)));
        let _ = s.write_all(if quit { b"quit" } else { b"toggle" });
        return;
    }
    if quit {
        return; // não estava a correr
    }

    // Em Wayland não é possível posicionar a janela nem pedir desfoque sem bibliotecas
    // do KDE; via XWayland dá para fazer as duas coisas.
    if std::env::var_os("QT_QPA_PLATFORM").is_none() {
        std::env::set_var("QT_QPA_PLATFORM", "xcb");
    }

    QGuiApplication::set_desktop_file_name(&QString::from("searchlight"));
    let mut app = QGuiApplication::new();
    if let Some(mut a) = app.as_mut() {
        a.as_mut().set_application_name(&QString::from("searchlight"));
        a.as_mut().set_application_version(&QString::from(VERSION));
    }

    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/org/searchlight/qml/Searchlight.qml"));
    }

    if let Some(app) = app.as_mut() {
        std::process::exit(app.exec());
    }
}
