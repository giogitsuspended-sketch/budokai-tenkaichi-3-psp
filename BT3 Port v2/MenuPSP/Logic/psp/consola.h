/* Arranque de la lógica del menú y lo que esta pide al hardware de la PS2. */
#ifndef CONSOLA_H
#define CONSOLA_H

/* Inicia los módulos del juego en el orden del original (Game_Main). datos: la carpeta de los archivos exportados.
 * Deja gProgress como un arranque en frío (mode 1, baseFile 0x1C1); después se llama a Progress_Main. */
void Juego_Iniciar(const char *datos);

#endif
