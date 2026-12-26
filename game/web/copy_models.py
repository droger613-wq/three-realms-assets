#!/usr/bin/env python3
"""Copy the models the game loads, without unused animation clips and with the
parts of each character joined.

usage: copy_models.py <repo models dir> <output dir>
"""
import array, json, pathlib, re, shutil, struct, sys

GAME = pathlib.Path(__file__).resolve().parent.parent
CLIENT = "".join(f.read_text("utf-8") for f in (GAME / "crates/game-client/src").glob("*.rs"))
CORE = (GAME / "crates/game-core/src/world.rs").read_text("utf-8")


def wanted_models():
    paths = set(re.findall(r'"models/([\w/]+\.glb)', CLIENT + CORE))
    paths |= {f"characters/{n}.glb" for n in re.findall(r'"((?:female|tiger|race|hero)_\w+)"', CLIENT)}
    paths |= {f"characters_art/{n}.glb" for n in re.findall(r'"(char_\w+)"', CLIENT)}
    paths |= {f"monsters/{n}.glb" for n in re.findall(r'"(slime_\w+)"', CLIENT)}
    paths |= {f"props/{c}_crystal_node.glb" for c in ("mana", "black")}
    # Forged weapons in every element, and all ores.
    models = GAME.parent / "models"
    paths |= {f"weapons_elem/{f.name}" for f in (models / "weapons_elem").glob("*.glb")}
    paths |= {f"ores/{f.name}" for f in (models / "ores").glob("*.glb")}
    return sorted(paths)


def clip_names():
    actors = (GAME / "crates/game-client/src/actors.rs").read_text("utf-8")
    lists = re.findall(r'Self::\w+ => &\[([^\]]+)\]', actors)
    names = set(re.findall(r'"(\w+)"', "".join(lists)))
    if len(lists) != 8:
        raise SystemExit(f"expected 8 clip names in actors.rs, found {names}")
    return names


# What some heroes hold in the right hand; the game puts their weapon there.
IN_HAND = {"c01_08_paladin": "RHandProp", "char_08_guru_goblin_elder": "Guru_Staff", "char_16_mira_elf_chef": "Mira_Spatula"}

FORMATS = {5121: "B", 5123: "H", 5125: "I", 5126: "f"}
WIDTHS = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}


def read(doc, blob, index):
    """An accessor as one flat array."""
    a = doc["accessors"][index]
    v = doc["bufferViews"][a["bufferView"]]
    if "byteStride" in v:
        raise ValueError("interleaved")
    kind = FORMATS[a["componentType"]]
    start = v.get("byteOffset", 0) + a.get("byteOffset", 0)
    size = a["count"] * WIDTHS[a["type"]] * array.array(kind).itemsize
    return array.array(kind, blob[start:start + size])


