#!/usr/bin/env python3
"""Lista entradas del AFS (id de juego = indice + 1) con nombre y primeros bytes.
    python3 afs_list.py PZS3US1.AFS 0x590 0x5A0"""
import struct, sys


def toc(path):
    with open(path, "rb") as f:
        assert f.read(4) == b"AFS\0"
        n = struct.unpack("<I", f.read(4))[0]
        ents = [struct.unpack("<II", f.read(8)) for _ in range(n)]
        no, nl = struct.unpack("<II", f.read(8))
        names = [""] * n
        if no and nl >= n * 0x30:
            f.seek(no)
            blob = f.read(n * 0x30)
            names = [blob[i * 0x30:i * 0x30 + 32].split(b"\0")[0].decode("cp932", "replace") for i in range(n)]
    return ents, names


def read_id(path, fid):
    ents, _ = toc(path)
    off, size = ents[fid - 1]
    with open(path, "rb") as f:
        f.seek(off)
        return f.read(size)


if __name__ == "__main__":
    p, lo, hi = sys.argv[1], int(sys.argv[2], 0), int(sys.argv[3], 0)
    ents, names = toc(p)
    with open(p, "rb") as f:
        for fid in range(lo, hi):
            off, size = ents[fid - 1]
            f.seek(off)
            h = f.read(16)
            print(f"id {fid:#06x} ({fid:5d})  size {size:9d}  {names[fid - 1]:32s} {h.hex()}")
