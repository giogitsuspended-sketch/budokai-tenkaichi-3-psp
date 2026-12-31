/* Decide si la pelea que han preparado los menús la puede hacer el combate. Docs/TRASPASO.md cuenta lo que se pasan los dos. */
#include "combate.h"

#include <stdio.h>
#include <string.h>

#include "battle/battle_setup.h"
#include "sala.h"

#define PROGRAMA "COMBATE.PBP"
#define REGISTRO_LISTA 48               /* lo que ocupa cada elemento de roster.bin y escenarios.bin, detrás de 16 de cabecera */

/* La segunda es la del propio proyecto del combate: si ya está instalado, COMBATE.PBP se pone ahí y usa sus mismos datos. */
static const char *const CARPETAS[] = { "BT3COMBATE", "BudokaiTenkaichi 3 Dev" };

static u8 sLista[16 + REGISTRO_LISTA * 448];    /* lo más que admite el combate: 192 personajes y 256 formas */

static u32 u32_en(const u8 *p)
{
    return p[0] | p[1] << 8 | p[2] << 16 | (u32)p[3] << 24;
}

static s32 leer_lista(const char *carpeta, const char *archivo, const char *magia)
{
    char ruta[300];
    FILE *f;
    s32 n;

    /* por carpetas (rutas.h) o, como antes, todo en assets */
    snprintf(ruta, sizeof ruta, "%sdata/%s/%s", carpeta, archivo[0] == 'e' ? "stages" : "common", archivo);
    f = fopen(ruta, "rb");
    if (f == NULL) {
        snprintf(ruta, sizeof ruta, "%sassets/%s", carpeta, archivo);
        f = fopen(ruta, "rb");
    }
    if (f == NULL)
        return 0;
    n = fread(sLista, 1, sizeof sLista, f);
    fclose(f);
    return n >= 16 && memcmp(sLista, magia, 4) == 0 && u32_en(sLista + 4) == 1 ? n : 0;
}

/* roster.bin: los personajes y, detrás, sus formas; de cada forma, el número del personaje en el juego. */
static s32 hay_personaje(s32 tam, s32 chara)
{
    s32 personajes = u32_en(sLista + 8), formas = u32_en(sLista + 12), i;

    if (personajes < 0 || personajes > 192 || formas < 0 || formas > 256 || tam != 16 + REGISTRO_LISTA * (personajes + formas))
        return 0;
    for (i = 0; i < formas; i++) {
        const u8 *f = sLista + 16 + REGISTRO_LISTA * (personajes + i);

        if ((f[0] | f[1] << 8) == chara)
            return 1;
    }
    return 0;
}

static s32 hay_escenario(s32 tam, s32 escenario)
{
    s32 n = u32_en(sLista + 8), i;

    if (n < 0 || n > 40 || tam != 16 + REGISTRO_LISTA * n)
        return 0;
    for (i = 0; i < n; i++)
        if (sLista[16 + REGISTRO_LISTA * i] == escenario)
            return 1;
    return 0;
}

/* El duelo; las misiones, Sim Dragon y la clasificación de Disc Fusion (2); Survival y los circuitos (3), con los rivales en cola; los
 * torneos (4); las lecciones (5), el entrenamiento (6) y la demostración del título. */
static s32 lo_hace(s32 modo)
{
    return modo == BTL_MODE_VERSUS || modo == BTL_MODE_2 || modo == BTL_MODE_POOL || modo == BTL_MODE_4 || modo == BTL_MODE_5 || modo == BTL_MODE_TRAINING ||
        modo == BTL_MODE_DEMO;
}

/* Duelo por equipos y DP: de 1 a 5, y el que empieza es uno de ellos. */
static s32 cuantos_bien(const BattleSide *lado)
{
    return lado->memberCount >= 1 && lado->memberCount <= BTL_MEMBER_MAX && lado->lead >= 0 && lado->lead < lado->memberCount;
}

