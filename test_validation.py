"""Validation probes use synthetic replies or runtime metadata only."""

import unittest
from unittest.mock import AsyncMock, MagicMock, patch

from brain import voice


class Probes(unittest.IsolatedAsyncioTestCase):
    async def probe(self, name):
        emit = AsyncMock()
        await voice.dispatch({"op": "diagnostics", "probe": name}, emit, None, None)
        return emit.await_args.kwargs["report"]

    async def test_runtime_scope(self):
        with (
            patch.object(voice, "devices", side_effect=AssertionError),
            patch.object(voice.asyncio, "open_connection", side_effect=AssertionError),
        ):
            self.assertTrue((await self.probe("brain"))["authenticated"])
            self.assertIn("python", await self.probe("python"))
            self.assertNotIn("mic_count", await self.probe("disk"))

    async def test_service_isolated(self):
        for name, port in [("lm_studio", 1234), ("ollama", 11434)]:
            writer = MagicMock()
            writer.wait_closed = AsyncMock()
            with patch.object(
                voice.asyncio, "open_connection", return_value=(None, writer)
            ) as connect:
                self.assertEqual(
                    (await self.probe(name))[name], "TCP listener detected"
                )
                connect.assert_awaited_once_with("127.0.0.1", port)
                writer.wait_closed.assert_awaited_once()
        with patch.object(voice.asyncio, "open_connection", side_effect=TimeoutError):
            self.assertEqual(
                (await self.probe("ollama"))["ollama"], "No listener detected"
            )

    async def test_no_device_names(self):
        with (
            patch.object(voice.sys, "platform", "win32"),
            patch.object(voice, "devices", return_value=["private microphone"]),
        ):
            self.assertEqual(voice.validation_probe("mic"), {"mic_count": 1})
