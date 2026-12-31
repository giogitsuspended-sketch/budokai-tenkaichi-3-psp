#!/usr/bin/env python3
"""Límites del port de PSP que el exportador comprueba (los mismos valores que Logic/src; test_limites_psp.py los
compara con el código Rust). Escrito por Claude (equipo de escenarios), Docs/port/EXPORTAR_TODO_DISENO.md §6.4.
  ARENA_MODELO    graficos/modelo.rs MODELO_MAX: un c<N>_n<T>.bin más grande no carga
  ARENA_ANIM      animacion/anim.rs ARENA_ANIM: lo que pasa de ahí va a un bloque aparte, de COLA_ANIM como mucho; un c<N>_anim.bin
                  más grande que los dos juntos no carga
  TEC_BUF         main.rs TEC_LARGO: paquete de efectos de técnica c<N>_r<K>.bin
  KB_BUF          main.rs KB_LARGO: paquete de ki blast c<N>_kb.bin
  ARENA_EFECTOS   efectos/arena.rs: la suma por forma de c<N>_carga.bin, c<N>_r<K>.bin y c<N>_kb.bin (cada uno a 64)
  TOPE_ESCENARIO  graficos/reserva_esc.rs: la reserva de un escenario (terreno + colisión + cielo)
  ARENA_PARTNER   graficos/modelo.rs ARENA_PARTNER: el modelo o<id>.bin de un partner de técnica (export_psp_partner.py)
"""
ARENA_MODELO = 1024 * 1024
ARENA_ANIM = 1200 * 1024
COLA_ANIM = 212 * 1024
TEC_BUF = 226 * 1024
KB_BUF = 80 * 1024
ARENA_EFECTOS = 736 * 1024
TOPE_ESCENARIO = 12 * 1024 * 1024
ARENA_PARTNER = 1280 * 1024
# escenario.rs MAX_TEX_PAQUETE: texturas por paquete del terreno (texpack.rs no carga más de 64); las de más van a
# e<NN>_mapa_tex2.bin
MAX_TEX_PAQUETE = 64
# escenario.rs MAX_CLAVES: pares (grupo, textura) distintos del terreno; con más no carga ("escenario: claves")
MAX_CLAVES = 128
# escenario.rs MAX_TESELAS: teselas del terreno (con más no carga); el LOD 0 único (32 m) tiene que caber
MAX_TESELAS_MAPA = 5888

# cabecera de e<NN>_arboles.bin (escenario.rs CABECERA): el trozo de los árboles mide al menos esto
CABECERA_ARBOLES = 32
# colision.rs TAM: un e<NN>_col.bin que no quepa no pide trozo
TAM_COL = 768 * 1024


def medida(n):
    """reserva_esc::medida: n redondeado a 16."""
    return (n + 15) & ~15


def reserva_escenario(tam):
    """Bytes que pide el port al cargar el escenario con su cielo (escenario::bytes + colision::bytes +
    cielo::bytes + superficies::bytes): cada archivo + 16 redondeado a 16; sin archivo, 16; árboles al menos su cabecera.
    `tam`: {"mapa_tex", "mapa_tex2", "mapa", "arboles", "col", "cielo_tex", "cielo",
    "sup", "sup_tex", "obj", "esc"} -> bytes del archivo (falta = no está)."""
    def t(k):
        return tam.get(k, 0) + 16
    total = medida(t("mapa_tex")) + medida(t("mapa")) + medida(max(t("arboles"), CABECERA_ARBOLES))
    if tam.get("mapa_tex2"):
        total += medida(t("mapa_tex2"))  # segundo paquete de texturas: solo si el archivo está
    total += medida(max(t("obj"), CABECERA_ARBOLES)) + medida(tam.get("esc", 0))  # objetos rompibles y sus trozos
    total += medida(t("col")) if t("col") <= TAM_COL else 0
    total += medida(t("cielo_tex")) + medida(t("cielo"))
    if tam.get("sup") and tam.get("sup_tex"):
        total += medida(t("sup")) + medida(t("sup_tex"))  # superficies::bytes: solo si están los dos archivos
    return total
