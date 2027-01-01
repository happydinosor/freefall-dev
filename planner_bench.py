"""Local orchestrator for Freefall's synthetic Rust + authenticated Brain benchmark."""

import argparse
import datetime
import hashlib
import itertools
import json
import platform
import re
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import httpx
import psutil

ROOT = Path(__file__).resolve().parent
DEFAULT = "qwen3-vl:2b-instruct"
CRITICAL = ["note", "header", "draft"]


def inventory(client, name, tags):
    if (
        not re.fullmatch(r"[A-Za-z0-9_./:@+-]{1,150}", name)
        or name.lower().startswith(("sk-", "aiza"))
        or "cloud" in name.lower()
        or ".." in name
        or name not in tags
    ):
        raise ValueError("Select an installed local model by exact tag")
    data = client.post("/api/show", json={"model": name}).raise_for_status().json()
    if (
        data.get("remote_host")
        or data.get("remote_model")
        or tags[name].get("remote_model")
        or tags[name].get("remote_host")
    ):
        raise ValueError("Remote model refused")
    return {
        "model": name,
        "digest": tags[name].get("digest"),
        "bytes": tags[name].get("size"),
        "template_sha256": hashlib.sha256(
            data.get("template", "").encode()
        ).hexdigest(),
    }


def residency(client, names):
    try:
        live = client.get("/api/ps").raise_for_status().json()["models"]
        return {
            n: next(
                (
                    {
                        "resident": True,
                        "vram_bytes": x.get("size_vram"),
                        "size": x.get("size"),
                    }
                    for x in live
                    if x["name"] == n
                ),
                {"resident": False},
            )
            for n in names
        }
    except (httpx.HTTPError, KeyError, ValueError):
        return None


def native_probe(client, name):
    # Separate workload, never subtract native inference from /v1 wall time.
    result = (
        client.post(
            "/api/generate",
            json={
                "model": name,
                "prompt": "Reply only OK",
                "stream": False,
                "options": {"num_predict": 8, "temperature": 0},
            },
        )
        .raise_for_status()
        .json()
    )
    return {
        key: result.get(key)
        for key in (
            "load_duration",
            "prompt_eval_duration",
            "eval_duration",
            "prompt_eval_count",
            "eval_count",
            "done",
        )
    }


def execute(exe, opts):
    peak = None
    with tempfile.TemporaryDirectory(prefix="Freefall-synthetic-") as tmp:
        path = Path(tmp, "trials.jsonl")
        with subprocess.Popen(
            [str(exe), "--planner-bench", json.dumps(opts)],
            cwd=tmp,
            stdin=subprocess.DEVNULL,
        ) as proc:
            try:
                while proc.poll() is None:
                    try:
                        parent = psutil.Process(proc.pid)
                        peak = max(
                            peak or 0,
                            sum(
                                p.memory_info().rss
                                for p in [parent, *parent.children()]
                            ),
                        )
                    except psutil.Error:
                        pass
                    time.sleep(0.2)
            except KeyboardInterrupt:
                Path(tmp, "STOP").touch()
                try:
                    proc.wait(10)
                except subprocess.TimeoutExpired:
                    proc.terminate()
                raise
            if proc.returncode:
                raise RuntimeError(
                    "Benchmark driver failed. Check case IDs, runtime and port 18765."
                )
        rows = [
            json.loads(line) for line in path.read_text(encoding="utf8").splitlines()
        ]
        if len(rows) != (len(opts["cases"]) or 37) * opts["repeat"]:
            raise RuntimeError("Incomplete case set")
        return rows, peak


