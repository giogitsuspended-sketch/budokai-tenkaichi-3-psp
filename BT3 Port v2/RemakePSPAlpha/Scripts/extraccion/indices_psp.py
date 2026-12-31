#!/usr/bin/env python3
"""Índices que lee el port al arrancar (Docs/port/EXPORTAR_TODO_DISENO.md, §6.3). No contienen datos del juego salvo
nombres y números de personaje / escenario.

roster.bin  "BT3R" v1 (little endian):
  'BT3R', u32 version=1, u32 npers, u32 nformas
  npers   x { u16 primera_forma, u8 nformas, u8 0, char nombre[44] }            (48 B)
  nformas x { u16 chara, u8 mascara_trajes (bit n = c<chara>_n<n>.bin), u8 stocks, char nombre[44] }  (48 B)
escenarios.bin "BT3E" v1:
  'BT3E', u32 version=1, u32 n, u32 0
  n x { u8 esc, u8 banderas (bit0 cielo, bit1 terreno, bit2 colision), u16 0, u32 bytes_reserva, char nombre[40] }  (48 B)
Nombres ASCII terminados en 0 y rellenos con 0; un nombre más largo se corta.
"""
import struct

VERSION = 1


def _nombre(s, n):
    b = s.encode("ascii", "replace")[:n - 1]
    return b + b"\0" * (n - len(b))


def _leer_nombre(b):
    return b.split(b"\0", 1)[0].decode("ascii")


def escribir_roster(personajes):
    cab, formas = [], []
    for p in personajes:
        cab.append(struct.pack("<HBB", len(formas), len(p["formas"]), 0) + _nombre(p["nombre"], 44))
        for f in p["formas"]:
            formas.append(struct.pack("<HBB", f["chara"], f["trajes"], f["stocks"]) + _nombre(f["nombre"], 44))
    return struct.pack("<4sIII", b"BT3R", VERSION, len(cab), len(formas)) + b"".join(cab) + b"".join(formas)


def leer_roster(b):
    mag, ver, np_, nf = struct.unpack_from("<4sIII", b, 0)
    if mag != b"BT3R" or ver != VERSION or len(b) != 16 + 48 * (np_ + nf):
        raise ValueError("roster.bin no válido")
    base = 16 + 48 * np_
    formas = []
    for i in range(nf):
        o = base + 48 * i
        chara, trajes, stocks = struct.unpack_from("<HBB", b, o)
        formas.append({"nombre": _leer_nombre(b[o + 4:o + 48]), "chara": chara, "trajes": trajes, "stocks": stocks})
    out = []
    for i in range(np_):
        o = 16 + 48 * i
        f0, n, _ = struct.unpack_from("<HBB", b, o)
        out.append({"nombre": _leer_nombre(b[o + 4:o + 48]), "formas": formas[f0:f0 + n]})
    return out


def escribir_escenarios(escenarios):
    ent = []
    for e in escenarios:
        ban = (1 if e["cielo"] else 0) | (2 if e["terreno"] else 0) | (4 if e["col"] else 0)
        ent.append(struct.pack("<BBHI", e["esc"], ban, 0, e["bytes"]) + _nombre(e["nombre"], 40))
    return struct.pack("<4sIII", b"BT3E", VERSION, len(ent), 0) + b"".join(ent)


def leer_escenarios(b):
    mag, ver, n, _ = struct.unpack_from("<4sIII", b, 0)
    if mag != b"BT3E" or ver != VERSION or len(b) != 16 + 48 * n:
        raise ValueError("escenarios.bin no válido")
    out = []
    for i in range(n):
        o = 16 + 48 * i
        esc, ban, _, by = struct.unpack_from("<BBHI", b, o)
        out.append({"esc": esc, "nombre": _leer_nombre(b[o + 8:o + 48]), "cielo": bool(ban & 1),
                    "terreno": bool(ban & 2), "col": bool(ban & 4), "bytes": by})
    return out
