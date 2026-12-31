#!/usr/bin/env python3
"""Extrae los datos de combate que necesita el comportamiento del jugador (SLUS-21678).

    python3 -I extract_battle_data.py <PZS3US1.AFS original> <SLUS_216.78> <salida> <chara>:<nombre> ...

Por personaje (archivo de modelo 0x590 + chara*10; entrada n del juego = miembro n-1, BtlObj_BindTables):
  miembro 0x11 (entrada 0x12) parametros generales   -> objeto +0x91C  BtlParam (btl_tech_a.h) + BtlTechBParam (btl_tech_b.h)
  miembro 0x12 (entrada 0x13) 0xA3 registros de ataque de 0x30 -> +0x920  BtlAtkRecord
  miembro 0x13 (entrada 0x14) 13 ki blasts de 0x34   -> +0x924  BtlKiBlastData
  miembro 0x14 (entrada 0x15) movimiento             -> +0x928  BtlMoveData
  miembro 0x17 (entrada 0x18) tecnicas ranuras 2..4  -> +0x92C  BtlSuperData
  miembro 0x18 (entrada 0x19) habilidades ranuras 0..1 -> +0x930 BtlSkillData
  miembros 0x15, 0x16, 0x1A, 0x1B (entradas 0x16, 0x17, 0x1B, 0x1C): pose de referencia / cadenas secundarias /
  cortes de camara: se guardan en crudo (hex).
Comun (archivo 2, FILE_TABLE de btl_char_mgr.c): palabra 3 flags por animacion, 5 cortes de camara, 6 voces,
  7 filas de las acciones de ataque 0x70..0xAD, 8 registro base por personaje {vida max, ki inicial, -, stocks},
  9 filas de aviso de tecnica.
Ejecutable: gBtlStatCurve (0x2EE7C0, f32[13][3]) y el esqueleto de referencia de los movimientos (0x2F2420, 71 x xyz).
"""
import json, os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]


def members(d):
    n = u32(d, 0)
    offs = [u32(d, 4 + 4 * i) for i in range(n)]
    nz = sorted(set(o for o in offs if o))
    ends = dict(zip(nz, nz[1:] + [len(d)]))
    return [d[o:ends[o]] if o else b"" for o in offs]


def rd(fmt, d, o):
    v = struct.unpack_from("<" + fmt, d, o)
    return v[0] if len(v) == 1 else list(v)


def rf(x):
    return round(x, 5) if isinstance(x, float) else x


def rl(v):
    return [rf(x) for x in v] if isinstance(v, list) else rf(v)


def struct_read(d, fields):
    """fields: (offset, nombre, fmt, nota)"""
    out = {}
    for off, name, fmt, note in fields:
        out[name] = dict(off="0x%X" % off, value=rl(rd(fmt, d, off)), note=note)
    return out


