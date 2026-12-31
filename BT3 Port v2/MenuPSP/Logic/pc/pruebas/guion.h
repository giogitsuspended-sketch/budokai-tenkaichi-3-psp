/* Un guion de botones que se escribe seguido, aunque se ejecute un trozo en cada cuadro: Mando_LeerBotones llama al guion, y cada
 * ESPERA o PULSA devuelve lo pulsado en ese cuadro y sigue por ahí en el siguiente. Las variables que duren más de un cuadro
 * tienen que ser static.
 *
 *     static u32 guion(void)
 *     {
 *         GUION;
 *         ESPERA(gTitle != NULL);
 *         PULSA(PAD_START);
 *         assert(...);
 *         FIN_GUION;
 *     }
 */
#ifndef GUION_H
#define GUION_H

#include <stdio.h>
#include <stdlib.h>

#include "types.h"

#define GUION_LIMITE 3000       /* cuadros que se espera a que algo pase */

static void *sGuionPor;         /* la etiqueta por la que sigue (&&: extensión de gcc) */
static s32 sGuionEspera;

static inline void guion_esperando(const char *que, s32 linea)
{
    if (++sGuionEspera > GUION_LIMITE) {
        fprintf(stderr, "linea %d: nunca pasa %s\n", linea, que);
        exit(1);
    }
}

#define GUION                                               \
    if (sGuionPor != NULL)                                  \
        goto *sGuionPor
#define FIN_GUION exit(0)
#define ESPERA(condicion) ESPERA_(condicion, __COUNTER__)
#define ESPERA_(condicion, n) ESPERA__(condicion, n)
#define ESPERA__(condicion, n)                              \
    do {                                                    \
        sGuionEspera = 0;                                   \
        sGuionPor = &&por_##n;                              \
    por_##n:                                                \
        if (!(condicion)) {                                 \
            guion_esperando(#condicion, __LINE__);          \
            return 0;                                       \
        }                                                   \
    } while (0)
#define CUADROS(cuantos) ESPERA(sGuionEspera >= (cuantos))
/* Un cuadro pulsado y otro suelto, para que el siguiente PULSA se note; con `mantenido` antes, durante y después. */
#define PULSA(boton) PULSA_CON(0, boton)
#define PULSA_CON(mantenido, boton) PULSA_(mantenido, boton, __COUNTER__)
#define PULSA_(mantenido, boton, n) PULSA__(mantenido, boton, n)
#define PULSA__(mantenido, boton, n)                        \
    do {                                                    \
        sGuionPor = &&pulsado_##n;                          \
        return (mantenido) | (boton);                       \
    pulsado_##n:                                            \
        sGuionPor = &&suelto_##n;                           \
        return mantenido;                                   \
    suelto_##n:;                                            \
    } while (0)

#endif