static s32 estan_todos(s32 tam, const BattleSide *lado)
{
    s32 i;

    for (i = 0; i < lado->memberCount; i++)
        if (!hay_personaje(tam, lado->members[i].chara))
            return 0;
    return 1;
}

/* Los del modo 3, detrás de la configuración (BattleMemberPool). */
static s32 esta_la_cola(s32 tam)
{
    const BattleMemberPool *cola = Battle_GetWork5A8();
    s32 i;

    if (cola->count < 1 || cola->count > BTL_POOL_MAX)
        return 0;
    for (i = 0; i < cola->count; i++)
        if (!hay_personaje(tam, cola->members[i].chara))
            return 0;
    return 1;
}

const char *Combate_Buscar(const char *base, char *eboot, s32 tam)
{
    const BattleSetup *s = Battle_GetSetup();
    char padre[200], carpeta[260];
    char *barra;
    FILE *f = NULL;
    u32 i;
    s32 n, historia;

    /* la historia: los luchadores y el escenario los pone el guion, así que solo hace falta que esté exportado */
    historia = s->script > 0;       /* rule.mode aun vale 0: tambien lo pone el guion */
    if (historia)
        ;
    else if (!lo_hace(s->rule.mode))
        return "el combate no hace este modo";
    else if (s->sides[1].control != BTL_CONTROL_CPU && !Sala_Activa())  /* el luchador 1, con el mando o con la consola */
        return "es de dos jugadores";
    else if (!cuantos_bien(&s->sides[0]) || !cuantos_bien(&s->sides[1]))
        return "un equipo no vale";

    /* de "ms0:/PSP/GAME/BT3MENU/" se quita la carpeta propia */
    if ((size_t)snprintf(padre, sizeof padre, "%s", base) >= sizeof padre || padre[0] == 0)
        return "no se sabe la carpeta";
    padre[strlen(padre) - 1] = 0;
    barra = strrchr(padre, '/');
    if (barra == NULL)
        return "no se sabe la carpeta";
    barra[1] = 0;
    /* primero la carpeta propia: el juego entero en una sola carpeta, con COMBATE.PBP al lado del EBOOT.PBP del menú */
    snprintf(carpeta, sizeof carpeta, "%s", base);
    if (snprintf(eboot, tam, "%s%s", carpeta, PROGRAMA) < tam)
        f = fopen(eboot, "rb");
    for (i = 0; i < sizeof CARPETAS / sizeof CARPETAS[0] && f == NULL; i++) {
        snprintf(carpeta, sizeof carpeta, "%s%s/", padre, CARPETAS[i]);
        if (snprintf(eboot, tam, "%s%s", carpeta, PROGRAMA) < tam)
            f = fopen(eboot, "rb");
    }
    if (f == NULL)
        return "el combate no esta instalado";
    fclose(f);

    if (historia) {
        char ruta[300];

        snprintf(ruta, sizeof ruta, "%sdata/common/historia_%d.bin", carpeta, (int)s->script - 1);
        f = fopen(ruta, "rb");
        if (f == NULL) {
            snprintf(ruta, sizeof ruta, "%sassets/historia_%d.bin", carpeta, (int)s->script - 1);
            f = fopen(ruta, "rb");
        }
        if (f == NULL)
            return "esta historia no esta portada";
        fclose(f);
        return NULL;
    }
    n = leer_lista(carpeta, "roster.bin", "BT3R");
    if (!estan_todos(n, &s->sides[0]) || !estan_todos(n, &s->sides[1]))
        return "el combate no tiene un personaje";
    if (s->rule.mode == BTL_MODE_POOL && !esta_la_cola(n))
        return "el combate no tiene un rival de la cola";
    n = leer_lista(carpeta, "escenarios.bin", "BT3E");
    if (!hay_escenario(n, s->rule.stage))
        return "el combate no tiene el escenario";
    return NULL;
}
