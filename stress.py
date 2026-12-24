"""Developer-only synthetic runner. No bridge, device enumeration or live adapters."""

import argparse
import asyncio
import base64
import html
import json
import os
import subprocess
import time
from pathlib import Path
from unittest.mock import patch

import psutil

import brain
from brain import voice


def percentiles(samples):
    values = sorted(samples)
    return [values[len(values) * p // 100] for p in (50, 95, 99)]


async def soak(args, profile, fps, partial, capacity, context):
    jpeg = base64.b64encode(
        (brain.ROOT / "upstream/clients/core/fixtures/frame.jpg").read_bytes()
    ).decode()
    audio = voice.Buffer(capacity)
    frames = asyncio.Queue(1)
    db = brain.Ledger(":memory:")
    counters = {
        "audio": 0,
        "partial": 0,
        "merged": 0,
        "frames": 0,
        "requests": 0,
        "completed": 0,
        "feedback_muted": 0,
        "checks": 0,
    }
    proc = psutil.Process()
    rss = peak = proc.memory_info().rss
    start = time.monotonic()
    cpu = time.process_time()
    end = start + args.seconds / 4
    stops = []
    speaking = False
    fixture = {"name": "Fixture", "url": ""}

    def fake(p, url, key, prompt):
        assert p == fixture and not url and not key
        counters["requests"] += 1
        return brain.FakeProvider(script=prompt, chunk=16, delay_s=args.delay_ms / 1000)

    async def produce():
        nonlocal peak
        frame_at = transcribe_at = start
        while (now := time.monotonic()) < end:
            if speaking:
                counters["feedback_muted"] += 1
            else:
                audio.callback(bytes(1280), 640, None, False)
                block = audio.read()
                assert block is not None
                counters["checks"] += 1
                counters["audio"] += 1
                if now >= transcribe_at:
                    await voice.Fixture().decode(
                        {"language": "auto"}, block, 16000, False
                    )
                    counters["partial"] += 1
                    transcribe_at = now + partial / 1000
            if now >= frame_at:
                peak = max(peak, proc.memory_info().rss)
                if frames.full():
                    frames.get_nowait()
                    counters["merged"] += 1
                counters["frames"] += 1
                frames.put_nowait(counters["frames"])
                frame_at = now + 1 / fps
            await asyncio.sleep(1 / args.hz)

    async def consume():
        nonlocal speaking
        iteration = 0
        latest = None
        while time.monotonic() < end or iteration < 2:
            if not frames.empty():
                latest = frames.get_nowait()
            if latest is None:
                return
            text = await voice.Fixture().decode(
                {"language": "auto"}, bytes(1280), 16000, True
            )
            req = {
                "op": "run",
                "profiles": [fixture] * 2,
                "vision": fixture,
                "local": True,
                "text": text,
                "fixture": 0,
                "limits": {"context": context},
                "image": {"id": latest, "size": [1280, 800], "jpeg": jpeg},
            }
            cancel = iteration % 3 == 0
            preview = []
            stamp = None

            async def emit(kind, data, preview=preview, cancel=cancel):
                nonlocal stamp
                if kind == "preview":
                    preview.append(data["frame"])
                if cancel and kind == "stage" and data["role"] == "planner":
                    stamp = time.perf_counter_ns()
                    asyncio.current_task().cancel()
                    await asyncio.sleep(0)

            try:
                await asyncio.create_task(brain.process(req, emit, db, None))
            except asyncio.CancelledError:
                if stamp is None:
                    raise
                stops.append(time.perf_counter_ns() - stamp)
                assert not preview
            else:
                assert not cancel and preview == [latest]
                counters["completed"] += 1
                speaking = True
                await asyncio.sleep(0.05)
                speaking = False
            counters["checks"] += 1
            iteration += 1
            await asyncio.sleep(0.02)

    try:
        with patch.object(brain, "adapter", fake):
            async with asyncio.TaskGroup() as group:
                group.create_task(produce())
                group.create_task(consume())
    finally:
        db.db.close()
    assert stops and counters["completed"] and audio.blocks.empty()
    duration = time.monotonic() - start
    final = proc.memory_info().rss
    return dict(
        profile=profile,
        **counters,
        elapsed_s=round(duration, 3),
        cpu_pct=round((time.process_time() - cpu) * 100 / duration, 2),
        rss_delta=final - rss,
        peak_growth=max(peak, final) - rss,
        cancellations=len(stops),
        cancel_ns=percentiles(stops),
    )


def office():
    """Closed in-memory reference tasks, deliberately outside the agent action schema."""
    cases = [
        ("rename", ["rename"], ("draft-2", "A1", False, False)),
        ("navigate_cell", ["right", "down"], ("draft", "B2", False, False)),
        ("format", ["right", "down", "select", "bold"], ("draft", "B2", True, True)),
        ("correct", ["right", "left", "select"], ("draft", "A1", True, False)),
    ]
    for name, steps, goal in cases:
        start = time.perf_counter_ns()
        filename = "draft"
        x = y = 0
        selected = bold = False
        for op in steps:
            if op == "rename":
                filename = "draft-2"
            elif op == "select":
                selected = True
            elif op == "bold" and selected:
                bold = True
            elif op in ("right", "left", "down"):
                x += (op == "right") - (op == "left")
                y += op == "down"
                selected = False
            else:
                raise AssertionError("unsupported")
            assert x in (0, 1) and y in (0, 1)
        assert (filename, "AB"[x] + str(y + 1), selected, bold) == goal
        yield {
            "task": name,
            "steps": len(steps),
            "elapsed_ns": time.perf_counter_ns() - start,
        }


def dashboard(report):
    parts = [
        """<!doctype html><meta charset=utf-8><title>Freefall · Stress</title>
<style>:root{color-scheme:light dark}body{max-width:65em;margin:auto;padding:2em;font:16px system-ui}
th,td{padding:.5em;text-align:right;border-bottom:1px solid #8886}table{width:100%;font-variant-numeric:tabular-nums}
h2{margin-top:2em}summary{cursor:pointer;padding:1em}pre{overflow:auto}</style>
<h1>Freefall · Simulation / ผลจำลอง</h1>""",
        f"<p>Checks passed / ผ่าน {report['passed']} · Failed / ไม่ผ่าน {report['failed']} · P50/95/99 · ns</p>",
    ]
    for section, title, fields in [
        (
            "virtual",
            "Accelerated / เร่งเวลา",
            "profile hours ticks peak merged recoveries event_ns safe_stop_ns",
        ),
        (
            "wall",
            "Wall clock / เวลาจริง",
            "profile elapsed_s cpu_pct rss_delta completed cancellations cancel_ns",
        ),
        ("tasks", "Scripted / งานจำลอง", "task actions virtual_ms"),
        ("office", "Mock only / แบบจำลองเท่านั้น", "task steps elapsed_ns"),
    ]:
        parts.append(
            f"<h2>{title}</h2><table><tr>"
            + "".join(f"<th>{k}</th>" for k in fields.split())
            + "</tr>"
        )
        for row in report[section]:
            parts.append(
                "<tr>"
                + "".join(
                    f"<td>{html.escape(str(row[k]))}</td>" for k in fields.split()
                )
                + "</tr>"
            )
        parts.append("</table>")
    parts.append(
        "<details><summary>Details / รายละเอียด</summary><pre>"
        + html.escape(json.dumps(report, indent=2))
        + "</pre></details>"
    )
    return "".join(parts)


def main():
    parser = argparse.ArgumentParser()
    for key, default, low, high in [
        ("seconds", 30, 4, 600),
        ("seed", 173, 1, 2**32 - 1),
        ("hz", 25, 1, 100),
        ("delay-ms", 5, 0, 100),
    ]:
        parser.add_argument(
            "--" + key, type=int, default=default, metavar=f"{low}..{high}"
        )
    args = parser.parse_args()
    if not (
        4 <= args.seconds <= 600
        and 1 <= args.seed < 2**32
        and 1 <= args.hz <= 100
        and 0 <= args.delay_ms <= 100
    ):
        parser.error("outside synthetic bounds")
    if not __debug__:
        parser.error("assertions required")
    start = time.monotonic()
    print("Virtual desktop / เดสก์ท็อปจำลอง", flush=True)
    process = subprocess.run(
        [
            "cargo",
            "test",
            "--locked",
            "--offline",
            "--test",
            "stress",
            "--",
            "--nocapture",
            "--test-threads=1",
        ],
        env=dict(os.environ, FF_SEED=str(args.seed), FF_HZ=str(args.hz)),
        stdout=subprocess.PIPE,
        timeout=300,
        check=True,
    )

    def rows(key):
        return [
            json.loads(line.split(key, 1)[1])
            for line in process.stdout.splitlines()
            if key in line
        ]

    virtual = rows(b"FF_RESULT ")
    tasks = rows(b"FF_TASK ")
    assert len(virtual) == 12 and len(tasks) >= 6
    wall = []
    for profile in [
        ("eco", 1, 1200, 16, 4096),
        ("balanced", 2, 600, 25, 8000),
        ("performance", 5, 350, 25, 8000),
        ("custom", 3, 450, 8, 2000),
    ]:
        print(
            "Soak / ทดสอบต่อเนื่อง",
            profile[0],
            round(time.monotonic() - start, 2),
            flush=True,
        )
        wall.append(
            asyncio.run(asyncio.wait_for(soak(args, *profile), args.seconds / 4 + 10))
        )
        print(wall[-1], flush=True)
        if os.getenv("GITHUB_ACTIONS") == "true":
            row = wall[-1]
            print(
                f"::notice::Soak {row['profile']} {row['elapsed_s']}s, RSS delta {row['rss_delta']} bytes, {row['requests']} mock stages, {row['completed']} previews, {row['cancellations']} cancellations, P95 {row['cancel_ns'][1]} ns"
            )
    report = {
        "options": vars(args),
        "virtual": virtual,
        "tasks": tasks,
        "office": list(office()),
        "stops": rows(b"FF_STOP "),
        "wall": wall,
        "passed": sum(x["checks"] for x in virtual + tasks + wall),
        "failed": 0,
    }
    out = Path("stress-results")
    out.mkdir(exist_ok=True)
    raw = json.dumps(report, indent=2)
    (out / "stress.json").write_text(raw + "\n")
    (out / "stress.html").write_text(dashboard(report), encoding="utf8")


if __name__ == "__main__":
    main()
