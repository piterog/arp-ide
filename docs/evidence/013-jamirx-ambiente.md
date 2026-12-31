# T001 — Ambiente gráfico do JamirX

Inventário local de 2026-12-24 (`date -I`). Consultas de leitura sem interação com janelas, ativação de serviços ou envio de dados.

## Sessão

- `cat /etc/fedora-release` → Fedora release 45 (Forty Five).
- `uname -r` → 7.3.6-300.fc45.x86_64.
- `printf '%s\n' "${XDG_SESSION_TYPE:-ausente}" "${XDG_CURRENT_DESKTOP:-ausente}" "${DISPLAY:+X11}" "${WAYLAND_DISPLAY:+Wayland}"` → wayland, GNOME, X11, Wayland. Os dois últimos marcadores indicam variáveis preenchidas, sem revelar endereços.

## Pacotes e executáveis

`rpm -q gnome-shell mutter xdg-desktop-portal xdg-desktop-portal-gnome pipewire xdotool libei wl-clipboard xorg-x11-server-Xwayland` (consultas agrupadas, sufixo comum .fc45.x86_64 omitido).

| Pacote | Versão e revisão |
| --- | --- |
| gnome-shell, mutter | 51.1-1 |
| xdg-desktop-portal | 1.22.1-2 |
| xdg-desktop-portal-gnome | 51.0-2 |
| pipewire | 1.6.12-1 |
| xdotool | 4.20260303.1-1 |
| libei | 1.6.0-3 |
| wl-clipboard | 2.3.0-2 |
| xorg-x11-server-Xwayland | 24.1.15-1 |

`rpm -q grim slurp ydotool weston cage Xvfb xorg-x11-server-Xvfb xorg-x11-server-Xephyr gnome-screenshot` → todos ausentes no RPM.

`for tool in grim spectacle gnome-screenshot import xdotool ydotool wtype weston cage Xvfb Xephyr; do command -v "$tool" || echo "$tool ausente"; done` → apenas /usr/bin/import e /usr/bin/xdotool encontrados. `rpm -qf /usr/bin/import` → ImageMagick-7.1.2.36-1.fc45.remi.x86_64.

`rg -o 'org.freedesktop.impl.portal.(Screenshot|ScreenCast|RemoteDesktop)' /usr/share/xdg-desktop-portal/portals/gnome.portal` → o backend GNOME declara RemoteDesktop, ScreenCast e Screenshot.

## Limitações

As declarações do portal e os pacotes indicam candidatos para captura e entrada. A disponibilidade de ferramentas X11 deixa em aberto o acesso a janelas Wayland nativas. Permissões, funcionamento, seleção exclusiva do alvo e isolamento permanecem por demonstrar. A T003 deve prever provas em sessão dedicada com dados sintéticos após aprovação.
