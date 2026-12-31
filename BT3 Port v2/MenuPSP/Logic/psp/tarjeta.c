/* La tarjeta de memoria que ve el juego: las funciones McCard_* que llama sys/mcflow_a.c, con el mismo trato que las originales
 * (battle/stgm_a_b.c) y Guardado_* debajo.
 *
 * Cada función se llama una vez por cuadro y devuelve 0 hasta acabar. gMcCardCmd dice de quién es el paso gMcCardStep; una
 * operación que empieza con el de otra parte de cero. Con un error se queda devolviendo 0 y quien llama lo ve en `result`:
 *   -1       la tarjeta ha vuelto después de faltar (sceMcResChangedCard): se dice una vez
 *   -3, -8   no cabe; no se ha podido leer o escribir
 *   -4       no existe
 *   -11      no hay tarjeta. Es de los que McCard_IsFatalError reconoce
 * Una partida dañada o de otro tamaño no es un error de lectura: acaba con MCCARD_F_DIFF en `flags`, y el juego avisa.
 *
 * Las repeticiones no pasan por la utilidad de guardar: son archivos sueltos (repeticiones.h) y se leen y escriben en el momento. */
#include <stdio.h>
#include <string.h>

#include "battle/stgm_a_b.h"
#include "autoguardado.h"
#include "guardado.h"
#include "repeticiones.h"

s32 gMcCardStep = 0;        /* 0x2FE918 y 0x2FE91C: .sdata con valor 0 */
s32 gMcCardCmd = 0;
McCardPort gMcCardPort[2];  /* 0x331D80 */
_Static_assert(sizeof gMcCardPort == 0x48, "gMcCardPort");

#define SISTEMA "BASLUS-21678DBZT3"
#define INTENTOS 60         /* búsquedas de la partida que pueden fallar seguidas: con la espera de cada una, más de dos segundos */
#define LIBRE_MAX 8000      /* KB: una tarjeta de PS2 no tiene más, y el juego lo compara con 0x3D y con 0xA0 */
#define NO_EXISTE (-4)
#define SIN_TARJETA (-11)

static s32 sFaltaba;        /* la última vez que se miró no había tarjeta */

s32 McCard_GetStep(void)
{
    return gMcCardStep;
}

void McCard_ResetStep(void)
{
    gMcCardStep = 0;
}

static void entrar(s32 cmd)
{
    if (gMcCardCmd != cmd)
        gMcCardStep = 0;
    gMcCardCmd = cmd;
}

/* 0, -1 si acaba de volver, o sin tarjeta. */
static s32 mirar(void)
{
    s32 vuelve;

    if (!Guardado_HayTarjeta()) {
        sFaltaba = 1;
        return SIN_TARJETA;
    }
    vuelve = sFaltaba;
    sFaltaba = 0;
    return vuelve ? -1 : 0;
}

static s32 codigo(s32 resultado)
{
    switch (resultado) {
    case GUA_BIEN:
        return 0;
    case GUA_NO_HAY:
        return NO_EXISTE;
    case GUA_SIN_TARJETA:
        sFaltaba = 1;
        return SIN_TARJETA;
    case GUA_LLENA:
        return -3;
    }
    return -8;
}

void McCard_Init(void)
{
    memset(gMcCardPort, 0, sizeof gMcCardPort);
    McCard_Probe(0);
}

s32 McCard_GetInfo(s32 port)
{
    McCardPort *p = &gMcCardPort[port];

    entrar(MCCARD_CMD_INFO);
    switch (gMcCardStep) {
    case 0:
        p->result = 0;
        p->ret = 0;
        gMcCardStep++;
        return 0;
    case 1:
        p->result = mirar();
        if (p->result == SIN_TARJETA) {
            p->type = p->free = p->format = 0;
        } else {
            p->type = 2;
            p->format = 1;
            p->free = LIBRE_MAX;        /* sin medir: el juego solo lo mira cuando no hay partida (operar) */
        }
        gMcCardStep++;
        return 1;
    }
    return 1;
}

s32 McCard_Probe(s32 port)
{
    gMcCardCmd = MCCARD_CMD_INFO_PROBE;
    gMcCardPort[port].ret = 0;
    gMcCardPort[port].result = mirar();
    return 1;
}

/* La Memory Stick está siempre formateada: el juego no llega a llamarla. */
s32 McCard_Format(s32 port)
{
    gMcCardPort[port].result = 0;
    gMcCardStep = 0;
    gMcCardCmd = 0;
    return 1;
}

