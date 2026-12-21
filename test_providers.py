import asyncio
import json
import unittest
from unittest.mock import patch
import httpx
import brain


class MemoryVault:
    def __init__(self):
        self.entries = {}

    def access(self, name, url, value=None):
        if value is not None:
            self.entries[name, url] = value
        return self.entries.get((name, url))


class Providers(unittest.IsolatedAsyncioTestCase):
    def setUp(self):
        self.db = brain.Ledger(":memory:")
        self.addCleanup(self.db.db.close)
        self.vault = MemoryVault()
        self.profile = dict(
            name="Custom",
            url="http://127.0.0.1:9999/v1",
            model="unit",
            **{"in": 1.0, "out": 2.0},
        )
        self.req = dict(
            op="run",
            profiles=[self.profile] * 2,
            local=True,
            text="เปิด Notes",
            fixture=0,
            limits=dict(requests=20, usd=0),
        )
        self.events = []

    async def emit(self, kind, data):
        self.events.append((kind, data))

    async def run_mock(self, respond):
        async with httpx.AsyncClient(transport=httpx.MockTransport(respond)) as c:
            with patch.object(brain._http, "client", return_value=c):
                await brain.process(self.req, self.emit, self.db, self.vault)

    async def test_adapters(self):
        for name in brain.NAMES:
            with self.subTest(name=name):
                self.profile["name"] = name
                self.vault.access(name, self.profile["url"], "private-fixture")
                replies = iter(['{"decision":"allow"}', '{"action":"open:notes"}'])

                def respond(request):
                    self.assertIn(
                        "private-fixture", str(list(request.headers.values()))
                    )
                    text = next(replies)
                    if name == "Gemini":
                        data = dict(
                            candidates=[dict(content=dict(parts=[dict(text=text)]))]
                        )
                    elif name == "Anthropic":
                        data = dict(
                            type="content_block_delta",
                            delta=dict(type="text_delta", text=text),
                        )
                    else:
                        data = dict(
                            choices=[dict(delta=dict(content=text))],
                            usage=dict(prompt_tokens=12, completion_tokens=5),
                        )
                    return httpx.Response(
                        200,
                        text="data: "
                        + json.dumps(data)
                        + "\n\n"
                        + (
                            'data: {"type":"message_stop"}\n\n'
                            if name == "Anthropic"
                            else ""
                        ),
                    )

                await self.run_mock(respond)
                self.assertEqual(self.events[-1], ("preview", {"action": "open:notes"}))
                self.assertNotIn("private-fixture", str(self.events))
        self.assertEqual(self.db.totals()["requests"], 14)

    async def test_faults(self):
        for code, expected in [(401, "auth"), (403, "auth"), (429, "rate")]:
            with self.assertRaises(Exception) as caught:
                await self.run_mock(
                    lambda r: httpx.Response(code, text="private-fixture")
                )
            self.assertEqual(brain.failure(caught.exception), expected)
            self.assertNotIn("private-fixture", str(self.events))

    async def test_reject_untrusted(self):
        def bad(request):
            return httpx.Response(
                200,
                text='data: {"choices":[{"delta":{"content":"private-fixture"}}]}\n\n',
            )

        with self.assertRaisesRegex(brain.Fault, "invalid"):
            await self.run_mock(bad)
        self.assertEqual([e[0] for e in self.events], ["stage"])

    async def test_policy(self):
        for url in (
            "http://127.0.0.1@evil.invalid",
            "https://evil.invalid",
            "http://localhost",
            "http://127.0.0.1.evil.invalid",
            "http://127.0.0.1/?key=private",
        ):
            self.profile["url"] = url
            with self.assertRaises(brain.Fault):
                await brain.process(self.req, self.emit, self.db, self.vault)
        self.assertFalse(self.events)

    async def test_cancel(self):
        entered = asyncio.Event()

        async def stall(request):
            entered.set()
            await asyncio.Future()

        task = asyncio.create_task(self.run_mock(stall))
        await asyncio.wait_for(entered.wait(), 2)
        task.cancel()
        with self.assertRaises(asyncio.CancelledError):
            await task
        self.assertEqual(self.db.totals()["requests"], 1)
        self.assertIsNone(self.db.totals()["usd"])

    def test_limits_and_usage(self):
        limits = dict(requests=1, usd=0.000001)
        with self.assertRaisesRegex(brain.Fault, "limit"):
            self.db.reserve(limits, self.profile, "hello")
        limits["usd"] = 1.0
        row = self.db.reserve(limits, self.profile, "hello")
        self.db.finish(
            row,
            self.profile,
            brain._http.StreamTiming(input_tokens=10, output_tokens=5),
        )
        self.assertAlmostEqual(self.db.totals()["usd"], 0.00002)
        with self.assertRaisesRegex(brain.Fault, "limit"):
            self.db.reserve(limits, self.profile, "hello")

    async def test_discovery_and_capabilities(self):
        payload = {
            "models": [
                {
                    "name": "models/text",
                    "supportedGenerationMethods": ["generateContent"],
                },
                {
                    "name": "models/vector",
                    "supportedGenerationMethods": ["embedContent"],
                },
            ]
        }
        self.profile["name"] = "Gemini"
        client = httpx.AsyncClient(
            transport=httpx.MockTransport(lambda r: httpx.Response(200, json=payload))
        )
        with patch.object(brain.httpx, "AsyncClient", return_value=client):
            ids = await brain.discover(self.profile, self.profile["url"], None)
        self.assertEqual(ids, ["text"])

    def test_credential_bound_to_endpoint(self):
        self.vault.access("Custom", "https://first.invalid", "private-fixture")
        self.assertIsNone(self.vault.access("Custom", "https://other.invalid"))
        self.assertEqual(brain.failure(TimeoutError()), "timeout")

    async def test_validate_both_before_disclosure(self):
        self.req["profiles"] = [self.profile, dict(self.profile, model="")]
        with self.assertRaisesRegex(brain.Fault, "model"):
            await self.run_mock(lambda r: self.fail("unexpected disclosure"))
        self.assertFalse(self.events)


