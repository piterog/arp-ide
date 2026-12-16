#!/usr/bin/env python3
"""Aggregate recorded PoC evidence and validate it against the frozen matrix."""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import re
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path, PurePosixPath
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
STATUSES = {"passed", "failed", "not_run"}
CLASSIFICATIONS = {"required", "exploratory"}
SUPPLEMENTAL_STATES = {"complete", "partial", "not_run", "pending_owner"}
SENSITIVE_KEY = re.compile(r"(?i)(api[_-]?key|authorization|credential|password|passwd|private[_-]?key|secret|token)")
ASSIGNMENT_SECRET = re.compile(
    r"(?i)\b(api[_-]?key|authorization|credential|password|passwd|private[_-]?key|secret|token)"
    r"(\s*[:=]\s*)(['\"]?)([^\s,;'\"]+)"
)
BEARER_SECRET = re.compile(r"(?i)(\bbearer\s+)[A-Za-z0-9._~+/-]+=*")
URI_USERINFO = re.compile(r"(\b[a-z][a-z0-9+.-]*://)[^/@\s:]+:[^/@\s]+@", re.IGNORECASE)


class ValidationInputError(ValueError):
    """Evidence cannot be safely or consistently aggregated."""


def redact_value(value: Any, key: str = "") -> Any:
    """Redact common secret-shaped fields and strings before writing a report."""
    if SENSITIVE_KEY.search(key):
        return "[redacted]"
    if isinstance(value, dict):
        return {str(name): redact_value(item, str(name)) for name, item in value.items()}
    if isinstance(value, list):
        return [redact_value(item) for item in value]
    if not isinstance(value, str):
        return value
    value = ASSIGNMENT_SECRET.sub(r"\1\2\3[redacted]", value)
    value = BEARER_SECRET.sub(r"\1[redacted]", value)
    return URI_USERINFO.sub(r"\1[redacted]@", value)


def _read_json(path: Path) -> dict[str, Any]:
    try:
        value = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, UnicodeError, json.JSONDecodeError) as error:
        raise ValidationInputError(f"Não foi possível ler JSON válido em {path.name}.") from error
    if not isinstance(value, dict):
        raise ValidationInputError(f"O JSON {path.name} deve conter um objeto.")
    return value


def _safe_evidence_path(path: Path) -> str:
    try:
        relative = path.resolve().relative_to(ROOT)
        value = relative.as_posix()
    except ValueError:
        value = f"evidence/{path.name}"
    candidate = PurePosixPath(value)
    if candidate.is_absolute() or not candidate.parts or any(
        part in {"", ".", ".."} for part in candidate.parts
    ):
        raise ValidationInputError("Caminho de evidência inseguro.")
    if any(ord(character) < 32 for character in value):
        raise ValidationInputError("Caminho de evidência contém caracteres de controle.")
    return value


def _fingerprint(snapshot: dict[str, Any]) -> str:
    fields = {
        key: value
        for key, value in snapshot.items()
        if key not in {"collected_at", "fingerprint", "proposed_fedora_install"}
    }
    canonical = json.dumps(fields, sort_keys=True)
    return hashlib.sha256(canonical.encode("utf-8")).hexdigest()


def blocks_recommendation(results: list[dict[str, Any]]) -> bool:
    """Required failures/not-runs and all security incidents block progression."""
    for result in results:
        status = result.get("status")
        classification = result.get("classification")
        incident = result.get("securityIncident", result.get("security_incident", False))
        if incident or (classification == "required" and status != "passed"):
            return True
    return False


def exit_code(results: list[dict[str, Any]]) -> int:
    """Return the quickstart status: 0 complete, 1 blocked, 2 incomplete/invalid."""
    if any(result.get("securityIncident", result.get("security_incident", False)) for result in results):
        return 1
    if any(
        result.get("status") == "failed" and result.get("classification") == "required"
        for result in results
    ):
        return 1
    if any(result.get("status") == "not_run" for result in results):
        return 2
    return 0


def _counts_by_classification(results: list[dict[str, Any]]) -> dict[str, dict[str, int]]:
    return {
        classification: {
            status: sum(
                result["classification"] == classification and result["status"] == status
                for result in results
            )
            for status in sorted(STATUSES)
        }
        for classification in sorted(CLASSIFICATIONS)
    }


