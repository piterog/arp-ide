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
codesign --force --sign - --entitlements "$probe_source/service.entitlements" "$probe_xpc"
codesign --force --sign - "$probe_app"
codesign --verify --verbose=2 "$probe_xpc"
codesign --verify --verbose=2 "$probe_app"
"$probe_app/Contents/MacOS/ArpXpcProbe"
