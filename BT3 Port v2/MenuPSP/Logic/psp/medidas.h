/* Lo que tardan los cuadros de cada pantalla. Se acumula en memoria y se escribe en el registro al dejar la pantalla y al salir:
 * escribir con la imagen en movimiento costaría cuadros. */
#ifndef MEDIDAS_H
#define MEDIDAS_H

#include "types.h"

#define MEDIDAS_TOPE 16600          /* µs: a partir de ahí no se llega a 60 cuadros por segundo */

/* Lo peor de una pantalla puede ser cosa de la tarjeta (al empezar una voz) o de los fundidos: se cuentan aparte. */
enum { MEDIDA_NORMAL, MEDIDA_TARJETA, MEDIDA_FUNDIDO, MEDIDA_CLASES };

typedef struct {
    u32 us;
    u8 tarjeta, fundido;            /* ha coincidido con una lectura; lleva un velo */
} MedidaTiempo;

typedef struct {
    MedidaTiempo cpu, ge;
    s32 cpu_vale, ge_vale;          /* 0: no contar (el cuadro ha escrito en el registro, o lleva dentro una carga) */
    u32 dibujos, perdidos, envio;
} MedidaCuadro;

/* Pone todo a cero. carga: µs desde que se dejó la anterior hasta el primer cuadro. heap y libre: KB. */
void Medidas_Pantalla(const char *nombre, u32 carga, u32 heap, u32 libre);
void Medidas_Cuadro(const MedidaCuadro *m);
void Medidas_Anotar(void);          /* nada si la pantalla no ha tenido cuadros */

/* ---- Comparar maneras de dibujar (medir.txt) ---- */

/* Una sola vez por ejecución: COMPARAR_RONDAS vueltas a todas, y solo con el menú quieto, para que todas dibujen lo mismo. Si se
 * mueve el cursor o se sale del menú se espera, y luego se sigue por donde iba. */
#define COMPARAR_RONDAS 2
#define COMPARAR_CUADROS 300        /* seguidos con cada una */
#define COMPARAR_SALTAR 6           /* los primeros de cada tanda no cuentan: aún se copian texturas */
#define COMPARAR_QUIETO 600         /* cuadros sin tocar nada, también al entrar: el saludo del guía y su cambio de texto */

typedef struct {
    const char *nombre;
    u32 tecnicas;
} ManeraDibujo;

/* Un cuadro más, medido con las que se devolvieron en la llamada anterior. quieto: cuántos seguidos sin tocar nada. Devuelve con
 * cuáles dibujar el siguiente: las de la última manera, que es la normal, mientras se espera y al acabar. */
u32 Comparar_Cuadro(const ManeraDibujo *maneras, s32 n, s32 quieto, const MedidaCuadro *m);
s32 Comparar_Acabado(void);
/* Una línea por manera, una sola vez: al acabar o, si no llegó, al salir del programa, y entonces lo dice. */
void Comparar_Anotar(const ManeraDibujo *maneras, s32 n);

#endif
