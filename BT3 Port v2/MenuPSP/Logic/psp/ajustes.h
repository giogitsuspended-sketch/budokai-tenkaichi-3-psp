/* «PSP Settings», en Options, debajo de Controller (hasta el 30-12-2026, dentro de Controller, en el sitio de «Vibration»):
 * menús en 16:9 o en 4:3, choques con el stick o con □, CPU más difícil, todo desbloqueado, filtro de pantalla, velocidad de la CPU y mods. Se guardan en ajustes_psp.txt, junto al EBOOT, y no en
 * la partida. */
#ifndef AJUSTES_H
#define AJUSTES_H

#include "types.h"

#include "letreros.h"

#define NOMBRE_TAM 16
#define MAPA_AUTO 2

typedef struct {
    s32 menus43;        /* 1: los menús como en la PS2, en 4:3 y con franjas negras. 2: pulled wide to fill the screen */
    s32 choque_boton;   /* 1: en los choques, □ vale por girar el stick */
    s32 cpu;            /* 0: el nivel de la CPU que diga el juego; 1 y 2: por encima del más alto del juego (AJUSTES_CPU) */
    s32 todo;           /* 1: todo desbloqueado; la partida de antes está en partida_sin_todo.bin */
    s32 filtro;         /* 0: ninguno; 1: CRT; 2: PS2 (filtro.h) */
    s32 reloj;          /* 0: 333 MHz; 1: 222; 2: 443, solo en la pelea y con ARK-5 (Logic/src/datos/velocidad.rs) */
    s32 depura;         /* 1: la barra de FPS y memoria (depura.h), en los menús y en la pelea */
    char nombre[NOMBRE_TAM];    /* el que ven los demás jugando en línea o ad hoc: ASCII, de 1 a 15 letras. Al principio, el apodo de la consola */
    /* La página «Video». El preset pone fps30, contorno, sombra, aura, brillo, desenfoque, efectos y calidad; tocar cualquier fila lo deja en 2 */
    s32 preset;         /* 0: Performance; 1: Fidelity; 2: Custom; 3: PS2, que además pone el filtro PS2 y los menús y los vídeos en 4:3 */
    s32 contorno;       /* 1: el contorno negro de los luchadores */
    s32 sombra;         /* la del suelo. 0: con la malla ligera; 1: con todo el modelo; 2: ninguna */
    s32 aura;           /* la de cargar ki. 0: a baja resolución; 1: entera */
    s32 brillo;         /* 1: el brillo del sol */
    s32 efectos;        /* 0: los archivos ligeros de mods/Rendimiento, si están; 1: los fieles a la PS2 */
    s32 calidad;        /* 0: la pelea quita efectos cuando el GE no da abasto (`Calidad`, Logic/src/main.rs); 1: nunca. El 0 lo pone Performance; en Custom, solo el usuario */
    s32 mapa;           /* 1: los mapas ligeros de data/stages_low, que ocupan menos memoria; 0: los de siempre; MAPA_AUTO: los de siempre si la pelea tiene la
                         * memoria extendida, y si no los ligeros. En una PSP-1000, siempre los ligeros. Los presets no lo cambian */
    s32 fps30;          /* 1: la pelea, siempre a 30 cuadros por segundo; 0: los que dé, hasta 60. Los menús no cambian */
    s32 autoguardar;    /* 1: la partida se guarda sin preguntar (autoguardado.h) */
    s32 mem64;          /* 1: la pelea pide los 64 MB de las PSP-2000 y posteriores (memoria64.h); en una PSP-1000 la fila no sale */
    s32 desenfoque;     /* 1: en la pelea, el escenario lejano se ve borroso (Logic/src/graficos/lejania_ge.rs); 2: a 0,1, casi nada. Quitado de serie: repinta la pantalla entera */
    s32 pelis43;        /* «Intro», también para el final. 1: 4:3, como en la PS2, con luz a los lados; 0: 16:9, la misma imagen estirada a toda la pantalla */
    s32 subtitulos;     /* los de las peleas de la historia. 0: como en la PS2; 1: más grandes; 2: sin ellos (Logic/src/combate/guia.rs) */
    s32 mods;           /* 1: se usan los archivos de mods/ (mods.h) */
    s32 idioma;         /* «Text»: el de los textos (idioma.h). 0, inglés */
    s32 servidor;       /* Online: la letra del servidor elegido a mano (linea.c), o 0: el más cercano */
    s32 cancion;        /* la música de las peleas: su número en la lista del juego (0x18, al azar), o -1 si nunca se ha elegido */
} Ajustes;
extern Ajustes gAjustes;

/* base: la carpeta del EBOOT, con la barra final. Lee los ajustes y mira los mods. Sin llamarla valen los de fábrica y no se guarda nada. */
void Ajustes_Iniciar(const char *base);
/* Para el combate, en `reservado` del traspaso: bit 0, choques con □; bit 1, mods apagados; bits 2 y 3, `cpu`; bits 4 y 5, `filtro`; bits 6 y 7, `reloj`; bit 8, `depura`; bit 9, `fps30`; bit 10, `desenfoque`; bits 11 y 12, `subtitulos`; lo demás, en `Ajustes_Bits` y en Docs/TRASPASO.md. */
u32 Ajustes_Bits(void);

/* La canción elegida, en Options > Sound > BGM o en la elección de escenario: se guarda y es la que sale puesta en las peleas siguientes. En el
 * juego la lista de Options solo sirve para escucharlas. Entre dos consolas no cuenta: las dos tienen que llevar la misma. */
void Ajustes_PonerCancion(s32 id);
/* La que tiene que salir puesta: la guardada, o `puesta` si no hay. */
s32 Ajustes_Cancion(s32 puesta);

/* El servidor de Online elegido a mano (su letra), o 0. Se guarda: el menú arranca de cero después de cada pelea. */
void Ajustes_PonerServidor(s32 clave);

/* «Mods» de esta página, desde la lista de mods del menú principal (menu_mods.h). */
void Ajustes_PonerMods(s32 si);

/* ---- La página ---- */

#define AJUSTES_LINEA 24        /* la línea del guía de la fila, que hablaba de la vibración */
#define AJUSTES_SIN_VOZ(linea) ((linea) == 24 || (linea) == 39 || (linea) == 40)

/* Al abrir las opciones: pone los letreros nuevos en la textura (ent: las entradas del archivo de texturas 16) y los textos del guía en
 * su tabla (la sección 33). */
void Ajustes_Preparar(void *ent, u32 *tabla);
Letras *Ajustes_Letras(void);   /* las de letras.bin en el idioma puesto, o NULL; para versus.c */
void Ajustes_Abrir(void);
s32 Ajustes_Abierta(void);
s32 Ajustes_Paso(void);         /* una vez por cuadro con la página abierta; 0 al cerrarla */
s32 Ajustes_Mhz(void);          /* la velocidad del menú: 222 o 333 */
void Ajustes_Titulo(void *ent);  /* la TexEntry del título «Controller»: con la página abierta enseña «PSP Settings» */
void Ajustes_Dibujar(void);     /* encima de la película; nada si está cerrada */

#endif
