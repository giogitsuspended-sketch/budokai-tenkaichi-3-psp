/* «Text» en los ajustes: el idioma de los textos. El del disco es el inglés; los demás son una carpeta, data/idiomas/<es>/, con los archivos que
 * cambian (los letreros, como en un mod: mods.h) y texto.bin, con los textos de los menús. Los hace Scripts/idiomas_textos.py. Escrito por Claude. */
#ifndef IDIOMA_H
#define IDIOMA_H

#include "types.h"

enum { IDIOMAS = 8 };

void Idioma_Iniciar(const char *base);          /* la carpeta del EBOOT: mira cuáles están */
s32 Idioma_Hay(s32 idioma);
const char *Idioma_Nombre(s32 idioma);          /* en su propio idioma, en bytes (Idioma_Letra) */
void Idioma_Poner(s32 idioma);                  /* si no está, el inglés */
s32 Idioma_Actual(void);
/* El texto `str` (FONT_CMD_STR16 o STR8, en *clase) en el idioma puesto, o él mismo si no está traducido. */
void *Idioma_Texto(void *str, s32 *clase);
/* Lo mismo para un formato de snprintf, en bytes que lee Idioma_Letra. Si la traducción no lleva los mismos huecos (%s, %d), el inglés. Vale hasta la octava llamada. */
const char *Idioma_Formato(const char *ingles);
/* Pone sobre el archivo `nombre` del menú, ya leído, los letreros del idioma (Scripts/dibujos_idioma.py). 1 si ha cambiado algo. */
s32 Idioma_Dibujos(const char *nombre, u8 *datos, u32 tam);
/* La letra de un byte de un texto de 8 bits: Latin-1, o las que diga fuente.bin (ruso, japonés, hindi). */
u16 Idioma_Letra(u8 c);
/* Los huecos de fuentes del juego (gFontSlots, al acabar Font_InitEx), o NULL cuando ya no están: en el tercero van las letras del idioma puesto (fuente.bin,
 * Scripts/letras_idioma.py), también las del que se ponga después. */
struct FontSlot;
void Idioma_Fuente(struct FontSlot *huecos);

#endif
