"""Read cargo test --bin freefall-demo production_path -- --nocapture output."""

import json
import sys
from collections import defaultdict

samples = defaultdict(list)
rows = []
for line in sys.stdin:
    if line.startswith("CANCEL_US "):
        samples["cancel"].append(int(line.split()[1]) / 1000)
    if not line.startswith("TRIAL "):
        continue
    row = json.loads(line[6:])
    rows.append(row)
    timeline = row["timeline_us"]
    if timeline[-1][0] != "Complete":
        continue
    first = row["proposal_us"][0]
    samples["submit_to_decision_metric"].append(row["decision_metric_us"] / 1000)
    samples["decision_metric_to_proposal"].append(
        (first - row["decision_metric_us"]) / 1000
    )
    samples["submit_to_proposal"].append(first / 1000)
    samples["total"].append(timeline[-1][1] / 1000)
    samples["decision_http"].append(row["stages_ms"][0])
    samples["planner_http"].extend(row["stages_ms"][1:])
    for i, key in enumerate(("apply_ns", "verify_ns")):
        samples[key[:-3]].extend(ns / 1e6 for ns in row[key])
    verified = [us for stage, us in timeline if stage == "Verified"]
    for prev, nxt in zip(verified[:-1], row["proposal_us"][1:], strict=True):
        samples["verified_to_next_proposal"].append((nxt - prev) / 1000)


def distribution(seq):
    v = sorted(seq)
    return {
        "n": len(v),
        "p50": v[len(v) // 2],
        "p95": v[len(v) * 95 // 100],
        "max": v[-1],
    }


print(
    json.dumps(
        {
            "ms": {key: distribution(values) for key, values in samples.items()},
            "trials": rows,
        },
        indent=2,
    )
)
