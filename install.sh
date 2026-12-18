#!/bin/sh
# Compila e instala o Searchlight para o utilizador atual (sem sudo, exceto as dependências).
set -e
SRC="$(cd "$(dirname "$0")" && pwd)"
DEST="$HOME/.local/share/searchlight/app"
# compilar fora do disco partilhado (mais rápido e sem problemas de permissões)
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/searchlight-build}"

need=""
command -v cargo >/dev/null 2>&1 || need="$need rust"
[ -e /usr/lib/qt6/qml/org/kde/kirigami ] || need="$need kirigami"
[ -e /usr/include/qt6/QtQuick ] || need="$need qt6-declarative"
if [ -n "$need" ]; then
    echo "A instalar as dependências:$need"
    sudo pacman -S --needed $need qt6-base
fi

echo "A compilar (a primeira vez demora alguns minutos)…"
(cd "$SRC" && cargo build --release)

mkdir -p "$DEST" "$HOME/.local/bin" "$HOME/.local/share/applications" "$HOME/.config/autostart"
# versões até à 0.4.x eram em Python
rm -f "$DEST/searchlight.py" "$DEST/Searchlight.qml"
install -m 755 "$CARGO_TARGET_DIR/release/searchlight" "$DEST/searchlight.new"
cp "$SRC/VERSION" "$SRC/CHANGELOG.md" "$SRC/CHANGELOG.pt-PT.md" "$DEST/"

# reiniciar o Searchlight que estiver a correr, para carregar a versão nova
"$HOME/.local/bin/searchlight" --quit 2>/dev/null || true
pkill -f "$HOME/.local/bin/searchlight" 2>/dev/null || true   # versões < 0.3.1 não conhecem --quit
pkill -f "$DEST/searchlight.py" 2>/dev/null || true
sleep 0.5
mv -f "$DEST/searchlight.new" "$DEST/searchlight"
ln -sf "$DEST/searchlight" "$HOME/.local/bin/searchlight"

cat > "$HOME/.local/share/applications/searchlight.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Searchlight
Comment=Lançador ao estilo do Search Light
Exec=$HOME/.local/bin/searchlight
Icon=edit-find
NoDisplay=true
EOF

cat > "$HOME/.config/autostart/searchlight.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Searchlight
Exec=$HOME/.local/bin/searchlight --daemon
Icon=edit-find
OnlyShowIn=KDE;
X-KDE-autostart-phase=2
EOF

nohup "$HOME/.local/bin/searchlight" --daemon >/dev/null 2>&1 &

echo
echo "Searchlight $(cat "$SRC/VERSION") instalado e a correr."
echo "Se ainda não tiveres o atalho, define-o:"
echo "  Definições do Sistema → Teclado → Atalhos → Adicionar novo → Comando"
echo "  Comando: $HOME/.local/bin/searchlight"
echo
echo "Para reiniciar à mão:  searchlight --quit; searchlight --daemon &"
