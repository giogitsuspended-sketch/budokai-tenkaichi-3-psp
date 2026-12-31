/* «Auto Save» de los ajustes: guarda la partida sin preguntar. No es del juego.
 *
 * Dos partes: donde el juego ya preguntaba si guardar (la historia, la tienda, las opciones), se usa el guardado sin ventana de los ports de PC y
 * de Vita (sMcQuick, sys/mcflow_a.c); y al volver de una pelea o entrar en otra pantalla, si la partida ha cambiado, se guarda sola (Autoguardado_Cuadro).
 *
 * Solo con una partida «propia»: la que se ha cargado o creado desde que se abrió el juego. Quien empieza de cero sin guardar no pisa la que
 * hubiera en la tarjeta. */
#ifndef AUTOGUARDADO_H
#define AUTOGUARDADO_H

#include "types.h"

/* Lo llama tarjeta.c cuando una lectura o una escritura ha acabado bien. */
void Autoguardado_Hecho(s32 escrita);
/* En el título: «New Game» deja de ser la partida de la tarjeta hasta que se cree una; «Continue», la que se leyó al arrancar. */
void Autoguardado_Nueva(void);
void Autoguardado_Continuar(void);
/* 1 si se puede guardar sin preguntar. */
s32 Autoguardado_Vale(void);
/* «Saving...» y «Saved»: solo con «Debug Info» en los ajustes. NULL quita el que haya. Que no se haya podido guardar se avisa siempre. */
void Autoguardado_Avisar(const char *texto, s32 cuadros);
/* Una vez por cuadro. `pantalla` cambia con cada pantalla nueva. */
void Autoguardado_Cuadro(u32 pantalla);
/* Para la ida y la vuelta de la pelea (retorno.c): si la partida es propia. */
s32 Autoguardado_Propia(void);
void Autoguardado_Volver(s32 propia);

#endif
