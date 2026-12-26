#!/usr/bin/env python3
"""Find walls that lie in exactly the same plane with different colours (they
flicker as torn patches) and lift the smaller one a little.

usage: fix_overlaps.py [--write] <model.glb>...
"""
import io, json, struct, sys
import numpy as np
from PIL import Image

NEAR = 0.004  # closer than this counts as the same plane
LIFT = 0.025
KINDS = {5126: "f4", 5125: "u4", 5123: "u2", 5121: "u1"}
WIDTH = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}


def view(d, data, i):
    a = d["accessors"][i]
    v = d["bufferViews"][a["bufferView"]]
    n, t = WIDTH[a["type"]], np.dtype(KINDS[a["componentType"]])
    step = v.get("byteStride", n * t.itemsize)
    at = v.get("byteOffset", 0) + a.get("byteOffset", 0)
    return np.ndarray((a["count"], n), t, data, at, (step, t.itemsize))


def colours(d, data, p, tri):
    m = d["materials"][p["material"]] if "material" in p else {}
    pbr = m.get("pbrMetallicRoughness", {})
    base = np.array(pbr.get("baseColorFactor", [1, 1, 1, 1])[:3])
    if "baseColorTexture" not in pbr or "TEXCOORD_0" not in p["attributes"]:
        return np.tile(base, (len(tri), 1))
    v = d["bufferViews"][d["images"][d["textures"][pbr["baseColorTexture"]["index"]]["source"]]["bufferView"]]
    at = v.get("byteOffset", 0)
    img = np.asarray(Image.open(io.BytesIO(bytes(data[at:at + v["byteLength"]]))).convert("RGB")) / 255
    uv = view(d, data, p["attributes"]["TEXCOORD_0"])[tri].mean(1) % 1
    h, w = img.shape[:2]
    return img[(uv[:, 1] * h).astype(int) % h, (uv[:, 0] * w).astype(int) % w] * base


def covers(big, small, n):
    """Some point well inside the small triangle lies inside the big one."""
    keep = [i for i in range(3) if i != np.argmax(abs(n))]
    a, b, c = big[:, keep]
    m = np.array([b - a, c - a]).T
    if abs(np.linalg.det(m)) < 1e-9:
        return False
    w = np.array([[1, 1, 1], [4, 1, 1], [1, 4, 1], [1, 1, 4]]) / [[3], [6], [6], [6]]
    s, t = np.linalg.solve(m, (w @ small[:, keep] - a).T)
    return bool(((s > 0.02) & (t > 0.02) & (s + t < 0.98)).any())


def check(path, write):
    raw = bytearray(open(path, "rb").read())
    n = struct.unpack("<I", raw[12:16])[0]
    d = json.loads(raw[20:20 + n])
    data = memoryview(raw)[28 + n:]
    found = 0
    for mesh in d.get("meshes", []):
        pos, tris, cols, home = [], [], [], []
        for p in mesh["primitives"]:
            v = view(d, data, p["attributes"]["POSITION"])
            t = view(d, data, p["indices"]).reshape(-1, 3).astype(int)
            pos.append(v)
            cols.append(colours(d, data, p, t))
            tris.append(t + sum(len(x) for x in pos[:-1]))
        xyz = np.concatenate(pos).astype(float)
        tri, col = np.concatenate(tris), np.concatenate(cols)
        # Shells: triangles joined through corners at the same place.
        _, spot = np.unique(xyz.round(4), axis=0, return_inverse=True)
        spot = spot.reshape(-1)
        group = np.arange(spot.max() + 1)
        def root(i):
            while group[i] != i:
                group[i] = group[group[i]]
                i = group[i]
            return i
        for t in spot[tri]:
            for o in t[1:]:
                group[root(o)] = root(t[0])
        shell = np.array([root(i) for i in spot])
        c = xyz[tri]
        cross = np.cross(c[:, 1] - c[:, 0], c[:, 2] - c[:, 0])
        area = np.linalg.norm(cross, axis=1) / 2
        normal = cross / (2 * area[:, None] + 1e-12)
        depth = (normal * c[:, 0]).sum(1)
        # Nobody sees a model from below.
        big = np.where((area > 0.02) & (normal[:, 1] > -0.5))[0]
        lift = {}
        for k, i in enumerate(big):
            rest = big[k + 1:]
            same = rest[(normal[rest] @ normal[i] > 0.9995) & (abs(depth[rest] - depth[i]) < NEAR)]
            for j in same:
                if shell[tri[i][0]] == shell[tri[j][0]] or abs(col[i] - col[j]).max() < 0.08:
                    continue
                a, b = (i, j) if area[i] >= area[j] else (j, i)
                if covers(c[a], c[b], normal[a]) or covers(c[b], c[a], normal[a]):
                    lift[(shell[tri[b][0]], tuple(normal[b].round(2)), round(depth[b], 2))] = b
        for (s, _, _), b in lift.items():
            on = (shell == s) & (abs(xyz @ normal[b] - depth[b]) < NEAR)
            at = 0
            for v in pos:
                part = on[at:at + len(v)]
                v[part] += (normal[b] * LIFT).astype("f4")
                at += len(v)
            print(f"{path}: area {area[b]:.2f} at {c[b].mean(0).round(2)} facing {normal[b].round(2)}")
        found += len(lift)
    if write and found:
        open(path, "wb").write(raw)
    return found


def main():
    files = [a for a in sys.argv[1:] if a != "--write"]
    print(sum(check(f, "--write" in sys.argv) for f in files), "overlaps in", len(files), "models")


main()
