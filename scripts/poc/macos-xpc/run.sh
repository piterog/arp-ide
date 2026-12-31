#!/usr/bin/env bash
set -euo pipefail

# Executar apenas em runner macOS descartável. Nenhum serviço do ArP é alterado.
[[ "$(uname -s)" == Darwin ]] || { printf 'Este experimento requer macOS.\n' >&2; exit 1; }
probe_source="$(cd "$(dirname "$0")" && pwd)"
probe_temp="$(mktemp -d "${TMPDIR:-/tmp}/arp-xpc-probe.XXXXXXXX")"
probe_app="$probe_temp/ArpXpcProbe.app"
probe_xpc="$probe_app/Contents/XPCServices/ArpXpcProbeService.xpc"
mkdir -p "$probe_app/Contents/MacOS" "$probe_xpc/Contents/MacOS"
cp "$probe_source/app.plist" "$probe_app/Contents/Info.plist"
cp "$probe_source/service.plist" "$probe_xpc/Contents/Info.plist"
clang -fobjc-arc -framework Foundation "$probe_source/service.m" -o "$probe_xpc/Contents/MacOS/ArpXpcProbeService"
clang -fobjc-arc -framework Foundation "$probe_source/client.m" -o "$probe_app/Contents/MacOS/ArpXpcProbe"
bash "$probe_source/build-fixture-git.sh" "$probe_temp" \
  "$probe_xpc/Contents/MacOS/ArpFixtureGit" "$probe_xpc/Contents/Resources/Licenses"
codesign --force --sign - "$probe_xpc/Contents/MacOS/ArpFixtureGit"
codesign --force --sign - --entitlements "$probe_source/service.entitlements" "$probe_xpc"
codesign --force --sign - "$probe_app"
codesign --verify --verbose=2 "$probe_xpc"
codesign --verify --verbose=2 "$probe_xpc/Contents/MacOS/ArpFixtureGit"
codesign --verify --verbose=2 "$probe_app"

# Criar somente um repositório local sintético, sem hooks e sem rede.
probe_repo="$probe_temp/repo"
probe_bundle="$probe_temp/fixture.bundle"
mkdir "$probe_repo"
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null GIT_TERMINAL_PROMPT=0
printf 'Git disponível ao preparar a fixture: '
command -v git
git --version
if ! /usr/bin/xcrun --find git; then
  printf 'xcrun não localizou Git; os demais testes continuarão.\n' >&2
fi
git -C "$probe_repo" init --template= --initial-branch=main
printf 'fixture\n' > "$probe_repo/fixture.txt"
git -C "$probe_repo" -c core.hooksPath=/dev/null add fixture.txt
git -C "$probe_repo" -c core.hooksPath=/dev/null -c user.name='ArP Fixture' -c user.email='fixture@example.invalid' commit -m 'fixture'
git -C "$probe_repo" bundle create "$probe_bundle" --all
ARP_XPC_BUNDLE="$probe_bundle" "$probe_app/Contents/MacOS/ArpXpcProbe"