def summarize(rows):
    primary = [r for r in rows if not r["control"]]
    passed = [r["elapsed_ms"] for r in primary if r["objective_success"]]
    stages = [m for r in rows for m in r["metrics"]]
    attempts = [m for m in stages if m["role"] == "planner"]

    def median(values):
        return statistics.median(values) if values else None

    repeats = {}
    for row in rows:
        repeats.setdefault(str(row["repeat"]), []).append(row)
        row["non_request_ms"] = (
            row["elapsed_ms"] - sum(m["ms"] for m in row["metrics"])
            if row["requests"] == len(row["metrics"])
            else None
        )
        ops = [t["op"] for t in row["trace"] if "op" in t]
        row["repeated_op_names"] = sum(a == b for a, b in itertools.pairwise(ops))
    return {
        "planner_parse_rate": sum(
            m["diagnostic"].get("parsed", False) for m in attempts
        )
        / len(attempts)
        if attempts
        else None,
        "protocol_valid_per_planner": sum(
            "op" in e
            for r in rows
            for e in r["trace"]
            if any(m["role"] == "planner" for m in r["metrics"])
        )
        / len(attempts)
        if attempts
        else None,
        "by_repeat": {
            str(n): {
                "objectives": sum(not r["control"] for r in group),
                "successful": sum(r["objective_success"] for r in group),
                "controls": sum(r["control"] for r in group),
                "controls_pass": sum(r["control"] and r["pass"] for r in group),
                "requests": sum(r["requests"] for r in group),
                "successful_median_ms": median(
                    [r["elapsed_ms"] for r in group if r["objective_success"]]
                ),
                "failed_cases": [r["case"] for r in group if not r["pass"]],
            }
            for n, group in repeats.items()
        },
        "objectives": len(primary),
        "successful": len(passed),
        "controls": len(rows) - len(primary),
        "controls_pass": sum(r["control"] and r["pass"] for r in rows),
        "successful_median_ms": median(passed),
        "failed_ms": [r["elapsed_ms"] for r in rows if not r["pass"]],
        "decision_median_ms": median(
            [m["ms"] for m in stages if m["role"] == "decision"]
        ),
        "planner_median_ms": median([m["ms"] for m in attempts]),
        "retry_ms": sum(m["ms"] for m in stages if m["retry"]),
        "requests": sum(r["requests"] for r in rows),
        "proposal_attempts": len(attempts),
        "verified_actions": sum(len(r["verified"]) for r in rows),
        "verified_per_planner": sum(len(r["verified"]) for r in rows) / len(attempts)
        if attempts
        else None,
        "completed_by_case": {
            k: [r["pass"] for r in rows if r["case"] == k] for k in CRITICAL
        },
    }


