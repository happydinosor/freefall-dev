"""Offline developer benchmark. Run serially with a free loopback port."""

import asyncio
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import psutil

import brain
from brain import voice


def report(label, values):
    values.sort()
    n = len(values)
    print("PERF", label, n, *(values[n * p // 100] for p in (50, 95, 99)))


def startup():
    with tempfile.TemporaryDirectory() as folder:
        env = dict(os.environ, LOCALAPPDATA=folder)
        for label in ["application", "brain"]:
            values = []
            for _ in range(10):
                start = time.perf_counter_ns()
                if label == "application":
                    subprocess.run(
                        [
                            str(Path("target/debug/freefall-demo").absolute()),
                            "--self-test",
                        ],
                        env=env,
                        check=True,
                        timeout=30,
                    )
                else:
                    with subprocess.Popen(
                        [sys.executable, "-I", "-B", "brain.py"],
                        stdout=subprocess.PIPE,
                        env=env,
                    ) as child:
                        try:
                            assert child.stdout.readline()
                            values.append(time.perf_counter_ns() - start)
                        finally:
                            child.terminate()
                    continue
                values.append(time.perf_counter_ns() - start)
            report(label, values)


async def main():
    db = brain.Ledger(":memory:")
    req = {
        "op": "run",
        "local": True,
        "fixture": 0,
        "text": "Freefall เปิด Notes",
        "profiles": [{"name": "Fixture", "url": ""}] * 2,
    }
    stages = []

    async def emit(kind, data):
        if kind == "stage":
            stages.append(data["role"])

    times = []
    for _ in range(10):
        t = time.perf_counter_ns()
        await brain.process(req, emit, db, None)
        times.append(time.perf_counter_ns() - t)
    report("fixture_pair", times)
    print("stages", stages.count("decision"), stages.count("planner"))
    for shortcut in (False, True):
        req.update(text="open:notes", direct=shortcut)
        stages.clear()
        times.clear()
        for _ in range(10):
            t = time.perf_counter_ns()
            await brain.process(req, emit, db, None)
            times.append(time.perf_counter_ns() - t)
        report("shortcut_" + str(shortcut), times)
        print("stages", stages.count("decision"), stages.count("planner"))
    db.db.close()
    buf = voice.Buffer()
    raw = bytearray(1280)
    proc = psutil.Process()
    times = []
    for _ in range(10000):
        start = time.perf_counter_ns()
        buf.callback(raw, 640, None, False)
        assert buf.read() == raw
        times.append(time.perf_counter_ns() - start)
    report("audio", times)
    before = proc.memory_info().rss
    cpu = time.process_time_ns()
    for _ in range(250000):
        buf.callback(raw, 640, None, False)
        assert buf.read() == raw
    print("soak", time.process_time_ns() - cpu, before, proc.memory_info().rss)


if __name__ == "__main__":
    startup()
    asyncio.run(main())
