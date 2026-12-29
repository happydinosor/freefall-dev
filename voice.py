"""One cancellable voice session. PCM is short-lived, never a command."""

import asyncio
import io
import json
import math
import os
import platform
import queue
import re
import struct
import sys
import time
import wave
from pathlib import Path

import httpx
from freefall.audio.vad import EnergyVAD, rms_dbfs

RATES = (16000, 24000, 44100, 48000)
SAMPLES = {
    "en": "Freefall open Notes",
    "th": "ฟรีฟอล เปิดโน้ต",
    "auto": "Freefall เปิด Notes",
}


class VoiceError(Exception):
    pass


class Buffer:
    def __init__(self, capacity=25):
        if type(capacity) is not int or not 8 <= capacity <= 25:
            raise VoiceError("invalid")
        self.capacity = capacity
        # Exactly one PortAudio producer per stream. Only the consumer removes items.
        self.blocks = queue.SimpleQueue()
        self.lost = False

    def callback(self, data, count, stamp, status):
        if status or self.lost or self.blocks.qsize() >= self.capacity:
            self.lost = True
            return
        self.blocks.put_nowait((time.monotonic(), bytes(data)))

    def read(self):
        if self.lost:
            raise VoiceError("overflow")
        try:
            t, b = self.blocks.get_nowait()
        except queue.Empty:
            return None
        if time.monotonic() - t > 1.5:
            raise VoiceError("stale")
        return b


def devices():
    import sounddevice as sd

    hosts = sd.query_hostapis()
    return [
        {"id": i, "name": d["name"]}
        for i, d in enumerate(sd.query_devices())
        if d["max_input_channels"] and hosts[d["hostapi"]]["name"] == "Windows WASAPI"
    ]


def microphone(cfg, buffer):
    if cfg.get("mic") is not True or cfg.get("consent") is not True:
        raise VoiceError("consent")
    try:
        import sounddevice as sd

        if cfg["device"] not in devices():
            raise VoiceError("device")
        rate = cfg["rate"]
        return sd.RawInputStream(
            device=cfg["device"]["id"],
            channels=1,
            dtype="int16",
            samplerate=rate,
            blocksize=rate // 25,
            callback=buffer.callback,
        )
    except VoiceError:
        raise
    except Exception:  # noqa: BLE001 - keep native errors and device names private
        raise VoiceError("permission") from None


def wav_bytes(pcm, rate):
    data = io.BytesIO()
    with wave.open(data, "wb") as f:
        f.setparams((1, 2, rate, 0, "NONE", ""))
        f.writeframes(pcm)
    return data.getvalue()


def local_path(path):
    return (
        path.is_absolute()
        and ".." not in path.parts
        and not path.anchor.startswith(("//", chr(92) * 2))
        and ":" not in str(path)[len(path.anchor) :]
        and not path.is_symlink()
    )


def load_audio(cfg):
    if cfg["source"] == "tone":
        rate = 16000
        return rate, b"".join(
            struct.pack("<h", int(5000 * math.sin(i * 0.17))) for i in range(rate * 2)
        ) + bytes(rate * 2)
    path = Path(cfg["path"])
    if (
        cfg["source"] != "file"
        or not local_path(path)
        or path.suffix.lower() != ".wav"
        or str(path).startswith(("//", "\\\\"))
        or not path.is_file()
        or path.stat().st_size > 2_000_000
    ):
        raise VoiceError("file")
    with wave.open(str(path), "rb") as f:
        r = f.getframerate()
        if (
            r not in RATES
            or f.getsampwidth() != 2
            or f.getnchannels() != 1
            or f.getnframes() > r * 20
        ):
            raise VoiceError("file")
        return r, f.readframes(r * 20)


def authorize(c):
    if c["engine"] == "cloud" and (
        c.get("local") is not False
        or c.get("cloudConsent") is not True
        or c.get("hands") is not False
    ):
        raise VoiceError("privacy")
    if c["engine"] == "local" and not re.fullmatch(
        r"http://127\.0\.0\.1:[0-9]{1,5}/v1", c["url"]
    ):
        raise VoiceError("privacy")


