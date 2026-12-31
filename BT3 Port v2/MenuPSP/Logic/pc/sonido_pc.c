#include <assert.h>
#include <errno.h>
#include <stdio.h>

#include "../psp/sonido.h"
#include "sonido_pc.h"

#define ARCHIVOS 8

s32 gSonidoPcFalla, gSonidoPcAbiertos, gSonidoPcAperturas;
void (*gSonidoPcAntes)(void);
void (*gSonidoPcInterrumpe)(void);

static struct {
    FILE *f;
    s32 invalido;
} sArchivos[ARCHIVOS];
static s32 sBloqueado;

/* En las pruebas hay un solo hilo: solo se comprueba que cada entrada tiene su salida y que dentro no se tocan archivos. */
u32 Sonido_Bloquear(void)
{
    assert(!sBloqueado);
    if (gSonidoPcInterrumpe != NULL)
        gSonidoPcInterrumpe();
    sBloqueado = 1;
    return 0x51;
}

void Sonido_Soltar(u32 antes)
{
    assert(sBloqueado && antes == 0x51);
    sBloqueado = 0;
}

s32 Sonido_ArchivoAbrir(const char *ruta, s32 *tam)
{
    s32 i;

    assert(!sBloqueado);
    if (gSonidoPcAntes != NULL)
        gSonidoPcAntes();
    if (gSonidoPcFalla)
        return -1;
    for (i = 0; sArchivos[i].f != NULL; i++)
        assert(i + 1 < ARCHIVOS);
    sArchivos[i].f = fopen(ruta, "rb");
    if (sArchivos[i].f == NULL)
        return errno == ENOENT ? SONIDO_NO_EXISTE : -1;
    sArchivos[i].invalido = 0;
    fseek(sArchivos[i].f, 0, SEEK_END);
    *tam = ftell(sArchivos[i].f);
    gSonidoPcAbiertos++;
    gSonidoPcAperturas++;
    return i;
}

s32 Sonido_ArchivoLeer(s32 archivo, s32 pos, void *destino, s32 bytes)
{
    assert(!sBloqueado && sArchivos[archivo].f != NULL);
    if (gSonidoPcAntes != NULL)
        gSonidoPcAntes();
    /* en la consola, lo demás es mucho más lento (SECTOR, en sonido.c) */
    assert(pos % 512 == 0 && (size_t)destino % 64 == 0);
    if (gSonidoPcFalla || sArchivos[archivo].invalido || fseek(sArchivos[archivo].f, pos, SEEK_SET) != 0)
        return -1;
    return fread(destino, 1, bytes, sArchivos[archivo].f);
}

void Sonido_ArchivoCerrar(s32 archivo)
{
    assert(!sBloqueado && sArchivos[archivo].f != NULL);
    fclose(sArchivos[archivo].f);
    sArchivos[archivo].f = NULL;
    gSonidoPcAbiertos--;
}

void Sonido_Esperar(s32 us)
{
    (void)us;
}

void SonidoPc_Invalidar(void)
{
    s32 i;

    for (i = 0; i < ARCHIVOS; i++)
        sArchivos[i].invalido = 1;
}