def merge(doc, blob, empty=None):
    """Join the dozen skinned parts of a character into two or three.

    Every part is a separate draw call on the phone. Parts with a plain colour
    share one material and carry their colour in the vertices instead.
    """
    nodes = [n for n in doc["nodes"] if "mesh" in n and "skin" in n]
    joints = {tuple(s["joints"]) for s in doc.get("skins", [])}
    # The first node carries the joined parts, so it must not be the prop.
    nodes.sort(key=lambda n: n.get("name") == empty)
    if empty and nodes[-1].get("name") != empty:
        raise ValueError(f"no {empty}")
    shown_nodes = [n for n in nodes if n.get("name") != empty] if empty else nodes
    parts = [p for n in shown_nodes for p in doc["meshes"][n["mesh"]]["primitives"]]
    names = {"POSITION", "NORMAL", "TEXCOORD_0", "JOINTS_0", "WEIGHTS_0"}
    if len(parts) < 4 or len(joints) != 1 or any(
            set(p["attributes"]) != names or "targets" in p or p.get("mode", 4) != 4 for p in parts):
        return blob
    groups = {}
    for p in parts:
        m = doc["materials"][p["material"]]
        surface = m.get("pbrMetallicRoughness", {})
        glows = any(m.get("emissiveFactor", [0]))
        if "baseColorTexture" in surface or glows:
            key = p["material"]
        else:
            key = "metal" if surface.get("metallicFactor", 1) > 0.5 else "plain"
        groups.setdefault(key, []).append(p)
    blob = bytearray(blob)

    def add(values, like=None, **more):
        blob.extend(b"\0" * (-len(blob) % 4))
        doc["bufferViews"].append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(values.tobytes())})
        blob.extend(values.tobytes())
        old = {k: doc["accessors"][like][k] for k in ("componentType", "type")} if like is not None else {}
        doc["accessors"].append({**old, "bufferView": len(doc["bufferViews"]) - 1, **more})
        return len(doc["accessors"]) - 1

    joined = []
    for key, members in groups.items():
        data = {n: array.array(read(doc, blob, members[0]["attributes"][n]).typecode) for n in names}
        indices, colors, count = array.array("I"), array.array("H"), 0
        for p in members:
            here = doc["accessors"][p["attributes"]["POSITION"]]["count"]
            for n in names:
                data[n].extend(read(doc, blob, p["attributes"][n]))
            indices.extend(i + count for i in read(doc, blob, p["indices"]))
            color = doc["materials"][p["material"]].get("pbrMetallicRoughness", {}).get("baseColorFactor", [1] * 4)
            colors.extend([round(c * 65535) for c in color] * here)
            count += here
        attributes = {}
        textured = not isinstance(key, str) and "baseColorTexture" in doc["materials"][key].get("pbrMetallicRoughness", {})
        for n in sorted(names if textured else names - {"TEXCOORD_0"}):
            bounds = {}
            if n == "POSITION":
                bounds = {"min": [min(data[n][k::3]) for k in range(3)], "max": [max(data[n][k::3]) for k in range(3)]}
            normal = {"normalized": True} if doc["accessors"][members[0]["attributes"][n]].get("normalized") else {}
            attributes[n] = add(data[n], members[0]["attributes"][n], count=count, **bounds, **normal)
        material = key
        if isinstance(key, str):
            attributes["COLOR_0"] = add(colors, componentType=5123, type="VEC4", normalized=True, count=count)
            metal = key == "metal"
            doc["materials"].append({"name": key, "doubleSided": True, "pbrMetallicRoughness": {
                "metallicFactor": 0.86 if metal else 0, "roughnessFactor": 0.28 if metal else 0.76}})
            material = len(doc["materials"]) - 1
        small = count < 65535
        packed = array.array("H" if small else "I", indices)
        joined.append({"attributes": attributes, "material": material, "indices": add(
            packed, componentType=5123 if small else 5125, type="SCALAR", count=len(packed))})
    first = nodes[0]
    doc["meshes"].append({"name": "Character", "primitives": joined})
    first["mesh"] = len(doc["meshes"]) - 1
    gone = [i for i, n in enumerate(doc["nodes"]) if any(n is x for x in nodes[1:])]
    for n in nodes[1:]:
        del n["mesh"], n["skin"]
    for n in doc["nodes"] + doc["scenes"]:
        for k in ("children", "nodes"):
            left = [c for c in n.get(k, []) if c not in gone]
            if left:
                n[k] = left
            else:
                n.pop(k, None)
    # Meshes nobody shows any more must not be packed.
    shown = {n["mesh"] for n in doc["nodes"] if "mesh" in n}
    order = {old: new for new, old in enumerate(sorted(shown))}
    doc["meshes"] = [doc["meshes"][i] for i in order]
    for n in doc["nodes"]:
        if "mesh" in n:
            n["mesh"] = order[n["mesh"]]
    return bytes(blob)


def slim(data, keep, empty=None):
    json_len = struct.unpack("<I", data[12:16])[0]
    doc = json.loads(data[20:20 + json_len])
    blob = data[20 + json_len + 8:]
    if len(doc.get("animations", [])) < 2:
        return data
    doc["animations"] = [a for a in doc["animations"] if a["name"] in keep]
    blob = merge(doc, blob, empty)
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
        small = slim(data, keep, IN_HAND.get(pathlib.Path(path).stem))
        (target / path).parent.mkdir(parents=True, exist_ok=True)
        (target / path).write_bytes(small)
        before, after = before + len(data), after + len(small)
    print(f"{len(wanted_models())} models: {before / 1e6:.1f} MB -> {after / 1e6:.1f} MB")


main()
