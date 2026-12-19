"""Gera um relatório local e compara com outra execução na mesma máquina."""
import argparse
import csv
import io
import json
import math
import os
import platform
import statistics
import subprocess
import tempfile
from datetime import datetime, timezone
from pathlib import Path

from compare import prepare

ROOT = Path(__file__).resolve().parents[1]
COUNTS = (0, 100, 10_000, 50_000, 100_000)
# Metas propostas, em milissegundos salvo onde indicado pelo nome.
GOALS = {"read_100000_ms": 500, "first_items_ms": 50, "window_ms": 200,
         "scroll_p50_ms": 1000 / 120, "filter_p95_ms": 16,
         "idle_cpu_pct": 1, "rss_mib": 100}


def run(*args, timeout=120):
    return subprocess.check_output(args, cwd=ROOT, text=True, timeout=timeout).strip()


def readings(binary, folder, count):
    data = run(binary, "--bench", folder)
    rows = list(csv.DictReader(io.StringIO(data)))
    if len(rows) != 12:
        raise ValueError("Número incorreto de rodadas")
    for number, row in enumerate(rows):
        if int(row["rodada"]) != number or int(row["itens"]) != count:
            raise ValueError("Rodada ou quantidade de arquivos incorreta")
        total = float(row["total_ms"])
        first = float(row["primeiro_lote_ms"] or 0)
        if not math.isfinite(total) or not 0 <= first <= total or (count and not row["primeiro_lote_ms"]):
            raise ValueError("Tempo de leitura inválido")
    metrics = {f"read_{count}_ms": statistics.median(float(r["total_ms"]) for r in rows[1:])}
    if count:
        metrics[f"first_{count}_ms"] = statistics.median(float(r["primeiro_lote_ms"]) for r in rows[1:])
    return metrics, rows


def ui_metrics(raw):
    metrics = {name: raw[name] for name in ("window_ms", "first_items_ms", "idle_cpu_pct", "rss_mib")}
    for key, count in (("scroll", 120), ("handler", 24), ("filter", 24)):
        values = sorted(raw[f"{key}_ms"])
        if len(values) != count or any(v < 0 or not math.isfinite(v) for v in values):
            raise ValueError(f"Amostras inválidas de {key}")
        metrics[f"{key}_p50_ms"] = statistics.median(values)
        metrics[f"{key}_p95_ms"] = values[math.ceil(.95 * len(values)) - 1]
        metrics[f"{key}_max_ms"] = max(values)
    if any(value < 0 or not math.isfinite(value) for value in metrics.values()):
        raise ValueError("Medição de interface inválida")
    return metrics


def regressions(metrics, baseline, tolerance):
    if metrics.keys() != baseline.keys():
        raise ValueError("Compare relatórios com os mesmos cenários")
    # Evitar ruído de microssegundos, escalonamento da CPU e picos isolados.
    failures = []
    for key, value in metrics.items():
        if key.endswith("_max_ms"):
            continue
        previous = baseline[key]
        margin = max(previous * tolerance, 0.25 if key == "idle_cpu_pct" else 1.0)
        if value > previous + margin:
            failures.append(f"{key} passou de {previous:.3f} para {value:.3f}")
    return failures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ui", action="store_true", help="Abre uma janela real por alguns segundos")
    parser.add_argument("--quality", choices=("balanced", "fast", "high"), default="balanced")
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--tolerance", type=float, default=.25)
    parser.add_argument("--strict", action="store_true", help="Falha também quando uma meta proposta não é atingida")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    if not args.ui and args.quality != "balanced":
        parser.error("--quality requer --ui")
    if not math.isfinite(args.tolerance) or args.tolerance < 0:
        parser.error("Informe uma tolerância não negativa")
    now = datetime.now(timezone.utc)
    output = args.output or ROOT / "target/performance" / f"{now:%Y%m%dT%H%M%S%fZ}.json"
    if output.exists():
        parser.error("Escolha outro arquivo de saída para preservar as medições anteriores")
    baseline = json.loads(args.baseline.read_text()) if args.baseline else None
    if baseline and ("ui" in baseline) != args.ui:
        parser.error("Use o mesmo modo de janela da referência (--ui ou sem --ui)")
    subprocess.run(["cargo", "build", "--release", "--locked"], cwd=ROOT, check=True)
    metadata = json.loads(run("cargo", "metadata", "--format-version", "1", "--no-deps"))
    binary = Path(metadata["target_directory"]) / "release/rustfiles"
    metrics = {}
    environment = {"system": platform.platform(), "cpu": next((line.split(":")[-1].strip()
        for line in Path("/proc/cpuinfo").read_text().splitlines() if line.startswith("model name")), platform.machine()),
        "storage": run("stat", "-f", "-c", "%T", tempfile.gettempdir()), "profile": "release"}
    report = {"utc": now.isoformat(), "environment": environment, "metrics": metrics, "samples": {},
              "commit": run("git", "rev-parse", "HEAD"), "dirty": bool(run("git", "status", "--porcelain"))}
    report["goals"] = GOALS
    with tempfile.TemporaryDirectory(prefix="rustfiles-bench-") as temp:
        for count in COUNTS:
            folder = Path(temp) / str(count)
            prepare(folder, count)
            summary, raw = readings(binary, folder, count)
            report["samples"][str(count)] = raw
            metrics.update(summary)
        if args.ui:
            env = dict(os.environ, RUSTFILES_BENCH_QUALITY=args.quality)
            raw = json.loads(subprocess.check_output(
                [binary, "--bench-ui", Path(temp) / "10000"], env=env, cwd=ROOT, timeout=45))
            if raw["quality"].lower() != args.quality:
                raise ValueError("Qualidade gráfica diferente da solicitada")
            # Os relatórios anteriores usavam sempre o modo equilibrado.
            if args.quality != "balanced":
                environment.update(quality=args.quality, shader_ready=raw["shader_ready"])
            if raw["items"] != 10_000:
                raise ValueError("Quantidade inesperada na janela de teste")
            environment.update(width=raw["width"], height=raw["height"], desktop=os.getenv("XDG_CURRENT_DESKTOP"))
            report["ui"] = raw
            metrics.update(ui_metrics(raw))
    output.parent.mkdir(exist_ok=True, parents=True)
    with output.open("x", encoding="utf-8") as file:
        json.dump(report, file, indent=2, allow_nan=False)
    print(output)
    failures = []
    for name, value in metrics.items():
        missed = name in GOALS and value > GOALS[name]
        print(f"{name:24} {value:9.3f}" + (f"  acima da meta de {GOALS[name]:.3f}" if missed else ""))
        if missed and args.strict:
            failures.append(name)
    if baseline:
        if baseline["environment"] != environment:
            parser.error("Ambientes diferentes. Confira CPU, sistema, armazenamento e janela.")
        failures.extend(regressions(metrics, baseline["metrics"], args.tolerance))
    if failures:
        raise SystemExit("Falha nas verificações de desempenho\n" + "\n".join(failures))


if __name__ == "__main__":
    main()
