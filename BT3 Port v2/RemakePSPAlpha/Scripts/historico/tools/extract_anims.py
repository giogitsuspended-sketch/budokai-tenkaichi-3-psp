#!/usr/bin/env python3
"""Extrae las animaciones de un personaje de BT3 (SLUS-21678) a JSON + lista CSV/Markdown.

    python3 -I extract_anims.py <PZS3US1.AFS> <chara> <carpeta de salida> <nombre> [comun2_flags.json]

Fuentes (descompilacion): include/battle/bobj_a.h (formato), src/battle/bobj_a.c (BtlObjAnim_Load / SamplePose /
UpdateEvents / Retarget), src/sys/math3d.c (Quat_Unpack), src/battle/bobj_a.c BtlObj_BindTables (las entradas de
archivo son base 1: la entrada n es el miembro n-1 del contenedor).

  archivo 0x590 + chara*10 + 8: contenedor; miembro i (0..0x19D) = movimiento i, comprimido BPE {u32 raw, u32 packed}.
  archivo de modelo, miembros 0x1C..0x23 (entradas 0x1D..0x24): movimientos 0x19E..0x1A5 del modelo, sin comprimir.
  movimiento: u8 unk00, u8 eventos, u16 longitud (ultimo fotograma), u16 unk04, u16 pista[71] (offset /4, 0 = reposo),
  eventos de 0x10 bytes en +0x94: u64 attr, u16 fotograma, u16 forma (offset /4 al volumen), u32 arg.
  pista: u16 flags (bit0 = solo rotacion), u16 n; solo rotacion: u64 quat[n] + u16 fotograma[n];
         completa: n x {f32 x, y, z; u32 fotograma; u64 quat} (0x18).
"""
import csv, json, math, os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "..", "Source", "repo", "port", "vita", "tools"))
from afs_list import read_id  # noqa: E402
import bt3tex  # noqa: E402
from anim_names import ANIM_NAMES  # noqa: E402

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]
u16 = lambda d, o: struct.unpack_from("<H", d, o)[0]
NODES = 71
ANIM_MAX = 0x19E


def members(d):
    n = u32(d, 0)
    offs = [u32(d, 4 + 4 * i) for i in range(n)]
    nz = sorted(set(o for o in offs if o))
    ends = dict(zip(nz, nz[1:] + [len(d)]))
    return [d[o:ends[o]] if o else b"" for o in offs]


def quat_unpack(p):
    """src/sys/math3d.c Quat_Unpack: 3 x 20 bits, el mayor componente (indice en bits 60..63) se reconstruye."""
    largest = (p >> 60) & 0xF
    v = [((p >> (i * 20)) & 0xFFFFF) * (1.0 / 1048575.0) - 0.5 for i in range(3)]
    v = [x * 1.41421356 for x in v]
    s = sum(x * x for x in v)
    w = math.sqrt(max(0.0, 1.0 - s))
    v.insert(largest if largest < 4 else 3, w)
    return [round(x, 6) for x in v[:4]]  # x, y, z, w


def parse_motion(a):
    ev_n, length, unk04 = a[1], u16(a, 2), u16(a, 4)
    tracks = {}
    for node in range(NODES):
        off = u16(a, 6 + node * 2)
        if not off:
            continue
        p = off * 4
        flags, n = u16(a, p), u16(a, p + 2)
        keys = []
        if flags & 1:
            times = p + 4 + n * 8
            for k in range(n):
                q = struct.unpack_from("<Q", a, p + 4 + k * 8)[0]
                keys.append(dict(f=u16(a, times + k * 2), q=quat_unpack(q)))
            tracks[node] = dict(rotOnly=True, keys=keys)
        else:
            for k in range(n):
                x, y, z, fr = struct.unpack_from("<fffI", a, p + 4 + k * 0x18)
                q = struct.unpack_from("<Q", a, p + 4 + k * 0x18 + 16)[0]
                keys.append(dict(f=fr, p=[round(x, 5), round(y, 5), round(z, 5)], q=quat_unpack(q)))
            tracks[node] = dict(rotOnly=False, keys=keys)
    events = []
    for i in range(ev_n):
        lo, hi, fr, shape, arg = struct.unpack_from("<IIHHI", a, 0x94 + i * 16)
        attr = lo | (hi << 32)
        e = dict(frame=fr, attr="0x%016X" % attr, bits=[b for b in range(64) if attr >> b & 1], arg="0x%X" % arg)
        if attr & 1:
            x, y, z, _u, r0, r1, r2 = struct.unpack_from("<7f", a, shape * 4)
            e["hit_begin"] = dict(sphere=bool(attr >> 32 & 1), attackNodeMask="0x%X" % arg,
                                  offset=[round(x, 4), round(y, 4), round(z, 4)], r=[round(r0, 4), round(r1, 4), round(r2, 4)])
        if attr & 2:
            e["hit_end"] = True
        events.append(e)
    return dict(unk00=a[0], length=length, unk04=unk04, tracks=tracks, events=events)


