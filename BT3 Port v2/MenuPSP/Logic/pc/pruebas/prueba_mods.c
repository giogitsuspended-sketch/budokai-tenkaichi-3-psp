/* La lista de mods (mods.h): qué sale en ella, apagar y encender, y que lo apagado no se use. No necesita los datos del juego. */
#define _GNU_SOURCE
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>

#include "types.h"
#include "../../psp/mods.h"

static char base[64];

static void escribir(const char *dentro, const char *texto)
{
    char ruta[200], *p;
    FILE *f;

    snprintf(ruta, sizeof ruta, "%s%s", base, dentro);
    for (p = ruta + strlen(base); (p = strchr(p, '/')) != NULL; *p++ = '/') {
        *p = 0;
        mkdir(ruta, 0777);
    }
    f = fopen(ruta, "w");
    assert(f != NULL);
    fputs(texto, f);
    fclose(f);
}

static void apagados(char *texto, size_t tam)
{
    char ruta[200];
    size_t n = 0;
    FILE *f;

    snprintf(ruta, sizeof ruta, "%smods_apagados.txt", base);
    f = fopen(ruta, "r");
    if (f != NULL) {
        n = fread(texto, 1, tam - 1, f);
        fclose(f);
    }
    texto[n] = 0;
}

int main(void)
{
    char orden[100], ruta[200], texto[200], largo[80];
    s32 archivos, i, puestos;

    strcpy(base, "/tmp/bt3_mods_XXXXXX");
    assert(mkdtemp(base) != NULL);
    strcat(base, "/");

    /* sin la carpeta mods */
    Mods_Iniciar(base);
    assert(Mods_Listar() == 0 && Mods_Cuantos(&archivos) == 0);

    /* lo que no es un mod del jugador no sale: el del juego, los de «_», los ocultos, los archivos sueltos y los nombres que el juego no lee */
    escribir("mods/Rendimiento/c0_r0.bin", "x");
    escribir("mods/_Quitado/menu/a0004.bin", "x");
    escribir("mods/.oculto/menu/a0004.bin", "x");
    escribir("mods/LEEME.txt", "x");
    snprintf(largo, sizeof largo, "mods/%040d/a.bin", 0);
    escribir(largo, "x");
    escribir("mods/Beta/menu/a0004.bin", "x");
    escribir("mods/Beta/c0_n0.bin", "x");
    escribir("mods/Alfa/menu/a0004.bin", "x");
    assert(Mods_Listar() == 2);
    assert(strcmp(Mods_Nombre(0), "Alfa") == 0 && strcmp(Mods_Nombre(1), "Beta") == 0);
    assert(Mods_Puesto(0) && Mods_Puesto(1) && Mods_Archivos(0) == 1 && Mods_Archivos(1) == 2);
    assert(Mods_Cuantos(&archivos) == 2 && archivos == 3);
    assert(Mods_Ruta(ruta, sizeof ruta, "a0004.bin") && strstr(ruta, "mods/Alfa/menu/a0004.bin") != NULL);

    /* apagado, manda el siguiente; y queda escrito */
    assert(Mods_Cambiar(0) == MODS_HECHO && !Mods_Puesto(0) && Mods_Puesto(1));
    apagados(texto, sizeof texto);
    assert(strcmp(texto, "Alfa\n") == 0);
    assert(Mods_Ruta(ruta, sizeof ruta, "a0004.bin") && strstr(ruta, "mods/Beta/menu/a0004.bin") != NULL);
    assert(Mods_Cambiar(1) == MODS_HECHO && !Mods_Ruta(ruta, sizeof ruta, "a0004.bin"));

    /* al volver a abrir el juego, igual; aunque el archivo venga de Windows y con otras mayúsculas */
    escribir("mods_apagados.txt", "ALFA\r\nNo está\r\n");
    Mods_Iniciar(base);
    assert(Mods_Cuantos(&archivos) == 1 && Mods_Listar() == 2 && !Mods_Puesto(0) && Mods_Puesto(1));
    assert(Mods_Cambiar(0) == MODS_HECHO && Mods_Puesto(0));
    apagados(texto, sizeof texto);
    assert(texto[0] == 0);

    /* no caben más de ocho, contando el del juego; los que sobran salen apagados */
    for (i = 0; i < 9; i++) {
        snprintf(texto, sizeof texto, "mods/M%d/menu/a0004.bin", (int)i);
        escribir(texto, "x");
    }
    assert(Mods_Listar() == 11 && Mods_Tope() == 7);
    for (i = puestos = 0; i < 11; i++)
        puestos += Mods_Puesto(i);
    assert(puestos == 7);
    for (i = 0; Mods_Puesto(i); i++)
        ;
    assert(Mods_Cambiar(i) == MODS_MUCHOS && !Mods_Puesto(i));

    snprintf(orden, sizeof orden, "rm -rf %s", base);
    assert(strncmp(base, "/tmp/bt3_mods_", 14) == 0 && system(orden) == 0);
    printf("mods: OK\n");
    return 0;
}
