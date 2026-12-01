#!/usr/bin/env python3
"""Rasterize the pinned Java PlantUML icon catalogs for offline use."""
import argparse
import hashlib
from pathlib import Path
import struct
import subprocess
from zipfile import ZipFile

JAR_SHA256 = "7a3eacbccd08311f14b107b1254e179adc1f81fa8bd52bbaf563a37f00ea026f"
BASE = "net/sourceforge/plantuml/"


def generate(jar_path):
    if hashlib.sha256(jar_path.read_bytes()).hexdigest() != JAR_SHA256:
        raise ValueError("Expected the pinned PlantUML 1.2026.2 oracle jar")
    assets = bytearray()
    aliases = {}
    unicode = {}
    with ZipFile(jar_path) as jar:
        emoji = BASE + "emoji/data/"
        iconic = BASE + "openiconic/data/"
        for line in jar.read(emoji + "emoji.txt").decode().splitlines():
            if not line or line.startswith("#"):
                continue
            code, *names = line.split(";")
            svg = jar.read(emoji + code + ".svg")
            if not svg.lstrip().startswith(b"<svg"):
                svg = b'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 36 36">' + svg + b"</svg>"
            span = insert(svg, ["e:" + name for name in (code, *names) if name], assets, aliases)
            if all(ch in "0123456789abcdef" for ch in code):
                unicode["u:" + code] = span
        for name in jar.read(iconic + "all.txt").decode().split():
            insert(jar.read(iconic + name + ".svg"), ["i:" + name], assets, aliases)
    here = Path(__file__).parent
    (here / "icons.bin").write_bytes(assets)
    for file, entries in [("index.tsv", aliases), ("unicode.tsv", unicode)]:
        (here / file).write_text("".join(
            f"{name}\t{start}\t{end}\n" for name, (start, end) in sorted(entries.items())),
            encoding="utf-8")


def insert(svg, names, assets, aliases):
    png = subprocess.run(
        ["rsvg-convert", "--width", "32", "--height", "32"],
        input=svg, check=True, capture_output=True,
    ).stdout
    if struct.unpack_from(">II", png, 16) != (32, 32):
        raise ValueError(names)
    start = len(assets)
    assets.extend(png)
    for name in names:
        aliases.setdefault(name, (start, len(assets)))
    return start, len(assets)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("jar", type=Path)
    generate(parser.parse_args().jar)