def _display(value: Any, limit: int = 120) -> str:
    if value is None:
        return "—"
    if isinstance(value, (dict, list)):
        rendered = json.dumps(value, ensure_ascii=False, sort_keys=True)
    else:
        rendered = str(value)
    rendered = " ".join(rendered.split()).replace("|", r"\|")
    return rendered if len(rendered) <= limit else rendered[: limit - 1] + "…"


def _load_supplemental(path: Path | None) -> list[dict[str, Any]]:
    if path is None:
        return []
    document = _read_json(path)
    items = document.get("items")
    if not isinstance(items, list):
        raise ValidationInputError("A consolidação complementar deve conter uma lista items.")
    validated = []
    for item in items:
        if not isinstance(item, dict):
            raise ValidationInputError("Item de consolidação complementar inválido.")
        area = item.get("area")
        state = item.get("state")
        summary = item.get("summary")
        evidence = item.get("evidence", [])
        if (
            not isinstance(area, str)
            or not area.strip()
            or state not in SUPPLEMENTAL_STATES
            or not isinstance(summary, str)
            or not summary.strip()
            or not isinstance(evidence, list)
        ):
            raise ValidationInputError("Área, estado, resumo ou evidências inválidos.")
        safe_evidence = []
        for source in evidence:
            if not isinstance(source, str) or not source.strip():
                raise ValidationInputError("Caminho complementar de evidência inválido.")
            candidate = PurePosixPath(source)
            if candidate.is_absolute() or any(part in {"", ".", ".."} for part in candidate.parts):
                raise ValidationInputError("Caminho complementar de evidência inseguro.")
            if not (ROOT / "docs/poc" / Path(*candidate.parts)).is_file():
                raise ValidationInputError(f"Evidência complementar ausente: {source}.")
            safe_evidence.append(candidate.as_posix())
        validated.append(
            {
                "area": area.strip(),
                "state": state,
                "summary": redact_value(summary.strip()),
                "evidence": safe_evidence,
            }
        )
    return validated


