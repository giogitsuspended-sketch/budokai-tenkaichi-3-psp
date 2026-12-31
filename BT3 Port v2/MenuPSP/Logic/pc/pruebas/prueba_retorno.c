/* Pruebas de la vuelta de un combate, con traspasos hechos aquí y los datos exportados. Cada una va en su proceso: los
 * bucles del original no tienen salida, y así ninguna hereda el estado de otra.
 *
 * retorno.c se incluye aquí para que se le pueda negar el borrado del archivo. */
#undef NDEBUG
#include <assert.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

#include "../../comun/traspaso.h"
#include "battle/battle.h"
#include "battle/view_a.h"
#include "combate.h"
#include "consola.h"
#include "../dib_anota.h"
#include "programa.h"
#include "sonido.h"
#include "sys/adx.h"
#include "sys/pad.h"
#include "sys/rand.h"
#include "sys/save.h"

static s32 no_se_borra;

static int borrar(const char *nombre)
{
    return no_se_borra ? -1 : remove(nombre);
}

#define remove borrar
#include "../../psp/retorno.c"
#undef remove

extern struct MainMenu *gMainMenu;
extern struct Title *gTitle;
s32 Progress_Main(s32 arg);

static char ruta[64], malo[64];
static char registro[8192];
static Traspaso t;
static void (*tras_cuadro)(void);

void Registro(const char *formato, ...)
{
    size_t usado = strlen(registro);
    va_list args;

    va_start(args, formato);
    vsnprintf(registro + usado, sizeof registro - usado, formato, args);
    va_end(args);
}

void Error_Archivo(const char *nombre)
{
    fprintf(stderr, "Error_Archivo: %s\n", nombre);
    exit(1);
}

u32 Mando_LeerBotones(void)
{
    return 0;
}

void Anota_CuadroTerminado(void)
{
    assert(gAnotaCuadros < 100);
    tras_cuadro();
}

/* ---- Un traspaso como el que dejará el combate ---- */

static ViewProgress *progreso(void)
{
    return (ViewProgress *)t.progreso;
}

static void hacer_traspaso(void)
{
    BattleResult *r = (BattleResult *)t.resultado;
    BattleEvents *e = (BattleEvents *)t.eventos;
    ViewProgress *p = progreso();
    u32 i;

    memset(&t, 0, sizeof t);
    t.sentido = TR_A_MENU;
    t.vuelta = 7;
    for (i = 0; i < sizeof t.partida; i++)
        t.partida[i] = i * 13 + (i >> 8);
    for (i = 0; i < RAND_N; i++)
        t.azar[i] = i * 0x01000193u + 5;
    t.azar_indice = 300;

    p->unk4 = 0x1C1;
    p->loadPack = p->loadRes = p->loadSprites = (void *)0xDEADBEE0;
    p->flags = 8;               /* MPROG_SAVE_LOADED */
    p->mode = 13;
    memset(p->unk7C, 0x5A, sizeof p->unk7C);
    p->unk7D4[0x27] = 0xA5;

    r->winner = 8;
    r->reason = 8;
    r->eventSummary = 0x123456789ABCDEF0ull;
    e->script = 0x1234;
    e->unk4 = 0x5678;
    e->interrupt = 0x55;
}

static void escribir(void)
{
    assert(Traspaso_Escribir(ruta, &t) == TR_OK);
}

/* ---- Pruebas ---- */

