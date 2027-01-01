"""Build only on the Windows runner in a fresh checkout."""

import hashlib
import json
import os
import shutil
import subprocess
import sys
import tarfile
import traceback
import urllib.request
import zipfile
from pathlib import Path

RUNTIME = (
    "https://github.com/astral-sh/python-build-standalone/releases/download/20261215/cpython-3.12.16%2B20261215-x86_64-pc-windows-msvc-install_only_stripped.tar.gz",
    "51ce1061f62891598a63d3adefd55d4e6381ac82f2d2dbc7fe352511789831da",
)
COMPILER = (
    "https://github.com/jrsoftware/issrc/releases/download/is-6_7_4/innosetup-6.7.4.exe",
    "a549929319f9120716677c685535ca4671e4b937b5fdc87e2585f32d8eb30e8c",
)
version = Path("VERSION").read_text().strip()
root = Path("bundle").absolute()
out = Path("out").absolute()
work = Path(os.environ.get("RUNNER_TEMP", ".")) / "ff-build"
stem = "Freefall-" + version


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def fetch(spec, filename):
    url, sha = spec
    dest = work / filename
    with urllib.request.urlopen(url, timeout=120) as response, dest.open("wb") as f:
        shutil.copyfileobj(response, f)
    if digest(dest) != sha:
        raise ValueError(filename)
    return dest


def run(*args, **kwargs):
    print(f"Running {Path(args[0]).name}", flush=True)
    result = subprocess.run(
        args, check=False, timeout=300, capture_output=True, **kwargs
    )
    if result.returncode:
        detail = (result.stderr or result.stdout).decode("utf8", "replace").splitlines()
        for line in detail[-5:]:
            if "://" not in line and "token" not in line.lower():
                print("::error::" + line[:220])
        raise RuntimeError(f"{Path(args[0]).name} failed with exit {result.returncode}")


def build():
    work.mkdir()
    root.mkdir()
    out.mkdir()
    with tarfile.open(fetch(RUNTIME, "runtime.tar.gz")) as archive:
        archive.extractall(work, filter="data")
    runtime = root / "runtime"
    shutil.move(work / "python", runtime)
    python = runtime / "python.exe"
    run(python, "-I", "-B", "-c", "import sys; assert sys.version_info[:3]==(3,12,16)")
    run(
        sys.executable,
        "-m",
        "pip",
        "install",
        "--no-compile",
        "--only-binary=:all:",
        "--require-hashes",
        "--target",
        runtime / "Lib/site-packages",
        "-r",
        "requirements-windows.lock",
    )
    run(
        python,
        "-I",
        "-B",
        "-c",
        "import win32api,win32cred,win32com.client,sounddevice,httpx,psutil,websockets",
    )
    shutil.copyfile("target/release/freefall-demo.exe", root / "Freefall.exe")
    for name in [
        "brain.py",
        "planner_bench.py",
        "voice.py",
        "VERSION",
        "README.md",
        "requirements-windows.lock",
    ]:
        shutil.copyfile(name, root / name)
    for name in ["assets", "docs", "upstream/src/freefall"]:
        shutil.copytree(
            name, root / name, ignore=shutil.ignore_patterns("__pycache__", "*.pyc")
        )
    shutil.copyfile("upstream/LICENSE", root / "upstream/LICENSE")
    files = {}
    for p in root.rglob("*"):
        if p.is_file():
            if p.name.lower() in {
                "usage.db",
                "settings.json",
                "diagnostics.json",
                "validation.json",
                "validation.md",
                ".env",
                "portable.flag",
                "instance.lock",
            }:
                raise ValueError(p.name)
            files[p.relative_to(root).as_posix()] = digest(p)
    manifest = root / "build-manifest.json"
    manifest.write_text(
        json.dumps(
            {
                "version": version,
                "commit": os.environ["FREEFALL_COMMIT"],
                "channel": "development",
                "runtime": RUNTIME,
                "compiler": COMPILER,
                "files": files,
            },
            sort_keys=True,
            indent=2,
        ),
        encoding="utf8",
    )
    shutil.copy(manifest, out)
    for guide in (
        "GENUINE_AI_INTEGRATION.md",
        "KNOWN_ISSUES.md",
        "INSTALLATION.md",
        "PHYSICAL_TEST_GUIDE.md",
        "QUICK_START_TH.md",
    ):
        shutil.copy(root / "docs" / guide, out)
    shutil.copy(root / "docs/DEPENDENCY_INVENTORY.csv", out)
    portable = out / (stem + "-Portable-x64.zip")
    with zipfile.ZipFile(portable, "w", zipfile.ZIP_DEFLATED) as z:
        for name in [*files, manifest.name]:
            z.write(root / name, name)
    compiler = fetch(COMPILER, "inno.exe")
    run(
        compiler,
        "/VERYSILENT",
        "/SUPPRESSMSGBOXES",
        "/NORESTART",
        "/CURRENTUSER",
        "/DIR=" + str(work / "inno"),
    )
    run(
        work / "inno/ISCC.exe",
        "/Q",
        "/DAppVersion=" + version,
        "packaging/freefall.iss",
    )
    installer = out / (stem + "-Setup-x64.exe")
    verify(portable, installer, files)
    for path in [
        portable,
        installer,
        out / manifest.name,
        out / "DEPENDENCY_INVENTORY.csv",
    ]:
        sha = digest(path)
        record = path.with_name(path.name + ".sha256")
        record.write_text(f"{sha}  {path.name}\n", encoding="ascii")
        if digest(path) != record.read_text().split()[0]:
            raise ValueError(path.name)
        print(f"::notice::{path.name} SHA-256 {sha}")
        if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
            with Path(summary).open("a", encoding="utf8") as report:
                report.write(f"- {path.name} SHA-256 `{sha}`\n")


