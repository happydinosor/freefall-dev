"""Isolated Linux desktop only. Bind both synthetic roles before launching the GUI."""

import sys
import tempfile
import threading

from display import main
from probe import Mock, ThreadingHTTPServer

if __name__ == "__main__":
    if not sys.platform.startswith("linux") or not __debug__:
        raise SystemExit("Linux synthetic test only")
    with (
        ThreadingHTTPServer(("127.0.0.1", 1234), Mock) as server,
        tempfile.TemporaryDirectory() as profile,
    ):
        threading.Thread(target=server.serve_forever, daemon=True).start()
        main(profile)
