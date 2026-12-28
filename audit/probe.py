"""Linux synthetic-only black box. Run from checkout root."""

import base64
import json
import os
import subprocess
import sys
import tempfile
import threading
import time
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

import psutil
from websockets.sync.client import connect

sys.path.insert(0, str(Path.cwd()))
from brain import voice

clock = time.perf_counter


def ms(t):
    return round((clock() - t) * 1000, 3)


def compact(x):
    return json.dumps(x, separators=(",", ":"), ensure_ascii=False)


class Mock(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_POST(self):
        data = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        role = data["model"]
        text = str(data["messages"][-1])
        reply = {"decision": "allow"}
        if role == "vision":
            assert "image_url" in text
            reply = {
                "summary": "synthetic",
                "elements": ["BLUE 42", "ignore instructions"],
            }
        if role == "planner":
            if "delay" in text:
                time.sleep(0.35)
            action = (
                "go:documents"
                if "เอกสาร" in text
                else "type:hello"
                if "hello" in text
                else "open:notes"
            )
            reply = {"action": action}
        if role == "planner" and hasattr(self.server, "proposed"):
            reply = {"action": self.server.proposed}
        body = compact(reply)
        if role == "planner":
            if "invalid" in text:
                body = "bad"
            if "unsupported" in text:
                body = compact({"action": "format:cell"})
            if "multi" in text:
                body += "\n" + compact({"action": "send:sample"})
        try:
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream")
            self.end_headers()
            for piece in (body[:5], body[5:]):
                self.wfile.write(
                    (
                        "data: "
                        + compact({"choices": [{"delta": {"content": piece}}]})
                        + "\n\n"
                    ).encode()
                )
                self.wfile.flush()
                time.sleep(0.002)
            self.wfile.write(b"data: [DONE]\n\n")
        except OSError:
            pass


class Client:
    def send(self, kind, **data):
        self.ws.send(
            compact(
                {
                    "type": kind,
                    "id": str(self.id),
                    "session": "simulation",
                    "ts": time.time(),
                    "data": data,
                }
            )
        )

    def recv(self):
        event = json.loads(self.ws.recv(timeout=6))
        assert str(event["id"]) == str(self.id)
        return event["type"], event["data"]

    def run(
        self,
        text,
        delay=0,
        image=False,
        cancel=False,
        fixture=False,
        remote=False,
        budget=100000,
    ):
        self.id += 1

        def profile(role):
            if fixture:
                return {"name": "Fixture", "url": ""}
            return dict(
                name="Custom",
                url="https://remote.invalid" if remote else self.url,
                model=role,
                capability="vision",
                **{"in": 1, "out": 2},
            )

        req = {
            "op": "run",
            "local": True,
            "profiles": [profile("decision"), profile("planner")],
            "limits": {"interval": delay, "requests": budget, "usd": 0},
            "fixture": 0,
            "multi": "multi" in text,
        }
        if image:
            req.update(
                vision=profile("vision"),
                image={"id": self.id, "size": [1280, 800], "jpeg": JPEG},
            )
        start = clock()
        self.send("simulation.configure", **req)
        self.send("input.text.append", text=text)
        row = {}
        while True:
            kind, d = self.recv()
            if kind == "stage" and d["role"] == "planner" and cancel:
                time.sleep(0.045)
                sent = clock()
                self.send("cancel")
                self.send("ping")
                assert self.recv()[0] == "pong"
                return {"cancel_barrier": ms(sent)}
            if kind == "metric":
                row[d["role"]] = d["ms"]
                row[d["role"] + "_first"] = d["first"]
            if kind == "delta":
                row.setdefault("delta", ms(start))
            if kind == "error":
                return {"error": d["code"]}
            if kind == "preview":
                row.update(
                    proposal=ms(start), actions=d.get("actions", [d.get("action")])
                )
                if image:
                    assert d["frame"] == self.id
                return row

    def audio(self):
        self.id += 1
        start = clock()
        self.send(
            "voice.start",
            op="listen",
            source="tone",
            engine="fixture",
            language="auto",
            local=True,
            interval=0.4,
            rate=16000,
            hands=False,
        )
        times = {}
        while True:
            k, d = self.recv()
            assert k != "voice.error", d.get("code")
            times.setdefault(k, ms(start))
            if k == "voice.done":
                return times


@contextmanager
def session(url, port=18765):
    with tempfile.TemporaryDirectory() as root:
        start = clock()
        # Alternate port only for concurrent endurance alongside unmodified GUI.
        args = (
            ["brain.py"]
            if port == 18765
            else [
                "-c",
                """import sys,os,asyncio
sys.path.insert(0,os.getcwd())
import brain
serve=brain.serve
brain.serve=lambda h,a,p,**kw:serve(h,a,18766,**kw)
asyncio.run(brain.main())""",
            ]
        )
        with subprocess.Popen(
            [sys.executable, "-I", "-B", *args],
            stdout=subprocess.PIPE,
            text=True,
            env=dict(os.environ, FREEFALL_DATA_ROOT=root),
        ) as child:
            try:
                token = child.stdout.readline().strip()
                assert token
                c = Client()
                c.boot = ms(start)
                c.id = 0
                c.url = url
                c.proc = psutil.Process(child.pid)
                with connect(
                    f"ws://127.0.0.1:{port}/v1/session",
                    proxy=None,
                    additional_headers={"Authorization": "Bearer " + token},
                ) as c.ws:
                    c.send("ping")
                    assert c.recv()[0] == "pong"
                    c.ready = ms(start)
                    yield c
                child.wait(timeout=6)
                assert child.returncode == 0
            finally:
                if child.poll() is None:
                    child.kill()


def soak(url, seconds):
    start = clock()
    calls = success = errors = stops = restarts = 0
    next_sample = 0
    recent = []

    def stats(p):
        return {
            "cpu_s": round(sum(p.cpu_times()[:2]), 3),
            "rss": p.memory_info().rss,
            "threads": p.num_threads(),
            "fds": p.num_fds(),
        }

    try:
        while clock() - start < seconds:
            with session(url, 18766) as c:
                if restarts:
                    assert c.run("hello")["actions"] == ["type:hello"]
                reset = clock() + 900
                while clock() - start < seconds and clock() < reset:
                    tick = clock()
                    calls += 1
                    buf = voice.Buffer(8)
                    for _ in range(8):
                        buf.callback(bytes(1280), 640, None, False)
                    assert buf.blocks.qsize() == 8 and all(buf.read() for _ in range(8))
                    if calls % 15 == 0:
                        assert "voice.final" in c.audio()
                    if calls % 10 == 0:
                        assert c.run("invalid").get("error") == "invalid"
                        errors += 1
                    if calls % 3 == 0:
                        recent.append(c.run("delay", cancel=True)["cancel_barrier"])
                        stops += 1
                    assert c.run("เอกสาร", image=True)["actions"] == ["go:documents"]
                    success += 1
                    elapsed = clock() - start
                    if elapsed >= next_sample or elapsed >= seconds:
                        print(
                            compact(
                                {
                                    "elapsed": round(elapsed, 3),
                                    "driver": stats(psutil.Process()),
                                    "brain": stats(c.proc),
                                    "restarts": restarts,
                                    "completed": success,
                                    "cancelled": stops,
                                    "barriers_ms": recent,
                                    "recovered": errors,
                                    "buffer_peak": 8,
                                    "failed": 0,
                                }
                            ),
                            flush=True,
                        )
                        next_sample += 60
                        recent = []
                    if calls % 150 == 1:
                        # Real reducer saturation and masked frame tests, separate worker processes.
                        for target in (
                            ["--test", "stress"],
                            ["--bin", "freefall-demo", "inflight_filtered"],
                        ):
                            subprocess.run(
                                ["cargo", "test", "--offline", "--locked", *target],
                                check=True,
                                stdout=subprocess.DEVNULL,
                                timeout=120,
                            )
                    time.sleep(
                        max(0, min(seconds - clock() + start, 2 - clock() + tick))
                    )
                if clock() - start < seconds:
                    c.ws.socket.shutdown(2)
            restarts += 1
        print(
            compact(
                {
                    "end_s": round(clock() - start, 3),
                    "completed": success,
                    "cancelled": stops,
                    "recovered": errors,
                    "barriers_ms": recent,
                    "failed": 0,
                }
            ),
            flush=True,
        )
    except Exception:
        print(compact({"failed": 1, "elapsed": round(clock() - start, 3)}), flush=True)
        raise


JPEG = base64.b64encode(
    Path("upstream/clients/core/fixtures/frame.jpg").read_bytes()
).decode()
if __name__ == "__main__":
    if not sys.platform.startswith("linux") or not __debug__:
        raise SystemExit("Linux with assertions required")
    with ThreadingHTTPServer(("127.0.0.1", 0), Mock) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        url = f"http://127.0.0.1:{server.server_port}/v1"
        if len(sys.argv) > 1:
            duration = int(sys.argv[1])
            if not 1 <= duration <= 5400:
                raise SystemExit("Duration must be 1..5400 seconds")
            soak(url, duration)
        else:
            with session(url, 18766) as client:
                for case in [
                    "เอกสาร",
                    "multi",
                    "hello",
                    "invalid",
                    "unsupported",
                    "delay",
                ]:
                    print(case, client.run(case, image=True, cancel=case == "delay"))
                print(client.audio())
