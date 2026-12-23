"""Run only on an isolated virtual X display with no personal data."""

import os
import subprocess
import tempfile
import time
from pathlib import Path

import psutil

with tempfile.TemporaryDirectory() as t:
    d = Path(t) / "Freefall"
    d.mkdir()
    (d / "welcome-v1.done").touch()
    with subprocess.Popen(
        ["target/debug/freefall-demo"],
        env=dict(os.environ, LOCALAPPDATA=t, DISPLAY=os.environ["DISPLAY"]),
    ) as p:
        try:
            time.sleep(5)
            ui = psutil.Process(p.pid)
            group = [ui, *ui.children()]

            def stats():
                return sum(sum(x.cpu_times()[:2]) for x in group), sum(
                    x.memory_info().rss for x in group
                )

            cpu, rss = stats()
            time.sleep(15)
            cpu2, rss2 = stats()
            print(len(group), 100 * (cpu2 - cpu) / 15, rss, rss2)
        finally:
            p.terminate()