class Fixture:
    async def decode(self, c, pcm, rate, final):
        text = SAMPLES[c["language"]]
        return text if final else text[: max(4, len(text) * len(pcm) // (rate * 5))]


class WhisperHTTP:
    def __init__(self, vault):
        self.vault = vault

    async def decode(self, c, pcm, rate, final):
        authorize(c)
        cloud = c["engine"] == "cloud"
        base = "https://api.openai.com/v1" if cloud else c["url"]
        headers = {}
        if cloud:
            if not final:
                raise VoiceError("privacy")
            key = self.vault.access("OpenAI", base)
            if not key:
                raise VoiceError("auth")
            headers = {"Authorization": "Bearer " + key}
        params = {"model": c["model"]}
        if c["language"] != "auto":
            params["language"] = c["language"]
        async with httpx.AsyncClient(trust_env=False, timeout=15) as client:
            async with client.stream(
                "POST",
                base + "/audio/transcriptions",
                data=params,
                headers=headers,
                files={"file": ("segment.wav", wav_bytes(pcm, rate), "audio/wav")},
            ) as r:
                r.raise_for_status()
                body = bytearray()
                async for chunk in r.aiter_bytes(16384):
                    if len(body) + len(chunk) > 65536:
                        raise VoiceError("provider")
                    body.extend(chunk)
            text = json.loads(body)["text"]
            if not isinstance(text, str) or len(text) > 4000:
                raise VoiceError("provider")
            if cloud and key in text:
                raise VoiceError("auth")
            return text


# One request at a time via private pipes. The worker exits on any protocol error.
_WHISPER_WORKER = """
import io, struct, sys
from faster_whisper import WhisperModel

model = WhisperModel(sys.argv[1], device="cpu", compute_type="int8",
                     cpu_threads=4, local_files_only=True)
source, sink = sys.stdin.buffer, sys.stdout.buffer
while header := source.read(4):
    size, = struct.unpack("!I", header)
    if not 0 < size <= 1500000:
        break
    audio = source.read(size)
    if len(audio) != size:
        break
    parts, _ = model.transcribe(io.BytesIO(audio),
                                language=None if sys.argv[2] == "auto" else sys.argv[2],
                                beam_size=1)
    text = "".join(part.text for part in parts).encode("utf-8")
    if len(text) > 8000:
        break
    sink.write(struct.pack("!I", len(text)) + text)
    sink.flush()
"""


class FasterWhisper:
    """Lazy worker owned by one consented listen session."""

    def __init__(self):
        self.process = None
        self.busy = False
        self.closed = False

    async def close(self):
        self.closed = True
        if self.process is not None:
            self.process.stdin.close()
            if self.process.returncode is None:
                try:
                    self.process.kill()
                except ProcessLookupError:
                    pass
            await self.process.wait()

    async def decode(self, c, pcm, rate, final):
        if self.closed or self.busy:
            raise VoiceError("stale")
        audio = wav_bytes(pcm, rate)
        if len(audio) > 1500000:
            raise VoiceError("overflow")
        self.busy = True
        try:
            if self.process is None:
                folder = Path(c["model"])
                if (
                    not local_path(folder)
                    or not (folder / "model.bin").is_file()
                    or not (folder / "tokenizer.json").is_file()
                ):
                    raise VoiceError("weights")
                allowed = {"SYSTEMROOT", "WINDIR", "TEMP", "TMP", "PATH"}
                env = {
                    key: value
                    for key, value in os.environ.items()
                    if key.upper() in allowed
                }
                env["HF_HUB_OFFLINE"] = "1"
                spawn = asyncio.create_task(
                    asyncio.create_subprocess_exec(
                        sys.executable,
                        "-I",
                        "-c",
                        _WHISPER_WORKER,
                        str(folder),
                        c["language"],
                        env=env,
                        stdin=asyncio.subprocess.PIPE,
                        stdout=asyncio.subprocess.PIPE,
                        stderr=asyncio.subprocess.DEVNULL,
                    )
                )
                try:
                    self.process = await asyncio.shield(spawn)
                except asyncio.CancelledError:
                    self.process = await spawn
                    raise
            proc = self.process
            proc.stdin.write(struct.pack("!I", len(audio)) + audio)
            await proc.stdin.drain()
            (size,) = struct.unpack("!I", await proc.stdout.readexactly(4))
            if size > 8000:
                raise VoiceError("provider")
            return (await proc.stdout.readexactly(size)).decode("utf-8")
        except (OSError, asyncio.IncompleteReadError, UnicodeError) as exc:
            await self.close()
            raise VoiceError("weights") from exc
        except (VoiceError, asyncio.CancelledError):
            await self.close()
            raise
        finally:
            self.busy = False


async def listen(c, emit, release, vault):
    authorize(c)
    if (
        c["source"] not in ("tone", "file", "mic")
        or type(c.get("hands", False)) is not bool
    ):
        raise VoiceError("invalid")
    engine = {
        "fixture": Fixture(),
        "cloud": WhisperHTTP(vault),
        "local": WhisperHTTP(vault),
        "faster": FasterWhisper(),
    }[c["engine"]]
    live = c["source"] == "mic"
    buf = Buffer(c.get("capacity", 25))
    stream = None
    if live:
        rate = c["rate"]
        if rate not in RATES:
            raise VoiceError("device")
        stream = microphone(c, buf)
    else:
        rate, raw = load_audio(c)
    vad = EnergyVAD(rate=rate, max_utterance_s=15)
    job = None
    cursor = 0
    seq = 0
    last = 0
    heard = False

    previous = None

    async def decode(pcm, final, segment):
        nonlocal previous
        started = time.monotonic()
        async with asyncio.timeout(30):
            text = await engine.decode(c, pcm, rate, final)
        if not isinstance(text, str) or len(text) > 2000:
            raise VoiceError("provider")
        if live and not c.get("_visible", lambda: True)():
            raise VoiceError("stale")
        text = text.strip()
        if not final and previous == (segment, text):
            return
        previous = None if final else (segment, text)
        if segment == seq and text:
            await emit(
                "final" if final else "partial",
                text=text,
                segment=segment,
                ms=int(1000 * (time.monotonic() - started)),
            )

    async def discard():
        if job:
            job.cancel()
            await asyncio.gather(job, return_exceptions=True)

    try:
        if stream:
            if release.is_set():
                raise VoiceError("silence")
            stream.start()
        last_block = time.monotonic()
        while True:
            if job and job.done():
                await job
                job = None
            end = release.is_set()
            if live and not c.get("_visible", lambda: True)():
                raise VoiceError("stale")
            if live and not end:
                if not stream.active or time.monotonic() - last_block > 2:
                    raise VoiceError("device")
                chunk = buf.read()
                if chunk is None:
                    await asyncio.sleep(0.01)
                    continue
                last_block = time.monotonic()
            elif not live:
                chunk = raw[cursor : cursor + 2 * (rate // 25)]
                cursor += len(chunk)
                end = not chunk
                await asyncio.sleep(0.04)
            if end:
                events = vad.flush()
            else:
                if time.monotonic() - last >= 0.12:
                    await emit(
                        "level", db=round(rms_dbfs(chunk)), depth=buf.blocks.qsize()
                    )
                    last = time.monotonic()
                events = vad.feed(chunk)
            for event in events:
                if event.kind == "start":
                    seq += 1
                    await emit("speech", segment=seq)
                    await discard()
                    job = None
                    next_at = event.t + c["interval"]
                elif (
                    event.kind == "speech"
                    and event.t >= next_at
                    and not job
                    and c["engine"] in ("fixture", "local")
                ):
                    job = asyncio.create_task(decode(event.pcm, False, seq))
                    next_at = event.t + c["interval"]
                elif event.kind == "end":
                    heard = True
                    if c["engine"] == "cloud":
                        end = True
                    await discard()
                    if live and not c["hands"]:
                        stream.close()
                        stream = None
                        end = True
                    job = asyncio.create_task(decode(event.pcm, True, seq))
            if end:
                if stream:
                    stream.close()
                    stream = None
                if job:
                    await job
                if not heard:
                    raise VoiceError("silence")
                return
    finally:
        if stream:
            stream.close()
        try:
            await discard()
        finally:
            if isinstance(engine, FasterWhisper):
                await engine.close()


async def synthesis(c, emit, factory=None):
    if c.get("tts") is not True:
        raise VoiceError("consent")
    if factory is None:
        import win32com.client

        factory = win32com.client.Dispatch
    speaker = factory("SAPI.SpVoice")
    voices = speaker.GetVoices()
    if c["op"] == "voices":
        await emit("voices", items=[v.GetDescription() for v in voices])
        return
    speaker.Voice = voices.Item(c["voice"])
    speaker.Volume = c["volume"]
    speaker.Rate = c["speed"]
    try:
        speaker.Speak(c["sample"][:500], 1 | 16)  # asynchronous, explicitly plain text
        while not speaker.WaitUntilDone(0):
            await asyncio.sleep(0.04)
    finally:
        speaker.Speak("", 3)


def diagnostics():
    import psutil

    info = {
        "os": platform.system(),
        "brain": "authenticated",
        "arch": platform.machine(),
        "os_version": platform.version(),
        "available_ram_gib": round(psutil.virtual_memory().available / 2**30, 1),
        "free_app_disk_gib": round(
            psutil.disk_usage(str(Path(sys.executable).parent)).free / 2**30, 1
        ),
        "emergency": "Local button available, global controls unverified",
        "cpu_load_percent": psutil.cpu_percent(interval=0.1),
        "cores": psutil.cpu_count(),
        "ram_gib": round(psutil.virtual_memory().total / 2**30, 1),
        "python": platform.python_version(),
        "process_mib": round(psutil.Process().memory_info().rss / 2**20),
        "gpu_count": None,
        "mic_count": None,
        "credential_module": False,
        "screen": "Windows build required",
        "deps": "Core loaded",
    }
    if sys.platform == "win32":
        try:
            import win32cred

            info["credential_module"] = bool(win32cred)
            info["mic_count"] = len(devices())
            info["screen"] = "WGC compiled, runtime untested"
        except Exception:  # noqa: BLE001 - keep native errors and device names private
            info["deps"] = "Check pywin32 and sounddevice"
        try:
            import win32com.client

            wmi = win32com.client.GetObject("winmgmts:")
            for key, category in [("gpu", "VideoController"), ("cpu", "Processor")]:
                info[key] = [
                    str(device.Name)[:96]
                    for device in wmi.ExecQuery("SELECT Name FROM Win32_" + category)
                ][:8]
            info["gpu_count"] = len(info["gpu"])
            import win32api

            info["displays"] = [rect for _, _, rect in win32api.EnumDisplayMonitors()]
        except Exception:  # noqa: BLE001 - keep native errors and device names private
            info["gpu_count"] = None
    return info


def validation_probe(scope):
    """One explicit local probe. No device streams, inference, key reads or raw names."""
    if scope == "brain":
        return {"authenticated": True}
    if scope == "python":
        expected = Path(__file__).resolve().parent / "runtime/python.exe"
        return {
            "python": platform.python_version(),
            "bundled": Path(sys.executable).resolve() == expected.resolve(),
        }
    if scope == "disk":
        import psutil

        return {
            "free_app_disk_gib": round(
                psutil.disk_usage(str(Path(sys.executable).parent)).free / 2**30, 1
            )
        }
    if scope == "hardware":
        import psutil

        result = dict(
            cores=psutil.cpu_count(),
            available_ram_gib=round(psutil.virtual_memory().available / 2**30, 1),
            ram_gib=round(psutil.virtual_memory().total / 2**30, 1),
            process_mib=round(psutil.Process().memory_info().rss / 2**20),
            cpu_load_percent=psutil.cpu_percent(interval=0.1),
        )
        if sys.platform == "win32":
            try:
                import win32com.client

                wmi = win32com.client.GetObject("winmgmts:")
                for key, category, model in (
                    ("cpu", "Processor", "Ryzen AI 7 350"),
                    ("gpu", "VideoController", "Radeon 860M"),
                ):
                    names = [
                        str(d.Name).replace("(TM)", "")
                        for d in wmi.ExecQuery("SELECT Name FROM Win32_" + category)
                    ]
                    result[key] = (
                        model
                        if any(
                            model.lower() in " ".join(n.split()).lower() for n in names
                        )
                        else ("other" if any(names) else None)
                    )
            except Exception:  # noqa: BLE001
                pass
        return result
    if sys.platform != "win32":
        return {}
    if scope == "mic":
        return {"mic_count": len(devices())}
    if scope == "displays":
        import win32api

        return {"display_count": len(win32api.EnumDisplayMonitors())}
    if scope == "vault":
        import win32cred

        return {
            "credential_module": callable(win32cred.CredRead)
            and callable(win32cred.CredWrite)
        }
    raise VoiceError("invalid")


async def dispatch(c, emit, release, vault):
    if c["op"] == "diagnostics":
        scope = c.get("probe")
        info = {} if scope else diagnostics()
        if scope and scope not in ("ollama", "lm_studio"):
            info = validation_probe(scope)
        if sys.platform == "win32" and scope:
            info["os_version"] = platform.version()
        if scope:
            info["probe"] = scope
        for name, port in (("ollama", 11434), ("lm_studio", 1234)):
            if scope and scope != name:
                continue
            try:
                _, writer = await asyncio.wait_for(
                    asyncio.open_connection("127.0.0.1", port), 0.5
                )
                writer.close()
                await asyncio.wait_for(writer.wait_closed(), 0.5)
                info[name] = "TCP listener detected"
            except OSError:
                info[name] = "No listener detected"
        await emit("report", report=info)
    elif c["op"] == "devices":
        await emit("devices", items=devices())
    elif c["op"] in ("voices", "speak"):
        await synthesis(c, emit)
    elif c["op"] == "listen":
        async with asyncio.timeout(300):
            await listen(c, emit, release, vault)
    else:
        raise VoiceError("invalid")
