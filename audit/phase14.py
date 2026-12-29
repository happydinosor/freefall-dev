import json
import sys
import tempfile
import threading
from pathlib import Path

sys.path[:0] = ["tests", "audit"]
import display
from provider14 import Provider, ThreadingHTTPServer

with (
    tempfile.TemporaryDirectory() as folder,
    ThreadingHTTPServer(("127.0.0.1", 1234), Provider) as server,
):
    threading.Thread(target=server.serve_forever, daemon=True).start()
    root = Path(folder) / "Freefall"
    root.mkdir()
    (root / "welcome-v1.done").touch()
    config = {
        "version": 2,
        "thai": False,
        "light": False,
        "ask_all": False,
        "limit": 500,
        "cap": 0,
        "screen": {},
        "voice": [False] * 3,
        "profiles": [
            {"service": 2, "url": "http://127.0.0.1:1234/v1", "model": name}
            for name in ["decision", "planner"]
        ]
        + [{}],
    }
    (root / "settings.json").write_text(json.dumps(config))
    display.main(folder)
