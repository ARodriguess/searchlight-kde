//! O objeto `Backend` que a interface QML usa: pesquisa, ativar resultados, definições,
//! instância única, substituição do KRunner e desfoque.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, results)]
        #[qproperty(QString, options)]
        #[qproperty(QString, status)]
        #[qproperty(QString, version)]
        #[qproperty(i32, kwin_radius, cxx_name = "kwinRadius")]
        #[qproperty(QString, lang)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn start(self: Pin<&mut Backend>);

        #[qinvokable]
        fn search(self: Pin<&mut Backend>, text: &QString);

        #[qinvokable]
        fn activate(self: Pin<&mut Backend>, index: i32);

        #[qinvokable]
        #[cxx_name = "setConfig"]
        fn set_config(self: Pin<&mut Backend>, key: &QString, json: &QString);

        #[qinvokable]
        fn closed(self: Pin<&mut Backend>);

        #[qinvokable]
        #[cxx_name = "refreshCorners"]
        fn refresh_corners(self: Pin<&mut Backend>);

        #[qinvokable]
        #[cxx_name = "refreshLanguage"]
        fn refresh_language(self: Pin<&mut Backend>);

        #[qinvokable]
        #[cxx_name = "prepareWindow"]
        fn prepare_window(self: Pin<&mut Backend>);

        #[qinvokable]
        #[cxx_name = "coverScreen"]
        fn cover_screen(self: Pin<&mut Backend>, x: i32, y: i32, w: i32, h: i32);

        #[qinvokable]
        #[cxx_name = "setWindowOpacity"]
        fn set_window_opacity(self: Pin<&mut Backend>, opacity: f64);

        #[qinvokable]
        #[cxx_name = "windowCovers"]
        fn window_covers(self: Pin<&mut Backend>, x: i32, y: i32, w: i32, h: i32) -> bool;

        #[qinvokable]
        #[cxx_name = "updateBlur"]
        fn update_blur(self: Pin<&mut Backend>, x: i32, y: i32, w: i32, h: i32, r: i32, on: bool);

        #[qsignal]
        #[cxx_name = "hideRequested"]
        fn hide_requested(self: Pin<&mut Backend>);

        #[qsignal]
        #[cxx_name = "settingsRequested"]
        fn settings_requested(self: Pin<&mut Backend>);

        #[qsignal]
        #[cxx_name = "toggleRequested"]
        fn toggle_requested(self: Pin<&mut Backend>);

        #[qsignal]
        #[cxx_name = "openRequested"]
        fn open_requested(self: Pin<&mut Backend>, text: QString);

        #[qsignal]
        #[cxx_name = "openClipboardRequested"]
        fn open_clipboard_requested(self: Pin<&mut Backend>);

        #[qsignal]
        #[cxx_name = "copyRequested"]
        fn copy_requested(self: Pin<&mut Backend>, text: QString);

        #[qsignal]
        #[cxx_name = "quitRequested"]
        fn quit_requested(self: Pin<&mut Backend>);
    }

    impl cxx_qt::Threading for Backend {}
}

use crate::apps::{self, App};
use crate::x11::X11;
use crate::config::{self, Config};
use crate::newapps::NewApps;
use crate::i18n::{self, tr};
use crate::{calc, corners, krunner, launch};
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use serde::Serialize;
use std::collections::HashMap;
use std::io::Read;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

const GEAR_ICON: (&str, &str) = ("configure", "preferences-system");

#[derive(Clone, Serialize)]
pub struct Item {
    kind: &'static str,
    group: &'static str,
    title: String,
    subtitle: String,
    icon: String,
    fallback: String,
    #[serde(skip)]
    data: String,
}

/// Nome de ícone para o Kirigami.Icon: caminhos absolutos passam a URL, extensões saem.
fn icon_source(name: &str) -> String {
    if name.starts_with('/') {
        return format!("file://{name}");
    }
    for ext in [".png", ".svg", ".svgz", ".xpm"] {
        if let Some(s) = name.strip_suffix(ext) {
            return s.to_string();
        }
    }
    name.to_string()
}

