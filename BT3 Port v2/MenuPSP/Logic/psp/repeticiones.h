/* Las repeticiones: los siete archivos que ve el menú (ReplayMenu_*, McFlow_UpdateReplay*) y el que se pasan los dos programas.
 *
 * El combate deja lo grabado en repeticion.bin, junto al traspaso, y lo lee de ahí para verlo. Es el BtlReplayData del juego por fuera
 * (0x1A5F0 bytes); dentro lleva lo suyo (RemakePSPAlpha/Logic/src/combate/repeticion.rs), que aquí no se mira. Las guardadas van en
 * repeticiones/, cada una con el nombre que tenía su carpeta en la tarjeta y la misma disposición (McFlowReplayFile).
 * Escrito por Claude. */
#ifndef REPETICIONES_H
#define REPETICIONES_H

#include "types.h"

/* base: la carpeta del EBOOT, con la barra final. */
void Repeticiones_Iniciar(const char *base);

s32 Repeticiones_Existe(const char *nombre);
/* Los primeros `tam` bytes. 0, o -1 si no está o está cortada. */
s32 Repeticiones_Leer(const char *nombre, void *datos, s32 tam);
/* Encima de la que hubiera, que no se pierde si algo falla. 0 o -1. */
s32 Repeticiones_Escribir(const char *nombre, const void *datos, s32 tam);

/* La vuelta: lo que ha grabado el combate, a gBattleReplay con la pelea de `configuracion` (BattleSetup). */
s32 Repeticiones_DelCombate(const void *configuracion);
/* La ida: si se ha cargado una para verla, la deja para el combate. Devuelve su tamaño, 0 si no hay o -1 si no se puede. */
s32 Repeticiones_AlCombate(void);

#endif
