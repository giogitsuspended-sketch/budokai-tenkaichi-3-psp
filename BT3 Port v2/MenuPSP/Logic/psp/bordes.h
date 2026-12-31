/* Los dibujos que en la PS2 acababan justo en el borde de la pantalla, y que en la PSP, con pantalla a los lados, se verían cortados. */
#ifndef BORDES_H
#define BORDES_H

#include "dib.h"

/* Lo que se sale de la regla en la pantalla que está puesta (Anclajes_Modo) */
typedef enum {
    BORDES_NADA,                /* título, menú principal y opciones: sus tablas lo colocan todo */
    BORDES_NORMAL,
    BORDES_HISTORIA,            /* sus dibujos sueltos de toda la altura son árboles y rocas: van con el fondo */
    BORDES_SAGA,                /* dentro de una saga, y su final: lo suelto que dibuja ModeBg_Draw es paisaje (gBordesPaisaje) */
    BORDES_DUELO,               /* sus rocas y su hierba, sueltas y de lado a lado: van con el fondo */
    BORDES_COMPLETOS,           /* sus marcos están enteros: solo se alarga la ventana de avisos */
    BORDES_ENCICLOPEDIA,        /* lo mismo con la caja de texto de abajo */
    BORDES_CATALOGO             /* su panel sigue por fuera de la pantalla, vacío: se corta en el borde y se alarga desde ahí */
} BordesCaso;
extern BordesCaso gBordesCaso;
extern s32 gBordesPaisaje;      /* 1 mientras se dibuja el paisaje de una saga */
extern s32 gBordesApagado;      /* para las pruebas: todo tal cual */

/* La foto de la consola (la entrada que era el mando, en las opciones), o NULL. Se dibuja más grande que el mando: a un téxel por píxel de la
 * PSP, lo más nítido que puede verse. Scripts/consola_psp.py cuenta con ello. */
extern const struct TexEntry *gBordesConsola;

/* Lo mismo que Dib_Textura; si es uno de esos, desvanecido hacia el borde. Y los retratos de la elección de escenario, con su máscara
 * suave (mc_face_mask_*): a media luz y desvanecidos hacia el centro. Las demás máscaras son ventanas, y las hace dib.h. */
void Bordes_Textura(const struct TexEntry *pix, const struct TexEntry *clut, const DibVert v[4], const s32 rgba[4], u32 flags);

#endif
