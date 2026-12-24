"""No network or hardware. Exercise the real routing boundary."""

import asyncio
import unittest
from unittest.mock import AsyncMock, patch

import brain


class Routing(unittest.IsolatedAsyncioTestCase):
    def setUp(self):
        self.db = brain.Ledger(":memory:")
        self.addCleanup(self.db.db.close)
        self.req = {
            "op": "run",
            "local": True,
            "fixture": 0,
            "text": "Freefall เปิด Notes",
            "profiles": [{"name": "Fixture", "url": ""}] * 2,
            "limits": {"session": 2, "interval": 5000, "usd": 0, "requests": 8},
        }
        self.emit = AsyncMock()

    async def run_task(self):
        await brain.process(self.req, self.emit, self.db, None)

    async def test_coalescing_and_budgets(self):
        self.req["limits"]["session"] = 1
        with self.assertRaisesRegex(brain.Fault, "limit"):
            await self.run_task()
        self.emit.assert_not_awaited()
        self.req["limits"]["session"] = 2
        await self.run_task()
        prior = self.emit.await_count
        with self.assertRaisesRegex(brain.Fault, "duplicate"):
            await self.run_task()
        self.assertEqual(self.emit.await_count, prior)

    async def test_local_rejects_cloud_before_planning(self):
        self.req["profiles"][1] = {
            "name": "OpenAI",
            "url": "https://api.openai.com/v1",
            "model": "fixture",
        }
        with self.assertRaisesRegex(brain.Fault, "local"):
            await self.run_task()
        self.emit.assert_not_awaited()

    async def test_pacing_cancellable(self):
        await self.db.pace(5000)
        with patch.object(brain, "adapter") as adapter:
            task = asyncio.create_task(self.db.pace(5000))
            await asyncio.sleep(0)
            self.assertFalse(task.done())
            task.cancel()
            with self.assertRaises(asyncio.CancelledError):
                await task
            adapter.assert_not_called()

    async def test_literal_shortcut_after_decision_only(self):
        self.req.update(text="open:notes", direct=True)
        self.req["limits"]["session"] = 1
        await self.run_task()
        stages = [
            c.args[1]["role"] for c in self.emit.await_args_list if c.args[0] == "stage"
        ]
        self.assertEqual(stages, ["decision", "literal"])
        self.emit.assert_awaited_with("preview", {"action": "open:notes"})
        for text in [
            "send:sample",
            "open:notes\nsend:sample",
            "open:notes and delete",
            "Freefall เปิด Notes",
        ]:
            self.req["text"] = text
            with self.assertRaisesRegex(brain.Fault, "limit"):
                await self.run_task()

    async def test_context_rejection_and_interleaved_duplicates(self):
        self.req["limits"]["context"] = 512
        self.req["text"] = "ก" * 513
        with self.assertRaisesRegex(brain.Fault, "context"):
            await self.run_task()
        self.emit.assert_not_called()
        self.req["direct"] = True
        for text in ("open:notes", "go:documents"):
            self.req["text"] = text
            await self.run_task()
        self.req["text"] = "open:notes"
        with self.assertRaisesRegex(brain.Fault, "duplicate"):
            await self.run_task()

    def test_audio_queue_profiles(self):
        for size in (8, 16, 25):
            q = brain.voice.Buffer(size)
            for _ in range(100):
                q.callback(b"0", 1, None, None)
            self.assertEqual(q.blocks.qsize(), size)
            with self.assertRaisesRegex(brain.voice.VoiceError, "overflow"):
                q.read()
        for size in [0, 26, True]:
            with self.assertRaises(brain.voice.VoiceError):
                brain.voice.Buffer(size)
