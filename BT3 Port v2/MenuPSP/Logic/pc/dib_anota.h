/* Versión de dib.h que solo anota lo que se dibuja en cada cuadro, para las pruebas. */
#ifndef DIB_ANOTA_H
#define DIB_ANOTA_H

#include "recoloca.h"

typedef enum { ANOTA_TEXTURA, ANOTA_PLANO, ANOTA_LETRA, ANOTA_VELO } AnotaTipo;

typedef struct Anota {
    AnotaTipo tipo;
    const struct TexEntry *pix, *clut;     /* ANOTA_TEXTURA */
    const struct FontTex *fuente;          /* ANOTA_LETRA */
    s32 subpaleta;
    DibVert v[4];                   /* sin u, v en ANOTA_PLANO; vacío en ANOTA_VELO */
    s32 rgba[4];
    u32 flags;
    s32 recorte[4];                 /* el que valía: x0, y0, x1, y1 */
    const char *clip;               /* Rec_Clip al dibujar; el nombre vale mientras dure el cuadro */
    Anclaje anclaje;                /* el de Rec_Actual al dibujar; las coordenadas y el recorte van sin convertir */
    s32 reposo;             /* de Rec_Reposo */
} Anota;

/* Lo dibujado desde Dib_EmpezarCuadro. Sigue aquí hasta el siguiente cuadro. */
extern Anota gAnota[];
extern s32 gAnotaN;
extern s32 gAnotaCuadros;           /* cuadros terminados, contando este dentro del aviso */

/* 1 desde Dib_TerminarCuadro hasta Dib_Esperar: en la PSP el GE estaría leyendo aún las texturas de ese cuadro */
extern s32 gAnotaEnviado;

/* La define la prueba: se llama desde Dib_TerminarCuadro. Los bucles del original no tienen salida, así que es aquí
 * donde la prueba comprueba y acaba. */
void Anota_CuadroTerminado(void);

#endif
