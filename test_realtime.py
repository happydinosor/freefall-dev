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
