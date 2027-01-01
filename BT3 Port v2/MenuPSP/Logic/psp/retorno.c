#include <stdio.h>
#include <string.h>

#include "../comun/traspaso.h"
#include "ajustes.h"
#include "autoguardado.h"
#include "memoria64.h"
#include "retorno.h"
#include "battle/battle_setup.h"
#include "battle/view_a.h"
#include "programa.h"
#include "repeticiones.h"
#include "sala.h"
#include "sys/rand.h"
#include "sys/save.h"

extern ViewProgress *gProgress;
extern u32 gRandState[RAND_N];
extern s32 gRandIndex;
void SndOpt_Apply(void);        /* battle/view_b_c.c; su cabecera declara otro gProgress */

/* ---- Lo que queda del combate en el menú ----
 *
 * Los menús leen los dos bloques de gBattleWork (battle/battle_setup.c) con estas funciones (battle_load.c). Los dos primeros campos
 * de BattleEvents (script y unk4) identifican el guion que tenía cargado el otro programa: en este no valen para nada, y se dejan a
 * cero. */
#define PARTIDA_PROPIA 0x80000000u       /* en `reservado`: Autoguardado_Propia; el combate lo devuelve como llegó */
#define sResultado (*Battle_GetResult())
#define sSucesos (*Battle_GetEventWork())

s32 BattleResult_GetFlags(void)
{
    return Battle_GetResult()->winner;
}

s32 BattleResult_GetReason(void)
{
    return Battle_GetResult()->reason;
}

u64 BattleResult_GetEventSummary(void)
{
    return Battle_GetResult()->eventSummary;
}

BattleResult *BattleResult_GetPtr(void)
{
    return Battle_GetResult();
}

/* ---- El traspaso ---- */

static Traspaso t;
static u32 sVuelta;             /* la última; sigue de un arranque a otro con el propio traspaso */

_Static_assert(sizeof(ViewProgress) == sizeof ((Traspaso *)0)->progreso, "gProgress");
_Static_assert(sizeof(SaveData) == sizeof ((Traspaso *)0)->partida, "SaveData");
_Static_assert(RAND_N * 4 == sizeof ((Traspaso *)0)->azar, "azar");
_Static_assert(sizeof(BattleResult) == sizeof ((Traspaso *)0)->resultado, "BattleResult");
_Static_assert(sizeof(BattleSetup) == sizeof ((Traspaso *)0)->configuracion, "BattleSetup");
_Static_assert(sizeof(BattleEvents) == sizeof ((Traspaso *)0)->eventos, "BattleEvents");

/* Lo que no sirve pasa a llamarse traspaso.malo, en lugar del que hubiera: queda para mirarlo y no se anota en cada arranque. */
static void apartar(const char *ruta)
{
    char malo[300];
    const char *punto = strrchr(ruta, '.');

    snprintf(malo, sizeof malo, "%.*s.malo", punto != NULL ? (int)(punto - ruta) : (int)strlen(ruta), ruta);
    remove(malo);               /* en la PSP rename no sustituye un archivo que ya existe */
    if (rename(ruta, malo) != 0)
        Registro("no se pudo apartar el traspaso");
}

#define MAPAS_LIGEROS (1u << 21)       /* Ajustes_Bits */