static void repone_todo(void)
{
    void *pack = gProgress->loadPack, *res = gProgress->loadRes, *sprites = gProgress->loadSprites;

    escribir();
    assert(Retorno_Cargar(ruta) == 1);
    assert(access(ruta, F_OK) != 0);

    assert(gProgress->loadPack == pack && gProgress->loadRes == res && gProgress->loadSprites == sprites);
    progreso()->loadPack = pack;
    progreso()->loadRes = res;
    progreso()->loadSprites = sprites;
    assert(memcmp(gProgress, t.progreso, sizeof t.progreso) == 0);
    assert(memcmp(gSaveData, t.partida, sizeof t.partida) == 0);
    assert(memcmp(gRandState, t.azar, sizeof t.azar) == 0 && gRandIndex == 300);

    assert(BattleResult_GetFlags() == 8 && BattleResult_GetReason() == 8);
    assert(memcmp(Battle_GetResult(), t.resultado, sizeof t.resultado) == 0);
    /* los sucesos, menos los dos campos que identifican el guion del otro programa */
    ((BattleEvents *)t.eventos)->script = ((BattleEvents *)t.eventos)->unk4 = 0;
    assert(memcmp(Battle_GetEventWork(), t.eventos, sizeof t.eventos) == 0);

    /* la segunda vez ya no hay archivo */
    assert(Retorno_Cargar(ruta) == 0);
}

static ViewProgress antes_progreso;
static SaveData antes_partida;
static u32 antes_azar[RAND_N];
static s32 antes_indice;

/* No cambia nada. Con aparta, el archivo pasa a llamarse traspaso.malo: se anota una sola vez y no en cada arranque. */
static void rechazado(const char *que, s32 aparta)
{
    s32 queda = no_se_borra && access(ruta, F_OK) == 0;

    if (Retorno_Cargar(ruta) != 0 || memcmp(gProgress, &antes_progreso, sizeof antes_progreso) != 0 ||
        memcmp(gSaveData, &antes_partida, sizeof antes_partida) != 0 ||
        memcmp(gRandState, antes_azar, sizeof antes_azar) != 0 || gRandIndex != antes_indice ||
        BattleResult_GetFlags() != 0 || BattleResult_GetReason() != 0 || (access(ruta, F_OK) == 0) != queda) {
        fprintf(stderr, "no se rechaza bien: %s\n", que);
        exit(1);
    }
    if (aparta) {
        assert(access(malo, F_OK) == 0 && registro[0] != 0);
        registro[0] = 0;
        assert(Retorno_Cargar(ruta) == 0 && registro[0] == 0);
    }
}

static void rechaza_lo_que_no_sirve(void)
{
    static Traspaso leido;
    FILE *f;

    antes_progreso = *gProgress;
    antes_partida = *gSaveData;
    memcpy(antes_azar, gRandState, sizeof antes_azar);
    antes_indice = gRandIndex;

    rechazado("no hay archivo", 0);
    assert(registro[0] == 0);       /* es lo normal: no se anota */

    t.sentido = TR_A_COMBATE;
    escribir();
    rechazado("sentido contrario", 1);
    t.sentido = TR_A_MENU;

    escribir();
    f = fopen(ruta, "r+b");
    assert(f && fseek(f, 20000, SEEK_SET) == 0 && fputc(0x77, f) != EOF && fclose(f) == 0);
    rechazado("un byte cambiado", 1);

    escribir();
    assert(truncate(ruta, 1000) == 0);
    rechazado("cortado", 1);

    /* bien sumados, pero no son de este programa: escribirían fuera de las tablas o pedirían archivos que no existen */
    t.azar_indice = -1;
    escribir();
    rechazado("indice del azar negativo", 1);
    t.azar_indice = RAND_N + 2;
    escribir();
    rechazado("indice del azar grande", 1);
    t.azar_indice = RAND_N + 1;
    progreso()->unk4 = 0x1C2;
    escribir();
    rechazado("otro archivo base", 1);

    /* el apartado es el último, no el primero */
    assert(Traspaso_Leer(malo, &leido) == TR_OK && ((ViewProgress *)leido.progreso)->unk4 == 0x1C2);

    progreso()->unk4 = 0x1C1;
    escribir();
    assert(Retorno_Cargar(ruta) == 1);
}