def render_markdown(report: dict[str, Any], report_json_path: Path) -> str:
    """Render a scoped, partial report; matrix success is not final PoC acceptance."""
    results = report["results"]
    summary = report["summary"]
    classes = summary["byClassification"]
    required = classes["required"]
    exploratory = classes["exploratory"]
    lines = [
        "# Relatório parcial da PoC ArP",
        "",
        f"Gerado em `{report['generatedAt']}`. Fingerprint de ambiente: "
        f"`{report['environment']['fingerprint']}`.",
        "",
        "## Escopo e estado",
        "",
        f"O agregado cobre os {summary['total']} casos do manifesto da matriz PHP/Laravel, "
        f"a partir de {len(report['sources'])} arquivo(s) de evidência bruta. A consolidação "
        "complementar abaixo reúne execuções offline, smokes, desempenho e limites. O relatório "
        "não é o aceite final da PoC; a decisão final aguarda o proprietário.",
        "",
        f"No escopo da matriz, {required['passed']} required passaram, {required['failed']} falharam "
        f"e {required['not_run']} não foram executados. Nos casos exploratórios, "
        f"{exploratory['passed']} passaram, {exploratory['failed']} falharam e "
        f"{exploratory['not_run']} não foram executados. Falhas exploratory continuam visíveis "
        "e não foram convertidas em sucesso.",
        "",
        f"Incidentes de segurança reportados na matriz: {summary['securityIncidents']}. "
        f"O sinal de bloqueio da matriz é `{str(summary['blocking']).lower()}`; código de saída "
        f"{report['validationExitCode']}. Isso não decide o avanço da PoC inteira.",
        "",
        "## Resultados por alvo",
        "",
        "| Alvo | Required passou/falhou/não executado | Exploratory passou/falhou/não executado |",
        "| --- | ---: | ---: |",
    ]
    targets: dict[str, dict[str, Any]] = {}
    for result in results:
        targets.setdefault(
            result["targetId"],
            {"phpTarget": result["phpTarget"], "laravelMajor": result["laravelMajor"], "required": {}, "exploratory": {}},
        )
        bucket = targets[result["targetId"]][result["classification"]]
        bucket[result["status"]] = bucket.get(result["status"], 0) + 1
    for target_id, target in targets.items():
        name = f"PHP {target['phpTarget']}" if target["laravelMajor"] is None else f"Laravel {target['laravelMajor']} (PHP {target['phpTarget']})"
        required_counts = target["required"]
        exploratory_counts = target["exploratory"]
        lines.append(
            f"| {name} · `{target_id}` | {required_counts.get('passed', 0)}/{required_counts.get('failed', 0)}/{required_counts.get('not_run', 0)} | "
            f"{exploratory_counts.get('passed', 0)}/{exploratory_counts.get('failed', 0)}/{exploratory_counts.get('not_run', 0)} |"
        )

    failed = [result for result in results if result["status"] == "failed"]
    lines += ["", "## Falhas observadas", ""]
    if failed:
        lines += [
            "Os valores completos `expected`/`actual` permanecem no JSON vinculado; abaixo está o resumo por caso.",
            "",
            "| Alvo | Caso | Classe | Esperado | Observado | Evidência |",
            "| --- | --- | --- | --- | --- | --- |",
        ]
        for result in failed:
            lines.append(
                f"| `{result['targetId']}` | `{result['scenarioId']}` | {result['classification']} | "
                f"{_display(result['expected'])} | {_display(result['actual'])} | `{result['evidence']}` |"
            )
    else:
        lines.append("Nenhuma falha consta nas evidências agregadas.")

    not_run = [result for result in results if result["status"] == "not_run"]
    lines += ["", "## Casos não executados nesta matriz", ""]
    if not_run:
        for result in not_run:
            lines.append(
                f"- `{result['targetId']}:{result['scenarioId']}` ({result['classification']}): {result['evidence']}"
            )
    else:
        lines.append("Nenhum caso do manifesto ficou `not_run` neste conjunto de evidências.")

    supplemental = report.get("supplementalEvidence", [])
    if supplemental:
        lines += ["", "## Consolidação complementar da PoC", ""]
        for item in supplemental:
            links = ", ".join(
                f"[`{source}`]({source})" for source in item["evidence"]
            )
            suffix = f" Evidências: {links}." if links else ""
            lines.append(
                f"- **{item['area']} — `{item['state']}`:** {item['summary']}{suffix}"
            )

    lines += [
        "",
        "## Evidências fora da matriz LSP",
        "",
        "- Versões e limites: a matriz foi executada com Phpactor 2026.11.22.0 e runtime PHP 8.4.1; os alvos PHP 7.0–8.6 representam análise por alvo, não execução de cada runtime. PHP 8.6 é somente alvo de análise. Veja o registro detalhado em [evidência US2](evidence/us2.md).",
        "- US1 e desktop: itens ainda não executados estão listados em [desktop](evidence/desktop.md) e [US1](evidence/us1.md).",
        "- US4: regressões de caminhos e cofre foram executadas e registradas em [evidência US4](evidence/us4.md).",
        "- US3 e US5: serviços e integrações estão implementados; smokes e limitações por superfície constam nas evidências vinculadas.",
        "- Desempenho: não usar medições parciais como comparação; o proprietário dispensou a comparação com PhpStorm.",
        "",
        "## Fonte e decisão",
        "",
        f"JSON estruturado: [`{report_json_path.name}`]({report_json_path.name}). Fontes agregadas: "
        + (", ".join(f"`{source}`" for source in report["sources"]) or "nenhuma"),
        "A evidência não recomenda avanço automaticamente. O histórico da decisão e o estado de revisão estão em [decision.md](decision.md).",
        "",
    ]
    return "\n".join(lines)


def _validate_measurements(status: str, measurements: Any) -> list[dict[str, Any]] | None:
    if measurements is None:
        return None
    if status == "not_run":
        raise ValidationInputError("Resultado not_run não pode declarar medições.")
    if not isinstance(measurements, list):
        raise ValidationInputError("Medições devem ser uma lista ou null.")
    validated: list[dict[str, Any]] = []
    for measurement in measurements:
        if not isinstance(measurement, dict):
            raise ValidationInputError("Medição deve ser um objeto.")
        name = measurement.get("name")
        value = measurement.get("value")
        unit = measurement.get("unit")
        if (
            not isinstance(name, str)
            or not name.strip()
            or not isinstance(value, (int, float))
            or isinstance(value, bool)
            or not math.isfinite(value)
            or value < 0
            or not isinstance(unit, str)
            or not unit.strip()
            or re.search(r"\s", unit)
        ):
            raise ValidationInputError("Medição inválida: nome, valor finito e unidade são obrigatórios.")
        validated.append({"name": name, "value": value, "unit": unit})
    return validated


