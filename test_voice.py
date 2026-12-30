import asyncio
import tempfile
import time
import unittest
from pathlib import Path
from unittest.mock import MagicMock, patch

import httpx

from brain import voice as v


class AudioTests(unittest.IsolatedAsyncioTestCase):
    def setUp(self):
        self.cfg = {
            "op": "listen",
            "source": "tone",
            "engine": "fixture",
            "language": "auto",
            "local": True,
            "interval": 0.4,
            "rate": 16000,
            "hands": False,
        }
        self.events = []

    async def emit(self, kind, **data):
        self.events.append((kind, data))

    async def run_audio(self):
        await v.dispatch(self.cfg, self.emit, asyncio.Event(), None)

    def test_overrun_and_stale(self):
        buf = v.Buffer()
        for _ in range(26):
            buf.callback(b"0", 1, None, None)
        self.assertEqual(buf.blocks.qsize(), 25)
        with self.assertRaisesRegex(v.VoiceError, "overflow"):
            buf.read()
        buf = v.Buffer()
        buf.blocks.put((time.monotonic() - 4, b""))
        with self.assertRaisesRegex(v.VoiceError, "stale"):
            buf.read()

    def test_wav(self):
        with tempfile.TemporaryDirectory() as d:
            file = Path(d) / "test.wav"
            file.write_bytes(v.wav_bytes(bytes(32000), 16000))
            self.assertEqual(
                v.load_audio({"source": "file", "path": str(file)}),
                (16000, bytes(32000)),
            )

    async def test_vad_and_incremental(self):
        await self.run_audio()
        events = [k for k, _ in self.events if k != "level"]
        self.assertEqual(events[0], "speech")
        self.assertIn("partial", events)
        self.assertEqual(events[-1], "final")
        self.assertIn(
            ("final", "Freefall เปิด Notes"),
            [(k, d.get("text")) for k, d in self.events],
        )
        for lang in ("th", "en"):
            self.assertEqual(
                await v.Fixture().decode({"language": lang}, b"", 16000, True),
                v.SAMPLES[lang],
            )

    async def test_cancellation(self):
        job = asyncio.create_task(self.run_audio())
        await asyncio.sleep(0.2)
        job.cancel()
        with self.assertRaises(asyncio.CancelledError):
            await job
        self.assertFalse(any(k == "final" for k, _ in self.events))

    async def test_permission_and_disconnect(self):
        self.cfg["source"] = "mic"
        with self.assertRaisesRegex(v.VoiceError, "consent"):
            await self.run_audio()
        with patch.object(v, "microphone") as mic:
            mic.return_value.active = False
            with self.assertRaisesRegex(v.VoiceError, "device"):
                await self.run_audio()
            mic.return_value.close.assert_called_once()

    async def test_http(self):
        self.cfg.update(engine="cloud", cloudConsent=True, model="mock")
        with self.assertRaisesRegex(v.VoiceError, "privacy"):
            await self.run_audio()
        self.cfg.update(local=False, cloudConsent=False)
        with self.assertRaisesRegex(v.VoiceError, "privacy"):
            await self.run_audio()
        self.cfg.update(engine="local", url="http://127.0.0.1.example.com:8000/v1")
        with self.assertRaises(v.VoiceError):
            v.authorize(self.cfg)
        self.cfg.update(url="http://127.0.0.1:8080/v1")
        post = MagicMock(
            side_effect=lambda request: httpx.Response(200, json={"text": "hello"})
        )
        factory = httpx.AsyncClient

        def mocked(**options):
            return factory(transport=httpx.MockTransport(post), **options)

        with patch.object(httpx, "AsyncClient", side_effect=mocked):
            self.assertEqual(
                await v.WhisperHTTP(None).decode(self.cfg, b"", 16000, True), "hello"
            )
            post.side_effect = httpx.ConnectError("offline")
            with self.assertRaises(httpx.ConnectError):
                await v.WhisperHTTP(None).decode(self.cfg, b"", 16000, True)
            self.cfg.update(engine="cloud", cloudConsent=True)
            vault = MagicMock()
            vault.access.return_value = "fixture-secret"
            with self.assertRaises(v.VoiceError):
                await v.WhisperHTTP(vault).decode(self.cfg, b"", 16000, False)
            post.side_effect = lambda request: httpx.Response(200, content=b" " * 65537)
            with self.assertRaises(v.VoiceError):
                await v.WhisperHTTP(vault).decode(self.cfg, b"", 16000, True)
            post.side_effect = lambda request: httpx.Response(
                200, json={"text": "hello"}
            )
            self.assertEqual(
                await v.WhisperHTTP(vault).decode(self.cfg, b"", 16000, True), "hello"
            )

    async def test_speech_purge(self):
        speaker = MagicMock()
        speaker.WaitUntilDone.return_value = False
        cfg = {
            "tts": True,
            "voice": 0,
            "speed": 0,
            "volume": 20,
            "sample": "hello",
            "op": "speak",
        }
        job = asyncio.create_task(v.synthesis(cfg, self.emit, lambda _: speaker))
        await asyncio.sleep(0.08)
        job.cancel()
        with self.assertRaises(asyncio.CancelledError):
            await job
        speaker.Speak.assert_called_with("", 3)

    async def test_hidden_indicator(self):
        self.cfg.update(source="mic", _visible=lambda: False)
        with patch.object(v, "microphone") as mic:
            with self.assertRaisesRegex(v.VoiceError, "stale"):
                await self.run_audio()
            mic.return_value.close.assert_called_once()


