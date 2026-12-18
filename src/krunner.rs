//! Substituir o KRunner: o Searchlight fica com o nome D-Bus org.kde.krunner.
//!
//! O Plasma chama `query(texto)` em /App quando se escreve no ambiente de trabalho; o Plasma 6.8
//! usa `org.freedesktop.Application.ActivateAction("Query", [texto])` em /org/kde/krunner.

use crate::backend::qobject::Backend;
use cxx_qt::CxxQtThread;
use cxx_qt_lib::QString;
use std::collections::HashMap;
use zbus::fdo::{RequestNameFlags, RequestNameReply};
use zbus::{OwnedVariant as OwnedValue, Variant as Value};

use crate::i18n::tr;

pub fn active() -> &'static str {
    tr("Ativo: escrever no ambiente de trabalho abre o Searchlight", "On: typing on the desktop opens Searchlight")
}

pub fn off() -> &'static str {
    tr("Desligado", "Off")
}

fn taken() -> &'static str {
    tr(
        "O KRunner está a correr: desativa-o (ver README) e volta a ligar",
        "KRunner is running: disable it (see the README) and turn this on again",
    )
}

fn open(t: &CxxQtThread<Backend>, term: String) {
    let _ = t.queue(move |b| b.open_requested(QString::from(&term)));
}

fn toggle(t: &CxxQtThread<Backend>) {
    let _ = t.queue(|b| b.toggle_requested());
}

fn open_clipboard(t: &CxxQtThread<Backend>) {
    let _ = t.queue(|b| b.open_clipboard_requested());
}

struct KRunnerApp {
    t: CxxQtThread<Backend>,
}

#[zbus::interface(name = "org.kde.krunner.App")]
impl KRunnerApp {
    #[zbus(name = "query")]
    fn query(&self, term: String) {
        open(&self.t, term);
    }

    #[zbus(name = "display")]
    fn display(&self) {
        open(&self.t, String::new());
    }

    #[zbus(name = "toggleDisplay")]
    fn toggle_display(&self) {
        toggle(&self.t);
    }

    #[zbus(name = "displayWithClipboardContents")]
    fn display_with_clipboard_contents(&self) {
        open_clipboard(&self.t);
    }

    #[zbus(name = "querySingleRunner")]
    fn query_single_runner(&self, _runner: String, term: String) {
        open(&self.t, term);
    }
}

struct FdoApp {
    t: CxxQtThread<Backend>,
}

fn as_string(v: &Value) -> Option<String> {
    match v {
        Value::Str(s) => Some(s.to_string()),
        Value::Variant(inner) => as_string(inner),
        _ => None,
    }
}

#[zbus::interface(name = "org.freedesktop.Application")]
impl FdoApp {
    fn activate(&self, _platform_data: HashMap<String, OwnedValue>) {
        open(&self.t, String::new());
    }

    fn open(&self, _uris: Vec<String>, _platform_data: HashMap<String, OwnedValue>) {
        open(&self.t, String::new());
    }

    fn activate_action(&self, action: String, params: Vec<OwnedValue>, _platform_data: HashMap<String, OwnedValue>) {
        let term = params.first().and_then(|v| as_string(v)).unwrap_or_default();
        match action.to_lowercase().as_str() {
            "query" | "runcommand" => open(&self.t, term),
            "runclipboard" | "displaywithclipboardcontents" => open_clipboard(&self.t),
            _ => open(&self.t, String::new()),
        }
    }
}

/// Liga a substituição. A ligação devolvida mantém o nome; largá-la devolve-o.
pub fn enable(t: CxxQtThread<Backend>) -> Result<zbus::Connection, String> {
    zbus::block_on(async move {
        let conn = zbus::connection::Builder::session()
            .serve_at("/App", KRunnerApp { t: t.clone() })
            .serve_at("/org/kde/krunner", FdoApp { t })
            .build()
            .await
            .map_err(|e| format!("{}: {e}", tr("Sem ligação ao D-Bus", "No D-Bus connection")))?;
        match conn.request_name_with_flags("org.kde.krunner", RequestNameFlags::DO_NOT_QUEUE).await {
            Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner) => Ok(conn),
            _ => {
                eprintln!("searchlight: não foi possível ficar com org.kde.krunner (o KRunner está a correr?)");
                Err(taken().to_string())
            }
        }
    })
}
