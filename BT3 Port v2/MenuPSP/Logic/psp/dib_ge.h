/* Lo que la versión PSP de dib.h añade para el programa que la enlaza; la lógica del juego no lo ve.
 *
 * La CPU arma una lista mientras el GE dibuja la anterior. Las texturas, paletas y fuentes que se dibujan en el cuadro que se
 * está armando tienen que seguir en su sitio y sin cambios hasta que ese cuadro se termine (Dib_TerminarCuadro) y se espere
 * (Dib_Esperar, en dib.h). Antes, ni liberarlas ni escribir encima: esperar con el cuadro a medias no basta, porque
 * Dib_Esperar solo espera al último terminado. */
#ifndef DIB_GE_H
#define DIB_GE_H

#include "types.h"

/* Maneras de dibujar más baratas para el GE. Con 0, cada dibujo es una orden con su tira de dos triángulos.
 *
 * Con DIB_LETRAS y DIB_VRAM la imagen es idéntica. Con DIB_COLUMNAS y DIB_RECORTAR, casi: comparado cuadro a cuadro en
 * PPSSPP (construir.sh comparar), del 99,4 al 99,9 % de los canales cambia en 1 o nada; en píxeles sueltos de los contornos llega
 * a 34, porque u y v se redondean en cada trozo y el filtro, que va de 16 en 16 pasos, cae en el de al lado; y en el suelo del
 * menú, cuando la unión de sus dos mitades pasa justo por el centro de un píxel, una columna de 6 llega a 115. */
#define DIB_LETRAS 0x01         /* las letras seguidas con la misma paleta, en una sola orden */
#define DIB_COLUMNAS 0x02       /* cada dibujo en columnas que caben en la caché de texturas (trozos.h) */
#define DIB_RECORTAR 0x04       /* sin las partes transparentes (trozos.h) */
#define DIB_VRAM 0x08           /* las texturas más leídas, copiadas a la memoria de vídeo que sobra */
#define DIB_TODO 0x0F

void Dib_Tecnicas(u32 cuales);          /* DIB_*, desde el cuadro siguiente. Al arrancar, DIB_TODO */

/* Del último cuadro terminado, salvo los ge_*, que son del último que el GE acabó, y cuadros_perdidos y esperas, que se
 * acumulan. */
typedef struct {
    u32 cpu_us;             /* desde que volvió el Dib_TerminarCuadro anterior hasta cerrar la lista, con la lógica */
    u32 ge_us;              /* desde que se envió la lista hasta que el GE la terminó */
    u32 cuadros_perdidos;   /* retrazos de más entre dos cuadros seguidos */
    u32 quads;              /* enviados: ni los de fuera de la pantalla ni los que no cupieron */
    u32 texturas;           /* cambios de textura o de paleta */
    u32 esperas;            /* Dib_Esperar que ha pedido el programa: uno al dejar cada pantalla */
    u32 espera_en;          /* a qué hora fue el último (sceKernelGetSystemTimeLow) */
    u32 envio_us;           /* lo que tardó en aceptarse la lista: ge_us lo lleva dentro */
    u8 cpu_vigilado;        /* el contador de Dib_Vigilar era impar o cambió mientras tanto */
    u8 ge_vigilado;
    u8 velo, ge_velo;       /* el cuadro lleva un fundido */
} DibMedida;

/* Un contador que alguien cambia al empezar y al acabar algo que puede frenar al GE o a la CPU (gSonidoTarjeta): así se sabe qué
 * cuadros han coincidido con ello. NULL: nada. */
void Dib_Vigilar(const volatile u32 *contador);

/* Una imagen en 8888 de la pantalla entera. Empieza en la columna `x` de una de `fila` píxeles de ancho, múltiplo de 16 y alineada a 16. Tiene que seguir en su sitio hasta que
 * el cuadro se dibuje, y sin nada pendiente en la caché de la CPU. */
void Dib_Imagen(const u32 *pixeles, s32 fila, s32 x);
/* Las `ancho` columnas desde x, de la imagen entera (`fila` columnas y el alto de la pantalla), ensanchadas a toda la pantalla. */
void Dib_ImagenLlena(const u32 *pixeles, s32 fila, s32 x, s32 ancho);

/* Lo que se dibuja en 3D (escena3d.c), antes que nada del cuadro. Reservar: un búfer de profundidad donde estaban las texturas copiadas a la
 * memoria de vídeo; espera al GE. Entre Empezar y Acabar el estado del GE es de quien llama. Anterior: el cuadro que se acaba de enviar, para
 * leerlo como textura (512 x 512, 8888). */
void Dib_3DReservar(s32 si);
s32 Dib_3DEmpezar(void);
void Dib_3DAcabar(void);
const void *Dib_3DAnterior(void);
const void *Dib_3DAhora(void);          /* el que se está armando */
/* Una página para copiar el cuadro en pequeño: dibujar en ella, en 5650 (16) o en 8888 con la mitad de ancho (32), volver al cuadro (0), y leerla. */
#define DIB_PAGINA_ANCHO 256
#define DIB_PAGINA_ALTO 128
void Dib_3DEnPagina(s32 bits);
const void *Dib_3DPagina(void);

/* La consola ha dormido: lo copiado en la memoria de vídeo puede haberse perdido, y se vuelve a copiar. */
void Dib_Despertar(void);
/* Un cuadrado de 8 x 8 en la esquina de abajo a la derecha, encima de todo, desde este cuadro. rgba como en Dib_Velo; 0: nada. */
void Dib_Marca(u32 rgba);

/* Para las utilidades de la PSP, que quieren al GE libre: mientras no sea NULL, se llama a paso() una vez por cuadro con el GE parado.
 * dibuja: 1, la utilidad se ve (el teclado): cada cuadro espera a que el GE lo acabe y la utilidad pinta encima antes de mostrarse. 0, no
 * se ve (guardar): va en el hueco entre dos cuadros, sin ninguna espera de más; con la otra, la CPU y el GE dejaban de trabajar a la vez y
 * una pantalla cargada bajaba de 60 FPS mientras se guardaba. */
void Dib_Utilidad(void (*paso)(void), s32 dibuja);

/* 0, o el error de sceGuInit (negativo): entonces no se puede dibujar, y las funciones de dib.h no hacen nada. */
s32 Dib_Iniciar(void);
/* Espera al GE, muestra el último cuadro y suelta el GE. Vale en cualquier punto del cuadro, desde el hilo que dibuja, y
 * más de una vez. Hace falta antes de LoadExec, de salir y de escribir en la pantalla con la CPU (pspDebugScreenInit).
 * Después las funciones de dib.h no hacen nada, hasta otro Dib_Iniciar. */
void Dib_Cerrar(void);
const DibMedida *Dib_Medida(void);

#endif
