#!/usr/bin/env bash
set -euo pipefail

# Prova isolada, sem rede Git, sem distribuição e sem alterar o sistema.
[[ "$(uname -s)" == Darwin ]] || { printf 'Este build requer macOS.\n' >&2; exit 1; }
[[ $# -eq 3 ]] || { printf 'Uso: build-fixture-git.sh DIRETORIO_TEMPORARIO ARQUIVO_DE_SAIDA LICENCAS\n' >&2; exit 2; }
fixture_build_dir="$1"
fixture_git_output="$2"
fixture_licenses="$3"
fixture_git_version=2.56.1
fixture_git_sha=f0b0bf89264b9bd2e1c640363e7529643989da76281600473c50745cd34a607f
fixture_archive="$fixture_build_dir/git-$fixture_git_version.tar.xz"
fixture_source="$fixture_build_dir/git-$fixture_git_version"

curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' --max-time 180 \
  "https://www.kernel.org/pub/software/scm/git/git-$fixture_git_version.tar.xz" \
  --output "$fixture_archive"
printf '%s  %s\n' "$fixture_git_sha" "$fixture_archive" | shasum -a 256 -c -
tar -xJf "$fixture_archive" -C "$fixture_build_dir"

printf 'Build Git experimental %s; transporte HTTP/HTTPS desativado.\n' "$fixture_git_version"
make -C "$fixture_source" -j 3 \
  NO_GETTEXT=1 NO_TCLTK=1 NO_PERL=1 NO_RUST=1 NO_CURL=1 \
  NO_OPENSSL=1 NO_EXPAT=1 NO_DARWIN_PORTS=1 git
install -m 755 "$fixture_source/git" "$fixture_git_output"
mkdir -p "$fixture_licenses"
install -m 644 "$fixture_source/COPYING" "$fixture_licenses/Git-COPYING"
install -m 644 "$fixture_source/reftable/LICENSE" "$fixture_licenses/reftable-LICENSE"
install -m 644 "$fixture_source/sha1dc/LICENSE.txt" "$fixture_licenses/sha1dc-LICENSE.txt"
printf 'Git %s\nOrigem: https://www.kernel.org/pub/software/scm/git/git-%s.tar.xz\nSHA-256: %s\n' \
  "$fixture_git_version" "$fixture_git_version" "$fixture_git_sha" > "$fixture_licenses/ORIGEM.txt"
"$fixture_git_output" --version
du -h "$fixture_git_output"
file "$fixture_git_output"
otool -L "$fixture_git_output"
printf 'Licenças copiadas para o bundle experimental; inventário completo para distribuição ainda pendente.\n'
printf 'Origem e hash: kernel.org, Git %s, SHA-256 %s\n' "$fixture_git_version" "$fixture_git_sha"
