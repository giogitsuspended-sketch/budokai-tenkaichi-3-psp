#include "versus.h"

#include <stdlib.h>
#include <string.h>

#include "ajustes.h"
#include "dib.h"
#include "idioma.h"
#include "programa.h"
#include "sys/heap.h"

#include "letreros.h"
#include "ajustes_letras_versus.h"

#define ANCHO 512
#define ALTO 256
#define BYTES (0x60 + ANCHO * ALTO)

/* Las filas de la textura, en el orden de Scripts/generar_letras_ajustes.py --versus */
enum { F_LOCAL, F_ONLINE, F_CREAR, F_UNIRSE, F_SALA };

static u8 sEntrada[2][0x40] __attribute__((aligned(16)));
static u8 *sPix[2];

void Versus_Acabar(void)
{
    s32 i;

    for (i = 0; i < 2; i++) {
        if (sPix[i] != NULL)
            Heap_Free(sPix[i]);
        sPix[i] = NULL;
    }
}

/* Los campos de TexEntry (sys/gfxm_b_b.h) que hacen falta: la marca en 0x28, TEX0 en 0x30 y los píxeles en 0x38. */
s32 Versus_Iniciar(void *entradas[2])
{
    u32 marca, tex0[2];
    s32 i, x, y;
    const Letrero *l = LETREROS_VERSUS;
    const u8 *datos = LETRAS_VERSUS;
    Letras *otro;

    Versus_Acabar();
    for (i = 0; i < 2; i++) {
        memcpy(&marca, (u8 *)entradas[i] + 0x28, 4);
        memcpy(tex0, (u8 *)entradas[i] + 0x30, 8);
        if (marca != DIB_MARCA || (tex0[0] >> 20 & 63) != 0x13 || (tex0[0] >> 26 & 15) != 9) {
            Registro("versus: la textura de los tipos de pelea no es la esperada");
            Versus_Acabar();
            return 0;
        }
        sPix[i] = Heap_Alloc(BYTES, 0x40, 0, HEAP_ANY);
        if (sPix[i] == NULL) {
            Versus_Acabar();
            return 0;
        }
        memset(sPix[i], 0, BYTES);
        memcpy(sEntrada[i], entradas[i], 0x40);
        tex0[0] = (tex0[0] & 0x3FFFFFFF) | (8u & 3) << 30;      /* 256 de alto */
        tex0[1] = (tex0[1] & ~3u) | 8u >> 2;
        memcpy(sEntrada[i] + 0x30, tex0, 8);
        memcpy(sEntrada[i] + 0x38, &sPix[i], sizeof sPix[i]);
    }
    otro = Ajustes_Letras();
    if (otro != NULL) {
        l = Letras_Grupo(otro, LETRAS_VERSUS_);
        datos = Letras_Datos(otro);
    }
    for (i = 0; i < (s32)(sizeof LETREROS_VERSUS / sizeof LETREROS_VERSUS[0]); i++) {
        const u8 *letras = datos + l[i].datos;
        const s32 marcado = l[i].textura == 3, ancho = l[i].ancho;

        if (i == 0 || l[i].textura != l[i - 1].textura)
            memset(sPix[marcado] + 0x60, l[i].vacio, ANCHO * ALTO);
        for (y = 0; y < 32; y++)
            for (x = 0; x < ancho; x++) {
                const s32 ty = l[i].y + y;

                sPix[marcado][0x60 + (ty / 8 * 32 + x / 16) * 128 + ty % 8 * 16 + x % 16] = letras[y * ancho + x];
            }
    }
    free(otro);
    return 1;
}

void *Versus_Entrada(s32 marcada)
{
    return sPix[marcada] != NULL ? sEntrada[marcada] : NULL;
}

s32 Versus_Fila(s32 fase, s32 placa)
{
    return fase == VS_TIPOS ? placa : fase == VS_ELECCION ? F_LOCAL + placa : F_CREAR + placa;
}

/* La tabla de un archivo de textos: cuántos, y dónde empieza cada uno. La línea 0 no se usa: DuelMenu_Update la toma por el saludo. */
void *Versus_Texto(const char *texto, s32 *linea)
{
    static struct {
        u32 cuantos, donde[3];
        u16 texto[3][160];
    } a __attribute__((aligned(16)));
    static s32 turno;
    u16 *p;
    s32 i;

    turno ^= 1;
    a.cuantos = 3;
    for (i = 0; i < 3; i++)
        a.donde[i] = (u32)((u8 *)a.texto[i] - (u8 *)&a);
    a.texto[0][0] = 0xFEFF;
    p = a.texto[1 + turno];
    *p++ = 0xFEFF;
    for (i = 0; i < 157 && texto[i] != 0; i++)
        *p++ = Idioma_Letra((u8)texto[i]);  /* puede llevar un trozo ya traducido (Idioma_Formato) */
    *p = 0;
    *linea = 1 + turno;
    return &a;
}
