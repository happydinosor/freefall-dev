"""Trace model construction requests without importing or downloading a recognizer."""

import asyncio
import tempfile
from pathlib import Path
from unittest.mock import AsyncMock, patch

from probe import compact, voice


async def check():
    engine = voice.FasterWhisper()
    with tempfile.TemporaryDirectory() as tmp:
        for name in ("model.bin", "tokenizer.json"):
            (Path(tmp) / name).touch()
        proc = AsyncMock()
        proc.returncode = 0
        proc.communicate.return_value = (b"sample", None)
        with patch.object(
            asyncio, "create_subprocess_exec", return_value=proc
        ) as spawn:
            for _ in range(5):
                await engine.decode(
                    {"model": tmp, "language": "auto"}, bytes(32000), 16000, True
                )
            assert spawn.await_count == 5
            assert all(
                "WhisperModel(" in call.args[3]
                and "local_files_only=True" in call.args[3]
                for call in spawn.await_args_list
            )
            print(
                compact(
                    {
                        "decodes": 5,
                        "spawn_requests": spawn.await_count,
                        "real_model_runs": 0,
                    }
                )
            )


if __name__ == "__main__":
    asyncio.run(check())
