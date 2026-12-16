#!/usr/bin/env python3
"""Collect the local Fedora PoC inventory without installing or launching the IDE."""

import argparse
import hashlib
import json
import os
import platform
import re
import shlex
import shutil
import subprocess
import tempfile
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BUILD_PACKAGES = (
    "rust", "cargo", "rustfmt", "clippy", "gcc", "gcc-c++", "make",
    "webkit2gtk4.1-devel", "openssl-devel", "libappindicator-gtk3-devel",
    "librsvg2-devel", "libxdo-devel",
)
RUNTIME_PACKAGES = (
    "zenity", "xdg-desktop-portal", "xdg-desktop-portal-gnome",
)
TAURI_REQUIREMENTS = "https://v2.tauri.app/start/prerequisites/#linux"
TAURI_WEBDRIVER = "https://v2.tauri.app/develop/tests/webdriver/manual-setup/"
PHPACTOR_RELEASE = "https://github.com/phpactor/phpactor/releases/tag/2026.11.22.0"
TAURI_TOOLS = ROOT / "src-tauri" / "target" / "poc-tools"
VERSION_COMMANDS = {
    name: (name, "--version")
    for name in (
        "python3", "rustc", "cargo", "rustfmt", "cargo-clippy", "gcc", "g++",
        "make", "node", "npm", "php", "composer", "git", "rg", "curl", "wget",
        "file", "phpactor",
    )
}


def query(args: tuple[str, ...]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        args, cwd=ROOT, stdin=subprocess.DEVNULL, capture_output=True,
        text=True, errors="replace", timeout=5, check=False,
        env={**os.environ, "LC_ALL": "C"},
    )


def probe(args: tuple[str, ...], *, missing_output: str | None = None) -> dict[str, str]:
    executable = shutil.which(args[0])
    if not executable:
        return {"status": "missing"}
    try:
        result = query((executable, *args[1:]))
    except subprocess.TimeoutExpired:
        return {"path": executable, "status": "error", "detail": "tempo limite de 5 s"}
    except OSError as exc:
        return {"path": executable, "status": "error", "detail": f"erro do SO {exc.errno}"}
    if result.returncode == 1 and missing_output in (
        result.stdout.strip(), result.stderr.strip(),
    ):
        return {"status": "missing"}
    if result.returncode != 0:
        return {
            "path": executable, "status": "error", "detail": f"código {result.returncode}",
        }
    lines = (result.stdout or result.stderr).strip().splitlines()
    if not lines:
        return {"path": executable, "status": "present", "detail": "versão sem saída"}
    return {"path": executable, "status": "present", "version": lines[0][:200]}


def rpm_package(name: str) -> dict[str, str]:
    return probe(
        ("rpm", "-q", "--qf", "%{NAME}-%{VERSION}-%{RELEASE}.%{ARCH}\n", name),
        missing_output=f"package {name} is not installed",
    )


def tauri_driver() -> dict[str, str]:
    path = TAURI_TOOLS / "bin" / "tauri-driver"
    if not path.is_file() or not os.access(path, os.X_OK):
        return {"status": "missing"}
    try:
        result = query(("cargo", "install", "--list", "--root", str(TAURI_TOOLS)))
    except (OSError, subprocess.TimeoutExpired):
        return {"path": str(path), "status": "error", "detail": "consulta Cargo indisponível"}
    if result.returncode != 0:
        return {"path": str(path), "status": "error", "detail": f"Cargo retornou {result.returncode}"}
    match = re.search(r"^tauri-driver v([^:\n]+):$", result.stdout, re.MULTILINE)
    if match:
        return {"path": str(path), "status": "present", "version": match.group(1)}
    return {"path": str(path), "status": "unverified", "detail": "versão ausente no registro do Cargo"}


def phpstorm() -> dict[str, str]:
    command = shutil.which("phpstorm")
    candidates = [Path(command).resolve()] if command else []
    candidates.extend(sorted(Path("/opt").glob("PhpStorm*/bin/phpstorm")))
    for path in dict.fromkeys(candidates):
        if not path.is_file() or not os.access(path, os.X_OK):
            continue
        info = path.parent.parent / "product-info.json"
        try:
            product = json.loads(info.read_text(encoding="utf-8"))
            return {
                "path": str(path), "status": "present", "version": product["version"],
                "build": product["buildNumber"], "detail": f"metadados em {info.name}",
            }
        except (OSError, ValueError, KeyError, TypeError):
            if not info.exists():
                continue
            return {"path": str(path), "status": "error", "detail": "metadados inválidos"}
    if candidates:
        return {
            "path": str(candidates[0]), "status": "unverified",
            "detail": "launcher ou metadados não verificados",
        }
    return {"status": "missing", "detail": "não localizado no PATH ou em /opt"}