def main():
    afs, chara, out, name = sys.argv[1], int(sys.argv[2], 0), sys.argv[3], sys.argv[4]
    flags_tbl = json.load(open(sys.argv[5])) if len(sys.argv) > 5 else None
    os.makedirs(os.path.join(out, "movimientos"), exist_ok=True)
    fid = 0x590 + chara * 10 + 8
    anims = members(read_id(afs, fid))
    model = members(read_id(afs, 0x590 + chara * 10))
    rows = []
    problems = []
    for i in range(ANIM_MAX + 8):
        if i < ANIM_MAX:
            src = "archivo %#x miembro %d (BPE)" % (fid, i)
            blob = anims[i] if i < len(anims) else b""
            if len(blob) < 8 or u32(blob, 0) == 0:
                rows.append(dict(id=i, hex="0x%03X" % i, name=ANIM_NAMES.get(i, ""), present=0))
                continue
            try:
                a = bt3tex.unpack(blob)
            except Exception as ex:  # noqa: BLE001
                problems.append("mov %#x: BPE %s" % (i, ex))
                continue
        else:
            src = "modelo %#x miembro %d (sin comprimir)" % (0x590 + chara * 10, 0x1C + i - ANIM_MAX)
            a = model[0x1C + i - ANIM_MAX]
            if len(a) < 0x94:
                rows.append(dict(id=i, hex="0x%03X" % i, name=ANIM_NAMES.get(i, ""), present=0))
                continue
        try:
            m = parse_motion(a)
        except Exception as ex:  # noqa: BLE001
            problems.append("mov %#x: %s" % (i, ex))
            continue
        # comprobaciones: fotogramas de las claves dentro de 0..longitud y crecientes; cuaterniones unitarios
        for node, t in m["tracks"].items():
            fr = [k["f"] for k in t["keys"]]
            if fr != sorted(fr):
                problems.append("mov %#x nodo %d: fotogramas no crecientes" % (i, node))
            if fr and fr[-1] > m["length"] + 1:
                problems.append("mov %#x nodo %d: clave %d > longitud %d" % (i, node, fr[-1], m["length"]))
            for k in t["keys"]:
                n2 = sum(c * c for c in k["q"])
                if abs(n2 - 1) > 1e-3:
                    problems.append("mov %#x nodo %d: cuaternion no unitario %.4f" % (i, node, n2))
                    break
        m.update(id=i, name=ANIM_NAMES.get(i, ""), source=src, decodedBytes=len(a))
        fl = flags_tbl[i] if flags_tbl and i < len(flags_tbl) else None
        if fl is not None:
            m["animFlags"] = "0x%08X" % fl
        fn = "mov_%03X.json" % i
        with open(os.path.join(out, "movimientos", fn), "w") as f:
            json.dump(m, f, separators=(",", ":"))
        hits = sum(1 for e in m["events"] if "hit_begin" in e)
        full = sum(1 for t in m["tracks"].values() if not t["rotOnly"])
        rows.append(dict(id=i, hex="0x%03X" % i, name=m["name"], present=1, length=m["length"],
                         seconds=round(m["length"] / 60.0, 3), tracks=len(m["tracks"]), trans_tracks=full,
                         keys=sum(len(t["keys"]) for t in m["tracks"].values()), events=len(m["events"]), hit_windows=hits,
                         root_moves=int(0 in m["tracks"] and not m["tracks"][0]["rotOnly"]),
                         flags=m.get("animFlags", ""), file="movimientos/" + fn))
    cols = ["id", "hex", "name", "present", "length", "seconds", "tracks", "trans_tracks", "keys", "events",
            "hit_windows", "root_moves", "flags", "file"]
    with open(os.path.join(out, "lista_animaciones_%s.csv" % name), "w", newline="", encoding="utf-8") as f:
        w = csv.DictWriter(f, cols)
        w.writeheader()
        for r in rows:
            w.writerow(r)
    present = [r for r in rows if r.get("present")]
    md = ["# Animaciones de %s (personaje %d, SLUS-21678)" % (name, chara), "",
          "Fuente: archivo %#x (movimientos 0x000-0x19D, BPE) y archivo de modelo %#x miembros 0x1C-0x23 (0x19E-0x1A5)."
          % (fid, 0x590 + chara * 10), "",
          "Presentes: %d de %d. Longitud en fotogramas de animacion; el juego avanza `step` por actualizacion "
          "(30 Hz) y la duracion real la fija cada accion (`step = longitud / (segundos * 30)`). La columna 's@60' "
          "es solo longitud/60 como referencia." % (len(present), len(rows)), "",
          "| id | nombre (de la descompilacion; vacio = sin identificar) | long. | s@60 | pistas | con traslacion | "
          "eventos | ventanas de golpe | flags (comun 2) |", "|---|---|---|---|---|---|---|---|---|"]
    for r in rows:
        if r.get("present"):
            md.append("| %s | %s | %d | %.2f | %d | %d | %d | %d | %s |" % (r["hex"], r["name"], r["length"], r["seconds"],
                                                                        r["tracks"], r["trans_tracks"], r["events"],
                                                                        r["hit_windows"], r["flags"]))
        else:
            md.append("| %s | %s | (vacia) | | | | | | |" % (r["hex"], r["name"]))
    with open(os.path.join(out, "lista_animaciones_%s.md" % name), "w", encoding="utf-8") as f:
        f.write("\n".join(md) + "\n")
    with open(os.path.join(out, "problemas_%s.txt" % name), "w", encoding="utf-8") as f:
        f.write("\n".join(problems) + ("\n" if problems else "sin problemas\n"))
    print(name, "presentes", len(present), "de", len(rows), "problemas", len(problems))


if __name__ == "__main__":
    main()
