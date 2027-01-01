/* Los idiomas del conversor. Los textos en inglés del código son la clave: `T("Convert")` da su traducción, de app/Conversor/idiomas/<código>.txt, o el
 * mismo inglés si no está. convertir.py lee los mismos archivos. Escrito por Claude para mofazz. */
#ifndef LENGUA_H
#define LENGUA_H
#include <wchar.h>
#include "types.h"

enum { ID_EN, ID_ES, ID_PT, ID_JA, ID_DE, ID_FR, ID_RU, ID_HI, IDIOMAS };

/* carpeta: la de los archivos; codigo: «es», o vacío para el de Windows */
void Lengua_Iniciar(const wchar_t *carpeta, const wchar_t *codigo);
void Lengua_Poner(s32 cual);
s32 Lengua_Cual(void);
const wchar_t *Lengua_Codigo(s32 cual);
const wchar_t *Lengua_Nombre(s32 cual);     /* en su propio idioma */
const char *T(const char *ingles);          /* UTF-8 */
const wchar_t *TW(const char *ingles);      /* lo mismo para Windows; vale siempre */
#endif
