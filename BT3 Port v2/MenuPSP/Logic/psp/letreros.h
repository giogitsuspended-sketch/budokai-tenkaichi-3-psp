/* Los letreros que dibujan los scripts (generar_letras_ajustes.py) para las páginas que no son del juego. En inglés van en el programa; en otro idioma,
 * en data/idiomas/<es>/letras.bin (letreros_idioma.py), con los mismos letreros y en el mismo orden. Escrito por Claude. */
#ifndef LETREROS_H
#define LETREROS_H

#include "types.h"

typedef struct { u8 textura, vacio; s16 x, y, ancho; s32 datos; } Letrero;

enum { LETRAS_AJUSTES, LETRAS_VIDEO_, LETRAS_VERSUS_, LETRAS_GRUPOS };

/* letras.bin: "LTR1", cuántos hay en cada grupo, el tamaño del título y cuántos bytes de letras; y detrás los letreros de los tres grupos, las letras, la
 * paleta del título (1024) y sus índices. */
typedef struct {
    char magia[4];
    u32 cuantos[LETRAS_GRUPOS];
    u16 titulo_ancho, titulo_alto;
    u32 bytes;
    Letrero letrero[];
} Letras;

/* El del idioma puesto, ya comprobado, o NULL (en inglés, o si falta algo): se libera con free. */
Letras *Letras_Cargar(const s32 cuantos[LETRAS_GRUPOS]);
const Letrero *Letras_Grupo(const Letras *l, s32 grupo);
const u8 *Letras_Datos(const Letras *l);

#endif
