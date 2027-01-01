/* Las letras del conversor, dibujadas con las de Windows: así salen todos los idiomas. Todo desde el hilo de la ventana. Escrito por Claude. */
#ifndef ROTULOS_H
#define ROTULOS_H
#include <wchar.h>
#include "escena.h"

#define ROTULOS_E 3              /* píxeles por punto de los 480 x 272 */

void Rotulo_Iniciar(const wchar_t *app);
void Rotulo_Olvidar(void);      /* al cambiar de idioma */
/* Como el texto de un botón del juego: 512 x 32 a ROTULOS_E, malva o, encendida, dorado. clave: 0..31, una por texto. */
const Imagen *Rotulo_Etiqueta(s32 clave, const wchar_t *texto, s32 encendida);
/* Un botón redondeado de w x h con su texto en medio. clave: 0..15 */
const Imagen *Rotulo_Boton(s32 clave, const wchar_t *texto, s32 w, s32 h, s32 encendido);
/* El texto de la ventana de abajo, en w x h: se parte solo y se encoge hasta que cabe. Cambia cuando cambia el texto. */
const Imagen *Rotulo_Mensaje(const wchar_t *texto, s32 w, s32 h);
/* La página: fondo, título, pasos numerados y una línea al pie. */
const Imagen *Rotulo_Pagina(const wchar_t *titulo, const wchar_t *const *pasos, s32 n, const wchar_t *pie, s32 w, s32 h, s32 alto_util);
#endif
