/* Pruebas de la capa de tarjeta (Logic/psp/tarjeta.c) sobre el guardado de PC: las funciones McCard_* llamadas cuadro a cuadro,
 * como lo hace sys/mcflow_a.c. */
#define _GNU_SOURCE     /* mkdtemp, truncate */
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#include "../../psp/guardado.h"
#include "../../psp/respaldo.h"
#include "battle/stgm_a_b.h"
#include "sys/save.h"

extern McCardPort gMcCardPort[2];
extern s32 gMcCardStep, gMcCardCmd;

#define P gMcCardPort[0]
#define ESPERA 600

static char carpeta[] = "/tmp/guardadoXXXXXX";
static McCardFile sistema, repeticion;
static u8 b[PARTIDA_TAM] __attribute__((aligned(64))), c[PARTIDA_TAM] __attribute__((aligned(64)));

void Registro(const char *formato, ...)
{
    (void)formato;
}

void Error_Archivo(const char *nombre)
{
    fprintf(stderr, "Error_Archivo: %s\n", nombre);
    exit(1);
}

u32 Mando_LeerBotones(void)
{
    return 0;
}

/* Llama hasta que acaba o da un error, y devuelve lo que devolvió. */
#define HASTA(llamada)                                      \
    ({                                                      \
        s32 r_ = 0, n_;                                     \
        McCard_ResetStep();                                 \
        for (n_ = 0; n_ < ESPERA && r_ == 0; n_++) {        \
            r_ = (llamada);                                 \
            if (r_ == 0 && P.result < 0)                    \
                break;                                      \
        }                                                   \
        assert(n_ < ESPERA);                                \
        r_;                                                 \
    })

static void ruta(char *dst, const char *nombre)
{
    sprintf(dst, "%s/%s", carpeta, nombre);
}

/* Cambia un trozo de un archivo, o su tamaño. */
static void estropear(const char *nombre, long pos, long tam)
{
    char r[64];
    FILE *f;

    ruta(r, nombre);
    if (tam >= 0) {
        assert(truncate(r, tam) == 0);
        return;
    }
    f = fopen(r, "r+b");
    assert(f != NULL && fseek(f, pos, SEEK_SET) == 0);
    assert(fwrite("\xA5\xA5\xA5\xA5\xA5\xA5\xA5\xA5", 1, 8, f) == 8);
    fclose(f);
}

static void quitar(const char *nombre)
{
    char r[64];

    ruta(r, nombre);
    remove(r);
}

static void nueva(s32 semilla)
{
    s32 i;

    for (i = 0; i < PARTIDA_TAM; i++)
        b[i] = i * 7 + semilla + (i >> 8);
    assert(McCard_Checksum((u32 *)b, PARTIDA_TAM, 1) == 0);
}

static void guardar_y_leer(void)
{
    nueva(1);
    assert(HASTA(McCard_CreateSave(0, &sistema)) == 1);
    memcpy(c, b, sizeof c);
    McCard_ResetStep();
    assert(McCard_WriteSave(0, b, PARTIDA_TAM, &sistema) == 0);
    b[100] ^= 0xFF;         /* lo que se escribe es lo que había al pedirlo */
    while (McCard_WriteSave(0, b, PARTIDA_TAM, &sistema) == 0)
        assert(P.result >= 0);
    memset(b, 0, sizeof b);
    assert(HASTA(McCard_CheckFiles(0, &sistema)) == 1);
    assert(HASTA(McCard_ReadFile(0, b, PARTIDA_TAM, &sistema)) == 1);
    assert(P.flags == MCCARD_F_SAME && P.result == PARTIDA_TAM);
    assert(memcmp(b, c, sizeof b) == 0);
    assert(HASTA(McCard_FindSystemSave(0)) == 1 && P.result == 1);
    assert(HASTA(McCard_CalcNeed(0, &sistema, 0)) == 1 && P.size == 0);
    /* las repeticiones no existen, y no se confunden con la partida */
    assert(HASTA(McCard_CheckFiles(0, &repeticion)) == 0 && P.result == -4);
    assert(HASTA(McCard_ReadFile(0, b, PARTIDA_TAM, &repeticion)) == 0 && P.result == -4);
    assert(HASTA(McCard_FindSave(0, &repeticion)) == 1 && P.result == 0);
    assert(memcmp(b, c, sizeof b) == 0);
}

static void no_hay_partida(void)
{
    quitar("PARTIDA.BIN");
    assert(HASTA(McCard_CheckFiles(0, &sistema)) == 0 && P.result < 0 && !McCard_IsFatalError(P.result));
    assert(HASTA(McCard_FindSystemSave(0)) == 1 && P.result == 0);
    /* la tarjeta sí está, con sitio de sobra: no más de lo que diría una de PS2 */
    assert(HASTA(McCard_GetInfo(0)) == 1);
    assert(P.result == 0 && P.type == 2 && P.format == 1 && P.free > 0x3D && P.free <= 8000);
    assert(McCard_GetInfo(0) == 1);     /* pasado el último paso sigue dando 1 */
}

