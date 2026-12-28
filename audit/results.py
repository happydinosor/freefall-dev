"""Summarize fixed-field records only. Durations in milliseconds."""

import json
from pathlib import Path

root = Path(__file__).parent / "evidence"
raw = json.loads((root / "matrix.json").read_text())
local = json.loads((root / "local.json").read_text())
soak = [
    json.loads(line) for line in (root / "endurance.jsonl").read_text().splitlines()
]


def summarize(values):
    v = sorted(values)
    return [len(v), *[v[len(v) * p // 100] for p in (50, 95, 99)], v[-1]]


result = {}
for group in ("fresh_children", "500", "100", "0", "image", "audio", "corrections"):
    rows = raw[group]
    for field in rows[0]:
        if isinstance(rows[0][field], (float, int)):
            result[group + "_" + field] = summarize([r[field] for r in rows])
result["fresh_first"] = summarize(
    [r["first"]["proposal"] for r in raw["fresh_children"]]
)
result["title"] = summarize(local["title_ms"])
result["barrier"] = summarize([t for r in soak for t in r["barriers_ms"]])
for group in ("brain", "driver"):
    for key in ("rss", "threads", "fds", "cpu_s"):
        v = [r[group][key] for r in soak[:-1]]
        result[group + "_" + key] = {
            "first": v[0],
            "last": v[-1],
            "min": min(v),
            "max": max(v),
        }
assert result["barrier"][0] == soak[-1]["cancelled"]
for gap in ("500", "100"):
    result["isolated_" + gap] = summarize(
        json.loads((root / "tasks.json").read_text())[gap]
    )
print(json.dumps(result, indent=2))
