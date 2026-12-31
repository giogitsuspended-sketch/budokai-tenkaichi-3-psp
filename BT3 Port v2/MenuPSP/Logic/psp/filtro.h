/* Filtros de pantalla de los ajustes de la PSP: 1, CRT; 2, PS2. No son del juego. Los mismos que en la pelea (Logic/src/graficos/filtro.rs). */
#ifndef FILTRO_H
#define FILTRO_H

/* Lo último del cuadro, con la lista del GE abierta. cuadro: el búfer en el que se dibuja, de 512 de ancho y 8888. Deja el estado del GE
 * cambiado: el cuadro siguiente lo pone entero. */
void Filtro_Dibujar(int cual, const void *cuadro);

#endif
