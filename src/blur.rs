//! Pede ao KWin desfoque por trás da caixa (_KDE_NET_WM_BLUR_BEHIND_REGION, X11/XWayland).

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, PropMode, Window};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

pub struct Blur {
    conn: RustConnection,
    root: Window,
    blur_atom: u32,
    pid_atom: u32,
    name_atom: u32,
    window: Option<Window>,
}

impl Blur {
    pub fn new() -> Option<Self> {
        let (conn, screen) = x11rb::connect(None).ok()?;
        let root = conn.setup().roots.get(screen)?.root;
        let atom = |name: &[u8]| -> Option<u32> { Some(conn.intern_atom(false, name).ok()?.reply().ok()?.atom) };
        let blur_atom = atom(b"_KDE_NET_WM_BLUR_BEHIND_REGION")?;
        let pid_atom = atom(b"_NET_WM_PID")?;
        let name_atom = atom(b"_NET_WM_NAME")?;
        Some(Self { conn, root, blur_atom, pid_atom, name_atom, window: None })
    }

    /// Procura a janela do Searchlight: deste processo e com o título "Searchlight".
    fn find_window(&self) -> Option<Window> {
        let pid = std::process::id();
        let mut stack = vec![self.root];
        while let Some(w) = stack.pop() {
            if let Ok(Ok(tree)) = self.conn.query_tree(w).map(|c| c.reply()) {
                stack.extend(tree.children);
            }
            let Ok(Ok(p)) = self
                .conn
                .get_property(false, w, self.pid_atom, AtomEnum::CARDINAL, 0, 1)
                .map(|c| c.reply())
            else {
                continue;
            };
            if p.value32().and_then(|mut v| v.next()) != Some(pid) {
                continue;
            }
            let Ok(Ok(n)) = self
                .conn
                .get_property(false, w, self.name_atom, AtomEnum::ANY, 0, 64)
                .map(|c| c.reply())
            else {
                continue;
            };
            if n.value == b"Searchlight" {
                return Some(w);
            }
        }
        None
    }

    fn window(&mut self) -> Option<Window> {
        if self.window.is_none() {
            self.window = self.find_window();
        }
        self.window
    }

    pub fn clear(&mut self) {
        if let Some(w) = self.window() {
            let _ = self.conn.delete_property(w, self.blur_atom);
            let _ = self.conn.flush();
        }
    }

    /// Região com cantos arredondados, aproximada por retângulos de 1 px.
    pub fn apply(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32) {
        let Some(win) = self.window() else { return };
        let r = r.clamp(0, w.min(h) / 2);
        let mut rects: Vec<u32> = Vec::new();
        let mut push = |a: i32, b: i32, c: i32, d: i32| rects.extend([a as u32, b as u32, c.max(0) as u32, d.max(0) as u32]);
        for row in 0..r {
            let dy = r as f64 - row as f64 - 0.5;
            let inset = (r as f64 - ((r * r) as f64 - dy * dy).max(0.0).sqrt()).round() as i32;
            push(x + inset, y + row, w - 2 * inset, 1);
            push(x + inset, y + h - 1 - row, w - 2 * inset, 1);
        }
        push(x, y + r, w, h - 2 * r);
        let ok = self
            .conn
            .change_property32(PropMode::REPLACE, win, self.blur_atom, AtomEnum::CARDINAL, &rects)
            .ok()
            .and_then(|c| c.check().ok())
            .is_some();
        if !ok {
            self.window = None; // a janela mudou: procurar outra vez da próxima vez
        }
        let _ = self.conn.flush();
    }
}
