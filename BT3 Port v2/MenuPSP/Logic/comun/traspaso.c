/* Lectura y escritura del archivo de traspaso. Solo stdio: sirve en PC y en PSP. */
#include <stdio.h>
#include <string.h>

#include "traspaso.h"

static const char MAGIA[4] = { 'B', 'T', '3', 'T' };

/* CRC-32 (el de zlib) de todo lo que va detrás del campo suma. */
static uint32_t suma_de(const Traspaso *t)
{
    const uint8_t *p = (const uint8_t *)t + offsetof(Traspaso, suma) + sizeof t->suma;
    const uint8_t *fin = (const uint8_t *)t + sizeof *t;
    uint32_t crc = 0xFFFFFFFFu;
    int bit;

    while (p < fin) {
        crc ^= *p++;
        for (bit = 0; bit < 8; bit++)
            crc = (crc >> 1) ^ (0xEDB88320u & -(crc & 1));
    }
    return ~crc;
}

/* Se escribe en <ruta>.tmp y se renombra: un corte nunca deja a medias el archivo con el nombre bueno. */
int32_t Traspaso_Escribir(const char *ruta, Traspaso *t)
{
    char tmp[512];
    FILE *f;
    int escrito;

    memcpy(t->magia, MAGIA, sizeof t->magia);
    t->version = TRASPASO_VERSION;
    t->tam = sizeof *t;
    t->suma = suma_de(t);

    if (snprintf(tmp, sizeof tmp, "%s.tmp", ruta) >= (int)sizeof tmp)
        return TR_ESCRITURA;
    f = fopen(tmp, "wb");
    if (!f)
        return TR_ESCRITURA;
    escrito = fwrite(t, sizeof *t, 1, f) == 1;
    if (fclose(f) != 0)
        escrito = 0;
    if (escrito) {
        remove(ruta); /* en la PSP rename no sustituye un archivo que ya existe */
        if (rename(tmp, ruta) == 0)
            return TR_OK;
    }
    remove(tmp);
    return TR_ESCRITURA;
}

int32_t Traspaso_Leer(const char *ruta, Traspaso *t)
{
    FILE *f = fopen(ruta, "rb");
    size_t leidos;

    if (!f)
        return TR_NO_EXISTE;
    leidos = fread(t, 1, sizeof *t, f);
    fclose(f);

    /* magia y versión antes que el tamaño: otra versión puede medir distinto */
    if (leidos < offsetof(Traspaso, suma))
        return TR_CORTO;
    if (memcmp(t->magia, MAGIA, sizeof t->magia) != 0)
        return TR_MAGIA;
    if (t->version != TRASPASO_VERSION)
        return TR_VERSION;
    if (leidos < sizeof *t)
        return TR_CORTO;
    if (t->tam != sizeof *t)
        return TR_VERSION;
    if (t->suma != suma_de(t))
        return TR_SUMA;
    if (t->repeticion_tam != TR_REP_NADA && t->repeticion_tam != TR_REP_NO_VALE && t->repeticion_tam != TR_REP_TAM)
        return TR_REPETICION;
    return TR_OK;
}

/* Deja a cero BattleMember.data (+0x58) y buf[2] (+0x5C) de n miembros de 0x64 bytes. */
static void limpiar_miembros(uint8_t *miembro, int n)
{
    for (; n > 0; n--, miembro += 0x64)
        memset(miembro + 0x58, 0, 3 * 4);
}

void Traspaso_LimpiarPunteros(Traspaso *t)
{
    int lado;

    /* BattleSetup.sides[lado].members[5] */
    for (lado = 0; lado < 2; lado++)
        limpiar_miembros(t->configuracion + 0xC0 + lado * 0x270 + 4, 5);
    /* BattleMemberPool.members[50] */
    limpiar_miembros(t->cola + 8, 50);
    memset(t->progreso + 0x08, 0, 3 * 4);   /* ViewProgress.loadPack, loadRes y loadSprites */
    memset(t->eventos, 0, 2 * 4);           /* BattleEvents.script y unk4 */
}
