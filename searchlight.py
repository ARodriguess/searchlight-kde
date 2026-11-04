#!/usr/bin/env python3
"""
Searchlight para KDE Plasma — lançador centrado ao estilo do Search Light do GNOME.

Uso:
  searchlight            abre/fecha a janela (se já estiver a correr, alterna)
  searchlight --daemon   arranca escondido (para o arranque automático)
  searchlight --version  mostra a versão
  searchlight --quit     fecha o Searchlight que estiver a correr

Pesquisa:
  texto      apps, ficheiros (Baloo) e pesquisa na web
  2*(3+4)    calculadora
  >comando   corre um comando de shell
"""
import ast
import configparser
import ctypes
import ctypes.util
import json
import math
import operator
import os
import re
import shlex
import shutil
import subprocess
import sys
import urllib.parse
from pathlib import Path

# Em Wayland não é possível posicionar a janela nem pedir desfoque sem
# bibliotecas do KDE; via XWayland dá para fazer as duas coisas.
os.environ.setdefault("QT_QPA_PLATFORM", "xcb")

from PySide6.QtCore import (ClassInfo, QObject, Property, QSize, QTimer, QUrl,
                            Signal, Slot)
from PySide6.QtDBus import QDBusConnection
from PySide6.QtGui import QGuiApplication, QIcon, QPixmap, QRegion
from PySide6.QtNetwork import QLocalServer, QLocalSocket
from PySide6.QtQml import QQmlApplicationEngine
from PySide6.QtQuick import QQuickImageProvider

APP_DIR = Path(__file__).resolve().parent
try:
    VERSION = (APP_DIR / "VERSION").read_text().strip()
except OSError:
    VERSION = "?"
GEAR_ICONS = "configure|preferences-system-symbolic|emblem-system-symbolic|preferences-system"
SOCKET_NAME = f"searchlight-kde-{os.getuid()}"
DATA_DIR = Path(os.environ.get("XDG_DATA_HOME", Path.home() / ".local/share")) / "searchlight"
CONFIG_FILE = Path(os.environ.get("XDG_CONFIG_HOME", Path.home() / ".config")) / "searchlight.json"
USAGE_FILE = DATA_DIR / "usage.json"

DEFAULT_CONFIG = {
    "width": 680,               # largura da caixa (px)
    "top": 0.22,                # distância ao topo (fração do ecrã)
    "max_results": 8,
    "max_visible_rows": 9,      # linhas visíveis (define a altura fixa da janela)
    "dark": True,               # tema escuro ou claro
    "opacity": 0.72,            # opacidade da caixa (0–1)
    "dim": 0.35,                # quanto escurece o ecrã por trás (0–0.8)
    "radius": 18,               # raio dos cantos
    "blur": True,               # desfoque do KWin por trás da janela
    "file_search": True,        # usar o Baloo para ficheiros
    "web_search": "https://duckduckgo.com/?q={}",
    "replace_krunner": False,   # responder no lugar do KRunner (escrever no ambiente de trabalho)
}


def load_config():
    cfg = dict(DEFAULT_CONFIG)
    try:
        cfg.update(json.loads(CONFIG_FILE.read_text()))
    except FileNotFoundError:
        CONFIG_FILE.parent.mkdir(parents=True, exist_ok=True)
        CONFIG_FILE.write_text(json.dumps(DEFAULT_CONFIG, indent=2, ensure_ascii=False))
    except Exception as e:
        print("searchlight: config inválida:", e, file=sys.stderr)
    return cfg


def save_config(cfg):
    try:
        CONFIG_FILE.parent.mkdir(parents=True, exist_ok=True)
        CONFIG_FILE.write_text(json.dumps(cfg, indent=2, ensure_ascii=False))
    except Exception as e:
        print("searchlight: não foi possível gravar a config:", e, file=sys.stderr)


# ---------------------------------------------------------------- aplicações

def _locale_keys(key):
    lang = os.environ.get("LC_MESSAGES") or os.environ.get("LANG", "")
    lang = lang.split(".")[0]
    keys = []
    if lang:
        keys.append(f"{key}[{lang}]")
        if "_" in lang:
            keys.append(f"{key}[{lang.split('_')[0]}]")
    keys.append(key)
    return keys


def _get(sec, key):
    for k in _locale_keys(key):
        if k in sec and sec[k].strip():
            return sec[k].strip()
    return ""