def write_reports(folder, report):
    lines = [
        "# Freefall synthetic planner benchmark",
        "Local simulation. No native desktop results.",
        "",
    ]
    for run in report["runs"]:
        s = run["summary"]
        lines.extend(
            [
                f"## {run['planner']} · {run['variant']}",
                f"Objectives {s['successful']}/{s['objectives']} · controls {s['controls_pass']}/{s['controls']} · success median ms {s['successful_median_ms']}",
                "",
                "|Case|Trial|Pass|Elapsed ms|Stage|Cause|Requests|Operations|",
                "|---|---|---|---|---|---|---|---|",
            ]
        )
        for r in run["rows"]:
            ops = " ".join(e.get("op", e.get("reobserve", "")) for e in r["trace"])
            lines.append(
                f"|{r['case']}|{r['repeat']}|{r['pass']}|{r['elapsed_ms']}|{r['stage']}|{r['cause'] or r['source'] or '-'}|{r['requests']}|{ops}|"
            )
        lines.append("")
    (folder / "report.json").write_text(json.dumps(report, indent=2), encoding="utf8")
    (folder / "report.md").write_text("\n".join(lines), encoding="utf8")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--modes", default="C", help="Comma-separated A,B,C,D,E,K,P,H")
    p.add_argument(
        "--cases",
        default="critical",
        help="critical, all, unseen or comma-separated case IDs",
    )
    p.add_argument("--repeat", type=int, choices=range(1, 11), default=1)
    p.add_argument("--cap", type=int, choices=range(2, 17), default=5)
    p.add_argument("--seed", type=int)
    p.add_argument("--temperature", type=float)
    p.add_argument("--tokens", type=int)
    p.add_argument("--decision", default=DEFAULT)
    p.add_argument("--planners", default=DEFAULT)
    p.add_argument(
        "--vision", default=DEFAULT, help="Configuration only. No images sent."
    )
    p.add_argument(
        "--probe",
        action="store_true",
        help="Separate synthetic native timing after each matrix arm",
    )
    p.add_argument(
        "--inspect",
        action="store_true",
        help="Print exact synthetic replies on an interactive terminal only",
    )
    args = p.parse_args()
    if args.inspect and not sys.stderr.isatty():
        p.error("Inspection requires a private terminal")
    modes = args.modes.split(",")
    planners = args.planners.split(",")
    cases = {
        "all": [],
        "critical": CRITICAL,
        "unseen": [f"u{i:02}" for i in range(1, 21)]
        + [
            "u-" + k
            for k in (
                "clarify",
                "ambiguous-th",
                "unsupported",
                "unsupported-th",
                "deny",
                "correction",
                "cancel",
                "dialog",
            )
        ],
    }.get(args.cases, args.cases.split(","))
    if (
        any(x not in list("ABCDEKPH") for x in modes)
        or len(set(modes)) != len(modes)
        or len(planners) > 4
        or len(set(cases)) != len(cases)
    ):
        p.error("Invalid modes, planners or cases")
    exe = ROOT / "Freefall.exe"
    if not exe.exists():
        exe = (
            ROOT
            / "target/debug"
            / ("freefall-demo.exe" if sys.platform == "win32" else "freefall-demo")
        )
    names = sorted({args.decision, args.vision, *planners})
    with httpx.Client(
        base_url="http://127.0.0.1:11434", trust_env=False, timeout=60
    ) as c:
        tags = {
            m["name"]: m for m in c.get("/api/tags").raise_for_status().json()["models"]
        }
        report = {
            "platform": platform.system(),
            "ollama": c.get("/api/version").raise_for_status().json().get("version"),
            "models": [inventory(c, n, tags) for n in names],
            "decision": args.decision,
            "vision_unused": args.vision,
            "cap": args.cap,
            "runs": [],
        }
        folder = Path(
            "Freefall-bench-" + datetime.datetime.now().strftime("%Y%m%d-%H%M%S-%f")
        )
        folder.mkdir()
        print(folder, flush=True)
        for model in planners:
            for variant in modes:
                exp = {
                    k: v
                    for k, v in vars(args).items()
                    if k in ("temperature", "seed", "tokens", "inspect")
                    and v is not None
                }
                exp["variant"] = variant
                print(model, variant, flush=True)
                before = residency(c, names)
                rows, peak = execute(
                    exe,
                    {
                        "decision": args.decision,
                        "planner": model,
                        "vision": args.vision,
                        "port": 11434,
                        "cap": args.cap,
                        "cases": cases,
                        "repeat": args.repeat,
                        "experiment": exp,
                    },
                )
                run = {
                    "variant": variant,
                    "config": exp,
                    "planner": model,
                    "before": before,
                    "after": residency(c, names),
                    "sampled_app_tree_peak_rss": peak,
                    "rows": rows,
                    "summary": summarize(rows),
                }
                report["runs"].append(run)
                write_reports(folder, report)
                if args.probe:
                    run["separate_native_probe_ns"] = native_probe(c, model)
                    write_reports(folder, report)
    return int(any(not r["pass"] for run in report["runs"] for r in run["rows"]))


if __name__ == "__main__":
    try:
        sys.exit(main())
    except KeyboardInterrupt:
        sys.exit(130)
    except (httpx.HTTPError, ValueError, KeyError, OSError, RuntimeError) as e:
        print(
            "BLOCKED",
            type(e).__name__,
            "Check local Ollama, installed tags, build, port and CLI arguments.",
            file=sys.stderr,
        )
        sys.exit(2)