PARAM = [
    (0x00, "unk0", "H", "bit 0x80 probado por 7 llamadores"),
    (0x02, "unk2", "b", "4 = inmune a agarres, rush y algunas esquivas"),
    (0x03, "auraKind", "b", "tipo de aura"),
    (0x10, "flags", "I", "BtlParam_GetFlags"),
    (0x14, "flags2", "I", "bits de habilidades de ataque (BtlAct_TestAttackSkill)"),
    (0x18, "flags3", "I", "bits que necesitan el modo potenciado (flag 6)"),
    (0x28, "kiRegenLimit", "i", "nivel de ki donde para la regeneracion pasiva"),
    (0x2C, "kiRecoverGoal", "i", "ki que termina el estado de ki agotado (flag 0xBE)"),
    (0x30, "kiCharge", "i", "ki por segundo al cargar"),
    (0x34, "kiChargeWater", "i", "ki por segundo al cargar en el agua"),
    (0x38, "kiRegen", "i", "regeneracion pasiva de ki por segundo"),
    (0x3C, "kiRecover", "i", "recuperacion por segundo en ki agotado (x4 al pulsar)"),
    (0x44, "blastGain", "i", "ganancia de barra de blast por segundo"),
    (0x48, "recoverKiCost", "i", "ki que cuesta una recuperacion en el aire"),
    (0x4C, "kiDrain67", "i", "ki por segundo de las acciones 0x67..0x69"),
    (0x50, "maxPowerChargeTime", "f", "segundos para llenar 'max power'"),
    (0x54, "maxPowerTime", "f", "segundos que dura 'max power' (+0..8)"),
    (0x58, "searchType", "4b", "por traje: tipo de busqueda"),
    (0x5C, "unk5C", "f", ""),
    (0x60, "hitReactScale", "f", "escala de la reaccion a golpes recibidos"),
    (0x64, "gauge99CTime", "f", "segundos para llenar la barra de relevo (+0x99C)"),
    (0x68, "unk68", "f", ""),
    (0x6C, "unk6C", "f", ""),
    (0x70, "unk70", "h", "copiado a luchador +0xD6C cada fotograma"),
    (0x72, "unk72", "h", "copiado a luchador +0xD74 cada fotograma"),
    (0x74, "chargeRateA", "f", "ritmo de carga de ataque con barra +0xD80 = 0"),
    (0x78, "chargeRateB", "f", "ritmo de carga de ataque con barra +0xD80 = 100000"),
    (0x7C, "damageTaken", "f", "multiplicador del dano recibido"),
    (0x80, "blastLimitA", "h", "ki blasts clase 0 vivos a la vez"),
    (0x82, "blastLimitB", "h", "ki blasts clase 1 vivos a la vez"),
    (0x84, "unk84", "4B", ""),
    (0x88, "unk88", "2B", "accion encadenada al terminar 0x67..0x69 por flag 0x70"),
    (0x8A, "unk8A", "5B", ""),
    (0x8F, "unk8F", "9B", "indexado por BtlParam_GetUnk8F"),
    (0x98, "transTarget", "4B", "transformaciones: personaje destino (0xFF = ninguna)"),
    (0x9C, "transCost", "4B", "coste en stocks de blast"),
    (0xA0, "transSeq", "4B", "secuencia"),
    (0xA4, "transKind", "4B", "tipo"),
    (0xA8, "transA8", "4B", ""),
    (0xAC, "transDefault", "b", "destino con R3 neutro"),
    (0xAD, "unkAD", "B", "bit0: +5000 vida en fusion; bits 4+n: BtlParam_TestUnkADBit"),
    (0xAE, "fusionCost", "3B", "stocks"),
    (0xB1, "fusionSeq", "3B", ""),
    (0xB4, "fusionResult", "3B", "personaje resultado"),
    (0xB7, "fusionB7", "3B", ""),
    (0xBA, "fusionPartner", "12B", "[3][4] companeros validos"),
    (0xC6, "unkC6", "B", ""),
    (0xC7, "unkC7", "B", "porcentaje"),
    (0xC8, "unkC8", "f", ""),
]

ATK = [(0x00, "flags", "I"), (0x04, "damage", "H"), (0x06, "guardDamage", "H"), (0x08, "guardKi", "H"),
       (0x0A, "kiGain", "H"), (0x0C, "throwC", "H"), (0x0E, "throwE", "H"), (0x10, "unk10", "H"), (0x12, "pushHit", "B"),
       (0x13, "pushGuard", "B"), (0x14, "launchSpeed", "B"), (0x15, "launchA", "b"), (0x16, "launchB", "b"),
       (0x17, "shakePower", "B"), (0x18, "shakeTime", "B"), (0x19, "shakePowerB", "B"), (0x1A, "shakeTimeB", "B"),
       (0x1B, "react", "b"), (0x1C, "reactB", "b"), (0x1D, "reactD", "b"), (0x1E, "reactE", "b"), (0x1F, "reactC", "b"),
       (0x20, "reactSub", "b"), (0x21, "reactF", "b"), (0x22, "reactG", "b"), (0x23, "hitFx", "b"),
       (0x24, "hitSound", "b"), (0x25, "voice", "b"), (0x26, "priority", "b"), (0x27, "guardB", "b"),
       (0x28, "guardC", "b"), (0x29, "guardA", "b"), (0x2A, "guardE", "b"), (0x2B, "guardFlagSel", "b"),
       (0x2C, "armorIgnore", "b"), (0x2D, "unk2D", "3B")]

KIB = [(0x00, "flags", "H"), (0x02, "type", "b"), (0x03, "unk3", "b"), (0x04, "damage", "i"), (0x08, "guardDamage", "i"),
       (0x0C, "ki", "i"), (0x10, "speed_10kmh", "f"), (0x14, "turn_degps", "f"), (0x18, "time_s", "f"),
       (0x1C, "push_10kmh", "f"), (0x20, "guardPush", "f"), (0x24, "react", "b"), (0x25, "reactS800", "b"),
       (0x26, "reactS4000", "b"), (0x27, "reactS200", "b"), (0x28, "unk28", "f"), (0x2C, "unk2C", "f"),
       (0x30, "hits", "b"), (0x31, "unk31", "b")]