/* La tarjeta contesta mal al buscar la partida: no es que no haya, o se crearía otra encima. Se insiste, y si no hay manera es como si
 * no hubiera tarjeta. */
static void no_responde(void)
{
    s32 i;

    nueva(7);
    assert(HASTA(McCard_WriteSave(0, b, PARTIDA_TAM, &sistema)) == 1);
    GuardadoPc_Fallar(GUA_EXISTE, GUA_FALLO, 1);
    McCard_ResetStep();
    for (i = 0; i < 30; i++)
        assert(McCard_CheckFiles(0, &sistema) == 0 && P.result == 0);
    GuardadoPc_Fallar(GUA_EXISTE, GUA_BIEN, 1);     /* vuelve a responder */
    for (i = 0; i < 10 && McCard_CheckFiles(0, &sistema) == 0; i++)
        assert(P.result == 0);
    assert(i < 10);
    GuardadoPc_Fallar(GUA_EXISTE, GUA_FALLO, 1);
    assert(HASTA(McCard_CheckFiles(0, &sistema)) == 0 && McCard_IsFatalError(P.result));
    assert(HASTA(McCard_FindSystemSave(0)) == 0 && McCard_IsFatalError(P.result));
    GuardadoPc_Fallar(GUA_EXISTE, GUA_BIEN, 5);
    assert(HASTA(McCard_GetInfo(0)) == 1 && P.result == -1);      /* al volver, «tarjeta cambiada» */
}

static void sin_tarjeta(void)
{
    GuardadoPc_Fallar(0, GUA_SIN_TARJETA, 0);
    assert(HASTA(McCard_GetInfo(0)) == 1);
    assert(McCard_IsFatalError(P.result) && P.type != 2);
    McCard_Probe(0);
    assert(McCard_IsFatalError(P.result));
    assert(HASTA(McCard_CheckFiles(0, &sistema)) == 0 && McCard_IsFatalError(P.result));
    assert(HASTA(McCard_CreateSave(0, &sistema)) == 0 && McCard_IsFatalError(P.result));
    assert(HASTA(McCard_WriteSave(0, b, PARTIDA_TAM, &sistema)) == 0 && McCard_IsFatalError(P.result));
    assert(HASTA(McCard_CalcNeed(0, &sistema, 0)) == 0 && McCard_IsFatalError(P.result));
    GuardadoPc_Fallar(0, GUA_BIEN, 0);
    /* al volver, la primera respuesta es «tarjeta cambiada» (-1), y la espera el aviso del arranque */
    assert(HASTA(McCard_GetInfo(0)) == 1 && P.result == -1 && P.type == 2);
    assert(HASTA(McCard_GetInfo(0)) == 1 && P.result == 0);
}

static void llena(void)
{
    nueva(2);
    assert(HASTA(McCard_WriteSave(0, b, PARTIDA_TAM, &sistema)) == 1);
    memcpy(c, b, sizeof c);
    nueva(3);
    GuardadoPc_Fallar(GUA_ESCRIBIR, GUA_LLENA, 3);
    assert(HASTA(McCard_WriteSave(0, b, PARTIDA_TAM, &sistema)) == 0);
    assert(P.result < 0 && !McCard_IsFatalError(P.result));
    GuardadoPc_Fallar(GUA_ESCRIBIR, GUA_BIEN, 3);
    assert(HASTA(McCard_ReadFile(0, b, PARTIDA_TAM, &sistema)) == 1);
    assert(memcmp(b, c, sizeof b) == 0);
    /* sin sitio: preguntar cómo está la tarjeta no lo mide, porque en la consola puede tardar segundos; buscar una partida que no está, sí */
    GuardadoPc_Fallar(0, GUA_LLENA, 0);
    assert(HASTA(McCard_GetInfo(0)) == 1 && P.result == 0 && P.free > 0x3D);
    assert(HASTA(McCard_CheckFiles(0, &sistema)) == 1 && P.free > 0x3D);
    quitar("PARTIDA.BIN");
    assert(HASTA(McCard_CheckFiles(0, &sistema)) == 0 && P.result == -4 && P.free < 0x3D);
    assert(HASTA(McCard_GetInfo(0)) == 1 && P.free > 0x3D);
    assert(HASTA(McCard_FindSystemSave(0)) == 1 && P.result == 0 && P.free < 0x3D);
    GuardadoPc_Fallar(0, GUA_BIEN, 0);
}

