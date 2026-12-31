#!/usr/bin/env python3
"""Los 13 ki blasts de un personaje (BtlKiBlastData, 0x34 bytes) desde BT3Assets/psp/assets/c<pers>_param.bin (+0x100).

    python3 ver_kiblasts.py <c<pers>_param.bin>
"""
import struct, sys

b = open(sys.argv[1], "rb").read()
for k in range(13):
    o = 0x100 + k * 0x34
    fl, ty, _u3, dmg, _gd, ki, sp, tu, tm = struct.unpack_from("<HbbiiiFff".replace("F", "f"), b, o)
    hits, react = struct.unpack_from("<bb", b, o + 0x30)
    print("%2d flags 0x%X tipo %d dano %d ki %d vel %.0f giro %.0f tiempo %.2f impactos %d dispersion(+0x31) %d"
          % (k, fl, ty, dmg, ki, sp, tu, tm, hits, react))