static s32 es_partida(const McCardFile *file)
{
    return strcmp(file->dir, SISTEMA) == 0;
}

/* Pide la operación en el paso 0 y la avanza en el 1. Al acabar bien deja el paso en 2; mal, en 0. */
static s32 operar(McCardPort *p, s32 op, void *datos, s32 tam)
{
    static s32 fallos;
    s32 r;

    if (gMcCardStep == 0) {
        p->result = 0;
        p->ret = Guardado_Pedir(op, datos, tam) ? 0 : -200;     /* -200: la biblioteca está ocupada, se repite */
        if (p->ret == 0)
            gMcCardStep = 1;
        return GUA_EN_CURSO;
    }
    r = Guardado_Paso();
    /* que la tarjeta no conteste no es que no haya partida: el juego ofrecería crear otra encima */
    if (op == GUA_EXISTE && r == GUA_FALLO) {
        gMcCardStep = 0;
        if (++fallos < INTENTOS)
            return GUA_EN_CURSO;
        r = GUA_SIN_TARJETA;
    }
    if (r != GUA_EN_CURSO) {
        fallos = 0;
        p->result = codigo(r);
        if (op == GUA_EXISTE && r == GUA_NO_HAY)
            p->free = Guardado_LibreKB() < LIBRE_MAX ? Guardado_LibreKB() : LIBRE_MAX;
        gMcCardStep = r == GUA_BIEN ? 2 : 0;
        if (r == GUA_BIEN && op != GUA_EXISTE)
            Autoguardado_Hecho(op == GUA_ESCRIBIR);
    }
    return r;
}

/* La carpeta, el icono y los datos los crea a la vez la utilidad, en McCard_WriteSave: aquí solo se mira que se pueda. */
s32 McCard_CreateSave(s32 port, McCardFile *file)
{
    McCardPort *p = &gMcCardPort[port];

    (void)file;
    entrar(MCCARD_CMD_CREATE);
    if (gMcCardStep == 0) {
        p->result = 0;
        gMcCardStep++;
        return 0;
    }
    if (!Guardado_HayTarjeta()) {
        p->result = codigo(GUA_SIN_TARJETA);
        return 0;
    }
    gMcCardStep = 0;
    gMcCardCmd = 0;
    return 1;
}

s32 McCard_WriteSave(s32 port, void *data, s32 size, McCardFile *file)
{
    McCardPort *p = &gMcCardPort[port];

    entrar(MCCARD_CMD_SAVE);
    if (!es_partida(file)) {
        gMcCardStep = 0;
        if (!Guardado_HayTarjeta() || Repeticiones_Escribir(file->dir, data, size) != 0) {
            p->result = codigo(Guardado_HayTarjeta() ? GUA_FALLO : GUA_SIN_TARJETA);
            return 0;
        }
        p->result = 0;
        return 1;
    }
    if (gMcCardStep < 2)
        return operar(p, GUA_ESCRIBIR, data, size) == GUA_BIEN;
    gMcCardStep = 0;
    gMcCardCmd = 0;
    return 1;
}

s32 McCard_ReadFile(s32 port, void *buf, s32 size, McCardFile *file)
{
    McCardPort *p = &gMcCardPort[port];

    entrar(MCCARD_CMD_READ);
    if (gMcCardStep >= 2)
        return 1;
    if (gMcCardStep == 0)
        p->flags = 0;
    if (!es_partida(file)) {
        if (!Repeticiones_Existe(file->dir)) {
            p->result = Guardado_HayTarjeta() ? NO_EXISTE : codigo(GUA_SIN_TARJETA);
            return 0;
        }
        p->flags = Repeticiones_Leer(file->dir, buf, size) == 0 ? MCCARD_F_SAME : MCCARD_F_DIFF;
        p->result = p->flags == MCCARD_F_SAME ? size : 0;
        gMcCardStep = 2;
        return 1;
    }
    switch (operar(p, GUA_LEER, buf, size)) {
    case GUA_BIEN:
        p->flags = MCCARD_F_SAME;
        p->result = size;
        return 1;
    case GUA_DANADA:
        p->flags = MCCARD_F_DIFF;
        p->result = 0;
        gMcCardStep = 2;
        return 1;
    }
    return 0;
}

