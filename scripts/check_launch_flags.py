#!/usr/bin/env python3
"""Fail a build whose packaged launcher pins the garbage collector or the heap.

The jpackage launcher reports one opaque error -- "Failed to launch JVM" -- for
every reason the JVM cannot be created: a jlink runtime missing a module, a
launcher argument the JVM rejects, or a heap the machine cannot give the JVM.
The launcher arguments are baked into the generated LunarTune.cfg, so the heap
variants can be refused before an artifact is ever published.

The JVM's own ergonomics pick a collector and a heap that fit the machine they
run on: SerialGC over roughly a quarter of the RAM on a small laptop, G1 on a
large desktop. Pinning either in the launcher arguments overrides that choice,
and on a 1 GB machine a pinned G1 with a 45% heap ceiling cannot reserve its
heap at startup -- which is exactly the "Failed to launch JVM" the launcher
then reports. The packaged launcher must therefore carry no heap or collector
flags at all.

Usage: check_launch_flags.py <app-image-root-or-cfg> [...]
"""

from __future__ import annotations

import sys
from pathlib import Path

# Substrings that must not appear anywhere in a packaged launcher's arguments.
FORBIDDEN = (
    "-Xmx",
    "-Xms",
    "UseG1GC",
    "UseParallelGC",
    "UseSerialGC",
    "UseShenandoahGC",
    "UseZGC",
    "UseEpsilonGC",
    "UseStringDeduplication",
    "MaxRAMPercentage",
    "MinRAMPercentage",
    "InitialHeapSize",
    "MaxHeapSize",
    "NewSize",
    "MaxNewSize",
    "MetaspaceSize",
)

CFG_NAME = "LunarTune.cfg"


def pinned_flags(cfg: Path) -> list[str]:
    """The forbidden flags this launcher's arguments carry."""
    text = cfg.read_text(encoding="utf-8", errors="replace")
    return [flag for flag in FORBIDDEN if flag in text]


def collect_cfgs(roots: list[Path]) -> list[Path]:
    """Every packaged launcher config under the given roots."""
    cfgs: list[Path] = []
    for root in roots:
        if root.is_file():
            cfgs.append(root)
        elif root.is_dir():
            cfgs.extend(sorted(p for p in root.rglob(CFG_NAME) if p.is_file()))
        else:
            print(f"check_launch_flags: no such path: {root}", file=sys.stderr)
            raise SystemExit(2)
    return cfgs


def main(argv: list[str]) -> int:
    roots = [Path(arg) for arg in argv[1:]]
    if not roots:
        print("usage: check_launch_flags.py <app-image-root> [...]", file=sys.stderr)
        return 2

    cfgs = collect_cfgs(roots)
    if not cfgs:
        print(
            "check_launch_flags: no packaged "
            + CFG_NAME
            + " found in "
            + ", ".join(str(root) for root in roots)
            + " -- the app image was not built, so the launcher arguments were never checked",
            file=sys.stderr,
        )
        return 2

    failures = 0
    for cfg in cfgs:
        hits = pinned_flags(cfg)
        if hits:
            failures += 1
            print(f"check_launch_flags: FAIL {cfg}", file=sys.stderr)
            print(f"    pins {', '.join(hits)}", file=sys.stderr)
        else:
            print(f"check_launch_flags: OK   {cfg}")

    if failures:
        print(
            "check_launch_flags: the packaged launcher must let the JVM pick its own\n"
            "garbage collector and heap size. Remove the flags above from\n"
            "compose.desktop { jvmArgs(...) } in desktop/build.gradle.kts: pinning them\n"
            "makes the JVM fail to reserve its heap on low-RAM machines, which the\n"
            "launcher reports as \"Failed to launch JVM\".",
            file=sys.stderr,
        )
        return 1

    print(
        f"check_launch_flags: {len(cfgs)} packaged launcher(s) carry no heap or collector flags"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