def load_apps():
    dirs = [os.environ.get("XDG_DATA_HOME", str(Path.home() / ".local/share"))]
    dirs += os.environ.get("XDG_DATA_DIRS", "/usr/local/share:/usr/share").split(":")
    dirs += [str(Path.home() / ".local/share/flatpak/exports/share"),
             "/var/lib/flatpak/exports/share"]
    desktop = os.environ.get("XDG_CURRENT_DESKTOP", "KDE").split(":")
    apps, seen = [], set()
    for d in dirs:
        base = Path(d) / "applications"
        if not base.is_dir():
            continue
        for f in sorted(base.rglob("*.desktop")):
            app_id = str(f.relative_to(base)).replace("/", "-")
            if app_id in seen:
                continue
            seen.add(app_id)  # o primeiro diretório tem prioridade
            cp = configparser.ConfigParser(interpolation=None, strict=False)
            cp.optionxform = str
            try:
                cp.read(f, encoding="utf-8")
                sec = cp["Desktop Entry"]
            except Exception:
                continue
            if sec.get("Type", "Application") != "Application":
                continue
            if sec.get("NoDisplay", "").lower() == "true" or sec.get("Hidden", "").lower() == "true":
                continue
            only = [x for x in sec.get("OnlyShowIn", "").split(";") if x]
            if only and not set(only) & set(desktop):
                continue
            notin = [x for x in sec.get("NotShowIn", "").split(";") if x]
            if set(notin) & set(desktop):
                continue
            name = _get(sec, "Name")
            if not name:
                continue
            generic = _get(sec, "GenericName")
            comment = _get(sec, "Comment")
            keywords = _get(sec, "Keywords")
            apps.append({
                "id": app_id,
                "path": str(f),
                "name": name,
                "subtitle": generic or comment,
                "icon": sec.get("Icon", "application-x-executable"),
                "exec": sec.get("Exec", ""),
                "terminal": sec.get("Terminal", "").lower() == "true",
                "haystack": " ".join([name, generic, keywords.replace(";", " "),
                                      app_id.removesuffix(".desktop")]).lower(),
            })
    return apps


def score_app(app, q):
    name = app["name"].lower()
    if name == q:
        return 100
    if name.startswith(q):
        return 80
    if any(w.startswith(q) for w in re.split(r"[\s\-_.]+", name)):
        return 65
    if q in name:
        return 50
    words = app["haystack"].split()
    if any(w.startswith(q) for w in words):
        return 40
    if q in app["haystack"]:
        return 25
    # iniciais: "lo" -> "LibreOffice"? "vsc" -> "Visual Studio Code"
    initials = "".join(w[0] for w in re.split(r"[\s\-_.]+", name) if w)
    if len(q) >= 2 and initials.startswith(q):
        return 45
    return 0


# ---------------------------------------------------------------- calculadora

_OPS = {ast.Add: operator.add, ast.Sub: operator.sub, ast.Mult: operator.mul,
        ast.Div: operator.truediv, ast.FloorDiv: operator.floordiv,
        ast.Mod: operator.mod, ast.Pow: operator.pow,
        ast.USub: operator.neg, ast.UAdd: operator.pos}
_FUNCS = {k: getattr(math, k) for k in
          ("sqrt", "sin", "cos", "tan", "log", "log10", "log2", "exp", "floor", "ceil")}
_FUNCS.update(abs=abs, round=round)
_CONSTS = {"pi": math.pi, "e": math.e}


def _eval(node):
    if isinstance(node, ast.Expression):
        return _eval(node.body)
    if isinstance(node, ast.Constant) and isinstance(node.value, (int, float)):
        return node.value
    if isinstance(node, ast.BinOp) and type(node.op) in _OPS:
        a, b = _eval(node.left), _eval(node.right)
        if isinstance(node.op, ast.Pow) and abs(b) > 1000:
            raise ValueError
        return _OPS[type(node.op)](a, b)
    if isinstance(node, ast.UnaryOp) and type(node.op) in _OPS:
        return _OPS[type(node.op)](_eval(node.operand))
    if isinstance(node, ast.Name) and node.id in _CONSTS:
        return _CONSTS[node.id]
    if isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id in _FUNCS:
        return _FUNCS[node.func.id](*[_eval(a) for a in node.args])
    raise ValueError