MOVE = [(0x00, "speed_10kmh", "20f", "por tipo: 0/1 andar, 2/3 andar cerca, 4/5 dash, 6 dash dirigido, 9 vertical rapido, "
                                     "0xD salto, 0x10/0x11 subir/bajar (impar = en el agua)"),
        (0x50, "accel", "2f", "10 km/h por segundo"), (0x58, "angle58", "f", "grados"), (0x5C, "height", "2f", "x10"),
        (0x64, "kiCost_per_s", "4i", "ki por segundo"), (0x74, "turnRate_degps", "3f", ""),
        (0x80, "turnAccel", "4f", ""), (0x90, "turnMax_deg", "4f", "")]

SUPER = [(0x000, "flagsA", "3I"), (0x00C, "flags", "3I"), (0x018, "id", "3h"), (0x01E, "unk1E", "3h"),
         (0x024, "shotTime_s", "3f"), (0x054, "shotSpeed_10kmh", "3f"), (0x060, "shotTurn_degps", "3f"),
         (0x06C, "shotUnk6C", "3f"), (0x090, "unk90", "3b"), (0x093, "shots", "3b"), (0x096, "hitsB", "3b"),
         (0x099, "unk99", "3b"), (0x09C, "hitsC", "3b"), (0x13B, "hitDirKind", "3b"), (0x13E, "type", "3b"),
         (0x141, "react", "3b"), (0x144, "reactAlt", "3b"), (0x147, "reactS800", "3b"), (0x14A, "reactAltS800", "3b"),
         (0x14D, "unk14D", "3b"), (0x150, "guardKind", "3b"), (0x153, "hitSound", "6b"), (0x159, "steps", "3b"),
         (0x165, "unk165", "3b"), (0x168, "lastStep", "3b"), (0x16C, "push_10kmh", "3f"), (0x178, "guardPush", "3f"),
         (0x184, "damage", "3i"), (0x190, "guardDamage", "3i"), (0x19C, "ki", "3i"), (0x1A8, "recoil", "3i"),
         (0x1B4, "drain", "3i"), (0x1C0, "cooldown_s", "3f"), (0x1CC, "chargeLimit_s", "3f"),
         (0x1D8, "chargeScale", "3f"), (0x1E4, "throwAngleA", "3f"), (0x1F0, "throwAngleB", "3f"),
         (0x1FC, "rushSpeed_10kmh", "3f"), (0x208, "throwChara", "3h"), (0x20E, "throwCharaAlt", "3h"),
         (0x220, "unk220", "3b"), (0x223, "unk223", "3b"), (0x226, "unk226", "3b"), (0x229, "promptRow", "3b"),
         (0x22C, "time22C_s", "3f"), (0x238, "time238_s", "3f")]

SKILL = [(0x00, "flagsA", "2I"), (0x08, "flags", "2I"), (0x10, "id", "2h"), (0x14, "unk14", "2h"),
         (0x18, "shotTime_s", "2f"), (0x20, "shotSpeed_10kmh", "2f"), (0x28, "shotTurn_degps", "2f"),
         (0x30, "shotUnk30", "2f"), (0x38, "unk38", "2b"), (0x3A, "shots", "2b"), (0x3C, "hitsB", "2b"),
         (0x3E, "unk3E", "2b"), (0x40, "hitsC", "2b"), (0x62, "hitDirKind", "2b"), (0x64, "sequence", "2b"),
         (0x66, "statKind", "2b"), (0x68, "react", "2b"), (0x6A, "reactS800", "2b"), (0x6C, "hitSound", "2b"),
         (0x74, "push", "2f"), (0x7C, "guardPush", "2f"), (0x84, "damage", "2i"), (0x8C, "guardDamage", "2i"),
         (0x94, "stocks", "2b"), (0x96, "statLevel0_atk", "2b"), (0x98, "statLevel2_speed", "2b"),
         (0x9A, "statLevel1_def", "2b"), (0x9C, "statLevel3_blast", "2b"), (0x9E, "unk9E", "2b"), (0xA0, "time_s", "2f"),
         (0xA8, "healthPct", "2i"), (0xB0, "ki", "2i"), (0xB8, "valF", "2i"), (0xC0, "valE", "2i")]


def rec(d, o, fields):
    return {n: rl(rd(f, d, o + off)) for off, n, f in fields}


def slus_reader(path):
    e = open(path, "rb").read()
    assert e[:4] == b"\x7fELF"
    phoff, phentsize, phnum = u32(e, 0x1C), struct.unpack_from("<H", e, 0x2A)[0], struct.unpack_from("<H", e, 0x2C)[0]
    segs = []
    for i in range(phnum):
        p = phoff + i * phentsize
        typ, off, vaddr, _pa, filesz = struct.unpack_from("<5I", e, p)
        if typ == 1:
            segs.append((vaddr, off, filesz))

    def at(addr, n):
        for va, off, sz in segs:
            if va <= addr and addr + n <= va + sz:
                return e[off + addr - va:off + addr - va + n]
        raise KeyError(hex(addr))
    return at