fn item(kind: &'static str, title: &str, subtitle: &str, icon: &str, fallback: &str, data: &str) -> Item {
    let group = match kind {
        "settings" => "Searchlight",
        "calc" => tr("Calculadora", "Calculator"),
        "command" => tr("Comando", "Command"),
        "app" => tr("Aplicações", "Applications"),
        "file" => tr("Ficheiros", "Files"),
        "web" => tr("Pesquisa na web", "Web search"),
        _ => "",
    };
    Item {
        kind,
        group,
        title: title.into(),
        subtitle: subtitle.into(),
        icon: icon_source(icon),
        fallback: fallback.into(),
        data: data.into(),
    }
}

pub fn socket_path() -> PathBuf {
    use std::os::unix::fs::MetadataExt;
    // o mesmo caminho que o QLocalServer da versão em Python usava,
    // para que `searchlight --quit` também feche uma versão antiga
    let uid = std::fs::metadata("/proc/self").map(|m| m.uid()).unwrap_or(0);
    let tmp = std::env::var("TMPDIR").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/tmp".into());
    Path::new(&tmp).join(format!("searchlight-kde-{uid}"))
}

pub struct BackendRust {
    results: QString,
    options: QString,
    status: QString,
    version: QString,
    kwin_radius: i32,
    lang: QString,
    cfg: Config,
    items: Vec<Item>,
    apps: Arc<Vec<App>>,
    new_apps: NewApps,
    shown_new: bool,
    query: String,
    watcher: Option<notify::RecommendedWatcher>,
    usage: HashMap<String, i64>,
    baloo: Option<PathBuf>,
    search_gen: Arc<AtomicU64>,
    save_gen: Arc<AtomicU64>,
    krunner: Option<zbus::Connection>,
    x11: Option<X11>,
    started: bool,
}

impl Default for BackendRust {
    fn default() -> Self {
        let cfg = config::load();
        i18n::apply(&config::get_str(&cfg, "language"));
        let usage = std::fs::read_to_string(config::usage_file())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let apps = apps::load_apps();
        let new_apps = NewApps::load(&apps);
        Self {
            results: QString::from("[]"),
            options: QString::from(&serde_json::to_string(&cfg).unwrap_or_default()),
            status: QString::from(krunner::off()),
            version: QString::from(crate::VERSION),
            kwin_radius: -1,
            lang: QString::from(i18n::code()),
            cfg,
            items: Vec::new(),
            apps: Arc::new(apps),
            new_apps,
            shown_new: false,
            query: String::new(),
            watcher: None,
            usage,
            baloo: launch::which("baloosearch6").or_else(|| launch::which("baloosearch")),
            search_gen: Arc::new(AtomicU64::new(0)),
            save_gen: Arc::new(AtomicU64::new(0)),
            krunner: None,
            x11: None,
            started: false,
        }
    }
}

fn mime_icon(path: &Path) -> (String, String) {
    if path.is_dir() {
        return ("folder".into(), "folder".into());
    }
    match mime_guess::from_path(path).first() {
        Some(m) => {
            let top = m.type_().as_str();
            let fallback = match top {
                "text" | "image" | "audio" | "video" => format!("{top}-x-generic"),
                _ => "unknown".into(),
            };
            (m.essence_str().replace('/', "-"), fallback)
        }
        None => ("unknown".into(), "unknown".into()),
    }
}

/// Corre o baloosearch com um limite de tempo e devolve os ficheiros encontrados.
fn search_files(baloo: &Path, query: &str) -> Vec<Item> {
    let Ok(mut child) = Command::new(baloo)
        .args(["-l", "5", query])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return Vec::new();
    };
    let deadline = Instant::now() + Duration::from_millis(600);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Vec::new();
            }
        }
    }
    let mut out = String::new();
    if let Some(mut so) = child.stdout.take() {
        let _ = so.read_to_string(&mut out);
    }
    let home = std::env::var("HOME").unwrap_or_default();
    out.lines()
        .map(str::trim)
        .filter(|p| p.starts_with('/') && Path::new(p).exists())
        .map(|p| {
            let path = Path::new(p);
            let (icon, fallback) = mime_icon(path);
            let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let dir = path.parent().map(|d| d.to_string_lossy().to_string()).unwrap_or_default();
            let shown = match dir.strip_prefix(&home) {
                Some(rest) if !home.is_empty() => format!("~{rest}"),
                _ => dir,
            };
            item("file", &name, &shown, &icon, &fallback, p)
        })
        .collect()
}

