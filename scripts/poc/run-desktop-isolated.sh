#!/usr/bin/env bash
set -euo pipefail

# Local test helper: isolated network/PIDs and private D-Bus; selector is simulated.
if (( $# < 2 )); then
  printf 'Uso: %s <spec> <repo-demo> [repo-demo...]\n' "$0" >&2
  exit 2
fi
case "$1" in
  tests/desktop/startup.spec.ts|tests/desktop/workbench.spec.ts|tests/desktop/session.spec.ts) ;;
  tests/desktop/language-crash.spec.ts|tests/desktop/language-channel.spec.ts|tests/desktop/language-isolation.spec.ts|tests/desktop/language-server-request.spec.ts|tests/desktop/two-workspaces.spec.ts|tests/desktop/poc.spec.ts|tests/desktop/ai-stale.spec.ts|tests/desktop/git-sync.spec.ts|tests/desktop/git-status-bar.spec.ts|tests/desktop/git-file-comparison.spec.ts|tests/desktop/terminal-comparison.spec.ts) ;;
  *) printf 'Spec não permitida.\n' >&2; exit 2 ;;
esac
exec unshare --user --map-current-user --keep-caps --net --pid --fork --mount-proc bash -c '
  set -euo pipefail
  ip link set lo up
  exec setpriv --bounding-set=-all --inh-caps=-all --ambient-caps=-all \
    dbus-run-session -- bash -c '\''
      set -euo pipefail
      spec=$1
      shift
      /usr/bin/python3 scripts/poc/test-file-portal.py "$@" &
      portal_pid=$!
      trap "kill $portal_pid 2>/dev/null || true; wait $portal_pid 2>/dev/null || true" EXIT
      npx wdio run tests/desktop/wdio.conf.ts --spec "$spec"
    '\'' _ "$@"
' _ "$@"