def calculate(q):
    expr = q.lstrip("=").replace(",", ".").replace("^", "**").replace("×", "*").replace("÷", "/")
    if not re.search(r"\d", expr) or not re.fullmatch(r"[\d\s.+\-*/%()a-z_]+", expr):
        return None
    if not re.search(r"[+\-*/%()]|[a-z]", expr) and not q.startswith("="):
        return None  # só um número: não é uma conta
    try:
        val = _eval(ast.parse(expr, mode="eval"))
    except Exception:
        return None
    if isinstance(val, float):
        if val.is_integer() and abs(val) < 1e15:
            val = int(val)
        else:
            val = float(f"{val:.10g}")
    return str(val).replace(".", ",") if isinstance(val, float) else str(val)


# ---------------------------------------------------------------- ícones

class IconProvider(QQuickImageProvider):
    def __init__(self):
        super().__init__(QQuickImageProvider.ImageType.Pixmap)
        self.cache = {}

    def requestPixmap(self, icon_id, size, requested):
        s = requested.width() if requested.width() > 0 else 64
        key = (icon_id, s)
        if key not in self.cache:
            icon = QIcon()
            # vários nomes separados por "|": usa o primeiro que o tema tiver
            for name in urllib.parse.unquote(icon_id).split("|"):
                if name.startswith("/"):
                    icon = QIcon(name)
                else:
                    icon = QIcon.fromTheme(name)
                    if icon.isNull() and "." in name:
                        icon = QIcon.fromTheme(name.rsplit(".", 1)[0])
                if not icon.isNull():
                    break
            if icon.isNull():
                icon = QIcon.fromTheme("application-x-executable")
            pm = icon.pixmap(QSize(s, s))
            self.cache[key] = pm if not pm.isNull() else QPixmap(s, s)
        return self.cache[key]


# ---------------------------------------------------------------- desfoque (KWin, X11)

class X11Blur:
    """Pede ao KWin desfoque por trás da janela via _KDE_NET_WM_BLUR_BEHIND_REGION."""

    def __init__(self):
        self.ok = False
        lib = ctypes.util.find_library("X11")
        if not lib or QGuiApplication.platformName() != "xcb":
            return
        self.x = ctypes.cdll.LoadLibrary(lib)
        self.x.XOpenDisplay.restype = ctypes.c_void_p
        self.x.XInternAtom.restype = ctypes.c_ulong
        self.x.XInternAtom.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_int]
        self.x.XChangeProperty.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_ulong,
                                           ctypes.c_ulong, ctypes.c_int, ctypes.c_int,
                                           ctypes.c_void_p, ctypes.c_int]
        self.x.XFlush.argtypes = [ctypes.c_void_p]
        self.x.XDeleteProperty.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_ulong]
        self.dpy = self.x.XOpenDisplay(None)
        if not self.dpy:
            return
        self.atom = self.x.XInternAtom(self.dpy, b"_KDE_NET_WM_BLUR_BEHIND_REGION", 0)
        self.cardinal = self.x.XInternAtom(self.dpy, b"CARDINAL", 0)
        self.ok = True

    def clear(self, wid):
        if self.ok:
            self.x.XDeleteProperty(self.dpy, wid, self.atom)
            self.x.XFlush(self.dpy)

    def apply(self, wid, ox, oy, w, h, r):
        if not self.ok:
            return
        # região com cantos arredondados, aproximada por retângulos de 1px
        rects = []
        for y in range(r):
            dy = r - y - 0.5
            inset = int(round(r - math.sqrt(max(r * r - dy * dy, 0))))
            rects += [ox + inset, oy + y, w - 2 * inset, 1,
                      ox + inset, oy + h - 1 - y, w - 2 * inset, 1]
        rects += [ox, oy + r, w, max(h - 2 * r, 0)]
        arr = (ctypes.c_long * len(rects))(*rects)
        # 32 bits por elemento; 0 = PropModeReplace
        self.x.XChangeProperty(self.dpy, wid, self.atom, self.cardinal, 32, 0,
                               arr, len(rects))
        self.x.XFlush(self.dpy)


# ---------------------------------------------------------------- substituir o KRunner

KRUNNER_SERVICE = "org.kde.krunner"
KRUNNER_PATH = "/App"


@ClassInfo({"D-Bus Interface": "org.kde.krunner.App"})
class KRunnerBridge(QObject):
    """Implementa a interface D-Bus do KRunner. O Plasma chama query(texto)
    quando se escreve no ambiente de trabalho; Alt+Espaço e afins chamam display()."""

    def __init__(self, open_fn, toggle_fn):
        super().__init__()
        self._open = open_fn
        self._toggle = toggle_fn

    @Slot(str)
    def query(self, term):
        self._open(term)

    @Slot()
    def display(self):
        self._open("")

    @Slot()
    def toggleDisplay(self):
        self._toggle()

    @Slot()
    def displayWithClipboardContents(self):
        self._open(QGuiApplication.clipboard().text().strip())

    @Slot(str, str)
    def querySingleRunner(self, runner, term):
        self._open(term)


