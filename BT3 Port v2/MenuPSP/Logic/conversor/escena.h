/* El menú principal del juego como ventana del conversor. La escena (escena.c) es el código original de menu_a.c con otra lista de opciones y otros
 * textos; aquí no hay ningún dato del juego: los gráficos y los sonidos se leen de la carpeta que saca `convertir.py menu` del disco de cada uno.
 * Escrito por Claude para mofazz. */
#ifndef ESCENA_H
#define ESCENA_H

#include "../pc/dib_anota.h"
#include "types.h"

/* Las opciones, con el número que tienen en el menú del juego: su icono es el de esa. */
enum { OPC_SALIDA = 0, OPC_DISCO = 1, OPC_PSP = 2, OPC_CONVERTIR = 3, OPC_ABRIR = 5 };

/* Una imagen RGBA que se dibuja en lugar de una textura del juego, o la propia textura ya pasada a RGBA. */
typedef struct {
    s32 ancho, alto;
    const u32 *px;
    u32 serie;          /* distinto para cada una: quien dibuja guarda la suya con este número. Módulo 2048, su sitio: al cambiar lo demás se vuelve a subir */
} Imagen;

/* ---- Lo que da la escena ---- */
void Escena_Correr(const char *datos);              /* no vuelve hasta Escena_Salir */
void Escena_Salir(void);
void Escena_Texto(const char *texto);               /* ASCII, hasta tres líneas; se puede llamar desde otro hilo */
void Escena_Progreso(f32 parte);                    /* 0..1: cuántas bolas de dragón; con 1 brillan las siete */
void Escena_Ocupado(s32 si);                        /* «Convert» pasa a ser «Cancel» */
void Escena_Fanfarria(void);                       /* desde cualquier hilo */
void Escena_SinMusica(s32 si);                      /* antes de Escena_Correr */
s32 Escena_Opcion(void);                            /* la que está elegida */
void Escena_Raton(f32 x, f32 y, s32 pulsado);       /* en 480 x 272 */
void Escena_Botones(u32 pad);                       /* PAD_*, los que están pulsados ahora */

/* ---- Para quien dibuja ---- */
s32 Escena_Dibujos(void);                           /* cuántos hay en este cuadro */
/* El dibujo i: sus piezas en 480 x 272 (hasta REC_PIEZAS), su recorte, y su imagen (NULL si es liso). u y v van de 0 a 1. */
typedef struct {
    s32 piezas;
    DibVert v[REC_PIEZAS][4];
    s32 caja[4];
    const Imagen *im;
    s32 repetir;
    f32 rgba[4];        /* 0..2: 1 es sin cambio; el alfa, 0..1 */
    f32 alfa2;          /* el alfa del lado derecho, en los degradados */
    u32 flags;          /* FLASH_QUAD_ADD, SUB, MASK, MASK_SET */
} Dibujo;
void Escena_Dibujo(s32 i, Dibujo *d);

/* ---- Lo que pone el programa ---- */
void Programa_Cuadro(void);                         /* al acabar cada cuadro: dibujarlo y esperar */
void Programa_Opcion(s32 opcion);                   /* se ha elegido una */
const Imagen *Programa_Etiqueta(s32 opcion, s32 encendida);     /* su texto, como el de un botón del juego: 512 x 32 a la escala que sea */
s32 Programa_Extras(void);                          /* cuántos dibujos van encima de la escena */
void Programa_Extra(s32 i, Dibujo *d);              /* `d` llega sin piezas y sin cambios de color */

#endif
