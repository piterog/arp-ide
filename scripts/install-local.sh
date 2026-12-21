#!/usr/bin/env bash
# Instala os atalhos da compilação local no Fedora, sem privilégios de administrador.
set -euo pipefail
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)
binary="$root/src-tauri/target/release/arp-poc"
command_path="$HOME/.local/bin/arpi"
applications="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
launcher="$applications/local.arp.poc.desktop"
icon="$root/src-tauri/icons/icon.png"

if [[ ! -x "$binary" || ! -f "$icon" ]]; then
  printf '%s\n' 'Compile primeiro com npm run tauri -- build --no-bundle -- --locked.' >&2
  exit 1
fi
# Exec é interpretado pelo leitor de arquivos .desktop. Aceitar espaços dentro das aspas.
if [[ ! "$command_path" =~ ^/[[:alnum:]_./+\ -]+$ || "$icon" == *$'\n'* || "$icon" == *\\* ]]; then
  printf '%s\n' 'O caminho local contém caracteres incompatíveis com o lançador.' >&2
  exit 1
fi
# GTK names the window after the command (arpi); GNOME matches it to take this icon.
desktop_entry() {
  cat <<EOF
[Desktop Entry]
Type=Application
Name=ArP — Artisan PHP
Comment=Editar projetos PHP e Laravel
Exec="$command_path"
Icon=$icon
Terminal=false
Categories=Development;IDE;
Keywords=arpi;PHP;Laravel;
StartupWMClass=arpi
EOF
}

if [[ -e "$launcher" || -L "$launcher" ]]; then
  if [[ -L "$launcher" || ! -f "$launcher" ]] || ! desktop_entry | cmp -s - "$launcher"; then
    printf 'Lançador existente preservado em %s\n' "$launcher" >&2
    exit 1
  fi
fi
mkdir -p -- "$(dirname -- "$command_path")" "$applications"
if [[ ! -L "$command_path" || $(readlink -- "$command_path") != "$binary" ]]; then
  ln -sT -- "$binary" "$command_path"
fi
if [[ ! -e "$launcher" ]]; then
  (set -o noclobber; desktop_entry > "$launcher")
fi
desktop-file-validate "$launcher"
printf 'Comando instalado em %s\nLançador instalado em %s\n' "$command_path" "$launcher"
