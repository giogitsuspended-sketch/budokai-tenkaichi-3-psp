#include "autoguardado.h"

#include <stddef.h>

#include "ajustes.h"
#include "guardado.h"
#include "sala.h"
#include "programa.h"
#include "sys/save.h"

#define ESPERA 60               /* cuadros desde que la pantalla empieza: que no coincida con su fundido */

s32 McCard_Checksum(void *buf, s32 size, s32 write);

static s32 sLeida, sPropia, sEnCurso;
static u32 sSuma;               /* de lo último que se sabe guardado; 0, no se sabe */

/* Sin las dos primeras palabras, que son la suma del juego. */
static u32 suma(void)
{
    const u32 *p = (const u32 *)gSaveData;
    u32 h = 0x811C9DC5, i;

    for (i = 2; i < PARTIDA_TAM / 4; i++)
        h = (h ^ p[i]) * 0x01000193;
    return h | 1;
}

void Autoguardado_Hecho(s32 escrita)
{
    sLeida = 1;
    if (escrita) {
        sPropia = 1;
        sSuma = suma();
    } else {
        sSuma = 0;              /* lo leído aún no está en su sitio */
    }
}

void Autoguardado_Nueva(void)
{
    sPropia = 0;
}

void Autoguardado_Continuar(void)
{
    sPropia = sLeida;
    sSuma = suma();
}

s32 Autoguardado_Propia(void)
{
    return sPropia;
}

void Autoguardado_Volver(s32 propia)
{
    sLeida = sPropia = propia;
    sSuma = 0;                  /* tras una pelea se guarda siempre */
}

s32 Autoguardado_Vale(void)
{
    return gAjustes.autoguardar && sPropia && !Sala_Activa();       /* jugando entre dos, la partida es la del anfitrión */
}

void Autoguardado_Avisar(const char *texto, s32 cuadros)
{
    if (texto == NULL || gAjustes.depura)
        Programa_Aviso(texto, cuadros);
}

void Autoguardado_Cuadro(u32 pantalla)
{
    static u32 vista = ~0u, cuadros;
    static s32 hecho;

    if (sEnCurso) {
        const s32 r = Guardado_Paso();

        if (r == GUA_EN_CURSO)
            return;
        sEnCurso = 0;
        if (r == GUA_BIEN) {
            Autoguardado_Avisar("Saved", 60);
        } else {
            sSuma = 0;          /* se intenta otra vez en la pantalla siguiente */
            Registro("autoguardado: no se pudo (%d)", (int)r);
            Programa_Aviso("Auto Save failed", 240);
        }
        return;
    }
    if (pantalla != vista) {
        vista = pantalla;
        cuadros = 0;
        hecho = 0;
    }
    if (hecho || ++cuadros < ESPERA || !Autoguardado_Vale() || Guardado_Ocupado())
        return;
    hecho = 1;
    if (suma() == sSuma)
        return;
    McCard_Checksum(gSaveData, PARTIDA_TAM, 1);
    if (Guardado_Pedir(GUA_ESCRIBIR, gSaveData, PARTIDA_TAM)) {
        sSuma = suma();
        sEnCurso = 1;
        Autoguardado_Avisar("Saving...", 600);
    }
}
