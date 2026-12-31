/* Lo que «Versus Menu» (menu/menu_g_c.c) tiene de más en la PSP: la elección Local / Online de «1P VS 2P», y la sala (sala.h) dentro de la misma
 * pantalla, en las tres placas de los tipos de pelea. Escrito por Claude. */
#ifndef VERSUS_H
#define VERSUS_H

#include "types.h"

/* Qué enseñan las placas */
enum { VS_TIPOS, VS_ELECCION, VS_SALA, VS_ESPERA };

/* ---- versus.c: las letras y los textos ---- */

/* Al abrir la pantalla: las TexEntry de los tipos de pelea, sin marcar y marcados. 0 si no son las que se esperan. */
s32 Versus_Iniciar(void *entradas[2]);
void Versus_Acabar(void);
/* La TexEntry con las letras de la elección y de la sala, o NULL. Sus filas, de 32 de alto, son las de Versus_Fila. */
void *Versus_Entrada(s32 marcada);
s32 Versus_Fila(s32 fase, s32 placa);
/* Un archivo de textos para la ventana de los mensajes con solo ese; `linea`, la suya, que cambia cada vez: así se nota el cambio. */
void *Versus_Texto(const char *texto, s32 *linea);

/* ---- menu_g_c.c: lo que usa la sala mientras corre dentro de la pantalla ---- */

void Duel_SalaFase(s32 fase, s32 placa);
void Duel_SalaMover(s32 placa);
void Duel_SalaCuadro(const char *texto);

#endif
