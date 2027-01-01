/* La escena del conversor sin ventana, en Linux de 32 bits: prueba_escena <datos> <etiquetas.bin> <carpeta de fotos> <guion>
 * guion: n cuadros, P foto, U D arriba y abajo, X elegir, =n progreso en tantos por mil, B ocupado, R x,y ratón, F fanfarria, V el pico del sonido desde el último V */
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "../psp/programa.h"
#include "../psp/sonido.h"
#include "etiquetas.h"
#include "pinta.h"
#include "sys/pad.h"

static const char *sGuion, *sFotos;
static s32 sEspera, sFoto, sOcupado, sPico;

void Registro(const char *f, ...) { va_list a; va_start(a, f); vprintf(f, a); va_end(a); putchar('\n'); }
void Error_Archivo(const char *n) { fprintf(stderr, "falta %s\n", n); exit(1); }
void Programa_Opcion(s32 o) { printf("elegida %d\n", o); }
s32 Programa_Extras(void) { return 0; }
void Programa_Extra(s32 i, Dibujo *d) { (void)i; (void)d; }
const Imagen *Programa_Etiqueta(s32 o, s32 e) { return Etiquetas_Buscar(o == OPC_CONVERTIR && sOcupado ? ETI_CANCELAR : o, e); }

static void foto(void)
{
    static u32 px[960 * 544];
    char ruta[300];
    FILE *f;
    s32 i;

    Pinta_Escena(px, 960, 544);
    snprintf(ruta, sizeof ruta, "%s/e%02d.ppm", sFotos, sFoto++);
    f = fopen(ruta, "wb");
    fprintf(f, "P6\n960 544\n255\n");
    for (i = 0; i < 960 * 544; i++) { fputc(px[i] >> 16, f); fputc(px[i] >> 8, f); fputc(px[i], f); }
    fclose(f);
}

void Programa_Cuadro(void)
{
    static s16 bloque[2 * SONIDO_BLOQUE];
    char *fin;
    float x, y;
    int n;

    Sonido_Leer();
    Sonido_Mezclar(bloque, SONIDO_BLOQUE);
    for (n = 0; n < 2 * SONIDO_BLOQUE; n++)
        sPico = abs(bloque[n]) > sPico ? abs(bloque[n]) : sPico;
    Escena_Botones(0);
    if (sEspera-- > 0)
        return;
    while (*sGuion == ' ')
        sGuion++;
    sEspera = 4;
    switch (*sGuion) {
    case 0: Escena_Salir(); return;
    case 'P': foto(); break;
    case 'U': Escena_Botones(PAD_UP); break;
    case 'D': Escena_Botones(PAD_DOWN); break;
    case 'X': Escena_Botones(PAD_CROSS); break;
    case 'B': sOcupado = 1; break;
    case 'F': Escena_Fanfarria(); break;
    case 'V': printf("volumen %d\n", sPico); sPico = 0; break;
    case 'R': sscanf(sGuion + 1, "%f,%f%n", &x, &y, &n); Escena_Raton(x, y, 0); sGuion += n; break;
    case '=': Escena_Progreso(strtol(sGuion + 1, &fin, 10) / 1000.0f); sGuion = fin; return;
    default: sEspera = strtol(sGuion, &fin, 10); sGuion = fin; return;
    }
    sGuion++;
}

int main(int argc, char **argv)
{
    FILE *f;

    if (argc < 5 || (f = fopen(argv[2], "rb")) == NULL || !Etiquetas_Abrir(f))
        return 2;
    sFotos = argv[3];
    sGuion = argv[4];
    Escena_Texto("Choose the folder where your PSP game\nwill be saved.");
    Escena_SinMusica(getenv("SIN_MUSICA") != NULL);
    Escena_Correr(argv[1]);
    return 0;
}