def proc_field(path: str, name: str) -> str | None:
    with Path(path).open(encoding="utf-8") as stream:
        for line in stream:
            key, _, value = line.partition(":")
            if key.rstrip() == name:
                return value.strip()
    return None


def artifact_hashes() -> dict[str, dict[str, str]]:
    files = {"package-lock.json", "src-tauri/Cargo.lock", "fixtures/manifest.json"}
    for family in ("php", "laravel"):
        files.update(
            str(path.relative_to(ROOT))
            for path in (ROOT / "fixtures" / family).glob("*/composer.lock")
        )
    return {
        name: (
            {"status": "present", "sha256": hashlib.sha256((ROOT / name).read_bytes()).hexdigest()}
            if (ROOT / name).is_file() else {"status": "missing"}
        )
        for name in sorted(files)
    }


def collect() -> dict:
    release = platform.freedesktop_os_release()
    hardware = {
        "architecture": platform.machine(),
        "kernel": platform.release(),
        "cpu": proc_field("/proc/cpuinfo", "model name"),
        "logical_cpus": os.cpu_count(),
        "memory_total": proc_field("/proc/meminfo", "MemTotal"),
    }
    session = {
        key: bool(os.environ.get(key))
        for key in ("DISPLAY", "WAYLAND_DISPLAY", "DBUS_SESSION_BUS_ADDRESS", "XDG_RUNTIME_DIR")
    }
    versions = {name: probe(command) for name, command in VERSION_COMMANDS.items()}
    versions["zenity"] = probe(("zenity", "--version"))
    versions["tauri-driver"] = tauri_driver()
    versions["PhpStorm"] = phpstorm()
    versions["WebKitGTK pkg-config"] = probe(("pkg-config", "--modversion", "webkit2gtk-4.1"))
    versions["PHP extensions"] = probe((
        "php", "-r",
        'foreach (["mbstring", "posix", "tokenizer"] as $ext) {'
        ' echo $ext, "=", extension_loaded($ext) ? "on" : "off", " "; }',
    ))
    driver = shutil.which("WebKitWebDriver")
    versions["WebKitWebDriver"] = {"status": "missing"}
    if driver:
        owner = probe(("rpm", "-qf", driver))
        versions["WebKitWebDriver"] = {**owner, "path": driver}

    packages = {
        name: rpm_package(name)
        for name in (*BUILD_PACKAGES, "webkit2gtk4.1", *RUNTIME_PACKAGES)
    }
    snapshot = {
        "distribution": {key: release[key] for key in ("ID", "VERSION_ID", "PRETTY_NAME")},
        "hardware": hardware,
        "session": session,
        "versions": versions,
        "rpm_packages": packages,
        "artifact_hashes": artifact_hashes(),
    }
    fingerprint = hashlib.sha256(json.dumps(snapshot, sort_keys=True).encode()).hexdigest()
    missing = [package for package in BUILD_PACKAGES if packages[package]["status"] == "missing"]
    proposal = []
    if release["ID"] == "fedora" and missing:
        proposal = ["sudo", "dnf", "--repo=fedora", "--repo=updates", "install", *missing]
    return {
        "collected_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "fingerprint": fingerprint,
        **snapshot,
        "proposed_fedora_install": proposal,
    }


def cell(value: object) -> str:
    return re.sub(r"[\x00-\x1f\x7f]", " ", str(value)).replace("|", r"\|")