s32 Retorno_Cargar(const char *ruta)
{
    static ViewProgress p;
    s32 r = Traspaso_Leer(ruta, &t);

    if (r == TR_NO_EXISTE)
        return 0;
    if (r != TR_OK) {
        Registro("traspaso no valido (%d): se empieza por el titulo", (int)r);
        apartar(ruta);
        return 0;
    }
    if (t.sentido != TR_A_MENU) {
        Registro("traspaso de sentido %u: se empieza por el titulo", (unsigned)t.sentido);
        apartar(ruta);
        return 0;
    }
    /* La suma está bien, pero puede haberlo escrito otro programa (el de la fase 0 lleva datos de relleno): con otro índice
     * Rand_Next leería fuera de su tabla, y con otro archivo base se pedirían archivos que no hay. */
    memcpy(&p, t.progreso, sizeof p);
    if (t.azar_indice < 0 || t.azar_indice > RAND_N + 1 || p.unk4 != gProgress->unk4) {
        Registro("traspaso con datos de otro programa: se empieza por el titulo");
        apartar(ruta);
        return 0;
    }

    /* antes de usarlo: si algo fallara después, el siguiente arranque empezaría de cero. Y si no se deja borrar no se usa: se
     * aplicaría la misma vuelta en cada arranque */
    if (remove(ruta) != 0) {
        Registro("no se pudo borrar el traspaso: se empieza por el titulo");
        return 0;
    }

    /* los tres búferes de la pantalla de carga son los de este programa: los acaba de reservar Progress_Init */
    p.loadPack = gProgress->loadPack;
    p.loadRes = gProgress->loadRes;
    p.loadSprites = gProgress->loadSprites;
    p.flags &= ~PROGRESS_FLAG_40;       /* es una vuelta: ni comprobar la tarjeta ni logotipos (FirstRun_Main), y vale esta partida */
    *gProgress = p;
    memcpy(gSaveData, t.partida, sizeof t.partida);
    SndOpt_Apply();         /* como el original tras cargar una partida (sys/mcflow_a.c) */
    memcpy(gRandState, t.azar, sizeof t.azar);
    gRandIndex = t.azar_indice;
    memcpy(&sResultado, t.resultado, sizeof sResultado);
    memcpy(&sSucesos, t.eventos, sizeof sSucesos);
    sSucesos.script = sSucesos.unk4 = 0;
    sVuelta = t.vuelta;
    /* «Save Replay Data»: el motivo 0x1000 abre la pantalla de guardarla (Progress_Main); sin nada que guardar, la elección de
     * personaje, que es adonde vuelve ella */
    if ((sResultado.reason & 0x1000) && (t.repeticion_tam != TR_REP_TAM || Repeticiones_DelCombate(t.configuracion) != 0))
        sResultado.reason = 0x10;
    if (t.repeticion_tam == TR_REP_NO_VALE) {
        Registro("repeticion: es de otra version del combate");
        Programa_Aviso("Replay from another version", 240);
    }
    Autoguardado_Volver((t.reservado & PARTIDA_PROPIA) != 0);
    Registro("vuelta %u del combate: modo %d, resultado %d, motivo 0x%X", (unsigned)t.vuelta, (int)p.mode,
             (int)sResultado.winner, (unsigned)sResultado.reason);
    return 1;
}

s32 Retorno_Enviar(const char *ruta)
{
    s32 repeticion = Repeticiones_AlCombate();

    if (repeticion < 0)
        return 0;
    memset(&t, 0, sizeof t);
    t.sentido = TR_A_COMBATE;
    t.vuelta = ++sVuelta;
    memcpy(t.configuracion, Battle_GetSetup(), sizeof t.configuracion);
    if (Battle_GetMode() == BTL_MODE_POOL)
        memcpy(t.cola, Battle_GetWork5A8(), sizeof t.cola);
    memcpy(t.progreso, gProgress, sizeof t.progreso);
    memcpy(t.partida, gSaveData, sizeof t.partida);
    if (Sala_Activa())      /* la partida es la del anfitrión; el reparto de los botones, el de cada uno */
        memcpy(t.partida + offsetof(SaveData, key), Sala_Botones(), sizeof ((SaveData *)0)->key);
    memcpy(t.azar, gRandState, sizeof t.azar);
    t.azar_indice = gRandIndex;
    /* entre dos consolas, una PSP-1000 lleva los mapas ligeros aunque se pidan los normales: con el wifi no le sobra memoria, y son la misma pelea */
    t.reservado = Ajustes_Bits() | (Sala_Activa() && !Memoria64_Hay() ? MAPAS_LIGEROS : 0) | (Autoguardado_Propia() ? PARTIDA_PROPIA : 0);
    t.repeticion_tam = repeticion;
    Traspaso_LimpiarPunteros(&t);
    return Traspaso_Escribir(ruta, &t) == TR_OK;
}
