/* Fase 0: lo que comparten los dos programas mínimos (rutas, registro, pantalla, mando y salto). */
#ifndef SALTO_H
#define SALTO_H

#include <psptypes.h>

#include "../comun/traspaso.h"

#define SALTO_VUELTAS 20
#define SALTO_PAUSA 30              /* cuadros que se ve cada pantalla durante la serie */
#define SALTO_CARPETA_MENU "BT3MENU"
#define SALTO_CARPETA_COMBATE "BT3COMBATE"
#define SALTO_ARGUMENTO "salto"     /* argv[1] cuando arranca por un salto y no desde el XMB */
#define SALTO_IGNORADO -100         /* traspaso correcto, pero de otro sentido o de una prueba vieja */

/* Viaja en Traspaso.eventos: el menú se reinicia en cada vuelta y no recuerda nada más. */
typedef struct EstadoSerie {
    u64 inicio;                     /* tic de la pulsación de START */
    s32 en_serie, fallo;
    s32 ultimo_ms, maximo_ms;
} EstadoSerie;

extern char gRutaTraspaso[256];     /* en la carpeta del menú, igual que registro.txt */
extern int gRegistroMal;            /* 1 si alguna línea no se pudo escribir */

/* FPU sin excepciones, 333 MHz, HOME, mando y rutas a partir de argv[0]. */
void Salto_Iniciar(int argc, char **argv);
/* <carpeta que contiene la de este programa>/<carpeta>/<archivo> */
void Salto_Ruta(char *ruta, int tam, const char *carpeta, const char *archivo);
/* No vuelve si funciona; código de error si no. El GU debe estar iniciado y, si vuelve, queda cerrado. */
s32 Salto_Lanzar(const char *ruta_eboot);
/* Pone sentido y tic, escribe el traspaso y lanza el otro programa. Vuelve solo si falla, con el GU cerrado. */
s32 Salto_Enviar(Traspaso *t, u32 sentido, const char *carpeta);
/* TR_OK si *t acaba de llegar de un salto en ese sentido; si no, TR_* o SALTO_IGNORADO.
 * *ms: desde tic hasta primer_cuadro. */
s32 Salto_Recibir(Traspaso *t, u32 sentido, u64 primer_cuadro, s32 *ms);
/* Botones recién pulsados. Uno mantenido desde antes del arranque no cuenta hasta soltarlo. */
u32 Salto_Pulsados(void);

/* Los bloques de datos (de configuracion a azar_indice) llevan un patrón que depende de la vuelta. */
void Patron_Poner(Traspaso *t);
s32 Patron_Comprobar(const Traspaso *t);   /* -1 si está bien; si no, posición del primer byte malo */

void Registro_Nuevo(void);          /* el que hubiera pasa a registro_anterior.txt; si no se puede, se sigue en él */
void Registro_Anotar(const char *formato, ...) __attribute__((format(printf, 1, 2)));

void Pantalla_Iniciar(void);
void Pantalla_Empezar(u32 color);   /* limpia; después se escribe con pspDebugScreenPrintf */
void Pantalla_Mostrar(void);        /* vuelve cuando el cuadro ya se está viendo */

#endif