def markdown(snapshot: dict) -> str:
    lines = [
        "# Inventário do Fedora para a PoC",
        "",
        f"Coleta em `{snapshot['collected_at']}`.",
        f"Identificador da coleta `{snapshot['fingerprint']}`.",
        "",
        "Recrie este relatório com `python3 scripts/poc/inventory.py --output docs/poc/environment.json`.",
        "Os campos de referência são [EnvironmentSnapshot.fingerprint e EnvironmentSnapshot.versions]"
        "(../../specs/001-poc-fedora/data-model.md#environmentsnapshot).",
        "",
        "## Ambiente",
        "",
        f"- {snapshot['distribution']['PRETTY_NAME']}.",
        *[f"- `{key}` · {cell(value)}" for key, value in snapshot["hardware"].items()],
        "- Sinais de sessão presentes · " + (
            ", ".join(key for key, present in snapshot["session"].items() if present) or "nenhum"
        ) + ". A abertura de uma janela fica para a validação gráfica.",
        "",
        "## Ferramentas verificadas",
        "",
        "| Ferramenta | Estado da consulta | Versão ou detalhe | Caminho |",
        "|---|---|---|---|",
    ]
    states = {
        "present": "presente", "missing": "ausente", "error": "falha na consulta",
        "unverified": "a verificar",
    }
    for name, item in snapshot["versions"].items():
        version = item.get("version", item.get("detail", "—"))
        if "build" in item:
            version = f"{version} (build {item['build']})"
        lines.append(
            f"| {cell(name)} | {states[item['status']]} | {cell(version)} | "
            f"{cell(item.get('path', '—'))} |"
        )
    lines += ["", "## Pacotes e arquivos", "", "| Pacote RPM | Estado ou versão |", "|---|---|"]
    for name, item in snapshot["rpm_packages"].items():
        lines.append(f"| {name} | {cell(item.get('version', states[item['status']]))} |")
    lines.append("")
    for name, item in snapshot["artifact_hashes"].items():
        lines.append(f"- `{name}` · {item.get('sha256', states[item['status']])}.")
    if all(snapshot["artifact_hashes"][name]["status"] == "present" for name in (
        "package-lock.json", "src-tauri/Cargo.lock",
    )):
        lines += ["", "Versões fixadas da PoC em [package.json](../../package.json), "
                  "[Cargo.toml](../../src-tauri/Cargo.toml) e nos lockfiles acima."]

    lines += ["", "## Proposta para a T002", ""]
    if snapshot["proposed_fedora_install"]:
        lines += [
            "Instalar os pacotes ausentes pelos repositórios Fedora. "
            f"[Pré-requisitos do Tauri]({TAURI_REQUIREMENTS})",
            "",
            "```bash", shlex.join(snapshot["proposed_fedora_install"]), "```", "",
            "A execução depende da autorização registrada na T001. O DNF deve apresentar a transação "
            "para revisão se ela exigir atualização de pacotes já instalados.",
            "",
        ]
    elif snapshot["distribution"]["ID"] == "fedora" and all(
        snapshot["rpm_packages"][name]["status"] == "present" for name in BUILD_PACKAGES
    ):
        lines += ["Todos os pacotes Fedora de compilação e desenvolvimento listados estão presentes.", ""]
    else:
        lines += ["A coleta não gerou um comando de instalação para este ambiente.", ""]
    lines += [
        f"- Configuração do teste desktop no [guia da PoC](../../specs/001-poc-fedora/quickstart.md#2-verificações-automatizadas). "
        f"[Automação desktop do Tauri]({TAURI_WEBDRIVER})",
        f"- Para a T021, conferir o PHAR e o hash publicados do Phpactor 2026.11.22.0 e usar "
        f"o PHP local compatível. [Release candidata do Phpactor]({PHPACTOR_RELEASE})",
        "",
        "Esta coleta verifica presença e versões. Consulte a [revisão da instalação](install-review.md) "
        "para as verificações da preparação.",
    ]
    return "\n".join(lines) + "\n"


def atomic_write(path: Path, text: str) -> None:
    with tempfile.NamedTemporaryFile(
        dir=path.parent, mode="w", encoding="utf-8", delete=False,
    ) as stream:
        temporary = Path(stream.name)
        try:
            stream.write(text)
            stream.close()
            temporary.replace(path)
        finally:
            temporary.unlink(missing_ok=True)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path, help="arquivo JSON do inventário")
    args = parser.parse_args()
    if args.output.suffix != ".json":
        parser.error("--output deve terminar em .json")
    try:
        snapshot = collect()
        markdown_path = args.output.with_suffix(".md")
        args.output.parent.mkdir(parents=True, exist_ok=True)
        atomic_write(args.output, json.dumps(snapshot, ensure_ascii=False, indent=2) + "\n")
        atomic_write(markdown_path, markdown(snapshot))
    except (OSError, ValueError, KeyError) as exc:
        parser.exit(1, f"Falha ao registrar inventário: {exc}\n")
    print(f"Inventário salvo em {args.output} e {markdown_path}.")


if __name__ == "__main__":
    main()