/* Si no se puede borrar no se aplica: se repetiría la misma vuelta, con sus premios, en cada arranque. */
static void no_se_puede_borrar(void)
{
    antes_progreso = *gProgress;
    antes_partida = *gSaveData;
    memcpy(antes_azar, gRandState, sizeof antes_azar);
    antes_indice = gRandIndex;

    escribir();
    no_se_borra = 1;
    rechazado("no se puede borrar", 0);
    assert(strstr(registro, "no se pudo borrar") != NULL);
    no_se_borra = 0;
    assert(Retorno_Cargar(ruta) == 1);
}

static void acaba_en_el_menu(void)
{
    assert(gMainMenu != NULL && gTitle == NULL && gProgress->mode == 4);
    exit(0);
}

/* Combate abandonado: Progress_Main va al menú principal desde cualquier modo. */
static void vuelve_al_menu(void)
{
    escribir();
    assert(Retorno_Cargar(ruta) == 1);
    tras_cuadro = acaba_en_el_menu;
    Progress_Main(0);
    exit(1);
}

static void acaba_tras_duelo(void)
{
    assert(gProgress->mode == 38 && gMainMenu == NULL && gTitle == NULL);
    exit(0);
}

/* Motivo 0x80: al menú del duelo. */
static void elige_por_el_motivo(void)
{
    ((BattleResult *)t.resultado)->reason = 0x80;
    memset(t.partida, 0, sizeof t.partida);         /* esta pantalla sí lee las reglas guardadas */
    memcpy(t.progreso, gProgress, sizeof t.progreso);
    escribir();
    assert(Retorno_Cargar(ruta) == 1);
    tras_cuadro = acaba_tras_duelo;
    Progress_Main(0);
    exit(1);
}

static void acaba_en_el_titulo(void)
{
    assert(gTitle != NULL && gMainMenu == NULL);
    exit(0);
}

static void sin_traspaso_el_titulo(void)
{
    assert(Retorno_Cargar(ruta) == 0);
    gProgress->flags &= ~PROGRESS_FLAG_40;      /* sin el primer arranque, que es de prueba_flujo */
    tras_cuadro = acaba_en_el_titulo;
    Progress_Main(0);
    exit(1);
}

/* Una voz a la derecha del todo: por la izquierda solo se oye en mono. */
static s32 se_oye_a_la_izquierda(void)
{
    static s16 b[2 * SONIDO_BLOQUE];
    s32 i, k, izq = 0, der = 0;

    Voice_Play(0, 0x86F9, 0x80, 0x40);
    for (k = 0; k < 40; k++) {
        Sonido_Leer();
        Sonido_Mezclar(b, SONIDO_BLOQUE);
        for (i = 0; i < SONIDO_BLOQUE; i++) {
            izq |= b[2 * i];
            der |= b[2 * i + 1];
        }
    }
    assert(der != 0);
    return izq != 0;
}

static void aplica_mono_o_estereo(void)
{
    SaveData *s = (SaveData *)t.partida;
    s32 modo;

    s->bgmVolume = s->seVolume = SAVE_VOLUME_DEFAULT;
    for (modo = 1; modo >= 0; modo--) {
        s->soundMode = modo;
        escribir();
        assert(Retorno_Cargar(ruta) == 1);
        assert(se_oye_a_la_izquierda() == modo);
    }
}

/* La ida: la pelea y la sesión, sin punteros de este programa, y la vuelta que sigue a la última. */
static void envia_la_pelea(void)
{
    static Traspaso leido;
    BattleSetup *s = Battle_GetSetup();
    const BattleSetup *l = (const BattleSetup *)leido.configuracion;

    escribir();
    assert(Retorno_Cargar(ruta) == 1);
    s->rule.stage = 12;
    s->sides[1].members[0].chara = 77;
    s->sides[1].members[0].data = s;
    assert(Retorno_Enviar(ruta) == 1);
    assert(Traspaso_Leer(ruta, &leido) == TR_OK && leido.sentido == TR_A_COMBATE && leido.vuelta == 8);
    assert(l->rule.stage == 12 && l->sides[1].members[0].chara == 77 && l->sides[1].members[0].data == NULL);
    assert(memcmp(leido.partida, gSaveData, sizeof leido.partida) == 0 && leido.azar_indice == 300);
    assert(((const ViewProgress *)leido.progreso)->mode == 13 && ((const ViewProgress *)leido.progreso)->loadPack == NULL);
}

