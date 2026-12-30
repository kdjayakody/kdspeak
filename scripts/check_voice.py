#!/usr/bin/env python3
"""Verify local MIT voice files against the recorded SHA-256 checksums."""

from __future__ import annotations

import hashlib
import sys
from pathlib import Path

CHECKSUMS = {
    "si_LK-dilu-medium.onnx": "04f56c9ed332e976ff8549b6420387d1b39f59b502a897ebc6b2ea6745502b9d",
    "si_LK-dilu-medium.onnx.json": "c30fb4b53afe9249a45902d529f87b334c38fcd657f4762e3f5b72beff1749b7",
    "si_LK-sinhala-medium.onnx": "64265b84e6ea227070b0eed61838dd03463a17cf0c34a2cc64297cdbbee9b5d3",
    "si_LK-sinhala-medium.onnx.json": "ab55a924395e70c73819d20ea620860a08821a6f1776ccfbac4bbf9f42074598",
    "si_LK-ashoka-medium.onnx": "7ad3e2fae1c8abbb389abb2cc7b17624b620082193e88407791ae68b9011a166",
    "si_LK-ashoka-medium.onnx.json": "ff7910b0816934384fe5d7342b64a84596837fba513547062dada08844b2c184",
}


def digest(path: Path) -> str:
    sha = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            sha.update(chunk)
    return sha.hexdigest()


def main(argv: list[str]) -> int:
    paths = [Path(arg) for arg in argv[1:]]
    if not paths:
        paths = [Path(name) for name in CHECKSUMS if Path(name).exists()]
    if not paths:
        print("usage: check_voice.py [voice.onnx ...]", file=sys.stderr)
        print("No listed voice files were found in the current directory.", file=sys.stderr)
        return 1
    failed = False
    for path in paths:
        expected = CHECKSUMS.get(path.name)
        if expected is None:
            for name, digest_hex in CHECKSUMS.items():
                if path.name.endswith(name) or name in path.name:
                    expected = digest_hex
                    break
        if expected is None:
            print(f"{path}: no recorded checksum for this file name", file=sys.stderr)
            failed = True
            continue
        if not path.is_file():
            print(f"{path}: file not found", file=sys.stderr)
            failed = True
            continue
        got = digest(path)
        if got != expected:
            print(f"{path}: checksum mismatch", file=sys.stderr)
            print(f"  expected {expected}", file=sys.stderr)
            print(f"  got      {got}", file=sys.stderr)
            failed = True
        else:
            print(f"{path}: ok")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