def md_table(title, obj):
    lines = ["### " + title, "", "| campo | offset | valor | nota |", "|---|---|---|---|"]
    for k, v in obj.items():
        val = v["value"]
        if k.startswith("flags") or k in ("unk0",):
            val = ("0x%X" % val) if isinstance(val, int) else val
        lines.append("| %s | %s | %s | %s |" % (k, v["off"], val, v["note"]))
    return lines + [""]


def main():
    afs, slus, out = sys.argv[1], sys.argv[2], sys.argv[3]
    os.makedirs(out, exist_ok=True)
    # ---- comun 2
    c2 = read_id(afs, 2)
    tab = lambda w: u32(c2, 4 * w)
    flags = [u32(c2, tab(3) + 4 * i) for i in range(0x19E)]
    atk_actions = []
    for i in range((tab(8) - tab(7)) // 0x18):
        r = c2[tab(7) + i * 0x18:tab(7) + (i + 1) * 0x18]
        atk_actions.append(dict(action="0x%02X" % (0x70 + i), atkId="0x%02X" % r[3], raw=r.hex()))
    base = []
    for i in range((tab(9) - tab(8)) // 16):
        hm, ki0, u, st = struct.unpack_from("<4i", c2, tab(8) + i * 16)
        base.append(dict(chara=i, healthMax=hm, startKi=ki0, unused=u, blastStocks=st))
    voices = [dict(kind=i, first=rd("h", c2, tab(6) + i * 8), count=rd("h", c2, tab(6) + i * 8 + 2),
                   interval=rf(rd("f", c2, tab(6) + i * 8 + 4))) for i in range((tab(7) - tab(6)) // 8)]
    prompts = [c2[tab(9) + i * 0x14:tab(9) + (i + 1) * 0x14].hex() for i in range((tab(10) - tab(9)) // 0x14)]
    at = slus_reader(slus)
    curve = [list(map(rf, struct.unpack("<3f", at(0x2EE7C0 + r * 12, 12)))) for r in range(13)]
    refskel = [list(map(rf, struct.unpack("<3f", at(0x2F2420 + n * 12, 12)))) for n in range(71)]
    common = dict(
        source="PZS3US1.AFS archivo 2 (tablas FILE_TABLE 3,5,6,7,8,9) y SLUS_216.78 (.rodata)",
        animFlags=["0x%08X" % f for f in flags],
        animFlagsNote="una palabra por id de animacion (roster tbl[0]): 0x10000 = carga de ki, 0x8000 = en el aire, "
                      "0x800 = dano a la mitad, 0x100/0x200/0x1000/0x2000/0x4000 eligen la reaccion del registro de ataque",
        attackActions=atk_actions,
        attackActionsNote="roster +0x2C: fila por accion 0x70..0xAD (0x18 bytes); byte 3 = registro de ataque usado",
        charaBase=base, voiceKinds=voices, promptRows=prompts,
        cameraCutsRaw=c2[tab(5):tab(6)].hex(),
        statCurve=dict(rows=curve, format="[valor a nivel 80, a nivel 0, a nivel -20]; lineal a cada lado de 0",
                       rowNames={0: "bono carga de ki", 1: "bono regeneracion de ki", 2: "bono recuperacion de ki",
                                 3: "bono ganancia de blast", 4: "dano cuerpo a cuerpo", 5: "coste de ki al cubrirse",
                                 6: "dano de ki blast", 7: "(sin identificar)", 8: "velocidad de movimiento",
                                 9: "dano Blast 2", 10: "dano Ultimate", 11: "carga de max power",
                                 12: "tiempo extra de max power"}),
        referenceSkeleton=dict(nodes=refskel, note="D_002F2420: traslacion de referencia por nodo con la que se "
                                                   "crearon los movimientos (BtlObjAnim_Retarget useTable)"))
    with open(os.path.join(out, "comun_tablas_combate.json"), "w") as f:
        json.dump(common, f, indent=1)
    with open(os.path.join(os.path.dirname(out.rstrip("/")) or ".", "comun2_flags.json"), "w") as f:
        json.dump(flags, f)
    # ---- por personaje
    for spec in sys.argv[4:]:
        chara, name = spec.split(":")
        chara = int(chara, 0)
        m = members(read_id(afs, 0x590 + chara * 10))
        p, a, k, mv, sp, sk = m[0x11], m[0x12], m[0x13], m[0x14], m[0x17], m[0x18]
        res = dict(name=name, chara=chara, modelFile="0x%X" % (0x590 + chara * 10),
                   commonBase=base[chara] if chara < len(base) else None,
                   param=struct_read(p, PARAM),
                   attacks=[dict(id="0x%02X" % i, **rec(a, i * 0x30, ATK)) for i in range(0xA3)],
                   kiBlasts=[dict(kind=i, **rec(k, i * 0x34, KIB)) for i in range(13)],
                   movement=struct_read(mv, MOVE),
                   techniques=rec(sp, 0, SUPER), skills=rec(sk, 0, SKILL),
                   raw={"member_0x15_entry_0x16": m[0x15].hex(), "member_0x16_entry_0x17_chains": m[0x16].hex(),
                        "member_0x1A_entry_0x1B": m[0x1A].hex(), "member_0x1B_entry_0x1C_cuts": m[0x1B].hex()},
                   sizes={"param": len(p), "attacks": len(a), "kiBlasts": len(k), "movement": len(mv),
                          "techniques": len(sp), "skills": len(sk)})
        with open(os.path.join(out, "%s_datos_combate.json" % name), "w") as f:
            json.dump(res, f, indent=1)
        md = ["# Datos de combate: %s (personaje %d, modelo %s)" % (name, chara, res["modelFile"]), "",
              "Base comun (archivo 2, tabla 8): %s" % res["commonBase"], "",
              "Unidades: velocidades en 10 km/h (x*10*1000/3600/30 = unidades por fotograma de 30 Hz), giros en "
              "grados/s, tiempos en s, dano en puntos de vida (10000 = una barra), ki 100000 = barra llena, "
              "stock de blast = 100000.", ""]
        md += md_table("Parametros generales (+0x91C)", res["param"])
        md += md_table("Movimiento (+0x928)", res["movement"])
        md += ["### Ki blasts (+0x924)", "", "| tipo | dano | dano en guardia | ki | vel. | giro | tiempo | golpes | reaccion | flags |",
               "|---|---|---|---|---|---|---|---|---|---|"]
        for b in res["kiBlasts"]:
            md.append("| %d | %s | %s | %s | %s | %s | %s | %s | %s | 0x%X |" % (b["kind"], b["damage"], b["guardDamage"], b["ki"],
                      b["speed_10kmh"], b["turn_degps"], b["time_s"], b["hits"], b["react"], b["flags"]))
        md += ["", "### Tecnicas ranuras 2, 3, 4 (+0x92C)", "", "| campo | ranura 2 | ranura 3 | ranura 4 |", "|---|---|---|---|"]
        for kk, v in res["techniques"].items():
            if isinstance(v, list) and len(v) == 3:
                md.append("| %s | %s | %s | %s |" % (kk, v[0], v[1], v[2]))
            else:
                md.append("| %s | %s | | |" % (kk, v))
        md += ["", "### Habilidades ranuras 0, 1 (+0x930)", "", "| campo | ranura 0 | ranura 1 |", "|---|---|---|"]
        for kk, v in res["skills"].items():
            md.append("| %s | %s | %s |" % (kk, v[0], v[1]) if isinstance(v, list) and len(v) == 2 else "| %s | %s | |" % (kk, v))
        md += ["", "### Registros de ataque (+0x920), los que no estan vacios", "",
               "| id | flags | dano | guardia | ki guardia | ki gana | empuje | lanz. vel | angA | angB | reaccion | prioridad |",
               "|---|---|---|---|---|---|---|---|---|---|---|---|"]
        for r in res["attacks"]:
            if r["damage"] or r["flags"] or r["react"]:
                md.append("| %s | 0x%X | %d | %d | %d | %d | %d/%d | %d | %d | %d | %d | %d |" % (
                    r["id"], r["flags"], r["damage"], r["guardDamage"], r["guardKi"], r["kiGain"], r["pushHit"],
                    r["pushGuard"], r["launchSpeed"], r["launchA"], r["launchB"], r["react"], r["priority"]))
        with open(os.path.join(out, "%s_datos_combate.md" % name), "w", encoding="utf-8") as f:
            f.write("\n".join(md) + "\n")
        print(name, res["sizes"], "base", res["commonBase"])
    print("comun: flags", len(flags), "acciones de ataque", len(atk_actions), "personajes base", len(base),
          "curva fila 4", curve[4], "nodo 3 ref", refskel[3])


if __name__ == "__main__":
    main()
