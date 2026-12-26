#!/usr/bin/env python3
"""Copy the models the game loads, dropping unused animation clips.

usage: copy_models.py <repo models dir> <output dir>
"""
import json, pathlib, re, shutil, struct, sys

GAME = pathlib.Path(__file__).resolve().parent.parent
CLIENT = "".join(f.read_text("utf-8") for f in (GAME / "crates/game-client/src").glob("*.rs"))
CORE = (GAME / "crates/game-core/src/world.rs").read_text("utf-8")


def wanted_models():
    paths = set(re.findall(r'"models/([\w/]+\.glb)', CLIENT + CORE))
    paths |= {f"characters/{n}.glb" for n in re.findall(r'"((?:female|tiger|race|hero)_\w+)"', CLIENT)}
    paths |= {f"characters_art/{n}.glb" for n in re.findall(r'"(char_\w+)"', CLIENT)}
    paths |= {f"monsters/{n}.glb" for n in re.findall(r'"(slime_\w+)"', CLIENT)}
    paths |= {f"props/{c}_crystal_node.glb" for c in ("mana", "black")}
    return sorted(paths)


def clip_names():
    actors = (GAME / "crates/game-client/src/actors.rs").read_text("utf-8")
    lists = re.findall(r'Self::\w+ => &\[([^\]]+)\]', actors)
    names = set(re.findall(r'"(\w+)"', "".join(lists)))
    if len(lists) != 8:
        raise SystemExit(f"expected 8 clip names in actors.rs, found {names}")
    return names


def slim(data, keep):
    json_len = struct.unpack("<I", data[12:16])[0]
    doc = json.loads(data[20:20 + json_len])
    blob = data[20 + json_len + 8:]
    if len(doc.get("animations", [])) < 2:
        return data
    doc["animations"] = [a for a in doc["animations"] if a["name"] in keep]
    # Accessors still referenced, then the buffer views they need.
    used = set()
    for a in doc["animations"]:
        for s in a["samplers"]:
            used |= {s["input"], s["output"]}
    for m in doc["meshes"]:
        for p in m["primitives"]:
            used |= set(p["attributes"].values())
            used |= {p["indices"]} if "indices" in p else set()
            for t in p.get("targets", []):
                used |= set(t.values())
    used |= {s["inverseBindMatrices"] for s in doc.get("skins", []) if "inverseBindMatrices" in s}
    accessors = {old: new for new, old in enumerate(sorted(used))}
    doc["accessors"] = [doc["accessors"][i] for i in accessors]
    if any("sparse" in a for a in doc["accessors"]):
        return data
    views = {a["bufferView"] for a in doc["accessors"] if "bufferView" in a}
    views |= {i["bufferView"] for i in doc.get("images", []) if "bufferView" in i}
    out, remap, kept = bytearray(), {}, []
    for old in sorted(views):
        v = doc["bufferViews"][old]
        start = v.get("byteOffset", 0)
        out += b"\0" * (-len(out) % 4)
        remap[old] = len(kept)
        kept.append({**v, "byteOffset": len(out)})
        out += blob[start:start + v["byteLength"]]
    doc["bufferViews"] = kept
    for holder in doc["accessors"] + doc.get("images", []):
        if "bufferView" in holder:
            holder["bufferView"] = remap[holder["bufferView"]]
    for a in doc["animations"]:
        for s in a["samplers"]:
            s["input"], s["output"] = accessors[s["input"]], accessors[s["output"]]
    for m in doc["meshes"]:
        for p in m["primitives"]:
            p["attributes"] = {k: accessors[i] for k, i in p["attributes"].items()}
            if "indices" in p:
                p["indices"] = accessors[p["indices"]]
            for t in p.get("targets", []):
                t.update({k: accessors[i] for k, i in t.items()})
    for s in doc.get("skins", []):
        if "inverseBindMatrices" in s:
            s["inverseBindMatrices"] = accessors[s["inverseBindMatrices"]]
    out += b"\0" * (-len(out) % 4)
    doc["buffers"] = [{"byteLength": len(out)}]
    text = json.dumps(doc, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    total = 12 + 8 + len(text) + 8 + len(out)
    return (struct.pack("<III", 0x46546C67, 2, total)
            + struct.pack("<II", len(text), 0x4E4F534A) + text
            + struct.pack("<II", len(out), 0x004E4942) + bytes(out))


def main():
    source, target = map(pathlib.Path, sys.argv[1:3])
    keep, before, after = clip_names(), 0, 0
    for path in wanted_models():
        data = (source / path).read_bytes()  # fails the build if a model is missing
        small = slim(data, keep)
        (target / path).parent.mkdir(parents=True, exist_ok=True)
        (target / path).write_bytes(small)
        before, after = before + len(data), after + len(small)
    print(f"{len(wanted_models())} models: {before / 1e6:.1f} MB -> {after / 1e6:.1f} MB")


main()
