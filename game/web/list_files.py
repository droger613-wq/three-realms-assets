#!/usr/bin/env python3
"""Write files.json: every file of the build with a fingerprint of its content
and about how many bytes travel to fetch it (the host sends text and code
compressed). `offline.js` compares these lists to fetch only what changed.

usage: list_files.py <dist dir> <build commit>
"""
import gzip, hashlib, json, pathlib, sys

PACKED = {".html", ".js", ".json", ".wasm", ".svg", ".webmanifest"}
# Not part of the game, or always asked for from the network.
LEFT_OUT = {"files.json", "version.json", "sw.js"}

dist, commit = pathlib.Path(sys.argv[1]), sys.argv[2]
files = {}
for f in sorted(p for p in dist.rglob("*") if p.is_file()):
    name = f.relative_to(dist).as_posix()
    if name in LEFT_OUT or f.suffix in {".md", ".ts"}:
        continue
    data = f.read_bytes()
    size = len(gzip.compress(data, 6)) if f.suffix in PACKED else len(data)
    files[name] = [hashlib.sha256(data).hexdigest()[:16], size]
(dist / "files.json").write_text(json.dumps({"commit": commit, "files": files}, separators=(",", ":")))
print(f"{len(files)} files, {sum(s for _, s in files.values()) / 1e6:.1f} MB to fetch all of them")
