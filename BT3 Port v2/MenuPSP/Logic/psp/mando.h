/* De los botones de la PSP a los del mando 1 de la PS2. Sin llamadas a la consola: se prueba en el PC. */
#ifndef MANDO_H
#define MANDO_H

#include "types.h"

/* Los bits de SceCtrlData.Buttons. sistema.c comprueba que coinciden con los de pspctrl.h, que aquí no se puede incluir. */
#define MANDO_PSP_SELECT 0x000001
#define MANDO_PSP_START 0x000008
#define MANDO_PSP_ARRIBA 0x000010
#define MANDO_PSP_DERECHA 0x000020
#define MANDO_PSP_ABAJO 0x000040
#define MANDO_PSP_IZQUIERDA 0x000080
#define MANDO_PSP_L 0x000100
#define MANDO_PSP_R 0x000200
#define MANDO_PSP_TRIANGULO 0x001000
#define MANDO_PSP_CIRCULO 0x002000
#define MANDO_PSP_EQUIS 0x004000
#define MANDO_PSP_CUADRADO 0x008000

#define MANDO_CENTRO 128            /* del stick: de 0 a 255, con derecha y abajo hacia 255 */
#define MANDO_UMBRAL 64             /* desde aquí el stick vale como la cruceta */
#define MANDO_CUADROS_ARRANQUE 10   /* la primera lectura tras un salto de programa puede salir vacía */

/* Una lectura por cuadro. Devuelve los bits PAD_* de sys/pad.h. Un botón que ya estaba pulsado al arrancar no aparece hasta
 * que se suelta: venía de antes del salto de programa. */
u32 Mando_Procesar(u32 botones, s32 stick_x, s32 stick_y);

#endif