def _load_raw_results(
    evidence_dir: Path,
) -> tuple[dict[tuple[str, str], dict[str, Any]], set[str]]:
    if not evidence_dir.is_dir():
        raise ValidationInputError("Diretório de evidências não encontrado.")
    collected: dict[tuple[str, str], dict[str, Any]] = {}
    sources: set[str] = set()
    for path in sorted(evidence_dir.rglob("*.json")):
        document = _read_json(path)
        rows = document.get("results")
        if rows is None:
            continue
        if not isinstance(rows, list):
            raise ValidationInputError(f"A lista results em {path.name} é inválida.")
        if not rows:
            continue
        source = _safe_evidence_path(path)
        sources.add(source)
        tool = document.get("tool", document.get("phpactor"))
        for row in rows:
            if not isinstance(row, dict):
                raise ValidationInputError(f"Resultado inválido em {path.name}.")
            target = row.get("target", row.get("targetId"))
            case = row.get("case", row.get("scenarioId"))
            if not isinstance(target, str) or not isinstance(case, str):
                raise ValidationInputError(f"Resultado sem identidade em {path.name}.")
            identity = (target, case)
            if identity in collected:
                raise ValidationInputError(f"Resultado duplicado para {target}:{case}.")
            collected[identity] = {**row, "_source": source, "_tool": tool}
    return collected, sources


def aggregate(
    manifest_path: Path,
    evidence_dir: Path,
    environment_path: Path,
    supplemental_path: Path | None = None,
) -> tuple[dict[str, Any], int]:
    manifest = _read_json(manifest_path)
    environment = _read_json(environment_path)
    targets = manifest.get("targets")
    cases = manifest.get("cases")
    if not isinstance(targets, list) or not isinstance(cases, list):
        raise ValidationInputError("Manifesto não contém targets e cases válidos.")

    fingerprint = environment.get("fingerprint")
    if not isinstance(fingerprint, str) or not re.fullmatch(r"[0-9a-f]{64}", fingerprint):
        raise ValidationInputError("Fingerprint do inventário ausente ou inválido.")
    if _fingerprint(environment) != fingerprint:
        raise ValidationInputError("Fingerprint do inventário não corresponde aos dados observados.")
    versions = environment.get("versions")
    if not isinstance(versions, dict):
        raise ValidationInputError("EnvironmentSnapshot.versions deve ser um objeto.")

    case_by_id: dict[str, dict[str, Any]] = {}
    for case in cases:
        if not isinstance(case, dict) or not isinstance(case.get("id"), str):
            raise ValidationInputError("Manifesto contém caso sem id válido.")
        if case["id"] in case_by_id:
            raise ValidationInputError(f"Caso duplicado no manifesto: {case['id']}.")
        if case.get("classification") not in CLASSIFICATIONS:
            raise ValidationInputError(f"Classificação inválida para {case['id']}.")
        case_by_id[case["id"]] = case

    raw, sources = _load_raw_results(evidence_dir)
    results: list[dict[str, Any]] = []
    expected_ids: set[tuple[str, str]] = set()
    for target in targets:
        if not isinstance(target, dict) or not isinstance(target.get("id"), str):
            raise ValidationInputError("Manifesto contém target sem id válido.")
        target_id = target["id"]
        case_ids = target.get("caseIds")
        if not isinstance(case_ids, list):
            raise ValidationInputError(f"Target {target_id} não contém caseIds.")
        for case_id in case_ids:
            if case_id not in case_by_id:
                raise ValidationInputError(f"Caso {case_id} não declarado no manifesto.")
            case = case_by_id[case_id]
            identity = (target_id, case_id)
            expected_ids.add(identity)
            observed = raw.get(identity)
            if observed is None:
                status = "not_run"
                actual = None
                evidence = f"Nenhuma evidência bruta encontrada para {target_id}:{case_id}."
                measurements = None
                incident = False
            else:
                status = observed.get("status")
                classification = observed.get("classification")
                if status not in STATUSES:
                    raise ValidationInputError(f"Status inválido para {target_id}:{case_id}.")
                if classification != case["classification"]:
                    raise ValidationInputError(f"Classificação diverge da matriz em {target_id}:{case_id}.")
                actual = observed.get("actual")
                evidence = observed["_source"]
                measurements = _validate_measurements(status, observed.get("measurements"))
                incident = observed.get("securityIncident", observed.get("security_incident", False))
                if not isinstance(incident, bool):
                    raise ValidationInputError(f"securityIncident inválido em {target_id}:{case_id}.")
            results.append(
                {
                    "targetId": target_id,
                    "phpTarget": target.get("phpTarget"),
                    "laravelMajor": target.get("laravelMajor"),
                    "fixture": target.get("directory"),
                    "scenarioId": case_id,
                    "scenario": case["scenario"],
                    "tool": redact_value(observed.get("_tool")) if observed else None,
                    "attempts": redact_value(observed.get("confirmatoryRuns")) if observed else None,
                    "status": status,
                    "classification": case["classification"],
                    "expected": redact_value(
                        (observed.get("expected") if observed else None) or case["expected"]
                    ),
                    "actual": redact_value(actual),
                    "evidence": evidence,
                    "measurements": measurements,
                    "securityIncident": incident,
                }
            )

    unexpected = set(raw) - expected_ids
    if unexpected:
        target_id, case_id = sorted(unexpected)[0]
        raise ValidationInputError(f"Resultado não previsto na matriz: {target_id}:{case_id}.")

    counts = {
        status: sum(result["status"] == status for result in results)
        for status in sorted(STATUSES)
    }
    report = {
        "schemaVersion": 1,
        "generatedAt": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "environment": {"fingerprint": fingerprint, "versions": versions},
        "sources": sorted(sources),
        "summary": {
            "total": len(results),
            "counts": counts,
            "byClassification": _counts_by_classification(results),
            "securityIncidents": sum(result["securityIncident"] for result in results),
            "blocking": blocks_recommendation(results),
        },
        "results": results,
        "supplementalEvidence": _load_supplemental(supplemental_path),
    }
    report["validationExitCode"] = exit_code(results)
    return report, report["validationExitCode"]


