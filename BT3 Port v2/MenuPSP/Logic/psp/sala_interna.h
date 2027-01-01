/* Lo que la sala (sala.c) y las pantallas de Online (linea.c) tienen en común. Escrito por Claude. */
#ifndef SALA_INTERNA_H
#define SALA_INTERNA_H

#include "types.h"

#define SALA_AL_AZAR 0x23               /* el escenario «Random» del juego */
#define SALA_SIN_MAPA (-1)              /* el escenario se elige después de los personajes, como siempre */
#define LARGO_CODIGO 6                  /* la letra del servidor y cinco más */

typedef struct {
    s32 clase, limite;                  /* Single, Team o DP, y los puntos (0 a 2) */
    s32 mapa, tiempo;                   /* SALA_SIN_MAPA o el número del escenario; y la regla del tiempo del juego, 0 a 5, o -1: la de su partida */
} SalaReglas;

/* Entra en el grupo: 0, anfitrión; 1, invitado. Las reglas solo cuentan en el anfitrión. */
void Sala_Entrar(s32 rol, const char *grupo, const SalaReglas *reglas);
/* Un cuadro dentro de la sala, con su dibujo: 0, sigue; 1, empieza; 2, se ha dejado. `solo`: listo en cuanto haya otro, sin preguntar. */
s32 Sala_Dentro(s32 solo);
/* Se deja el grupo, sin apagar el wifi. */
void Sala_Dejar(void);
s32 Sala_HayOtro(void);
/* Hay algo que impide jugar en esta sala: llena, de otra versión... */
s32 Sala_NoVale(void);
/* Cinco letras de un código, y si lo escrito es un código entero (lo pasa a mayúsculas). */
void Sala_Letras(char *c, u32 x, s32 n);
s32 Sala_CodigoVale(char *c);

/* El dibujo */
#define SALA_BLANCO 0x80F8F8F8u
#define SALA_GRIS 0x80C8B8A8u
#define SALA_AMARILLO 0x8060D8FFu
void Sala_Caja(f32 x0, f32 y0, f32 x1, f32 y1, s32 r, s32 g, s32 b, s32 a);
/* alinea: 0, izquierda; 1, centro; 2, derecha. Más ancho que `cabe`, se encoge. */
void Sala_Escribir(s32 x, s32 y, f32 escala, s32 alinea, u32 color, const char *texto, s32 cabe);

/* linea.c: las pantallas de Online, hasta que los dos están listos (1) o se vuelve atrás (0) */
s32 Linea_Correr(void);

#endif