def _plain(v):
    """Desembrulha QDBusVariant / listas vindas do D-Bus."""
    if hasattr(v, "variant"):
        v = v.variant()
    if isinstance(v, (list, tuple)):
        return [_plain(x) for x in v]
    return v


@ClassInfo({"D-Bus Interface": "org.freedesktop.Application"})
class KRunnerAppBridge(QObject):
    """O Plasma 6.8 envia o que se escreve no ambiente de trabalho por
    org.freedesktop.Application.ActivateAction("Query", [texto]) em /org/kde/krunner."""

    def __init__(self, bridge):
        super().__init__()
        self.bridge = bridge

    @Slot("QVariantMap")
    def Activate(self, platform_data):
        self.bridge.display()

    @Slot("QStringList", "QVariantMap")
    def Open(self, uris, platform_data):
        self.bridge.display()

    @Slot(str, "QVariantList", "QVariantMap")
    def ActivateAction(self, action, params, platform_data):
        args = _plain(params) or []
        term = str(args[0]) if args else ""
        if action.lower() in ("query", "runcommand"):
            self.bridge.query(term)
        elif action.lower() in ("runclipboard", "displaywithclipboardcontents"):
            self.bridge.displayWithClipboardContents()
        else:
            self.bridge.display()


KRUNNER_APP_PATH = "/org/kde/krunner"


class KRunnerReplacement:
    def __init__(self, bridge):
        self.bridge = bridge
        self.app_bridge = KRunnerAppBridge(bridge)
        self.active = False
        self.status = "Desligado"

    def enable(self):
        if self.active:
            return
        bus = QDBusConnection.sessionBus()
        if not bus.isConnected():
            self.status = "Sem ligação ao D-Bus"
            return
        bus.registerObject(KRUNNER_PATH, self.bridge,
                           QDBusConnection.RegisterOption.ExportAllSlots)
        bus.registerObject(KRUNNER_APP_PATH, self.app_bridge,
                           QDBusConnection.RegisterOption.ExportAllSlots)
        if bus.registerService(KRUNNER_SERVICE):
            self.active = True
            self.status = "Ativo: escrever no ambiente de trabalho abre o Searchlight"
        else:
            bus.unregisterObject(KRUNNER_PATH)
            bus.unregisterObject(KRUNNER_APP_PATH)
            self.status = "O KRunner está a correr: desativa-o (ver README) e volta a ligar"
            print("searchlight: não foi possível ficar com org.kde.krunner "
                  "(o KRunner está a correr?)", file=sys.stderr)

    def disable(self):
        if not self.active:
            self.status = "Desligado"
            return
        bus = QDBusConnection.sessionBus()
        bus.unregisterService(KRUNNER_SERVICE)
        bus.unregisterObject(KRUNNER_PATH)
        bus.unregisterObject(KRUNNER_APP_PATH)
        self.active = False
        self.status = "Desligado"


# ---------------------------------------------------------------- backend