static void poner_archivo(const char *carpeta, const char *nombre, const void *datos, size_t tam)
{
    char r[200];
    FILE *f;

    snprintf(r, sizeof r, "%s%s", carpeta, nombre);
    f = fopen(r, "wb");
    assert(f && fwrite(datos, 1, tam, f) == tam && fclose(f) == 0);
}

/* Un combate instalado con los personajes 5 y 9 y el escenario 3. */
static void busca_el_combate(void)
{
    static const u8 lista[16 + 48 * 3] = { 'B', 'T', '3', 'R', 1, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, [16 + 2] = 2, [16 + 48] = 5, [16 + 96] = 9 };
    static const u8 escenarios[16 + 48] = { 'B', 'T', '3', 'E', 1, 0, 0, 0, 1, 0, 0, 0, [16] = 3 };
    char raiz[64], base[100], combate[128], orden[300], eboot[256], esperado[256];
    BattleSetup *s = Battle_GetSetup();

    snprintf(raiz, sizeof raiz, "/tmp/bt3_combate_%d", (int)getpid());
    snprintf(base, sizeof base, "%s/BT3MENU/", raiz);
    snprintf(combate, sizeof combate, "%s/BudokaiTenkaichi 3 Dev/", raiz);
    snprintf(orden, sizeof orden, "mkdir -p '%sassets' '%sassets'", base, combate);
    assert(system(orden) == 0);

    s->rule.mode = BTL_MODE_VERSUS;
    s->rule.stage = 3;
    s->sides[0].control = BTL_CONTROL_PAD;
    s->sides[1].control = BTL_CONTROL_CPU;
    s->sides[0].memberCount = s->sides[1].memberCount = 1;
    s->sides[0].members[0].chara = 9;
    s->sides[1].members[0].chara = 5;
    assert(Combate_Buscar(base, eboot, sizeof eboot) != NULL);      /* no está instalado */
    poner_archivo(combate, "COMBATE.PBP", "x", 1);
    assert(Combate_Buscar(base, eboot, sizeof eboot) != NULL);      /* sin sus datos */
    poner_archivo(combate, "assets/roster.bin", lista, sizeof lista);
    poner_archivo(combate, "assets/escenarios.bin", escenarios, sizeof escenarios);
    assert(Combate_Buscar(base, eboot, sizeof eboot) == NULL);
    snprintf(esperado, sizeof esperado, "%sCOMBATE.PBP", combate);
    assert(strcmp(eboot, esperado) == 0);

    s->sides[1].members[0].chara = 6;
    assert(Combate_Buscar(base, eboot, sizeof eboot) != NULL);
    s->sides[1].members[0].chara = 5;
    s->rule.stage = 4;
    assert(Combate_Buscar(base, eboot, sizeof eboot) != NULL);
    s->rule.stage = 3;
    /* por equipos: todos tienen que estar en el combate, y el que empieza, en el equipo */
    s->sides[1].memberCount = 2;
    s->sides[1].members[1].chara = 6;
    assert(Combate_Buscar(base, eboot, sizeof eboot) != NULL);
    s->sides[1].members[1].chara = 9;
    assert(Combate_Buscar(base, eboot, sizeof eboot) == NULL);
    s->sides[1].lead = 2;
    assert(Combate_Buscar(base, eboot, sizeof eboot) != NULL);
    s->sides[1].lead = 0;
    s->sides[1].memberCount = 6;
    assert(Combate_Buscar(base, eboot, sizeof eboot) != NULL);
    s->sides[1].memberCount = 1;
    /* consola contra consola y la demostración del título, sí; dos jugadores y los demás modos, no */
    s->sides[0].control = BTL_CONTROL_CPU;
    assert(Combate_Buscar(base, eboot, sizeof eboot) == NULL);
    s->rule.mode = BTL_MODE_DEMO;
    assert(Combate_Buscar(base, eboot, sizeof eboot) == NULL);
    s->rule.mode = BTL_MODE_TRAINING;
    assert(Combate_Buscar(base, eboot, sizeof eboot) == NULL);
    s->rule.mode = BTL_MODE_POOL;
    assert(Combate_Buscar(base, eboot, sizeof eboot) != NULL);
    s->rule.mode = BTL_MODE_VERSUS;
    s->sides[0].control = BTL_CONTROL_PAD;
    s->sides[1].control = BTL_CONTROL_PAD;
    assert(Combate_Buscar(base, eboot, sizeof eboot) != NULL);
    s->sides[1].control = BTL_CONTROL_CPU;
    assert(Combate_Buscar("", eboot, sizeof eboot) != NULL && Combate_Buscar(base, eboot, sizeof eboot) == NULL);

    /* todo en una carpeta: COMBATE.PBP junto al menú gana a la carpeta hermana */
    poner_archivo(base, "COMBATE.PBP", "x", 1);
    poner_archivo(base, "assets/roster.bin", lista, sizeof lista);
    poner_archivo(base, "assets/escenarios.bin", escenarios, sizeof escenarios);
    assert(Combate_Buscar(base, eboot, sizeof eboot) == NULL);
    snprintf(esperado, sizeof esperado, "%sCOMBATE.PBP", base);
    assert(strcmp(eboot, esperado) == 0);
    snprintf(orden, sizeof orden, "rm -r '%s'", raiz);
    assert(system(orden) == 0);
}

