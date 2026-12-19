//! Propriedades X11 da janela do Searchlight (via XWayland):
//! - desfoque do KWin por trás da caixa (_KDE_NET_WM_BLUR_BEHIND_REGION);
//! - ficar fora da barra de tarefas, do paginador e do Alt+Tab (_NET_WM_STATE), para os painéis
//!   do Plasma não a contarem como uma janela que lhes toca (o painel flutuante "colava").

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{
    AtomEnum, ClientMessageEvent, ConnectionExt, EventMask, MapState, PropMode, Window,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

pub struct X11 {
    conn: RustConnection,
    root: Window,
    blur_atom: u32,
    pid_atom: u32,
    name_atom: u32,
    state_atom: u32,
    moveresize_atom: u32,
    opacity_atom: u32,
    skip_atoms: [u32; 3],
    window: Option<Window>,
}

impl X11 {
    pub fn new() -> Option<Self> {
        let (conn, screen) = x11rb::connect(None).ok()?;
        let root = conn.setup().roots.get(screen)?.root;
        let atom = |name: &[u8]| -> Option<u32> { Some(conn.intern_atom(false, name).ok()?.reply().ok()?.atom) };
        let blur_atom = atom(b"_KDE_NET_WM_BLUR_BEHIND_REGION")?;
        let pid_atom = atom(b"_NET_WM_PID")?;
        let name_atom = atom(b"_NET_WM_NAME")?;
        let state_atom = atom(b"_NET_WM_STATE")?;
        let moveresize_atom = atom(b"_NET_MOVERESIZE_WINDOW")?;
        let opacity_atom = atom(b"_NET_WM_WINDOW_OPACITY")?;
        let skip_atoms = [
            atom(b"_NET_WM_STATE_SKIP_TASKBAR")?,
            atom(b"_NET_WM_STATE_SKIP_PAGER")?,
            atom(b"_KDE_NET_WM_STATE_SKIP_SWITCHER")?,
        ];
        Some(Self { conn, root, blur_atom, pid_atom, name_atom, state_atom, moveresize_atom, opacity_atom, skip_atoms, window: None })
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

    /// Marca a janela para ficar fora da barra de tarefas, do paginador e do Alt+Tab.
    /// Com a janela escondida escreve a propriedade (o KWin lê-a quando a janela volta a
    /// aparecer, e o Qt mantém-na); com a janela visível pede-o ao KWin por mensagem.
    pub fn skip_taskbar(&mut self) {
        let Some(win) = self.window() else { return };
        let current: Vec<u32> = self
            .conn
            .get_property(false, win, self.state_atom, AtomEnum::ATOM, 0, 64)
            .ok()
            .and_then(|c| c.reply().ok())
            .and_then(|r| r.value32().map(|v| v.collect()))
            .unwrap_or_default();
        let missing: Vec<u32> = self.skip_atoms.iter().copied().filter(|a| !current.contains(a)).collect();
        if missing.is_empty() {
            return;
        }
        let mapped = self
            .conn
            .get_window_attributes(win)
            .ok()
            .and_then(|c| c.reply().ok())
            .is_some_and(|a| a.map_state != MapState::UNMAPPED);
        if mapped {
            // _NET_WM_STATE: ação 1 = acrescentar; até duas propriedades por mensagem
            for pair in missing.chunks(2) {
                let ev = ClientMessageEvent::new(
                    32,
                    win,
                    self.state_atom,
                    [1, pair[0], pair.get(1).copied().unwrap_or(0), 1, 0],
                );
                let _ = self.conn.send_event(
                    false,
                    self.root,
                    EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                    ev,
                );
            }
        } else {
            let mut all = current;
            all.extend(missing);
            let _ = self.conn.change_property32(PropMode::REPLACE, win, self.state_atom, AtomEnum::ATOM, &all);
        }
        let _ = self.conn.flush();
    }

    /// Pede ao KWin a geometria indicada (ecrã inteiro), como um paginador: as janelas que se
    /// colocam sozinhas ficam presas à área livre, abaixo do painel de topo.
    pub fn cover(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let Some(win) = self.window() else { return };
        // gravidade estática (10) + x, y, largura e altura definidos (bits 8–11) + origem: paginador (2, bits 12–15)
        let flags: u32 = 10 | (0xF << 8) | (2 << 12);
        let ev = ClientMessageEvent::new(32, win, self.moveresize_atom, [flags, x as u32, y as u32, w as u32, h as u32]);
        let _ = self.conn.send_event(
            false,
            self.root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            ev,
        );
        let _ = self.conn.flush();
    }

    /// A janela está mesmo na geometria indicada? (posição real no ecrã, como o KWin a deixou;
    /// o Qt só sabe a que pediu até receber a resposta)
    pub fn covers(&mut self, x: i32, y: i32, w: i32, h: i32) -> bool {
        let Some(win) = self.window() else { return true };
        let Some(geo) = self.conn.get_geometry(win).ok().and_then(|c| c.reply().ok()) else { return true };
        let Some(pos) = self
            .conn
            .translate_coordinates(win, self.root, 0, 0)
            .ok()
            .and_then(|c| c.reply().ok())
        else {
            return true;
        };
        i32::from(pos.dst_x) == x && i32::from(pos.dst_y) == y && i32::from(geo.width) == w && i32::from(geo.height) == h
    }

    /// Opacidade da janela inteira no KWin (conteúdo e desfoque juntos): 0 enquanto a janela
    /// aparece e é posta no sítio; os efeitos de abrir e fechar animam-na entre 0 e 1.
    pub fn set_opacity(&mut self, opacity: f64) {
        let Some(win) = self.window() else { return };
        let value = (opacity.clamp(0.0, 1.0) * f64::from(u32::MAX)).round() as u32;
        let _ = self.conn.change_property32(PropMode::REPLACE, win, self.opacity_atom, AtomEnum::CARDINAL, &[value]);
        if value == 0 {
            // esperar pelo servidor X: o Qt mostra/esconde a janela por outra ligação, e o KWin
            // tem de saber que ela está invisível antes disso
            let _ = self.conn.sync();
        } else {
            let _ = self.conn.flush();
        }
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