class LocalService(unittest.TestCase):
    def test_authentication_duplicate_and_shutdown(self):
        import os
        import subprocess
        import sys
        import tempfile
        from websockets.sync.client import connect
        from websockets.exceptions import ConnectionClosed

        with tempfile.TemporaryDirectory() as folder:
            command = [sys.executable, "-I", "-B", str(brain.ROOT / "brain.py")]
            env = dict(os.environ, LOCALAPPDATA=folder)
            with subprocess.Popen(
                command,
                env=env,
                stdout=subprocess.PIPE,
                stderr=subprocess.DEVNULL,
                text=True,
            ) as child:
                try:
                    token = child.stdout.readline().strip()
                    self.assertTrue(bool(token))
                    duplicate = subprocess.run(
                        command, env=env, capture_output=True, timeout=6
                    )
                    self.assertNotEqual(duplicate.returncode, 0)
                    self.assertFalse(bool(duplicate.stdout))
                    address = "ws://127.0.0.1:18765/v1/session"
                    for headers in ({}, {"Authorization": "Bearer invalid"}):
                        with connect(
                            address, proxy=None, additional_headers=headers
                        ) as ws:
                            with self.assertRaises(ConnectionClosed):
                                ws.recv(timeout=3)
                            self.assertEqual(ws.close_code, 1008)
                    with connect(
                        address,
                        proxy=None,
                        additional_headers={"Authorization": "Bearer " + token},
                    ) as ws:
                        ws.send('{"id":"1","type":"shutdown","data":{}}')
                    self.assertEqual(child.wait(timeout=5), 0)
                finally:
                    if child.poll() is None:
                        child.terminate()
