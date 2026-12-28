"""Synthetic adapter and fixture comparisons through an unmodified brain child."""

import sys

from probe import Mock, ThreadingHTTPServer, compact, session, threading


def main(url):
    rows = {}
    cold = []
    for _ in range(6):
        with session(url) as c:
            cold.append({"token": c.boot, "ready": c.ready, "first": c.run("hello")})
            c.ws.socket.shutdown(2)
    rows["fresh_children"] = cold
    with session(url) as c:
        assert c.run("hello")["actions"] == ["type:hello"]
        rows["reconnected"] = True
        for interval in (500, 100, 0):
            trials = [c.run(f"hello Notes {i}", delay=interval) for i in range(20)]
            assert all(r["actions"] == ["type:hello"] for r in trials)
            rows[str(interval)] = trials
        rows["image"] = [c.run("เอกสาร", image=True) for _ in range(15)]
        assert all(r["actions"] == ["go:documents"] for r in rows["image"])
        rows["fixture"] = [
            c.run(t, fixture=True)
            for t in ("เปิดเอกสาร", "เขียนรายงานภาษาไทย", "จัดรูปแบบตาราง")
        ]
        assert all(r["actions"] == ["open:notes"] for r in rows["fixture"])
        for text, expected in [
            ("open Notes", ["open:notes"]),
            ("ไปที่เอกสาร", ["go:documents"]),
            ("hello สวัสดี", ["type:hello"]),
            ("multi", ["open:notes", "send:sample"]),
            ("unseen: explain CAD", ["open:notes"]),
        ]:
            rows[text] = c.run(text)
            assert rows[text]["actions"] == expected and "delta" in rows[text]
        for text, error, options in [
            ("unsupported", "invalid", {}),
            ("invalid", "invalid", {}),
            ("remote", "local", {"remote": True}),
            ("budget", "limit", {"budget": 0}),
        ]:
            rows[text] = c.run(text, **options)
            assert rows[text]["error"] == error
        rows["corrections"] = []
        for _ in range(12):
            stop = c.run("delay", cancel=True)
            changed = c.run("แก้ไข เอกสาร")
            assert changed["actions"] == ["go:documents"]
            rows["corrections"].append(stop)
        rows["audio"] = [c.audio() for _ in range(6)]
        assert all("voice.partial" in r and "voice.final" in r for r in rows["audio"])
    print(compact(rows))


if __name__ == "__main__":
    if not sys.platform.startswith("linux") or not __debug__:
        raise SystemExit("Use Linux with assertions")
    with ThreadingHTTPServer(("127.0.0.1", 0), Mock) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        main(f"http://127.0.0.1:{server.server_port}/v1")
