/* Recolocación: de la pantalla del original (512 x 448, vista en 4:3) a la de la PSP (480 x 272, 16:9).
 *
 * Cada clip de primer nivel de una pantalla tiene un anclaje, y todo lo que dibuja, hijos y textos incluidos, va con él.
 * El juego sigue dibujando en coordenadas del original: quien implementa dib.h convierte cada dibujo con Rec_Vertices y
 * su recorte con Rec_Caja, los dos con el Rec_Actual() de ese momento. */
#ifndef RECOLOCA_H
#define RECOLOCA_H

#include "dib.h"

#define REC_ANCHO 480
#define REC_ALTO 272

/* Centro, izquierda y derecha conservan las proporciones. Llenar ocupa todo el ancho y las conserva: se pierden 44
 * píxeles por arriba y otros tantos por abajo. Repetir ocupa todo el ancho sin cambiar la altura. */
typedef enum {
    ANC_CENTRO, ANC_IZQUIERDA, ANC_DERECHA, ANC_LLENAR, ANC_REPETIR,
    /* Como llenar, pero los 88 píxeles se pierden todos por abajo: los retratos, que tienen la cara arriba y los pies bajo las placas. */
    ANC_LLENAR_ARRIBA,
    /* Cada dibujo conserva las proporciones y su centro va al sitio que le toca en todo el ancho: lo del medio se queda en el
     * medio, y lo que estaba fuera de la pantalla sigue fuera. Para clips cuyas piezas tienen el mismo centro. */
    ANC_REPARTIR,
    /* Un marco de lado a lado: los extremos, con sus adornos, conservan las proporciones y se estira lo de en medio. Las letras y
     * lo que no llega de lado a lado van a la izquierda. */
    ANC_VENTANA,
    /* Ventanas de elección que entran y salen por los lados: al centro mientras están en la pantalla, y lo que el original aparca
     * fuera sigue fuera. Lo que ocupa casi todo el alto es un fondo y va de lado a lado. Las letras, siempre al centro: por separado, las
     * de los extremos de una línea se irían de su sitio. */
    ANC_MEDIO,
    /* Placas que entran por la derecha: a la izquierda, con sus proporciones. */
    ANC_PLACA,
    /* Lo mismo, y las bandas largas se estiran hasta donde llegaban por la derecha; sus dos puntas conservan las proporciones. Dentro
     * de un clip así, un hijo que esté en la tabla va con su fila: los textos miden lo mismo que la banda. */
    ANC_BANDA,
    ANC_ESTIRADO,       /* the PS2 picture pulled wide; only with gRec43 = 2 */
    ANC_CUANTOS,
    /* Solo en las tablas: los guías, que unas pantallas ponen a un lado y otras al otro. Con el primer dibujo del clip, Rec_Lado lo
     * convierte en izquierda o derecha. */
    ANC_LADO
} Anclaje;
typedef struct {
    const char *clip;
    Anclaje a;
    s32 reposo;         /* solo con ANC_MEDIO: dónde está el centro del clip cuando está quieto (x del original); 0 si da igual */
} AnclajeClip;

/* ---- Qué anclaje vale ---- */

/* Con 1, todo va al centro: la imagen de la PS2 entera, en 4:3. Lo que se salga lo tapan las franjas de Dib_TerminarCuadro.
 * With 2, the same picture pulled wide to fill the screen. */
extern s32 gRec43;
#define REC_FRANJA ((REC_ANCHO - 512.0f * 17.0f / 24.0f) * 0.5f)      /* 58,67: lo que mide cada franja */

void Rec_Pantalla(const AnclajeClip *tabla, s32 n);   /* NULL, 0: todo al centro. La tabla no se copia */
#define REC_GUIAS "(guias)"     /* nombre, en la tabla, de los clips mc_guide* que no están en ella */
#define REC_RESTO "(resto)"     /* nombre, en la tabla, de los clips que no están en ella; si falta, al centro */
#define REC_SUELTO "(suelto)"   /* nombre, en la tabla, de los dibujos que están en la película sin clip */
void Rec_EntrarClip(const char *nombre);              /* solo decide el primer nivel; los hijos heredan */
void Rec_SalirClip(void);
/* Con 1, ANC_MEDIO va como en las pantallas portadas después de las opciones: lo que asoma por la pantalla del original se corre siempre
 * entero, para que lo pegado a un borde no se separe de lo de al lado, y ningún dibujo se estira por ser alto. */
void Rec_Amplio(s32 si);
/* Lo que ANC_MEDIO corre a la derecha un dibujo, contado desde ANC_IZQUIERDA y en unidades del original. */
f32 Rec_CorreMedio(const DibVert v[4]);
void Rec_Lado(const f32 pt[4][2]);                    /* antes de cada dibujo de un clip */
/* El reposo del clip de primer nivel. Las piezas de una ventana lo necesitan para moverse juntas: cada una se corre según lo lejos que
 * está de su sitio. Rec_PonerReposo es para quien repite un dibujo ya anotado. */
s32 Rec_Reposo(void);
void Rec_PonerReposo(s32 x);
/* El anclaje de los fondos (Sprite_DrawPicture): ANC_LLENAR, si la pantalla no dice otra cosa. */
void Rec_PonerFondo(Anclaje a);
Anclaje Rec_Fondo(void);
const char *Rec_Clip(void);                           /* el de primer nivel que se está dibujando, o NULL */
Anclaje Rec_Actual(void);                             /* el fijado; si no, el del clip; fuera de los clips, centro */
void Rec_Fijar(Anclaje a);                            /* fondos y texto en cola. Se pueden anidar */
void Rec_Quitar(void);
/* 1 si no queda ningún clip sin salir ni anclaje sin quitar, ni se salió o se quitó de más. Salir o quitar de más no
 * cambia el anclaje, pero esto sigue dando 0 hasta Rec_Reiniciar. */
s32 Rec_Equilibrado(void);
void Rec_Reiniciar(void);                             /* cierra todo lo abierto; la tabla se queda */

/* ---- Conversión ---- */

void Rec_Punto(Anclaje a, f32 x, f32 y, f32 *px, f32 *py);
/* 1 si con este anclaje las letras se colocan solo con Rec_Punto, sin mirar cada una. */
s32 Rec_Simple(Anclaje a);
/* Con ANC_REPETIR y FLASH_QUAD_REPEAT en flags, además ensancha u alrededor de su centro para no estirar la trama.
 * Para las letras y los planos, flags 0. ent y sal pueden ser el mismo. */
void Rec_Vertices(Anclaje a, u32 flags, const DibVert ent[4], DibVert sal[4]);
/* Lo mismo para un dibujo con textura, que con ANC_VENTANA sale en varias piezas. Devuelve cuántas; cada una, con su u. */
#define REC_PIEZAS 3
s32 Rec_Piezas(Anclaje a, u32 flags, const DibVert ent[4], DibVert sal[REC_PIEZAS][4]);
/* Recorte, con x1 e y1 fuera: redondea hacia afuera y no se sale de 480 x 272. El de toda la pantalla original sigue
 * siendo toda la pantalla con cualquier anclaje, y uno vacío sigue vacío. */
void Rec_Caja(Anclaje a, s32 x0, s32 y0, s32 x1, s32 y1, s32 *px0, s32 *py0, s32 *px1, s32 *py1);

#endif