/* Si hay archivo en ese hueco. */
static s32 repeticion(McCardPort *p, const McCardFile *file)
{
    if (!Guardado_HayTarjeta()) {
        p->result = codigo(GUA_SIN_TARJETA);
        return 0;
    }
    if (!Repeticiones_Existe(file->dir)) {
        p->result = NO_EXISTE;
        p->free = LIBRE_MAX;    /* sin medir: si no cabe, lo dice la escritura */
        return 0;
    }
    p->result = 0;
    gMcCardStep = 2;
    return 1;
}

s32 McCard_CheckFiles(s32 port, McCardFile *file)
{
    McCardPort *p = &gMcCardPort[port];

    entrar(MCCARD_CMD_CHECK);
    if (gMcCardStep >= 2)
        return 1;
    if (!es_partida(file))
        return repeticion(p, file);
    return operar(p, GUA_EXISTE, NULL, 0) == GUA_BIEN;
}

/* Cuántas carpetas hay con ese nombre: 1 o 0. */
static s32 buscar(s32 port, s32 partida, const McCardFile *file)
{
    McCardPort *p = &gMcCardPort[port];

    entrar(MCCARD_CMD_FIND);
    if (gMcCardStep >= 2)
        return 1;
    if (!partida) {
        p->result = Repeticiones_Existe(file->dir);
        gMcCardStep = 2;
        return 1;
    }
    switch (operar(p, GUA_EXISTE, NULL, 0)) {
    case GUA_BIEN:
        p->result = 1;
        return 1;
    case GUA_NO_HAY:
        p->result = 0;
        gMcCardStep = 2;
        return 1;
    }
    return 0;
}

s32 McCard_FindSystemSave(s32 port)
{
    return buscar(port, 1, NULL);
}

s32 McCard_FindSave(s32 port, McCardFile *file)
{
    return buscar(port, es_partida(file), file);
}

/* La partida que ya existe se escribe encima y no necesita más sitio. El original se para con un error si le falta un archivo. */
s32 McCard_CalcNeed(s32 port, McCardFile *file, s32 replay)
{
    McCardPort *p = &gMcCardPort[port];

    (void)replay;
    entrar(MCCARD_CMD_NEED);
    if (gMcCardStep >= 2)
        return 1;
    p->size = 0;
    if (!es_partida(file))
        return repeticion(p, file);
    return operar(p, GUA_EXISTE, NULL, 0) == GUA_BIEN;
}

/* Los nombres del original. Aquí solo distinguen la partida de las repeticiones. */
void McCardFile_SetNames(McCardFile *file, char *name, s32 num, s32 unused, s32 replay)
{
    const char *icono = replay == 0 ? "dbzsm.ico" : "dbzsmr.ico";
    s32 i;

    (void)unused;
    memset(file->dir, 0, sizeof file->dir);
    memset(file->sysPath, 0, sizeof file->sysPath);
    memset(file->iconPath, 0, sizeof file->iconPath);
    memset(file->dataPath, 0, sizeof file->dataPath);
    memset(file->iconName, 0, sizeof file->iconName);
    if (num >= 0)
        snprintf(file->dir, 0x20, "BASLUS-21678%s%02d", name, (int)num);
    else
        snprintf(file->dir, 0x20, "BASLUS-21678%s", name);
    snprintf(file->sysPath, sizeof file->sysPath, "/%.32s/icon.sys", file->dir);
    snprintf(file->dataPath, sizeof file->dataPath, "/%.32s/%.32s", file->dir, file->dir);
    for (i = 0; i < 3; i++) {
        snprintf(file->iconPath[i], sizeof file->iconPath[i], "/%.32s/%s", file->dir, icono);
        strcpy(file->iconName[i], icono);
    }
}

s32 McCard_IsFatalError(s32 code)
{
    return (code >= -19 && code <= -11) || (code >= -49 && code <= -40) || (code >= -59 && code <= -50)
        || (code >= -79 && code <= -70);
}

/* La del original, con su defecto: solo da por mala la que tiene mal las dos palabras (&&). */
s32 McCard_Checksum(u32 *buf, s32 size, s32 write)
{
    const u8 *p = (const u8 *)buf + 8;
    u32 sum = 0;
    s32 i;

    if (size <= 0)
        return 1;
    size -= 8;
    if (write == 1)
        buf[0] = buf[1] = 0;
    for (i = 0; i < size; i++) {
        sum += i & 1 ? p[i] << 8 : p[i];
        sum -= (sum > 0xFFFF) * 0x10000;
    }
    if (write == 1) {
        buf[0] = sum >> 8;
        buf[1] = sum & 0xFF;
    } else if (buf[0] != sum >> 8 && buf[1] != (sum & 0xFF)) {
        return 1;
    }
    return 0;
}