static void danada(void)
{
    nueva(4);
    assert(McCard_Checksum((u32 *)b, PARTIDA_TAM, 0) == 0);
    memcpy(c, b, sizeof c);
    ((u32 *)b)[0]++;
    assert(McCard_Checksum((u32 *)b, PARTIDA_TAM, 0) == 0);     /* el defecto del original: una sola palabra mal, pasa */
    assert(!Partida_Valida(b, PARTIDA_TAM));                    /* la nuestra, no */
    ((u32 *)b)[1]++;
    assert(McCard_Checksum((u32 *)b, PARTIDA_TAM, 0) == 1);
    assert(McCard_Checksum((u32 *)b, 0, 0) == 1);

    /* dañada en la tarjeta: vale la copia */
    assert(HASTA(McCard_WriteSave(0, c, PARTIDA_TAM, &sistema)) == 1);
    estropear("PARTIDA.BIN", 0x1000, -1);
    assert(HASTA(McCard_ReadFile(0, b, PARTIDA_TAM, &sistema)) == 1 && P.flags == MCCARD_F_SAME);
    assert(memcmp(b, c, sizeof b) == 0);
    /* cortada al cambiar el nombre de la copia: vale la .tmp */
    {
        char bak[64], tmp[64];

        ruta(bak, "partida.bak");
        ruta(tmp, "partida.bak.tmp");
        assert(rename(bak, tmp) == 0);
    }
    memset(b, 0, sizeof b);
    assert(HASTA(McCard_ReadFile(0, b, PARTIDA_TAM, &sistema)) == 1 && memcmp(b, c, sizeof b) == 0);
    /* dañadas las dos: aviso, los datos de quien lee no cambian y no se borra nada */
    estropear("partida.bak.tmp", 0x2000, -1);
    assert(HASTA(McCard_ReadFile(0, b, PARTIDA_TAM, &sistema)) == 1);
    assert(P.flags == MCCARD_F_DIFF && memcmp(b, c, sizeof b) == 0);
    assert(HASTA(McCard_CheckFiles(0, &sistema)) == 1);
}

static void tamano_distinto(void)
{
    nueva(5);
    assert(HASTA(McCard_WriteSave(0, b, PARTIDA_TAM, &sistema)) == 1);
    quitar("partida.bak");
    estropear("PARTIDA.BIN", 0, 0x3000);
    assert(HASTA(McCard_ReadFile(0, b, PARTIDA_TAM, &sistema)) == 1);
    assert((P.flags & MCCARD_F_SAME) == 0 && (P.flags & MCCARD_F_DIFF));
    estropear("PARTIDA.BIN", 0, 0x5000);
    assert(HASTA(McCard_ReadFile(0, b, PARTIDA_TAM, &sistema)) == 1 && P.flags == MCCARD_F_DIFF);
    estropear("PARTIDA.BIN", 0, 0);
    assert(HASTA(McCard_ReadFile(0, b, PARTIDA_TAM, &sistema)) == 1 && P.flags == MCCARD_F_DIFF);
}

/* La suma, hecha aquí de otra manera: pares e impares por separado, y el acarreo que el original pierde (resta 0x10000 sin
 * devolverlo), es decir, módulo 0x10000. */
static void suma_del_original(void)
{
    u32 pares = 0, impares = 0, suma;
    s32 i;

    memset(b, 0, sizeof b);
    b[8] = 1;       /* 1 + 2 * 256 + 3 = 0x0204 */
    b[9] = 2;
    b[10] = 3;
    assert(McCard_Checksum((u32 *)b, PARTIDA_TAM, 1) == 0);
    assert(((u32 *)b)[0] == 2 && ((u32 *)b)[1] == 4);
    nueva(6);
    for (i = 8; i < PARTIDA_TAM; i += 2) {
        pares += b[i];
        impares += b[i + 1];
    }
    suma = (pares + impares * 256) & 0xFFFF;
    assert(((u32 *)b)[0] == suma >> 8 && ((u32 *)b)[1] == (suma & 0xFF));
    assert(Partida_Valida(b, PARTIDA_TAM) && !Partida_Valida(b, PARTIDA_TAM - 1));
}

int main(void)
{
    static const struct {
        const char *nombre;
        void (*fn)(void);
    } pruebas[] = {
        { "guardar_y_leer", guardar_y_leer }, { "no_hay_partida", no_hay_partida }, { "sin_tarjeta", sin_tarjeta },
        { "no_responde", no_responde },
        { "llena", llena }, { "danada", danada }, { "tamano_distinto", tamano_distinto },
        { "suma_del_original", suma_del_original },
    };
    size_t i;

    assert(mkdtemp(carpeta) != NULL);
    GuardadoPc_Carpeta(carpeta);
    McCard_Init();
    McCardFile_SetNames(&sistema, "DBZT3", -1, -1, 0);
    McCardFile_SetNames(&repeticion, "DBZT3R", 2, -1, 1);
    assert(strcmp(sistema.dataPath, "/BASLUS-21678DBZT3/BASLUS-21678DBZT3") == 0);
    assert(strcmp(repeticion.dir, "BASLUS-21678DBZT3R02") == 0);
    for (i = 0; i < sizeof pruebas / sizeof pruebas[0]; i++) {
        pruebas[i].fn();
        printf("%s: OK\n", pruebas[i].nombre);
    }
    quitar("PARTIDA.BIN");
    quitar("partida.bak");
    quitar("partida.bak.tmp");
    remove(carpeta);
    printf("%d pruebas OK\n", (int)(sizeof pruebas / sizeof pruebas[0]));
    return 0;
}