class LocalWorkerTests(unittest.IsolatedAsyncioTestCase):
    async def test_worker_reuses_process_and_kills_cancelled_decode(self):
        with tempfile.TemporaryDirectory() as directory:
            folder = Path(directory)
            for name in ("model.bin", "tokenizer.json"):
                (folder / name).touch()

            stub = """
import struct, sys, time
source, sink = sys.stdin.buffer, sys.stdout.buffer
count = 0
while header := source.read(4):
    size, = struct.unpack("!I", header)
    source.read(size)
    count += 1
    if count == 3:
        time.sleep(60)
    text = str(count).encode()
    sink.write(struct.pack("!I", len(text)) + text)
    sink.flush()
"""
            with patch.object(v, "_WHISPER_WORKER", stub):
                worker = v.FasterWhisper()
                self.addAsyncCleanup(worker.close)
                cfg = {"model": str(folder), "language": "th"}
                self.assertEqual(await worker.decode(cfg, b"\0\0", 16000, True), "1")
                process = worker.process
                self.assertEqual(await worker.decode(cfg, b"\0\0", 16000, True), "2")
                self.assertIs(worker.process, process)
                with self.assertRaises(TimeoutError):
                    async with asyncio.timeout(0.1):
                        await worker.decode(cfg, b"\0\0", 16000, True)
                self.assertIsNotNone(process.returncode)
                with self.assertRaisesRegex(v.VoiceError, "stale"):
                    await worker.decode(cfg, b"\0\0", 16000, True)

    async def test_close_reaps_idle_worker_and_a_new_session_loads_its_own(self):
        with tempfile.TemporaryDirectory() as directory:
            folder = Path(directory)
            for name in ("model.bin", "tokenizer.json"):
                (folder / name).touch()
            stub = """
import struct, sys
source, sink = sys.stdin.buffer, sys.stdout.buffer
while header := source.read(4):
    size, = struct.unpack("!I", header)
    source.read(size)
    sink.write(struct.pack("!I", 2) + b"ok")
    sink.flush()
"""
            cfg = {"model": str(folder), "language": "th"}
            with patch.object(v, "_WHISPER_WORKER", stub):
                previous = None
                for _ in range(2):
                    worker = v.FasterWhisper()
                    self.addAsyncCleanup(worker.close)
                    self.assertEqual(
                        await worker.decode(cfg, b"\0\0", 16000, True), "ok"
                    )
                    self.assertIsNot(worker.process, previous)
                    await worker.close()
                    previous = worker.process
                    self.assertIsNotNone(previous.returncode)
