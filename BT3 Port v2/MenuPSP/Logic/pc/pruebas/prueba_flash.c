/* Pruebas de lo cambiado en el lector de películas (sys/gfxm_b_c.c): recordar lo buscado no cambia lo que se encuentra. */
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "../dib_anota.h"
#include "sys/gfxm_b_c.h"

void Flash_ForgetMemo(void);

void Registro(const char *formato, ...)
{
    (void)formato;
}

void Anota_CuadroTerminado(void)
{
}

/* Como el original: siempre desde el principio */
static u8 *saltar(u8 *p, u32 n)
{
    while (n-- > 0) {
        u16 tam;

        p += strlen((char *)p) + 1;
        memcpy(&tam, p, 2);
        p += 2;
        if (tam == 0)
            return NULL;
        p += tam;
    }
    return p;
}

#define BLOQUES 300
static u8 cuadros[4][BLOQUES * 16 + 16];

static void hacer_cuadros(void)
{
    s32 i, k;

    for (k = 0; k < 4; k++) {
        u8 *p = cuadros[k];

        for (i = 0; i < BLOQUES; i++) {
            u16 tam = 1 + rand() % 9;

            if (rand() % 5 == 0)
                p += sprintf((char *)p, "f%d", rand() % 100);
            *p++ = 0;
            memcpy(p, &tam, 2);
            p += 2;
            memset(p, 0xA5, tam);
            p += tam;
        }
        memset(p, 0, 3);
    }
}

static void cuadros_iguales(void)
{
    s32 i, k, vuelta;

    for (vuelta = 0; vuelta < 5; vuelta++) {
        hacer_cuadros();            /* otra pantalla, en la misma memoria */
        Flash_ForgetMemo();
        for (i = 0; i < 20000; i++) {
            u32 n = rand() % (BLOQUES + 4);

            k = rand() % 4;
            assert(Flash_SkipNamed(cuadros[k], n) == saltar(cuadros[k], n));
        }
        for (k = 0; k < 4; k++)
            for (i = 0; i < BLOQUES + 4; i++)
                assert(Flash_SkipNamed(cuadros[k], i) == saltar(cuadros[k], i));
    }
}

/* Etiquetas 4 y 6 con registros de tamaños distintos */
static void registros_iguales(void)
{
    static u8 d[8000];
    s32 n[2] = { 50, 70 }, vuelta, i, k, pos;
    u8 *sitio[2][70];

    for (vuelta = 0; vuelta < 3; vuelta++) {
        memset(d, 0, sizeof d);
        for (k = pos = 0; k < 2; k++) {
            FlashTag *t = (FlashTag *)(d + pos);
            s32 ini = pos + 8;

            t->code = 4 + 2 * k;
            t->count = n[k];
            pos += 8;
            for (i = 0; i < n[k]; i++) {
                sitio[k][i] = d + pos;
                ((FlashTag *)(d + pos))->size = 4 * (rand() % 8);
                pos += 8 + ((FlashTag *)(d + pos))->size;
            }
            t->size = pos - ini;
        }
        Flash_ForgetMemo();
        for (i = 0; i < 5000; i++) {
            s32 r;

            k = rand() % 2;
            r = rand() % n[k];
            assert(Flash_GetRecord(d, 4 + 2 * k, r) == sitio[k][r]);
        }
    }
}

/* Como el original: bit a bit, el más alto primero */
static u32 leer_bits(const u8 *d, u32 pos, u32 n)
{
    u32 v = 0;

    for (; n > 0; n--, pos++)
        v = v << 1 | (d[pos >> 3] >> (7 - (pos & 7)) & 1);
    return v;
}

static void bits_iguales(void)
{
    static u8 d[256];
    s32 i;

    for (i = 0; i < 256; i++)
        d[i] = rand() >> 5;
    for (i = 0; i < 200000; i++) {
        u32 pos = rand() % (252 * 8 - 32), n = rand() % 33, en = pos;

        assert(Flash_ReadBits(d, &en, n) == leer_bits(d, pos, n) && en == pos + n);
    }
}

/* El primer bloque con ese nombre; -1 si no está. El último mide 0, y también se mira. */
static void nombres_iguales(void)
{
    s32 vuelta, i, k;

    for (vuelta = 0; vuelta < 5; vuelta++) {
        hacer_cuadros();
        for (k = 0; k < 4; k++)
            for (i = -1; i < 101; i++) {
                char nombre[8] = "";
                u8 *p = cuadros[k];
                s32 n = 0, esperado = -1;
                u16 tam;

                if (i >= 0)
                    sprintf(nombre, "f%d", i);
                do {
                    if (strcmp((char *)p, nombre) == 0) {
                        esperado = n;
                        break;
                    }
                    n++;
                    p += strlen((char *)p) + 1;
                    memcpy(&tam, p, 2);
                    p += 2 + tam;
                } while (tam != 0);
                assert(Flash_FindName(cuadros[k], nombre) == esperado);
            }
    }
}

int main(void)
{
    srand(7);
    cuadros_iguales();
    registros_iguales();
    bits_iguales();
    nombres_iguales();
    printf("4 pruebas OK\n");
    return 0;
}
