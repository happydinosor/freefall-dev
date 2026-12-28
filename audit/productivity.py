"""Does the current planner language represent even a correctly understood intent?"""

import sys
import time

from probe import Mock, ThreadingHTTPServer, compact, session, threading

CASES = [
    ("Open report.txt", "open:report.txt"),
    ("เขียนรายงานภาษาไทย", "type:รายงาน"),
    ("Format totals bold in Excel", "format:bold"),
    ("Select B2", "select:B2"),
    ("ไปที่เอกสาร", "go:documents"),
    ("Rename sample.txt to done.txt", "rename:done.txt"),
    ("Explain the AutoCAD ribbon", "explain:ribbon"),
    ("Open the File menu", "menu:file"),
    ("Organize Obsidian notes", "move:note"),
    ("Correction, type the sample greeting", "type:hello"),
    ("Switch to Files", "switch:files"),
    ("Ask which sheet", "clarify:sheet"),
    ("Close unexpected dialog", "dismiss:dialog"),
]


def run(server):
    url = f"http://127.0.0.1:{server.server_port}/v1"
    results = {}
    with session(url) as c:
        for text, action in CASES:
            server.proposed = action
            actual = c.run(text)
            results[text] = {"requested": action, "returned": actual}
            if action in ("go:documents", "type:hello"):
                assert actual["actions"] == [action]
            else:
                assert actual == {"error": "invalid"}
        server.proposed = "type:hello"
        for gap in (500, 100):
            trials = []
            for n in range(12):
                # Separate user submissions so the preceding planner doesn't throttle the next decision.
                time.sleep(gap / 1000)
                r = c.run(f"hello {n}", delay=gap)
                assert r["actions"] == ["type:hello"]
                trials.append(r["proposal"])
            results[str(gap)] = trials
    print(compact(results))


if __name__ == "__main__":
    if not sys.platform.startswith("linux") or not __debug__:
        raise SystemExit("Use Linux with assertions")
    with ThreadingHTTPServer(("127.0.0.1", 0), Mock) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        run(server)
