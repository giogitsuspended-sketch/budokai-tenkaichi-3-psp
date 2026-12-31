#include "repeticiones.h"

#include <stdio.h>
#include <string.h>
#include <sys/stat.h>

#include "battle/battle_setup.h"
#include "programa.h"

#define CARPETA "repeticiones"

static char sBase[200];

void Repeticiones_Iniciar(const char *base)
{
    snprintf(sBase, sizeof sBase, "%s", base);
}

static void ruta_de(char *ruta, size_t tam, const char *nombre, const char *fin)
{
    snprintf(ruta, tam, "%s" CARPETA "/%s%s", sBase, nombre, fin);
}

static s32 leer(const char *ruta, void *datos, s32 tam)
{
    FILE *f = fopen(ruta, "rb");
    s32 n;

    if (f == NULL)
        return -1;
    n = (s32)fread(datos, 1, tam, f);
    fclose(f);
    return n == tam ? 0 : -1;
}

/* Con otro nombre y luego en su sitio. En la PSP rename no sustituye un archivo que ya existe. */
static s32 escribir(const char *ruta, const void *datos, s32 tam)
{
    char tmp[300];
    FILE *f;
    s32 bien;

    snprintf(tmp, sizeof tmp, "%s.tmp", ruta);
    f = fopen(tmp, "wb");
    if (f == NULL)
        return -1;
    bien = (s32)fwrite(datos, 1, tam, f) == tam;
    if (fclose(f) != 0 || !bien) {
        remove(tmp);
        return -1;
    }
    remove(ruta);
    return rename(tmp, ruta) == 0 ? 0 : -1;
}

s32 Repeticiones_Existe(const char *nombre)
{
    char ruta[300];
    FILE *f;

    ruta_de(ruta, sizeof ruta, nombre, ".bin");
    f = fopen(ruta, "rb");
    if (f == NULL)
        return 0;
    fclose(f);
    return 1;
}

s32 Repeticiones_Leer(const char *nombre, void *datos, s32 tam)
{
    char ruta[300];

    ruta_de(ruta, sizeof ruta, nombre, ".bin");
    return leer(ruta, datos, tam);
}

s32 Repeticiones_Escribir(const char *nombre, const void *datos, s32 tam)
{
    char ruta[300];

    snprintf(ruta, sizeof ruta, "%s" CARPETA, sBase);
    mkdir(ruta, 0777);
    ruta_de(ruta, sizeof ruta, nombre, ".bin");
    if (escribir(ruta, datos, tam) != 0) {
        Registro("repeticion: no se pudo guardar %s", nombre);
        return -1;
    }
    return 0;
}

s32 Repeticiones_DelCombate(const void *configuracion)
{
    char ruta[300];

    memset(&gBattleReplay, 0, sizeof gBattleReplay);
    snprintf(ruta, sizeof ruta, "%srepeticion.bin", sBase);
    if (leer(ruta, &gBattleReplay.data, sizeof gBattleReplay.data) != 0) {
        Registro("repeticion: el combate no la ha dejado");
        return -1;
    }
    memcpy(&gBattleReplay.setup, configuracion, sizeof gBattleReplay.setup);
    return 0;
}

s32 Repeticiones_AlCombate(void)
{
    char ruta[300];

    if (!BattleReplay_IsActive() || !BattleReplay_IsLoaded())
        return 0;
    snprintf(ruta, sizeof ruta, "%srepeticion.bin", sBase);
    return escribir(ruta, &gBattleReplay.data, sizeof gBattleReplay.data) == 0 ? (s32)sizeof gBattleReplay.data : -1;
}