def verify(portable, installer, files):
    folder = work / "ทดสอบ Freefall"
    with zipfile.ZipFile(portable) as z:
        if sorted(z.namelist()) != sorted([*files, "build-manifest.json"]):
            raise RuntimeError("Archive inventory mismatch")
        z.extractall(folder)
    if digest(folder / "build-manifest.json") != digest(out / "build-manifest.json"):
        raise RuntimeError("Manifest mismatch")
    for name, sha in files.items():
        if digest(folder / name) != sha:
            raise ValueError(name)
    env = dict(
        os.environ,
        PATH=os.environ["SystemRoot"] + "\\System32",
        LOCALAPPDATA=str(work / "profile"),
    )

    def smoke(directory, expected=0):
        r = subprocess.run(
            [directory / "Freefall.exe", "--self-test"],
            cwd=work,
            env=env,
            timeout=35,
            check=False,
        )
        if r.returncode != expected:
            raise RuntimeError(f"Smoke exit {r.returncode}, expected {expected}")

    print("Checking portable runtime and isolated data", flush=True)
    (folder / "portable.flag").touch()
    smoke(folder)
    run(sys.executable, "-I", "-B", "tests/bench152.py", folder)
    if (
        not (folder / "Data/usage.db").exists()
        or (folder / "Data/settings.json").exists()
    ):
        raise RuntimeError("Data isolation")
    print("Checking missing and corrupt runtime", flush=True)
    import msvcrt

    with (work / "profile/Freefall/instance.lock").open("r+b") as lock:
        msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
        try:
            smoke(folder, 2)
        finally:
            msvcrt.locking(lock.fileno(), msvcrt.LK_UNLCK, 1)
    exe = folder / "runtime/python.exe"
    exe.rename(exe.with_suffix(".saved"))
    smoke(folder, 3)
    exe.write_bytes(b"invalid")
    smoke(folder, 3)
    target = work / "Installed Freefall"
    switches = [
        "/VERYSILENT",
        "/SUPPRESSMSGBOXES",
        "/NORESTART",
        "/CURRENTUSER",
        "/DIR=" + str(target),
    ]
    # Refuse an unrelated pre-existing installation before any files change.
    target.mkdir()
    existing = target / "Freefall.exe"
    existing.write_bytes(b"synthetic previous file")
    rejected = subprocess.run([installer, *switches], check=False, timeout=90)
    if rejected.returncode == 0 or existing.read_bytes() != b"synthetic previous file":
        raise RuntimeError("Unsafe installation over unrecognized executable")
    existing.unlink()
    for stage in ["install", "reinstall"]:
        if stage == "reinstall":
            # Model an interrupted upgrade after removal of the old interpreter.
            (target / "runtime/python.exe").unlink()
            smoke(target, 3)
        print("Checking " + stage, flush=True)
        run(installer, *switches)
        smoke(target)
        for name in [
            "Freefall.exe",
            "runtime/python.exe",
            "docs/samples/card.txt",
            "docs/QUICK_START_TH.md",
        ]:
            if digest(target / name) != files[name]:
                raise RuntimeError("Installed payload mismatch")
    run(target / "unins000.exe", "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART")
    if (target / "Freefall.exe").exists() or not (
        work / "profile/Freefall/usage.db"
    ).exists():
        raise RuntimeError("Uninstall failed")


if __name__ == "__main__":
    try:
        build()
    except Exception as error:
        step = traceback.extract_tb(error.__traceback__)
        location = [f"{f.name}-{f.lineno}" for f in step if f.filename == __file__]
        message = (
            str(error) if isinstance(error, (RuntimeError, OSError, ValueError)) else ""
        )
        if "://" in message:
            message = ""
        print(f"::error::{type(error).__name__} at {location} {message[:240]}")
        raise
