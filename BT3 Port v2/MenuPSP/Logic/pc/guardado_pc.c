/* guardado.h con archivos del PC, y con los fallos que pida la prueba. PARTIDA.BIN hace de partida de la utilidad de la PSP, y
 * partida.bak es la copia. */
#include <stdio.h>
#include <string.h>

#include "../psp/guardado.h"
#include "../psp/programa.h"
#include "../psp/respaldo.h"

#define TARDA 5

static char sCarpeta[192] = ".";
static struct {
    s32 resultado, cuadros;
} sFallo[GUA_ESCRIBIR + 1] = { { GUA_BIEN, 0 }, { GUA_BIEN, TARDA }, { GUA_BIEN, TARDA }, { GUA_BIEN, TARDA } };
static struct {
    s32 op, tam, quedan;
    void *datos;
} sPedida;
static u8 sBufer[PARTIDA_TAM + 1];
static s32 sLibre;              /* medido al no encontrar la partida */

static const char *ruta(const char *nombre)
{
    static char r[2][256];
    static s32 n;

    n ^= 1;
    snprintf(r[n], sizeof r[n], "%s/%s", sCarpeta, nombre);
    return r[n];
}

void GuardadoPc_Carpeta(const char *carpeta)
{
    snprintf(sCarpeta, sizeof sCarpeta, "%s", carpeta);
}

void GuardadoPc_Fallar(s32 op, s32 resultado, s32 cuadros)
{
    sFallo[op].resultado = resultado;
    sFallo[op].cuadros = cuadros;
}

s32 Guardado_HayTarjeta(void)
{
    return sFallo[0].resultado != GUA_SIN_TARJETA;
}

s32 Guardado_LibreKB(void)
{
    return sLibre;
}

s32 Guardado_Ocupado(void)
{
    return sPedida.op != 0;
}

s32 Guardado_Pedir(s32 op, void *datos, s32 tam)
{
    if (sPedida.op != 0)
        return 0;
    sPedida.op = op;
    sPedida.datos = datos;
    sPedida.tam = tam;
    sPedida.quedan = sFallo[op].cuadros;
    if (op == GUA_ESCRIBIR && tam == PARTIDA_TAM)
        memcpy(sBufer, datos, tam);
    return 1;
}

static s32 escribir(void)
{
    FILE *f;
    s32 bien;

    f = fopen(ruta("PARTIDA.BIN"), "wb");
    if (f == NULL)
        return GUA_FALLO;
    bien = fwrite(sBufer, 1, PARTIDA_TAM, f) == PARTIDA_TAM;
    if (fclose(f) != 0 || !bien)
        return GUA_FALLO;
    Respaldo_Escribir(ruta("partida.bak"), sBufer, PARTIDA_TAM);
    return GUA_BIEN;
}

static s32 leer(void)
{
    FILE *f = fopen(ruta("PARTIDA.BIN"), "rb");
    size_t n;

    if (f == NULL)
        return GUA_NO_HAY;
    n = fread(sBufer, 1, sizeof sBufer, f);
    fclose(f);
    if (n == PARTIDA_TAM && Partida_Valida(sBufer, n)) {
        memcpy(sPedida.datos, sBufer, n);
        return GUA_BIEN;
    }
    if (Respaldo_Leer(ruta("partida.bak"), sPedida.datos, sPedida.tam)) {
        Registro("partida danada: se usa la copia");
        return GUA_BIEN;
    }
    return GUA_DANADA;
}

s32 Guardado_Paso(void)
{
    s32 op = sPedida.op;
    FILE *f;

    if (op == 0)
        return GUA_FALLO;
    if (sPedida.quedan-- > 0)
        return GUA_EN_CURSO;
    sPedida.op = 0;
    if (!Guardado_HayTarjeta())
        return GUA_SIN_TARJETA;
    if (sFallo[op].resultado != GUA_BIEN)
        return sFallo[op].resultado;
    if (op != GUA_EXISTE && sPedida.tam != PARTIDA_TAM)
        return GUA_FALLO;
    switch (op) {
    case GUA_ESCRIBIR:
        return escribir();
    case GUA_LEER:
        return leer();
    }
    f = fopen(ruta("PARTIDA.BIN"), "rb");
    if (f == NULL) {
        sLibre = sFallo[0].resultado == GUA_LLENA ? 0 : 1000000;
        return GUA_NO_HAY;
    }
    fclose(f);
    return GUA_BIEN;
}
