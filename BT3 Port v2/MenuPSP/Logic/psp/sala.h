/* «1P VS 2P» entre dos PSP: la sala, y los menús a la vez en las dos.
 *
 * En el juego los dos jugadores eligen personaje en la misma pantalla, cada uno con su mando. Aquí también: una vez juntos, el anfitrión le
 * pasa al otro su partida, su progreso y su azar, y las dos consolas llevan los mismos menús con los mandos de los dos, el 1 el del
 * anfitrión y el 2 el del invitado. Solo viajan los botones, como en la pelea (RemakePSPAlpha/Logic/src/red). Al lanzar la pelea cada una
 * deja red_sesion.bin junto al traspaso, y la pelea vuelve a juntarlas.
 *
 * La partida del invitado no se toca: se aparta al empezar y vuelve al acabar. Mientras tanto no se guarda nada. Escrito por Claude. */
#ifndef SALA_H
#define SALA_H

#include "types.h"

void Sala_Iniciar(const char *base);
/* Antes de Sala_Correr. En línea la sala tiene un código al azar en vez de un número: en un servidor público entra cualquiera. */
void Sala_PonerOnline(s32 online);
/* La sala, dentro de Versus Menu (versus.h). 1: los dos están listos; 0: se ha vuelto atrás. */
s32 Sala_Correr(void);
/* Con un 1, y ya cerrada la pantalla: desde el cuadro que viene los dos menús van a la vez. */
void Sala_Empezar(void);
/* El escenario de esta pelea si ya se eligió antes de entrar, o -1: se elige después de los personajes. */
s32 Sala_Mapa(void);
/* Las dos consolas van a la vez. */
s32 Sala_Activa(void);
/* Un cuadro: `mio`, los botones de aquí; par, los de los dos. Espera a los del otro. 0 si se ha perdido. */
s32 Sala_Cuadro(u32 mio, u32 par[2]);
/* Antes de abrir la pelea: que al otro le haya llegado todo, y lo que leerán la pelea y la vuelta. */
void Sala_Lanzar(void);
/* Al arrancar, tras Retorno_Cargar: si se viene de una pelea de dos, se vuelve a buscar al otro. */
void Sala_Volver(void);
/* Se deja: la partida de aquí vuelve a su sitio. */
void Sala_Acabar(void);
/* El luchador de esta consola (0 o 1), y los botones de la pelea de la partida de aquí, para el traspaso. */
s32 Sala_Yo(void);
const void *Sala_Botones(void);
/* Tras perder al otro, lo que se pulsa solo en los dos mandos para volver al menú de los duelos (DuelMenu_Init); 0 si no hace falta. */
u32 Sala_Salir(void);

#endif