impl qobject::Backend {
    fn set_items(mut self: Pin<&mut Self>, items: Vec<Item>) {
        let json = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
        self.as_mut().rust_mut().items = items;
        self.set_results(QString::from(&json));
    }

    pub fn start(mut self: Pin<&mut Self>) {
        if self.rust().started {
            return;
        }
        self.as_mut().rust_mut().started = true;

        // instância única: outras execuções mandam "toggle" ou "quit" por este socket
        let path = socket_path();
        let _ = std::fs::remove_file(&path);
        match UnixListener::bind(&path) {
            Ok(listener) => {
                let t = self.qt_thread();
                std::thread::spawn(move || {
                    for conn in listener.incoming().flatten() {
                        let mut conn = conn;
                        let _ = conn.set_read_timeout(Some(Duration::from_millis(300)));
                        let mut buf = [0u8; 32];
                        let n = conn.read(&mut buf).unwrap_or(0);
                        let res = match buf[..n].trim_ascii() {
                            b"toggle" => t.queue(|b| b.toggle_requested()),
                            b"quit" => t.queue(|b| b.quit_requested()),
                            _ => Ok(()),
                        };
                        if res.is_err() {
                            break;
                        }
                    }
                });
            }
            Err(e) => eprintln!("searchlight: não foi possível abrir {}: {e}", path.display()),
        }

        // apps instaladas ou removidas: vigiar as pastas e reler a lista logo a seguir
        self.as_mut().watch_app_dirs();
        // recurso: reler de 5 em 5 minutos (p. ex. uma pasta de apps criada depois do arranque)
        let t = self.qt_thread();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_secs(300));
            let apps = apps::load_apps();
            if t.queue(move |b| b.set_apps(apps)).is_err() {
                break;
            }
        });

        if std::env::var("QT_QPA_PLATFORM").as_deref() == Ok("xcb") {
            self.as_mut().rust_mut().x11 = X11::new();
        }
        self.sync_krunner();
    }

    fn watch_app_dirs(mut self: Pin<&mut Self>) {
        let (tx, rx) = mpsc::channel::<notify::Result<notify::Event>>();
        use notify::{Config as WatchConfig, EventKindMask, Watcher};
        // só criar, apagar, renomear e escrever: os avisos de leitura não interessam e
        // criavam um ciclo (reler os .desktop gerava avisos que voltavam a reler a lista)
        let kinds = EventKindMask::CREATE
            | EventKindMask::REMOVE
            | EventKindMask::MODIFY_NAME
            | EventKindMask::MODIFY_DATA
            | EventKindMask::ACCESS_CLOSE;
        let mut watcher = match notify::RecommendedWatcher::new(tx, WatchConfig::default().with_event_kinds(kinds)) {
            Ok(w) => w,
            Err(e) => {
                eprintln!("searchlight: não foi possível vigiar as pastas de apps: {e}");
                return;
            }
        };
        for dir in apps::app_dirs().into_iter().filter(|d| d.is_dir()) {
            let _ = watcher.watch(&dir, notify::RecursiveMode::Recursive);
        }
        self.as_mut().rust_mut().watcher = Some(watcher);

        let t = self.qt_thread();
        std::thread::spawn(move || {
            // cada evento abre uma janela de espera; só se relê quando a instalação
            // acalma (o pacman e o flatpak mexem em muitos ficheiros seguidos)
            // interessa só o que mexe em .desktop (ou em pastas: apps em subpastas)
            let relevant = |r: &notify::Result<notify::Event>| match r {
                Ok(ev) => {
                    !matches!(ev.kind, notify::EventKind::Access(notify::event::AccessKind::Open(_))
                        | notify::EventKind::Access(notify::event::AccessKind::Close(notify::event::AccessMode::Read))
                        | notify::EventKind::Modify(notify::event::ModifyKind::Metadata(_)))
                        && ev.paths.iter().any(|p| p.extension().map_or(true, |x| x == "desktop"))
                }
                Err(_) => false,
            };
            loop {
                match rx.recv() {
                    Ok(ev) if relevant(&ev) => {}
                    Ok(_) => continue,
                    Err(_) => break,
                }
                while rx.recv_timeout(Duration::from_millis(800)).is_ok() {}
                let apps = apps::load_apps();
                if t.queue(move |b| b.set_apps(apps)).is_err() {
                    break;
                }
            }
        });
    }

    fn set_apps(mut self: Pin<&mut Self>, apps: Vec<App>) {
        let same = {
            let old = &self.rust().apps;
            old.len() == apps.len()
                && old.iter().zip(&apps).all(|(a, b)| a.id == b.id && a.name == b.name && a.icon == b.icon && a.subtitle == b.subtitle)
        };
        if same {
            return; // nada mudou: não mexer nos resultados à vista
        }
        {
            let mut me = self.as_mut().rust_mut();
            me.new_apps.update(&apps);
            me.apps = Arc::new(apps);
        }
        // atualizar os resultados que estiverem à vista
        let q = QString::from(&self.rust().query);
        self.search(&q);
    }

    /// A janela fechou: as sugestões de apps novas já foram vistas.
    pub fn closed(mut self: Pin<&mut Self>) {
        if self.rust().shown_new {
            let mut me = self.as_mut().rust_mut();
            me.shown_new = false;
            me.new_apps.clear_pending();
        }
    }

    fn sync_krunner(mut self: Pin<&mut Self>) {
        let want = config::get_bool(&self.rust().cfg, "replace_krunner");
        let has = self.rust().krunner.is_some();
        let status = if want && !has {
            match krunner::enable(self.qt_thread()) {
                Ok(conn) => {
                    self.as_mut().rust_mut().krunner = Some(conn);
                    krunner::active().to_string()
                }
                Err(msg) => msg,
            }
        } else if !want {
            self.as_mut().rust_mut().krunner = None; // larga o nome org.kde.krunner
            krunner::off().to_string()
        } else {
            krunner::active().to_string()
        };
        self.set_status(QString::from(&status));
    }

    pub fn search(mut self: Pin<&mut Self>, text: &QString) {
        let text = text.to_string();
        self.as_mut().rust_mut().query = text.clone();
        let gen = self.rust().search_gen.fetch_add(1, Ordering::SeqCst) + 1;
        let trimmed = text.trim().to_string();
        let q = trimmed.to_lowercase();
        let mut res = Vec::new();
        if q.is_empty() {
            // caixa vazia: sugerir as apps instaladas desde a última vez
            if config::get_bool(&self.rust().cfg, "suggest_new_apps") && !self.rust().new_apps.pending().is_empty() {
                let max = config::get_usize(&self.rust().cfg, "max_results", 8);
                let me = self.rust();
                for id in me.new_apps.pending().iter().take(max) {
                    if let Some(a) = me.apps.iter().find(|a| &a.id == id) {
                        let sub = if a.subtitle.is_empty() {
                            tr("Nova aplicação", "New application").to_string()
                        } else {
                            format!("{} · {}", tr("Nova aplicação", "New application"), a.subtitle)
                        };
                        let mut it = item("app", &a.name, &sub, &a.icon, "application-x-executable", &a.id);
                        it.group = tr("Aplicações novas", "New applications");
                        res.push(it);
                    }
                }
                let shown = !res.is_empty();
                self.as_mut().rust_mut().shown_new = shown;
            }
            self.set_items(res);
            return;
        }
        if let Some(cmd) = text.trim_start().strip_prefix('>') {
            let cmd = cmd.trim();
            if !cmd.is_empty() {
                res.push(item("command", cmd, tr("Correr comando", "Run command"), "utilities-terminal", "system-run", cmd));
            }
            self.set_items(res);
            return;
        }
        if q.chars().count() >= 3
            && ["searchlight", "definições", "definicoes", "configurar", "settings", "preferences", "configure"]
                .iter()
                .any(|w| w.starts_with(&q))
        {
            res.push(item(
                "settings",
                tr("Definições do Searchlight", "Searchlight settings"),
                tr("Opacidade, escurecer o fundo, tamanho…", "Opacity, background dimming, size…"),
                GEAR_ICON.0,
                GEAR_ICON.1,
                "",
            ));
        }
        if let Some(v) = calc::calculate(&q) {
            // a calculadora escreve com vírgula decimal; em inglês usa-se o ponto
            let v = if i18n::en() { v.replace(',', ".") } else { v };
            let sub = format!("{trimmed} =  · {}", tr("Enter para copiar", "Enter to copy"));
            res.push(item("calc", &v, &sub, "accessories-calculator", "applications-education-mathematics", &v));
        }

        let max = config::get_usize(&self.rust().cfg, "max_results", 8);
        {
            let me = self.rust();
            let mut scored: Vec<(i64, &App)> = me
                .apps
                .iter()
                .filter_map(|a| {
                    let s = apps::score(a, &q) as i64;
                    (s > 0).then(|| (s + me.usage.get(&a.id).copied().unwrap_or(0).min(20), a))
                })
                .collect();
            scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.to_lowercase().cmp(&b.1.name.to_lowercase())));
            for (_, a) in scored.into_iter().take(max) {
                res.push(item("app", &a.name, &a.subtitle, &a.icon, "application-x-executable", &a.id));
            }
        }
        if !config::get_str(&self.rust().cfg, "web_search").is_empty() {
            res.push(item(
                "web",
                &if i18n::en() {
                    format!("Search the web for “{trimmed}”")
                } else {
                    format!("Pesquisar «{trimmed}» na web")
                },
                tr("Navegador", "Browser"),
                "internet-web-browser",
                "applications-internet",
                &trimmed,
            ));
        }
        self.as_mut().set_items(res);

        // ficheiros (Baloo): numa thread, depois de uma pausa curta na escrita
        let baloo = self.rust().baloo.clone();
        if let Some(baloo) = baloo.filter(|_| config::get_bool(&self.rust().cfg, "file_search") && q.chars().count() >= 3) {
            let gen_now = self.rust().search_gen.clone();
            let t = self.qt_thread();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(180));
                if gen_now.load(Ordering::SeqCst) != gen {
                    return; // o utilizador entretanto continuou a escrever
                }
                let files = search_files(&baloo, &trimmed);
                if !files.is_empty() {
                    let _ = t.queue(move |b| b.add_files(gen, files));
                }
            });
        }
    }

    fn add_files(self: Pin<&mut Self>, gen: u64, files: Vec<Item>) {
        if self.rust().search_gen.load(Ordering::SeqCst) != gen {
            return;
        }
        let mut res: Vec<Item> = self.rust().items.iter().filter(|r| r.kind != "file").cloned().collect();
        let idx = if res.last().is_some_and(|r| r.kind == "web") { res.len() - 1 } else { res.len() };
        res.splice(idx..idx, files);
        self.set_items(res);
    }

    pub fn activate(mut self: Pin<&mut Self>, index: i32) {
        let Some(it) = usize::try_from(index).ok().and_then(|i| self.rust().items.get(i).cloned()) else {
            return;
        };
        match it.kind {
            "app" => self.as_mut().launch_app(&it.data),
            "file" => launch::detach(&["xdg-open", &it.data]),
            "web" => {
                let url = config::get_str(&self.rust().cfg, "web_search").replace("{}", &launch::url_quote(&it.data));
                launch::detach(&["xdg-open", &url]);
            }
            "command" => launch::detach(&["sh", "-c", &it.data]),
            "calc" => self.as_mut().copy_requested(QString::from(&it.data)),
            "settings" => {
                self.settings_requested();
                return;
            }
            _ => {}
        }
        self.hide_requested();
    }

    fn launch_app(mut self: Pin<&mut Self>, id: &str) {
        let Some(app) = self.rust().apps.iter().find(|a| a.id == id).cloned() else { return };
        let mut me = self.as_mut().rust_mut();
        *me.usage.entry(id.to_string()).or_insert(0) += 1;
        let json = serde_json::to_string(&me.usage).unwrap_or_default();
        let _ = std::fs::create_dir_all(config::data_dir()).and_then(|_| std::fs::write(config::usage_file(), json));
        launch::launch_app(&app);
    }

    pub fn set_config(mut self: Pin<&mut Self>, key: &QString, json: &QString) {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&json.to_string()) else { return };
        let key = key.to_string();
        if self.rust().cfg.get(&key) == Some(&value) {
            return;
        }
        self.as_mut().rust_mut().cfg.insert(key.clone(), value);
        let snapshot = self.rust().cfg.clone();
        let text = serde_json::to_string(&snapshot).unwrap_or_default();
        self.as_mut().set_options(QString::from(&text));

        // gravar só quando se parar de mexer (os sliders mandam muitos valores)
        let save_gen = self.rust().save_gen.clone();
        let gen = save_gen.fetch_add(1, Ordering::SeqCst) + 1;
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            if save_gen.load(Ordering::SeqCst) == gen {
                config::save(&snapshot);
            }
        });

        if key == "replace_krunner" {
            self.sync_krunner();
        } else if key == "language" {
            self.update_language();
        }
    }

    /// Com a opção "system", volta a ver o idioma do Plasma (chamado sempre que o Searchlight abre).
    pub fn refresh_language(self: Pin<&mut Self>) {
        let setting = config::get_str(&self.rust().cfg, "language");
        if setting != "pt" && setting != "en" {
            self.update_language();
        }
    }

    /// Aplica a opção `language` e, se o idioma mudou, refaz os textos que vêm do Rust.
    fn update_language(mut self: Pin<&mut Self>) {
        if !i18n::apply(&config::get_str(&self.rust().cfg, "language")) {
            return;
        }
        self.as_mut().set_lang(QString::from(i18n::code()));
        let status = if self.rust().krunner.is_some() {
            krunner::active()
        } else if config::get_bool(&self.rust().cfg, "replace_krunner") {
            // falhou ao ligar: tentar outra vez dá a mensagem já no idioma novo
            return self.sync_krunner_then_search();
        } else {
            krunner::off()
        };
        self.as_mut().set_status(QString::from(status));
        let query = QString::from(&self.rust().query);
        self.search(&query);
    }

    fn sync_krunner_then_search(mut self: Pin<&mut Self>) {
        self.as_mut().sync_krunner();
        let query = QString::from(&self.rust().query);
        self.search(&query);
    }

    /// Volta a ler o raio do efeito do KWin (numa thread: fala com o KWin por D-Bus).
    pub fn refresh_corners(self: Pin<&mut Self>) {
        let t = self.qt_thread();
        std::thread::spawn(move || {
            let r = corners::kwin_radius();
            let _ = t.queue(move |b| {
                if *b.kwin_radius() != r {
                    b.set_kwin_radius(r);
                }
            });
        });
    }

    /// Fora da barra de tarefas, do paginador e do Alt+Tab (chamado antes de mostrar e no
    /// primeiro fotograma, porque na primeira abertura a janela X ainda não existe antes).
    pub fn prepare_window(mut self: Pin<&mut Self>) {
        if let Some(x) = self.as_mut().rust_mut().x11.as_mut() {
            x.skip_taskbar();
        }
    }

    pub fn cover_screen(mut self: Pin<&mut Self>, x: i32, y: i32, w: i32, h: i32) {
        if let Some(x11) = self.as_mut().rust_mut().x11.as_mut() {
            x11.cover(x, y, w, h);
        }
    }

    pub fn set_window_opacity(mut self: Pin<&mut Self>, opacity: f64) {
        if let Some(x11) = self.as_mut().rust_mut().x11.as_mut() {
            x11.set_opacity(opacity);
        }
    }

    pub fn window_covers(mut self: Pin<&mut Self>, x: i32, y: i32, w: i32, h: i32) -> bool {
        match self.as_mut().rust_mut().x11.as_mut() {
            Some(x11) => x11.covers(x, y, w, h),
            None => true,
        }
    }

    pub fn update_blur(mut self: Pin<&mut Self>, x: i32, y: i32, w: i32, h: i32, r: i32, on: bool) {
        if let Some(x11) = self.as_mut().rust_mut().x11.as_mut() {
            if on {
                x11.apply(x, y, w, h, r);
            } else {
                x11.clear();
            }
        }
    }
}
