#!/usr/bin/env python3
"""Build examples/c/speak.c against the release library on Linux, macOS, or Windows."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RELEASE = ROOT / "target" / "release"
SOURCE = ROOT / "examples" / "c" / "speak.c"
INCLUDE = ROOT / "include"


def output_path() -> Path:
    name = "kdspeak-speak.exe" if sys.platform == "win32" else "kdspeak-speak"
    override = os.environ.get("KDSPEAK_C_EXAMPLE_OUT")
    if override:
        return Path(override)
    if sys.platform == "win32":
        return Path(os.environ.get("TEMP", ".")) / name
    return Path("/tmp") / name


def find_windows_lib() -> Path:
    for name in ("kdspeak.dll.lib", "kdspeak.lib"):
        candidate = RELEASE / name
        if candidate.exists():
            return candidate
    raise SystemExit("kdspeak import library not found in target/release")


def build() -> Path:
    out = output_path()
    out.parent.mkdir(parents=True, exist_ok=True)
    if sys.platform == "win32":
        lib = find_windows_lib()
        compiler = shutil.which("cl")
        if compiler:
            subprocess.check_call(
                [
                    compiler,
                    "/nologo",
                    f"/I{INCLUDE}",
                    str(SOURCE),
                    str(lib),
                    f"/Fe:{out}",
                ],
                cwd=ROOT,
            )
        else:
            compiler = shutil.which("gcc") or shutil.which("cc")
            if not compiler:
                raise SystemExit("no C compiler found (need cl, gcc, or cc)")
            subprocess.check_call(
                [
                    compiler,
                    f"-I{INCLUDE}",
                    str(SOURCE),
                    str(lib),
                    "-o",
                    str(out),
                ],
                cwd=ROOT,
            )
        dll = RELEASE / "kdspeak.dll"
        if dll.exists():
            shutil.copy2(dll, out.parent / "kdspeak.dll")
    else:
        compiler = shutil.which("cc") or shutil.which("gcc") or shutil.which("clang")
        if not compiler:
            raise SystemExit("no C compiler found (need cc, gcc, or clang)")
        cmd = [
            compiler,
            f"-I{INCLUDE}",
            str(SOURCE),
            f"-L{RELEASE}",
            "-lkdspeak",
            "-o",
            str(out),
        ]
        if sys.platform == "darwin":
            cmd.insert(-2, f"-Wl,-rpath,{RELEASE}")
        else:
            cmd.insert(-2, f"-Wl,-rpath,{RELEASE}")
        subprocess.check_call(cmd, cwd=ROOT)
    print(out)
    return out


if __name__ == "__main__":
    build()