int main(int argc, char **argv)
{
    static void (*const PRUEBAS[])(void) = {
        repone_todo, rechaza_lo_que_no_sirve, no_se_puede_borrar, vuelve_al_menu, elige_por_el_motivo, sin_traspaso_el_titulo,
        aplica_mono_o_estereo, envia_la_pelea, busca_el_combate,
    };
    char datos[512];
    const char *barra = strrchr(argv[0], '/');
    s32 total = sizeof PRUEBAS / sizeof PRUEBAS[0];
    s32 i, estado, bien = 0;

    (void)argc;
    /* el ejecutable está en Logic/salida/pc/ */
    snprintf(datos, sizeof datos, "%.*s/../../../BT3Assets/psp/assets/menu", barra ? (int)(barra - argv[0]) : 1,
             barra ? argv[0] : ".");
    for (i = 0; i < total; i++) {
        pid_t hijo = fork();

        assert(hijo >= 0);
        if (hijo == 0) {
            alarm(60);
            snprintf(ruta, sizeof ruta, "/tmp/bt3_retorno_%d.bin", (int)getpid());
            snprintf(malo, sizeof malo, "/tmp/bt3_retorno_%d.malo", (int)getpid());
            Juego_Iniciar(datos);
            registro[0] = 0;
            hacer_traspaso();
            PRUEBAS[i]();
            exit(0);
        }
        assert(waitpid(hijo, &estado, 0) == hijo);
        snprintf(ruta, sizeof ruta, "/tmp/bt3_retorno_%d.bin", (int)hijo);
        remove(ruta);
        snprintf(ruta, sizeof ruta, "/tmp/bt3_retorno_%d.malo", (int)hijo);
        remove(ruta);
        if (estado == 0)
            bien++;
        else
            fprintf(stderr, "FALLA la prueba %d (estado 0x%X)\n", i, estado);
    }
    if (bien != total)
        return 1;
    printf("%d pruebas OK\n", bien);
    return 0;
}