class Backend(QObject):
    resultsChanged = Signal()
    showRequested = Signal()
    hideRequested = Signal()
    settingsRequested = Signal()
    configChanged = Signal()
    krunnerStatusChanged = Signal()

    def __init__(self, cfg):
        super().__init__()
        self.cfg = cfg
        self._results = []
        self._query = ""
        self.apps = load_apps()
        try:
            self.usage = json.loads(USAGE_FILE.read_text())
        except Exception:
            self.usage = {}
        self.baloo = shutil.which("baloosearch6") or shutil.which("baloosearch")
        self.file_timer = QTimer(singleShot=True, interval=180)
        self.file_timer.timeout.connect(self._search_files)
        # recarregar a lista de apps de 5 em 5 minutos (apps instaladas entretanto)
        self.reload_timer = QTimer(interval=300_000)
        self.reload_timer.timeout.connect(lambda: setattr(self, "apps", load_apps()))
        self.reload_timer.start()
        self.krunner_status = "Desligado"
        self.save_timer = QTimer(singleShot=True, interval=400)
        self.save_timer.timeout.connect(lambda: save_config(self.cfg))

    # -- propriedades para o QML
    def _get_results(self):
        return self._results

    results = Property("QVariantList", _get_results, notify=resultsChanged)

    def _get_config(self):
        return self.cfg

    config = Property("QVariantMap", _get_config, notify=configChanged)

    @Property(str, constant=True)
    def version(self):
        return VERSION

    def _get_krunner_status(self):
        return self.krunner_status

    krunnerStatus = Property(str, _get_krunner_status, notify=krunnerStatusChanged)

    @Slot(str, "QVariant")
    def setConfig(self, key, value):
        if self.cfg.get(key) == value:
            return
        self.cfg[key] = value
        self.configChanged.emit()
        self.save_timer.start()

    # -- pesquisa
    @Slot(str)
    def search(self, text):
        self._query = text
        q = text.strip().lower()
        res = []
        if not q:
            self._set(res)
            return
        if text.lstrip().startswith(">"):
            cmd = text.lstrip()[1:].strip()
            if cmd:
                res.append(self._item("command", cmd, "Correr comando", "utilities-terminal", cmd))
            self._set(res)
            return
        if len(q) >= 3 and any(w.startswith(q) for w in
                               ("searchlight", "definições", "definicoes", "configurar", "settings")):
            res.append(self._item("settings", "Definições do Searchlight",
                                  "Opacidade, escurecer o fundo, tamanho…", GEAR_ICONS, ""))
        calc = calculate(q)
        if calc is not None:
            res.append(self._item("calc", calc, f"{text.strip()} =  · Enter para copiar",
                                  "accessories-calculator", calc))
        scored = []
        for app in self.apps:
            s = score_app(app, q)
            if s:
                s += min(self.usage.get(app["id"], 0), 20)
                scored.append((s, app))
        scored.sort(key=lambda t: (-t[0], t[1]["name"].lower()))
        for _, app in scored[: self.cfg["max_results"]]:
            res.append(self._item("app", app["name"], app["subtitle"], app["icon"], app["id"]))
        if self.cfg.get("web_search"):
            res.append(self._item("web", f"Pesquisar «{text.strip()}» na web", "Navegador",
                                  "internet-web-browser", text.strip()))
        self._set(res)
        if self.cfg.get("file_search") and self.baloo and len(q) >= 3:
            self.file_timer.start()

    def _search_files(self):
        q = self._query.strip()
        if not q:
            return
        try:
            out = subprocess.run([self.baloo, "-l", "5", q], capture_output=True,
                                 text=True, timeout=0.6).stdout
        except Exception:
            return
        if self._query.strip() != q:
            return  # o utilizador entretanto continuou a escrever
        files = []
        for line in out.splitlines():
            p = line.strip()
            if p.startswith("/") and os.path.exists(p):
                icon = "folder" if os.path.isdir(p) else self._mime_icon(p)
                home = str(Path.home())
                shown = "~" + p[len(home):] if p.startswith(home) else p
                files.append(self._item("file", os.path.basename(p), os.path.dirname(shown),
                                        icon, p))
        if not files:
            return
        res = [r for r in self._results if r["kind"] != "file"]
        idx = len(res) - 1 if res and res[-1]["kind"] == "web" else len(res)
        self._set(res[:idx] + files + res[idx:], keep_selection=True)

    @staticmethod
    def _mime_icon(path):
        from PySide6.QtCore import QMimeDatabase
        return QMimeDatabase().mimeTypeForFile(path).iconName()

    @staticmethod
    def _item(kind, title, subtitle, icon, data):
        return {"kind": kind, "title": title, "subtitle": subtitle or "",
                "icon": "image://icons/" + urllib.parse.quote(icon or "", safe=""),
                "data": data}

    def _set(self, res, keep_selection=False):
        self._results = res
        self.resultsChanged.emit()

    # -- ativar
    @Slot(int)
    def activate(self, i):
        if not 0 <= i < len(self._results):
            return
        r = self._results[i]
        kind, data = r["kind"], r["data"]
        if kind == "app":
            self._launch_app(data)
        elif kind == "file":
            self._detach(["xdg-open", data])
        elif kind == "web":
            self._detach(["xdg-open", self.cfg["web_search"].format(urllib.parse.quote(data))])
        elif kind == "command":
            self._detach(["sh", "-c", data])
        elif kind == "calc":
            QGuiApplication.clipboard().setText(data)
        elif kind == "settings":
            self.settingsRequested.emit()
            return
        self.hideRequested.emit()

    def _launch_app(self, app_id):
        app = next((a for a in self.apps if a["id"] == app_id), None)
        if not app:
            return
        self.usage[app_id] = self.usage.get(app_id, 0) + 1
        try:
            DATA_DIR.mkdir(parents=True, exist_ok=True)
            USAGE_FILE.write_text(json.dumps(self.usage))
        except Exception:
            pass
        # preferir o lançador do KDE (trata de Terminal=true, ativação, etc.)
        for tool in (["kioclient", "exec", app["path"]], ["kioclient5", "exec", app["path"]],
                     ["gtk-launch", app_id.removesuffix(".desktop")],
                     ["gio", "launch", app["path"]]):
            if shutil.which(tool[0]):
                self._detach(tool)
                return
        cmd = re.sub(r"%[fFuUdDnNickvm]", "", app["exec"]).strip()
        self._detach(shlex.split(cmd))

    @staticmethod
    def _detach(argv):
        env = dict(os.environ)
        # as apps lançadas devem voltar a usar Wayland
        if env.get("QT_QPA_PLATFORM") == "xcb" and env.get("WAYLAND_DISPLAY"):
            env.pop("QT_QPA_PLATFORM")
        try:
            subprocess.Popen(argv, env=env, start_new_session=True,
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        except Exception as e:
            print("searchlight: falhou", argv, e, file=sys.stderr)


# ---------------------------------------------------------------- main

def main():
    if "--version" in sys.argv or "-V" in sys.argv:
        print(f"searchlight-kde {VERSION}")
        return 0
    daemon = "--daemon" in sys.argv
    quit_cmd = "--quit" in sys.argv

    # instância única: se já estiver a correr, manda alternar (ou sair) e termina
    sock = QLocalSocket()
    sock.connectToServer(SOCKET_NAME)
    if sock.waitForConnected(300):
        sock.write(b"quit" if quit_cmd else b"toggle")
        sock.waitForBytesWritten(300)
        return 0
    if quit_cmd:
        return 0  # não estava a correr

    QGuiApplication.setDesktopFileName("searchlight")
    app = QGuiApplication(sys.argv)
    app.setApplicationName("searchlight")
    app.setApplicationVersion(VERSION)
    app.setQuitOnLastWindowClosed(False)

    cfg = load_config()
    backend = Backend(cfg)
    engine = QQmlApplicationEngine()
    engine.addImageProvider("icons", IconProvider())
    engine.rootContext().setContextProperty("backend", backend)
    engine.load(QUrl.fromLocalFile(str(APP_DIR / "Searchlight.qml")))
    if not engine.rootObjects():
        return 1
    win = engine.rootObjects()[0]

    blur = X11Blur()

    def update_blur():
        if not win.isVisible():
            return
        card = win.findChild(QObject, "card")
        if not card:
            return
        wid = int(win.winId())
        if not cfg.get("blur"):
            blur.clear(wid)
            return
        dpr = win.devicePixelRatio()
        blur.apply(wid, int(card.property("x") * dpr), int(card.property("y") * dpr),
                   int(card.property("width") * dpr), int(card.property("height") * dpr),
                   int(cfg["radius"] * dpr))

    def later(*_):
        QTimer.singleShot(0, update_blur)

    card = win.findChild(QObject, "card")
    if card:
        for sig in (card.heightChanged, card.widthChanged, card.xChanged, card.yChanged):
            sig.connect(later)
    win.visibleChanged.connect(lambda v: v and QTimer.singleShot(30, update_blur))
    backend.configChanged.connect(later)

    # ---- substituir o KRunner (opcional)
    def open_with(term):
        win.openWith(term)

    replacement = KRunnerReplacement(KRunnerBridge(open_with, lambda: win.toggle()))

    def sync_krunner(*_):
        if cfg.get("replace_krunner"):
            replacement.enable()
        else:
            replacement.disable()
        if backend.krunner_status != replacement.status:
            backend.krunner_status = replacement.status
            backend.krunnerStatusChanged.emit()

    sync_krunner()
    backend.configChanged.connect(sync_krunner)

    server = QLocalServer()
    QLocalServer.removeServer(SOCKET_NAME)
    server.listen(SOCKET_NAME)

    def on_conn():
        c = server.nextPendingConnection()
        c.waitForReadyRead(300)
        cmd = bytes(c.readAll()).strip()
        if cmd == b"toggle":
            win.toggle()
        elif cmd == b"quit":
            QTimer.singleShot(0, app.quit)
        c.disconnectFromServer()

    server.newConnection.connect(on_conn)

    if not daemon:
        QTimer.singleShot(0, win.toggle)
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
