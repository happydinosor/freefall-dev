"""Synthetic protocol, privacy and lifecycle regression cases."""

import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import httpx
from websockets.exceptions import ConnectionClosed
from websockets.sync.client import connect

import brain
import voice


def packet(kind, request="1", **data):
    return json.dumps(
        {"type": kind, "id": request, "session": "simulation", "ts": 7, "data": data}
    )


class Boundaries(unittest.IsolatedAsyncioTestCase):
    def test_one_use_binding_and_channel_isolation(self):
        protocol = brain.Protocol()
        start = packet("simulation.configure", op="run")
        text = packet("input.text.append", text="fixture")
        protocol.accept(start, 7)
        protocol.accept(packet("voice.start", op="listen"), 7)
        protocol.accept(text, 7)
        for raw in [
            start,
            text,
            packet("cancel", "2"),
            packet("simulation.settings", "2", op="run"),
        ]:
            with self.assertRaises(brain.Fault):
                protocol.accept(raw, 7)
        protocol.accept(packet("simulation.configure", "2", op="run"), 7)
        protocol.accept(packet("cancel", "2"), 7)
        with self.assertRaises(brain.Fault):
            protocol.accept(packet("input.text.append", "2", text="fixture"), 7)

    def test_invalid_wire_and_ambiguous_observation(self):
        request = packet("simulation.configure", op="run")
        for raw in [
            request.replace('"simulation"', '"other"'),
            request.replace('"ts": 7', '"ts": 0'),
            request.replace('"ts": 7', '"ts": NaN'),
            request.replace('"ts": 7', '"ts": 7,"ts": 7'),
            b"binary",
            packet("execute"),
            packet("cancel", "0"),
        ]:
            with self.assertRaises(brain.Fault):
                brain.Protocol().accept(raw, 7)
        with self.assertRaises(brain.Fault):
            brain.observation('{"summary":"a","elements":[],"summary":"b"}')

    def test_strict_consent_and_local_paths(self):
        for key, value in [("local", 0), ("hands", None), ("cloudConsent", "false")]:
            cfg = {
                "engine": "cloud",
                "local": False,
                "hands": False,
                "cloudConsent": True,
            }
            cfg[key] = value
            with self.assertRaises(voice.VoiceError):
                voice.authorize(cfg)
        for path in [
            Path("relative.wav"),
            Path.cwd() / ".." / "other.wav",
            Path.cwd() / "file:alternate.wav",
        ]:
            self.assertFalse(voice.local_path(path))

    def test_endpoint_policy(self):
        for url, local in [
            ("http://127.0.0.1:0", True),
            ("https://service.invalid", 0),
            ("http://localhost", True),
            ("http://127.0.0.1@service.invalid", True),
            ("https://service.invalid/../x", False),
            ("http://service.invalid", False),
        ]:
            with self.assertRaises(brain.Fault):
                brain.endpoint({"name": "Custom", "url": url}, local)

    async def test_discovery_bound(self):
        client = httpx.AsyncClient(
            transport=httpx.MockTransport(
                lambda _: httpx.Response(200, content=b" " * 4_000_001)
            )
        )
        with (
            patch.object(brain.httpx, "AsyncClient", return_value=client),
            self.assertRaisesRegex(brain.Fault, "discovery"),
        ):
            await brain.discover({"name": "Custom"}, "https://fixture.invalid", None)

    def test_missing_dependencies_never_advertises_token(self):
        with tempfile.TemporaryDirectory() as folder:
            result = subprocess.run(
                [sys.executable, "-I", "-S", "-B", str(Path(brain.__file__))],
                capture_output=True,
                check=False,
                timeout=10,
                env=dict(os.environ, LOCALAPPDATA=folder),
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertFalse(bool(result.stdout))
            self.assertIn(b"ModuleNotFoundError", result.stderr)

    def test_brain_loss_and_fresh_session(self):
        with tempfile.TemporaryDirectory() as folder:
            for crash in (True, False):
                with subprocess.Popen(
                    [sys.executable, "-I", "-B", str(Path(brain.__file__))],
                    stdout=subprocess.PIPE,
                    stderr=subprocess.DEVNULL,
                    text=True,
                    env=dict(os.environ, LOCALAPPDATA=folder),
                ) as child:
                    try:
                        token = child.stdout.readline().strip()
                        self.assertTrue(bool(token))
                        with connect(
                            "ws://127.0.0.1:18765/v1/session",
                            proxy=None,
                            additional_headers={"Authorization": "Bearer " + token},
                        ) as ws:
                            ws.send('{"type":"ping","id":0,"data":{}}')
                            self.assertEqual(
                                json.loads(ws.recv(timeout=5))["type"], "pong"
                            )
                            if crash:
                                previous = token
                                child.kill()
                                with self.assertRaises(ConnectionClosed):
                                    ws.recv(timeout=5)
                            else:
                                self.assertTrue(previous != token)
                                # Abrupt client disappearance must end the claimed service.
                                ws.socket.shutdown(2)
                        child.wait(timeout=8)
                    finally:
                        if child.poll() is None:
                            child.kill()
