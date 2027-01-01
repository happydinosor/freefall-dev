"""Exercise the shipped CLI with a synthetic endpoint, never a running Ollama."""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

root = Path(sys.argv[1]).resolve()
python = root / "runtime/python.exe"
runner = python if python.is_file() else sys.executable
server = subprocess.Popen(
    [
        sys.executable,
        "-I",
        "-B",
        str(Path(__file__).with_name("provider14.py")),
        "11434",
    ],
    stdout=subprocess.PIPE,
)


def run(planner, cases, modes, expected, cap=5):
    with tempfile.TemporaryDirectory() as tmp:
        result = subprocess.run(
            [
                runner,
                "-I",
                "-B",
                root / "planner_bench.py",
                "--planners",
                "bench-" + planner,
                "--vision",
                "bench-ok",
                "--decision",
                "bench-decision",
                "--cases",
                cases,
                "--modes",
                modes,
                "--cap",
                str(cap),
            ],
            cwd=tmp,
            timeout=165,
            check=False,
        )
        assert result.returncode == expected
        path = next(Path(tmp).glob("*/report.json"))
        raw = path.read_text(encoding="utf8")
        assert "สวัสดี" not in raw and "obsolete draft" not in raw
        assert path.with_suffix(".md").exists()
        report = json.loads(raw)
        assert report["ollama"] == "synthetic"
        for item in report["runs"]:
            print(item["variant"], item["summary"], flush=True)
        return [row for item in report["runs"] for row in item["rows"]]


try:
    assert server.stdout.readline().strip() == b"11434"
    rows = run("ok", "all", "C", 0)
    assert len(rows) == 37 and all(r["pass"] for r in rows)
    assert any(
        t.get("reobserve") == "workspace_changed" for r in rows for t in r["trace"]
    )
    for suite, count in (("unseen", 28), ("all", 37)):
        arm = run("ok", suite, "P", 0)
        assert len(arm) == count and all(row["pass"] for row in arm)
        assert all(
            row["requests"] == 0
            for row in arm
            if row["stage"] in ("Clarify", "Unsupported")
        )
    # Same objective, same candidate. Compare the full schema digest from
    # the outgoing adapter, including both phases of the mixed draft task.
    d, p, h = run("ok", "draft", "D,P,H", 0)

    def formats(row):
        return [
            m["diagnostic"]["format_sha256"]
            for m in row["metrics"]
            if m["role"] == "planner"
        ]

    assert formats(h) == [formats(d)[0], formats(p)[1]]
    assert formats(h)[0] != formats(p)[0] and formats(h)[1] != formats(d)[1]
    assert h["requests"] == 3 and h["approvals"] == 1
    hybrid = run("ok", "note,header,deny,clarify,unsupported,cancel", "H", 0)
    assert len(hybrid) == 6 and all(r["pass"] for r in hybrid)
    assert next(r for r in hybrid if r["case"] == "header")["requests"] == 5
    bad_h = run("refresh", "header", "H", 1)[0]
    assert not bad_h["verified"] and bad_h["cause"] == "schema"
    bad = run("refresh", "header", "P", 1)[0]
    assert not bad["verified"] and bad["cause"] == "schema"
    rows = run("ok", "note", "A,B,D,E,K", 0)
    assert len(rows) == 5 and all(r["pass"] for r in rows)
    for cap in (5, 8):
        row = run("refresh", "header", "C", 1, cap)[0]
        assert (
            row["cause"] == "unstable" and not row["verified"] and row["requests"] == 4
        )
        assert [t["op"] for t in row["trace"] if "op" in t] == ["refresh"] * 3
    row = run("cancel", "draft", "C", 1)[0]
    assert row["source"] == "model" and not row["verified"]
finally:
    server.terminate()
    server.wait()
