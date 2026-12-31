/* La barra de «Debug Info» de los ajustes: `FPS 60 (14.2 ms)  RAM 22.5/24.0 MB  HEAP 3.4/7.9 MB`, abajo a la izquierda y encima de todo. La
 * misma que en la pelea (Logic/src/interfaz/barra_depuracion.rs). No es del juego. */
#ifndef DEPURA_H
#define DEPURA_H

/* Lo que enseñará HEAP, en KB. */
void Depura_Heap(int usado, int total);
/* Con la lista del GE abierta, lo último del cuadro. us: lo que tardó el anterior (lo mayor de CPU y GE). Una vez por cuadro. */
void Depura_Dibujar(int us);

/* Unas letras pequeñas abajo a la derecha (programa.h); en el mismo sitio del cuadro. */
void Depura_Aviso(const char *t);

#endif
