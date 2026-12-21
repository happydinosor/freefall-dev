"""Replay upstream brain fakes without a service, secrets or network."""
import json
import sys
import unittest
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / "upstream/src"))
from freefall.decide.base import Question
from freefall.decide.fake import FakeDecider
from freefall.providers.fake import FakeProvider


class Replay(unittest.IsolatedAsyncioTestCase):
    async def test_fixture(self):
        schema = json.loads((ROOT / "upstream/protocol/freefall-protocol.v1.json").read_text())
        self.assertIn("input.text.append", schema["$defs"]["InputTextAppend"]["x-events"])
        with patch("socket.socket.connect", side_effect=AssertionError("offline")):
            for line in (ROOT / "cases.tsv").read_text(encoding="utf8").splitlines():
                goal, command, expected = line.split("\t")
                planner = FakeProvider(script=command, chunk=2)
                result = "".join([part async for part in planner.stream([])])
                self.assertEqual(result, command)
                fast = FakeDecider({"route": expected})
                answer, = await fast.decide(
                    [Question("route", "choice", "Route preview", ["show", "deny", "ask", "stop"])],
                    text=goal,
                )
                self.assertEqual(answer.choice, expected)
                self.assertIn(answer.choice, ["show", "deny", "ask", "stop"])

    async def test_mixed_unicode(self):
        goal = "เปิด Notes สวัสดี"
        model = FakeProvider(script=goal, chunk=1)
        self.assertEqual("".join([s async for s in model.stream([])]), goal)