def write_json(path: Path, report: dict[str, Any]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    encoded = json.dumps(report, ensure_ascii=False, indent=2) + "\n"
    descriptor, temporary_name = tempfile.mkstemp(prefix=f".{path.name}.", dir=path.parent)
    try:
        with os.fdopen(descriptor, "w", encoding="utf-8") as stream:
            stream.write(encoded)
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(temporary_name, path)
    except Exception:
        try:
            os.unlink(temporary_name)
        except OSError:
            pass
        raise


def write_text(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    descriptor, temporary_name = tempfile.mkstemp(prefix=f".{path.name}.", dir=path.parent)
    try:
        with os.fdopen(descriptor, "w", encoding="utf-8") as stream:
            stream.write(content)
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(temporary_name, path)
    except Exception:
        try:
            os.unlink(temporary_name)
        except OSError:
            pass
        raise


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--matrix", type=Path, required=True, help="manifesto congelado da PoC")
    parser.add_argument(
        "--evidence-dir",
        type=Path,
        default=ROOT / "docs/poc/evidence",
        help="diretório de JSONs brutos com listas results",
    )
    parser.add_argument(
        "--environment",
        type=Path,
        default=ROOT / "docs/poc/environment.json",
        help="EnvironmentSnapshot usado para associar o fingerprint",
    )
    parser.add_argument(
        "--supplemental-evidence",
        type=Path,
        help="consolidação redigida de evidências complementares, relativa a docs/poc",
    )
    parser.add_argument("--output", type=Path, required=True, help="destino JSON agregado")
    parser.add_argument("--markdown", type=Path, help="destino do relatório Markdown (padrão: sidecar .md)")
    args = parser.parse_args()
    try:
        report, status = aggregate(
            args.matrix,
            args.evidence_dir,
            args.environment,
            args.supplemental_evidence,
        )
        write_json(args.output, report)
        markdown_path = args.markdown or args.output.with_suffix(".md")
        write_text(markdown_path, render_markdown(report, args.output))
    except (OSError, ValidationInputError) as error:
        print(f"Validação incompleta: {error}", file=sys.stderr)
        return 2
    return status


if __name__ == "__main__":
    raise SystemExit(main())
