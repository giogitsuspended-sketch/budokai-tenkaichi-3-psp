#!/usr/bin/env python3
"""Cabecera del archivo comun 2 (tablas de combate).  python3 probe_common.py PZS3US1.AFS"""
import struct, sys
from afs_list import read_id
d = read_id(sys.argv[1], 2)
print(len(d), [hex(x) for x in struct.unpack_from("<16I", d, 0)])
