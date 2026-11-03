#!/bin/sh
# Instala o Searchlight para o utilizador atual (sem sudo, exceto as dependências).
set -e
SRC="$(cd "$(dirname "$0")" && pwd)"
DEST="$HOME/.local/share/searchlight/app"

if ! python3 -c "import PySide6" 2>/dev/null; then
    echo "A instalar o PySide6…"
    sudo pacman -S --needed pyside6
fi

mkdir -p "$DEST" "$HOME/.local/bin" "$HOME/.local/share/applications" "$HOME/.config/autostart"
cp "$SRC/searchlight.py" "$SRC/Searchlight.qml" "$SRC/VERSION" "$SRC/CHANGELOG.md" "$DEST/"
chmod +x "$DEST/searchlight.py"
ln -sf "$DEST/searchlight.py" "$HOME/.local/bin/searchlight"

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

# reiniciar o Searchlight que estiver a correr, para carregar a versão nova
"$HOME/.local/bin/searchlight" --quit 2>/dev/null || true
pkill -f "$HOME/.local/bin/searchlight" 2>/dev/null || true   # versões < 0.3.1 não conhecem --quit
pkill -f "$DEST/searchlight.py" 2>/dev/null || true
sleep 0.5
nohup "$HOME/.local/bin/searchlight" --daemon >/dev/null 2>&1 &

echo
echo "Searchlight $(cat "$SRC/VERSION") instalado e a correr."
echo "Se ainda não tiveres o atalho, define-o:"
echo "  Definições do Sistema → Teclado → Atalhos → Adicionar novo → Comando"
echo "  Comando: $HOME/.local/bin/searchlight"
echo
echo "Para reiniciar à mão:  searchlight --quit; searchlight --daemon &"
