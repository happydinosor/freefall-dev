"""Launch a fresh 1060x740 Xvfb sandbox. Input applies exclusively to that server."""

import ctypes as c
import os
import shlex
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import psutil


def main(folder):
    out = Path(os.environ.get("AUDIT_OUTPUT", "audit/evidence"))
    out.mkdir(exist_ok=True, parents=True)
    server = subprocess.Popen(
        ["Xvfb", "-displayfd", "1", "-nolisten", "tcp", "-screen", "0", "1060x740x24"],
        stdout=subprocess.PIPE,
    )
    display = ":" + str(int(server.stdout.readline()))
    env = dict(os.environ, DISPLAY=display, LOCALAPPDATA=folder)
    x = c.CDLL("libX11.so.6")
    xt = c.CDLL("libXtst.so.6")
    x.XOpenDisplay.restype = c.c_void_p
    d = c.c_void_p(x.XOpenDisplay(display.encode()))
    assert d
    app = None
    try:
        for line in sys.stdin:
            for item in shlex.split(line):
                if item == "exit":
                    return
                if item == "launch":
                    assert app is None or app.poll() is not None
                    app = subprocess.Popen(["target/debug/freefall-demo"], env=env)
                elif item == "closed":
                    print("exit", app.wait(timeout=8))
                elif item.startswith("@"):
                    dest = out / (item[1:] + ".png")
                    subprocess.run(
                        ["import", "-window", "root", str(dest)], env=env, check=True
                    )
                    subprocess.run(
                        [
                            "convert",
                            str(dest),
                            "-resize",
                            "530",
                            str(Path(folder) / "view.png"),
                        ],
                        check=True,
                    )
                elif item.startswith("+"):
                    time.sleep(float(item[1:]))
                elif item == "profile":
                    import json

                    config = json.loads(
                        (Path(folder) / "Freefall/settings.json").read_text()
                    )
                    print({k: config[k] for k in ("thai", "light", "profiles")})
                    print([p.name for p in (Path(folder) / "Freefall").glob("*")])
                elif item == "latency":
                    # Compare just the page heading, away from the pointer.
                    class Header(c.Structure):
                        _fields_ = [("shape", c.c_int * 4), ("data", c.c_void_p)]

                    x.XGetImage.restype = c.POINTER(Header)
                    root = x.XDefaultRootWindow(d)

                    def heading(root=root):
                        h = x.XGetImage(d, root, 242, 24, 180, 32, c.c_ulong(-1), 2)
                        pixels = c.string_at(h.contents.data, 180 * 32 * 4)
                        x.XDestroyImage(h)
                        return pixels

                    samples = []
                    for y in [180, 143] * 12:
                        xt.XTestFakeMotionEvent(d, 0, 95, y, 0)
                        x.XSync(d, 0)
                        time.sleep(0.18)
                        old = heading()
                        xt.XTestFakeButtonEvent(d, 1, 1, 0)
                        x.XSync(d, 0)
                        time.sleep(0.06)
                        t = time.perf_counter()
                        xt.XTestFakeButtonEvent(d, 1, 0, 0)
                        x.XSync(d, 0)
                        while heading() == old:
                            if time.perf_counter() - t > 2:
                                raise TimeoutError("unchanged title")
                            time.sleep(0.004)
                        samples.append(round((time.perf_counter() - t) * 1000, 3))
                    print("title_ms", samples)
                elif item == "idle":
                    procs = [
                        psutil.Process(app.pid),
                        *psutil.Process(app.pid).children(),
                    ]
                    for p in procs:
                        p.cpu_percent()
                    time.sleep(15)
                    print([(p.cpu_percent(), p.memory_info().rss) for p in procs])
                elif item == "all":
                    for key, press in [(0xFFE3, 1), (97, 1), (97, 0), (0xFFE3, 0)]:
                        xt.XTestFakeKeyEvent(d, x.XKeysymToKeycode(d, key), press, 0)
                elif item.startswith("="):
                    window = subprocess.check_output(
                        ["xwininfo", "-root", "-tree"], env=env, text=True
                    )
                    target = next(
                        int(row.split()[0], 16)
                        for row in window.splitlines()
                        if "freefall-demo" in row
                    )
                    x.XSetInputFocus(d, target, 1, 0)
                    for ch in item[1:]:
                        code = x.XKeysymToKeycode(d, ord(ch))
                        for press in [1, 0]:
                            xt.XTestFakeKeyEvent(d, code, press, 0)
                else:
                    a, b, *buttons = map(int, item.split(","))
                    xt.XTestFakeMotionEvent(d, 0, a, b, 0)
                    x.XSync(d, 0)
                    time.sleep(0.12)
                    for btn in buttons or [1]:
                        for press in [1, 0]:
                            xt.XTestFakeButtonEvent(d, btn, press, 0)
                            x.XSync(d, 0)
                            time.sleep(0.045)
                x.XSync(d, 0)
                time.sleep(0.23)
            print("ready", flush=True)
    finally:
        if app and app.poll() is None:
            app.terminate()
            app.wait(timeout=6)
        server.terminate()
        server.wait(timeout=5)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temp:
        main(temp)
