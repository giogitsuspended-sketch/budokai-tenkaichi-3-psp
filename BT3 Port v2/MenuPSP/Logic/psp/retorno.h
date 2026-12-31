/* La ida al combate y la vuelta: el archivo de traspaso que se dejan los dos programas. */
#ifndef RETORNO_H
#define RETORNO_H

#include "types.h"

/* Si en ruta hay un traspaso válido hacia el menú, borra el archivo, repone gProgress, la partida y el azar, y deja el
 * resultado y los sucesos del combate donde los leen las funciones del original. Se llama después de Juego_Iniciar y antes
 * de Progress_Main, que es quien elige la pantalla.
 * Devuelve 1 si lo repuso. Si no hay archivo, no sirve (y entonces pasa a llamarse traspaso.malo) o no se deja borrar, 0 sin
 * tocar nada más: se empieza por el título. */
s32 Retorno_Cargar(const char *ruta);

/* La ida: escribe en ruta la pelea preparada y la sesión entera, para que el combate las devuelva con el resultado. La cola de rivales
 * no se rellena: solo la usan modos que el combate aún no hace. Devuelve 0 si no se pudo escribir. */
s32 Retorno_Enviar(const char *ruta);

#endif
