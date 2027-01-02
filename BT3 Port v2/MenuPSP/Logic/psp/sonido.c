/* Decodificación y mezcla. Los algoritmos vienen de RemakePSPAlpha/Logic/src/sonido (vag.rs, adx.rs, banco.rs y
 * mezclador.rs); los volúmenes, los lados, el tono y los estados, de sys/snd.c y sys/adx.c. Lo que cambia y lo que es
 * aproximado está en Docs/PROCEDENCIA.md. */
#include <math.h>
#include <stdio.h>
#include <string.h>

#include "mods.h"
#include "programa.h"
#include "rutas.h"
#include "sonido.h"
#include "sys/adx.h"
#include "sys/save.h"
#include "sys/snd.h"

#define UNO 16384               /* ganancia 1 */
#define TROZO 256               /* muestras que se mezclan de una vez; un cambio de volumen se reparte en un trozo */
#define FRACCION 65536

/* Por qué no hay más muestras */
enum { HAY = 1, VACIO = 0, FIN = -1 };

/* ==== Fallos y cuentas, que anota el hilo del juego ==== */

#define FALLOS 16

/* cada archivo se anota una sola vez */
static struct {
    s32 id;
    s32 anotado;
    const char *extension, *motivo;
} sFallos[FALLOS];
static volatile s32 sNFallos;

typedef struct {
    u32 efectos, voces, voces_enteras, musicas, lecturas, reaperturas, huecos;
} Cuenta;
static Cuenta sCuenta;

static void fallo(s32 id, const char *extension, const char *motivo)
{
    u32 antes;
    s32 i;

    antes = Sonido_Bloquear();
    for (i = 0; i < sNFallos; i++)
        if (sFallos[i].id == id)
            break;
    if (i == sNFallos && i < FALLOS) {
        sFallos[i].id = id;
        sFallos[i].extension = extension;
        sFallos[i].motivo = motivo;
        sNFallos = i + 1;
    }
    Sonido_Soltar(antes);
}

void Sonido_Anotar(void)
{
    Cuenta c;
    u32 antes;
    s32 i;

    /* antes de escribir, que tarda: lo que suene mientras cuenta para el siguiente */
    antes = Sonido_Bloquear();
    c = sCuenta;
    memset(&sCuenta, 0, sizeof sCuenta);
    Sonido_Soltar(antes);
    for (i = 0; i < sNFallos; i++) {
        if (sFallos[i].anotado)
            continue;
        sFallos[i].anotado = 1;
        Registro("sonido: a%04x.%s: %s", (unsigned)sFallos[i].id, sFallos[i].extension, sFallos[i].motivo);
    }
    Registro("sonido: efectos %u, voces %u (enteras %u), musicas %u, lecturas %u, reaperturas %u, huecos %u",
             c.efectos, c.voces, c.voces_enteras, c.musicas, c.lecturas, c.reaperturas, c.huecos);
}

/* ==== La tarjeta, que puede no responder un rato al dormir y despertar la consola ==== */

/* En pasadas del lector, que son cada 10 ms */
#define REINTENTOS 40
#define ENTRE_REINTENTOS 10
#define TRAS_REANUDAR 300       /* mientras, un archivo que no aparece no se da por perdido */
#define PAUSA_BOTON 40          /* un búfer de la música del título dura 1,2 s, y el de antes de la vuelta, 0,9 */

static volatile s32 sSuspendido, sReanudar, sPaciencia, sPausa;

s32 Sonido_Despertando(void)
{
    return sSuspendido || sReanudar || sPaciencia > 0;
}

void Sonido_Suspendido(void)
{
    sSuspendido = 1;
}

void Sonido_Reanudado(void)
{
    sReanudar = 1;
    sSuspendido = 0;
}

void Sonido_BotonApagado(void)
{
    sPausa = PAUSA_BOTON;
}

/* ==== Decodificadores ==== */

static u32 be16(const u8 *p)
{
    return p[0] << 8 | p[1];
}

static u32 be32(const u8 *p)
{
    return be16(p) << 16 | be16(p + 2);
}

static s32 entre(s32 v, s32 min, s32 max)
{
    return v < min ? min : v > max ? max : v;
}

static s32 recortar(s32 v)
{
    return entre(v, -32768, 32767);
}

s32 Sonido_BloqueAdx(const u8 *b, s32 c1, s32 c2, s32 *historia, s32 *pcm, s32 sumar)
{
    s32 escala = be16(b), s1 = historia[0], s2 = historia[1], i, d;

    if (escala & 0x8000)
        return 0;
    if (!sumar)
        memset(pcm, 0, 32 * sizeof *pcm);
    for (i = 0; i < 32; i += 2) {       /* de dos en dos: la muestra nueva ocupa el sitio de la más vieja */
        d = (s8)b[2 + i / 2];
        s2 = recortar((d >> 4) * escala + ((c1 * s1 + c2 * s2) >> 12));
        pcm[i] += s2;
        s1 = recortar(((s32)((u32)d << 28) >> 28) * escala + ((c1 * s2 + c2 * s1) >> 12));
        pcm[i + 1] += s1;
    }
    historia[0] = s1;
    historia[1] = s2;
    return 1;
}

/* El filtro de predicción de CRI, con 12 bits de fracción. */
void Sonido_CoeficientesAdx(u32 corte, u32 hz, s32 *c1, s32 *c2)
{
    const double raiz2 = 1.4142135623730951;
    double a = raiz2 - cos(2.0 * 3.141592653589793 * corte / hz), b = raiz2 - 1.0;
    double c = (a - sqrt((a + b) * (a - b))) / b;

    *c1 = (s32)(c * 8192.0 + 0.5);
    *c2 = -(s32)(c * c * 4096.0 + 0.5);
}

u32 Sonido_BloqueVag(const u8 *b, s32 *historia, s32 *pcm)
{
    static const s32 filtros[5][2] = { { 0, 0 }, { 60, 0 }, { 115, -52 }, { 98, -55 }, { 122, -60 } };
    s32 despl = b[0] & 15, filtro = b[0] >> 4, s1 = historia[0], s2 = historia[1], f0, f1, i, d, s;
    u32 marcas = b[1] & 7;

    if (marcas == 7 || filtro > 4) {        /* marco mudo, o dañado */
        memset(pcm, 0, 28 * sizeof *pcm);
        historia[0] = historia[1] = 0;
        return marcas;
    }
    f0 = filtros[filtro][0];
    f1 = filtros[filtro][1];
    for (i = 0; i < 28; i++) {
        d = i & 1 ? (s8)b[2 + i / 2] >> 4 : (s32)((u32)b[2 + i / 2] << 28) >> 28;
        s = ((d * 4096) >> despl) + (s1 * f0 + s2 * f1) / 64;
        s2 = s1;
        s1 = s;
        pcm[i] = recortar(s);
    }
    historia[0] = s1;
    historia[1] = s2;
    return marcas;
}

/* ==== Cambio de frecuencia y mezcla ==== */

/* De la frecuencia de origen a 44 100 Hz, entre cada dos muestras en línea recta. */
typedef struct {
    s32 a, b;                   /* las dos muestras de origen entre las que está la salida */
    u32 frac, paso;             /* 16.16 */
    s32 pcm[32];
    s32 i, n;                   /* siguiente muestra de pcm y cuántas valen */
} Origen;

/* Suma en `acum` hasta n muestras de `o`; `mas` rellena o->pcm. Las ganancias van de g[k] a hasta[k]. Devuelve cuántas ha
 * sumado; si son menos de n, *por_que dice el motivo. `centro`: las dos ganancias son iguales y no cambian. */
static inline __attribute__((always_inline)) s32 mezclar_(Origen *o, s32 (*mas)(void *), void *de, s32 *acum, s32 n,
                                                          const s32 *g, const s32 *hasta, s32 *por_que, s32 centro)
{
    s32 izq = g[0] << 10, der = g[1] << 10;         /* 10 bits más para repartir el cambio */
    s32 d_izq = (hasta[0] - g[0]) * 1024 / n, d_der = (hasta[1] - g[1]) * 1024 / n;
    s32 a = o->a, b = o->b, i = o->i, k, s;
    u32 frac = o->frac, paso = o->paso;

    for (k = 0; k < n; k++) {
        while (frac + paso >= FRACCION) {
            while (i >= o->n) {
                *por_que = mas(de);
                if (*por_que != HAY)
                    goto fin;
                i = o->i;
            }
            a = b;
            b = o->pcm[i++];
            frac -= FRACCION;       /* puede quedar «negativa» hasta la suma de abajo */
        }
        frac += paso;
        s = a + (((b - a) * (s32)(frac >> 3)) >> 13);
        if (centro) {
            s = (s * g[0]) >> 14;
            acum[2 * k] += s;
            acum[2 * k + 1] += s;
            continue;
        }
        acum[2 * k] += (s * (izq >> 10)) >> 14;
        acum[2 * k + 1] += (s * (der >> 10)) >> 14;
        izq += d_izq;
        der += d_der;
    }
fin:
    o->a = a;
    o->b = b;
    o->i = i;
    o->frac = frac;
    return k;
}

static s32 mezclar(Origen *o, s32 (*mas)(void *), void *de, s32 *acum, s32 n, const s32 *g, const s32 *hasta, s32 *por_que)
{
    if (g[0] == g[1] && hasta[0] == g[0] && hasta[1] == g[0])       /* casi siempre, y cuesta menos */
        return mezclar_(o, mas, de, acum, n, g, hasta, por_que, 1);
    return mezclar_(o, mas, de, acum, n, g, hasta, por_que, 0);
}

/* ==== Efectos: los bancos y la cola de órdenes (sys/snd.c) ==== */

#define RANURAS 2               /* máscaras 1 (el común) y 2 (el de los menús) */
#define VOCES 32
#define PENDIENTES (2 * SND_QUEUE_MAX)

/* Los bancos enteros. En la PS2 las muestras van a la memoria de la SPU2. */
static u8 sBanco0[0x9000] __attribute__((aligned(64)));
static u8 sBanco1[0xA6000] __attribute__((aligned(64)));

typedef struct {
    u32 ini, fin;               /* dentro del banco */
    u32 hz;
    s32 ganancia;               /* volúmenes de la secuencia, la nota y el timbre */
} Efecto;

typedef struct {
    u8 *datos;
    u32 cabe;
    s32 n;                      /* 0: no hay banco */
    Efecto efecto[SND_VAG_MAX];
} Banco;

static Banco sBancos[RANURAS] = { { .datos = sBanco0, .cabe = sizeof sBanco0 }, { .datos = sBanco1, .cabe = sizeof sBanco1 } };
static const s32 VOLUMEN_BANCO[RANURAS] = { 0xD8, 0xE0 };       /* gSndBankVolume */

/* SndCmd de tipo PLAY, con todo ya calculado */
typedef struct {
    s32 ranura, id;
    u32 paso;
    s32 ganancia[2];
} Orden;

typedef struct {
    s32 activa, ranura;
    u32 turno;                  /* para saber cuál es la más antigua */
    const u8 *datos;
    u32 sig, fin, repetir;
    s32 ultimo, repite;
    s32 historia[2];
    s32 ganancia[2];
    Origen origen;
} Voz;

static Orden sCola[SND_QUEUE_MAX];          /* del juego, hasta Snd_Update */
static s32 sEnCola;
static u16 sSerie;
static Orden sPendientes[PENDIENTES];       /* para el mezclador */
static volatile s32 sNPendientes;
static Voz sVoces[VOCES];                   /* del mezclador */
static u32 sTurno;
static s32 sMono;

static u32 le32(const u8 *p)
{
    return p[0] | p[1] << 8 | p[2] << 16 | (u32)p[3] << 24;
}

/* Sigue las tablas de Sony: la secuencia `id` toca una nota de un timbre, y el timbre, una muestra. Devuelve cuántos efectos
 * hay, o 0 si algo no cabe o no tiene la forma de los bancos del juego. */
static s32 leer_banco(Banco *b, u32 tam)
{
    const u8 *d = b->datos, *s, *t, *p;
    u32 cuerpo, hd, seq, fin, vagi, setb, sesq, n, i, j, o, timbre, muestra, muestras, timbres, tam_timbre;

    if (tam < 0x14)
        return 0;
    cuerpo = le32(d + 4);
    hd = le32(d + 8);
    seq = le32(d + 0xC);
    fin = le32(d + 0x10);
    if (cuerpo > hd || hd > tam || seq > tam || fin > tam || seq < hd + 0x40 || fin < seq + 0x2C)
        return 0;
    vagi = le32(d + hd + 0x30);
    setb = le32(d + hd + 0x34);
    sesq = le32(d + seq + 0x28);
    if (vagi > seq - hd || setb > seq - hd || sesq > fin - seq)
        return 0;
    vagi += hd;
    setb += hd;
    sesq += seq;
    if (vagi + 0x10 > seq || setb + 0x24 > seq || sesq + 0x34 > fin || memcmp(d + vagi, "IECSigaV", 8) != 0
        || memcmp(d + setb, "IECSbteS", 8) != 0 || memcmp(d + sesq, "IECSqseS", 8) != 0)
        return 0;
    muestras = le32(d + vagi + 0xC) + 1;
    tam_timbre = d[setb + 0x20];
    timbres = d[setb + 0x22] + 1;
    n = le32(d + sesq + 0x24) + 1;
    if (n - 1 >= SND_VAG_MAX || muestras - 1 >= SND_VAG_MAX || vagi + 0x10 + muestras * 4 > seq || tam_timbre < 4
        || setb + 0x24 + timbres * tam_timbre > seq || sesq + 0x34 + n * 4 > fin)
        return 0;
    for (i = 0; i < n; i++) {
        o = le32(d + sesq + 0x34 + 4 * i);
        if (o > fin - sesq || sesq + o + 0x15 > fin)
            return 0;
        s = d + sesq + o;
        timbre = s[0x13];
        if (s[0x11] != 0x90 || timbre >= timbres)
            return 0;
        t = d + setb + 0x24 + timbre * tam_timbre;
        muestra = t[0] | t[1] << 8;
        if (muestra >= muestras)
            return 0;
        o = le32(d + vagi + 0x10 + 4 * muestra);
        if (o > seq - vagi || vagi + o + 8 > seq)
            return 0;
        p = d + vagi + o;
        b->efecto[i].hz = p[4] | p[5] << 8;
        b->efecto[i].ini = cuerpo + le32(p);
        b->efecto[i].fin = hd;
        if (le32(p) > hd - cuerpo || b->efecto[i].hz == 0)
            return 0;
        /* 100 de 127 en todos los bancos del juego. La mitad es el máximo de una voz de la SPU2. */
        b->efecto[i].ganancia = (s32)(UNO / 2 * (s[4] / 127.0f) * (s[0x14] / 127.0f) * (t[3] / 127.0f) + 0.5f);
    }
    /* una muestra acaba donde empieza la siguiente, si no antes por su marca de fin */
    for (i = 0; i < n; i++)
        for (j = 0; j < n; j++)
            if (b->efecto[j].ini > b->efecto[i].ini && b->efecto[j].ini < b->efecto[i].fin)
                b->efecto[i].fin = b->efecto[j].ini;
    return n;
}

static s32 ranura_de(u32 mascara)
{
    return mascara == 1 ? 0 : mascara == 2 ? 1 : -1;
}

/* 0 a 9. Una partida dañada puede traer cualquier cosa. */
static s32 opcion_volumen(s32 v)
{
    return entre(v, 0, SAVE_VOLUME_DEFAULT);
}

static char sCarpeta[256];

static void olvidar_paquete(void);

void Sonido_Datos(const char *carpeta)
{
    olvidar_paquete();
    snprintf(sCarpeta, sizeof sCarpeta, "%s", carpeta);
}

static void ruta_de(char *ruta, s32 tam, s32 id, const char *extension)
{
    char nombre[24];

    snprintf(nombre, sizeof nombre, "a%04x.%s", (unsigned)id, extension);
    if (!Mods_Ruta(ruta, tam, nombre))
        Rutas_De(ruta, tam, sCarpeta, nombre);
}

/* Los bytes del archivo en el banco: su tamaño, 0 si no cabe, SONIDO_NO_EXISTE, u otro negativo si no se pudo leer. */
static s32 cargar_banco(Banco *b, const char *ruta)
{
    s32 tam = -1, archivo = Sonido_ArchivoAbrir(ruta, &tam);

    if (archivo < 0)
        return archivo;
    if (tam >= 0 && (u32)tam > b->cabe)
        tam = 0;
    else if (tam > 0 && Sonido_ArchivoLeer(archivo, 0, b->datos, tam) != tam)
        tam = -1;
    Sonido_ArchivoCerrar(archivo);
    return tam;
}

/* En el hilo del juego, y espera a la tarjeta, como el original al disco. Si falta, esos efectos no suenan. */
void Snd_LoadBankFile(u32 mask, s32 fileId)
{
    s32 r = ranura_de(mask), tam, intentos;
    char ruta[sizeof sCarpeta + 48];

    TRAZA("Snd_LoadBankFile %u 0x%X", mask, fileId);
    if (r < 0 || sBancos[r].n != 0)     /* como el original: con la ranura ocupada no hace nada */
        return;
    ruta_de(ruta, sizeof ruta, fileId, "bin");
    for (intentos = 0;; intentos++) {
        tam = cargar_banco(&sBancos[r], ruta);
        if (tam >= 0 || intentos == REINTENTOS || (tam == SONIDO_NO_EXISTE && !Sonido_Despertando()))
            break;
        Sonido_Esperar(ENTRE_REINTENTOS * 10000);
    }
    if (tam < 0)
        fallo(fileId, "bin", tam == SONIDO_NO_EXISTE ? "falta" : "no se pudo leer");
    else if ((sBancos[r].n = leer_banco(&sBancos[r], tam)) == 0)
        fallo(fileId, "bin", "incompleto o no es un banco");
}

void Snd_UnloadBank(u32 mask)
{
    s32 r = ranura_de(mask), i, n;
    u32 antes;

    TRAZA("Snd_UnloadBank %u", mask);
    if (r < 0 || sBancos[r].n == 0)
        return;
    antes = Sonido_Bloquear();
    sBancos[r].n = 0;
    for (i = 0; i < VOCES; i++)
        if (sVoces[i].ranura == r)
            sVoces[i].activa = 0;
    for (i = n = 0; i < sNPendientes; i++)
        if (sPendientes[i].ranura != r)
            sPendientes[n++] = sPendientes[i];
    sNPendientes = n;
    Sonido_Soltar(antes);
    for (i = n = 0; i < sEnCola; i++)
        if (sCola[i].ranura != r)
            sCola[n++] = sCola[i];
    sEnCola = n;
}

/* Snd_ScaleVolume, Snd_ScalePan, Snd_ScalePitch y Snd_QueuePlay. Los bancos de los dos lados, que se pueden callar
 * (BtlScript_IsSlotBusy), son del combate. */
s32 Snd_PlaySeEx(u32 mask, s32 id, s32 volume, s32 pan, s32 pitch)
{
    s32 r = ranura_de(mask), cents;
    float ganancia, angulo;
    Orden *o;

    if (r < 0 || id < 0 || id >= sBancos[r].n || sEnCola >= SND_QUEUE_MAX)
        return -1;
    volume = entre(volume * VOLUMEN_BANCO[r] * opcion_volumen(gSaveData->seVolume) / 0x480, 0, 0x7F);
    pan = entre(pan + 0x40, 0, 0x7F);
    cents = entre((s32)((f32)pitch * 18.75f), -1200, 1200);

    o = &sCola[sEnCola++];
    o->ranura = r;
    o->id = id;
    o->paso = sBancos[r].efecto[id].hz * FRACCION / SONIDO_HZ;
    if (cents != 0)
        o->paso = (u32)(o->paso * powf(2.0f, cents / 1200.0f));
    ganancia = sBancos[r].efecto[id].ganancia * (volume / 127.0f);
    if (sMono || pan == 0x40) {
        o->ganancia[0] = o->ganancia[1] = (s32)ganancia;
    } else {                            /* misma potencia en todo el recorrido, 1 y 1 en el centro */
        angulo = pan / 127.0f * 1.5707963f;
        o->ganancia[0] = (s32)(ganancia * 1.4142135f * cosf(angulo));
        o->ganancia[1] = (s32)(ganancia * 1.4142135f * sinf(angulo));
    }
    return sSerie++;
}

s32 Snd_PlaySe(u32 mask, s32 id)
{
    TRAZA("Snd_PlaySe %u %d", mask, id);
    return Snd_PlaySeEx(mask, id, 0x40, 0, 0);
}

/* Manda lo del cuadro. */
void Snd_Update(void)
{
    u32 antes;
    s32 i;

    if (sEnCola == 0)
        return;
    antes = Sonido_Bloquear();
    for (i = 0; i < sEnCola && sNPendientes < PENDIENTES; i++)
        sPendientes[sNPendientes++] = sCola[i];
    Sonido_Soltar(antes);
    sEnCola = 0;
}

/* En el mezclador. Si están todas ocupadas, se corta la más antigua. */
static void empezar_voz(const Orden *o)
{
    const Banco *b = &sBancos[o->ranura];
    Voz *v = &sVoces[0];
    s32 i;

    for (i = 0; i < VOCES; i++) {
        if (!sVoces[i].activa) {
            v = &sVoces[i];
            break;
        }
        if ((s32)(sVoces[i].turno - v->turno) < 0)
            v = &sVoces[i];
    }
    memset(v, 0, sizeof *v);
    v->activa = 1;
    v->ranura = o->ranura;
    v->turno = sTurno++;
    v->datos = b->datos;
    v->sig = v->repetir = b->efecto[o->id].ini;
    v->fin = b->efecto[o->id].fin;
    v->ganancia[0] = o->ganancia[0];
    v->ganancia[1] = o->ganancia[1];
    v->origen.paso = o->paso;
    sCuenta.efectos++;
}

static s32 mas_vag(void *p)
{
    Voz *v = p;
    u32 marcas;

    if (v->ultimo) {
        if (!v->repite)
            return FIN;
        v->sig = v->repetir;
    }
    if (v->sig + 16 > v->fin)
        return FIN;
    marcas = Sonido_BloqueVag(v->datos + v->sig, v->historia, v->origen.pcm);
    if (marcas & 4)
        v->repetir = v->sig;
    v->ultimo = marcas & 1;
    v->repite = marcas & 2;
    v->sig += 16;
    v->origen.i = 0;
    v->origen.n = 28;
    return HAY;
}

/* ==== Música y voces: los reproductores de CRI (sys/adx.c) ==== */

/* Múltiplo de un sector y de los bloques de uno y de dos canales */
#define BUFER (63 * SECTOR)
#define BUFER_MUSICA (2 * BUFER)        /* 2,4 s cada mitad: guardar la partida ocupa la tarjeta hasta 3,4 s (visto en una consola) */
#define PRIMERO_VOZ (31 * SECTOR + SECTOR / 2)      /* 1,2 s: menos espera al mover el cursor */
#define FLUJOS 4
#define FLUJO_SE 3
/* De la voz se lee lo siguiente pasado un momento, en pasadas del lector: moviendo el cursor deprisa cada una se corta antes, y
 * leerlo no servía de nada. Queda casi un segundo de margen. */
#define TRAS_EMPEZAR_VOZ 25

/* La tarjeta se lee por sectores enteros y a direcciones múltiplos de 64: así el controlador la vuelca directamente en el búfer.
 * Con otras posiciones copia sector a sector con la CPU. Cabe además lo que sobra por delante y por detrás. */
#define SECTOR 512
#define BUFER_REAL (BUFER + 2 * SECTOR)

typedef struct {
    u32 canales, hz, datos, unidad;     /* unidad: bytes de 32 muestras de todos los canales */
    u32 ini, fin;                       /* muestras: el bucle, o de 0 al final */
    s32 bucle;
    s32 c1, c2;
} CabeceraAdx;

typedef struct {
    s32 canal;                  /* ADX_CH_* */
    s32 ganancia_canal;         /* gAdxChannelGainTbl */

    /* Los cambia el juego */
    volatile u32 serie;         /* una más con cada petición, también la de parar */
    volatile s32 id;            /* negativo: parado */
    s32 volumen;                /* décimas de dB, como ADXT_GetOutVol */
    s32 pan;                    /* de -16 a 15 */
    volatile s32 ganancia[2];
    volatile s32 pausado;       /* espera a Adx_Resume */

    volatile s32 estado;        /* los tres; el lector, solo si la serie sigue siendo la suya */

    /* Del lector */
    u32 serie_lector;
    s32 archivo;
    s32 en_paquete;             /* el archivo es voces.bin, que se queda abierto */
    u32 base;                   /* dónde empieza el ADX dentro del archivo */
    s32 id_lector;
    u32 pos, fin_datos;         /* bytes del ADX: por dónde va y dónde acaba lo que se usa */
    s32 escribe;
    s32 leido_todo;
    s32 empezado;               /* el primer trozo ya está en su búfer */
    s32 intentos, espera, calma;

    /* Los prepara el lector y después son del mezclador */
    CabeceraAdx cab;
    Origen origen;
    s32 lee;
    u32 en;                     /* byte de bufer[lee] */
    u32 muestra;                /* primera del bloque siguiente */
    s32 saltar;
    s32 historia[2][2], historia_bucle[2][2];
    s32 hay_historia_bucle;
    s32 ganancia_ahora[2];
    s32 bloques;                /* con PREPARADO o ACABANDO, los mezclados desde entonces */

    volatile u32 lleno[2];      /* bytes que valen de cada búfer: los pone el lector y los quita el mezclador */
    u32 desde[2];               /* y dónde empiezan */
    u8 *bufer[2];
} Flujo;

static u8 sMusica[2][BUFER_MUSICA + 2 * SECTOR] __attribute__((aligned(64)));
static u8 sBufer[FLUJOS - 1][2][BUFER_REAL] __attribute__((aligned(64)));

static Flujo sFlujos[FLUJOS] = {
    { .bufer = { sMusica[0], sMusica[1] }, .canal = ADX_CH_BGM, .ganancia_canal = 0x3C, .id = -1, .archivo = -1, .leido_todo = 1 },
    { .bufer = { sBufer[0][0], sBufer[0][1] }, .canal = ADX_CH_VOICE0, .ganancia_canal = 0x46, .id = -1, .archivo = -1, .leido_todo = 1 },
    { .bufer = { sBufer[1][0], sBufer[1][1] }, .canal = ADX_CH_VOICE1, .ganancia_canal = 0x46, .id = -1, .archivo = -1, .leido_todo = 1 },
    { .bufer = { sBufer[2][0], sBufer[2][1] }, .canal = ADX_CH_SE0, .ganancia_canal = 0x60, .id = -1, .archivo = -1, .leido_todo = 1 },
};
static s32 sSinAltavoz;

/* ---- Lo que llama el juego ---- */

s32 Sonido_Ganancia(s32 volumen)
{
    return volumen <= ADX_OUTVOL_MUTE ? 0 : volumen >= 0 ? UNO : (s32)(UNO * powf(10.0f, volumen / 200.0f) + 0.5f);
}

/* Los dos canales de una música van al mismo lado (Adx_SetPan con pan0 = pan1): se oye en el centro aunque sea estéreo. */
static void calcular_ganancia(s32 volumen, s32 pan, s32 *ganancia)
{
    s32 g = Sonido_Ganancia(volumen);

    pan = sMono ? 0 : entre(pan, -15, 15);
    ganancia[0] = pan <= 0 ? g : g * (15 - pan) / 15;
    ganancia[1] = pan >= 0 ? g : g * (15 + pan) / 15;
}

static void poner_volumen(Flujo *f, s32 volumen)
{
    s32 g[2];

    f->volumen = volumen;
    calcular_ganancia(volumen, f->pan, g);
    f->ganancia[0] = g[0];
    f->ganancia[1] = g[1];
}

/* Adx_CalcOutVol */
static s32 calcular_volumen(const Flujo *f, s32 vol)
{
    s32 opcion = opcion_volumen(f->canal == ADX_CH_BGM ? gSaveData->bgmVolume : gSaveData->seVolume);
    s32 v = entre(vol * f->ganancia_canal * opcion / ADX_VOL_DIVISOR, 0, ADX_VOL_MAX);
    f32 s;

    if (v == 0)
        return ADX_OUTVOL_MUTE;
    s = sinf((ADX_VOL_MAX - v) * 0.0078125f);
    return s * s * 0.28f * -960.0f;
}

/* Con la sección crítica cerrada. Lo que sonaba deja de mezclarse. */
static void pedir_(Flujo *f, s32 id)
{
    f->id = id;
    f->pausado = 0;
    f->serie++;
    f->estado = id < 0 ? SONIDO_PARADO : sSinAltavoz ? SONIDO_TERMINADO : SONIDO_CABECERA;
}

static void parar(Flujo *f)
{
    u32 antes = Sonido_Bloquear();

    pedir_(f, -1);
    Sonido_Soltar(antes);
}

/* Adx_Play. Pedir lo que ya suena lo empieza de nuevo. Las voces reservadas (BtlScript_IsSlotBusy) son del combate. */
static void tocar(Flujo *f, s32 id, s32 vol, s32 pan, s32 pausado)
{
    s32 volumen = calcular_volumen(f, vol), g[2];
    u32 antes;

    pan = (entre(pan, -ADX_PAN_MAX, ADX_PAN_MAX) - 1) / 4;      /* Adx_ConvPan */
    calcular_ganancia(volumen, pan, g);
    /* todo a la vez: si no, lo anterior, quizá ya desvanecido, sonaría un momento con el volumen nuevo */
    antes = Sonido_Bloquear();
    f->pan = pan;
    f->volumen = volumen;
    f->ganancia[0] = g[0];
    f->ganancia[1] = g[1];
    pedir_(f, id);
    f->pausado = pausado;
    Sonido_Soltar(antes);
}

/* Adx_FadeOutStep */
static void bajar(Flujo *f)
{
    if (f->volumen > ADX_OUTVOL_MUTE)
        poner_volumen(f, entre(f->volumen - ADX_FADE_STEP, ADX_OUTVOL_MUTE, 0));
}

void Voice_Play(s32 voice, s32 id, s32 vol, s32 pan)
{
    TRAZA("Voice_Play %d 0x%X", voice, id);
    tocar(&sFlujos[1 + voice], id, vol, pan, 0);
    sCuenta.voces++;
}

void Voice_Stop(s32 voice)
{
    TRAZA("Voice_Stop %d", voice);
    parar(&sFlujos[1 + voice]);
}

s32 Voice_GetStat(s32 voice)
{
    return sFlujos[1 + voice].estado;
}

void Voice_FadeOutStep(s32 voice)
{
    bajar(&sFlujos[1 + voice]);
}

void Bgm_Play(s32 id)
{
    TRAZA("Bgm_Play 0x%X", id);
    tocar(&sFlujos[0], id, 0x40, 0, 0);
    sCuenta.musicas++;
}

/* Los vídeos: la música se prepara y espera a la imagen. Solo el reproductor de la música. */
void Adx_PlayPaused(s32 ch, s32 id, s32 vol, s32 pan)
{
    TRAZA("Adx_PlayPaused %d 0x%X", ch, id);
    if (ch == ADX_CH_BGM)
        tocar(&sFlujos[0], id, vol, pan, 1);
}

void Adx_Resume(s32 ch)
{
    if (ch == ADX_CH_BGM)
        sFlujos[0].pausado = 0;
}

s32 Bgm_GetStat(void)
{
    return sFlujos[0].estado;
}

void Bgm_Stop(void)
{
    TRAZA("Bgm_Stop");
    parar(&sFlujos[0]);
}

void Bgm_SetVolume(s32 vol)
{
    poner_volumen(&sFlujos[0], calcular_volumen(&sFlujos[0], vol));
}

void Bgm_FadeOutStep(void)
{
    bajar(&sFlujos[0]);
}

/* Las frases de los personajes (Voice_PlayCharaEx), del idioma de las opciones. */
void Voice_PlayChara(s32 voice, s32 chara, s32 line)
{
    Voice_Play(voice, (gSaveData->flags & SAVE_FLAG_ALT_VOICE ? VOICE_CHARA_BASE_ALT : VOICE_CHARA_BASE) + chara * VOICE_CHARA_LINES + line,
               ADX_VOL_MAX, 0);
}

/* Los efectos largos, que van en archivos como la música. Los menús solo usan el reproductor 0. */
void StreamSe_PlayDefault(s32 se, s32 id)
{
    TRAZA("StreamSe_PlayDefault %d 0x%X", se, id);
    tocar(&sFlujos[FLUJO_SE], id, 0x40, 0, 0);
}

void StreamSe_PlayPausedDefault(s32 se, s32 id)
{
    TRAZA("StreamSe_PlayPausedDefault %d 0x%X", se, id);
    tocar(&sFlujos[FLUJO_SE], id, 0x40, 0, 1);
}

void StreamSe_Resume(s32 se)
{
    (void)se;
    sFlujos[FLUJO_SE].pausado = 0;
}

void StreamSe_Stop(s32 se)
{
    (void)se;
    parar(&sFlujos[FLUJO_SE]);
}

s32 StreamSe_GetStat(s32 se)
{
    (void)se;
    return sFlujos[FLUJO_SE].estado;
}

void StreamSe_FadeOutStep(s32 se)
{
    (void)se;
    bajar(&sFlujos[FLUJO_SE]);
}

/* El original espera a que los seis reproductores estén parados; aquí lo están al volver. */
void Adx_StopAll(void)
{
    s32 i;

    TRAZA("Adx_StopAll");
    for (i = 0; i < FLUJOS; i++)
        parar(&sFlujos[i]);
}

void Snd_SetStereo(s32 stereo)
{
    s32 i;

    sMono = !stereo;
    for (i = 0; i < FLUJOS; i++)
        poner_volumen(&sFlujos[i], sFlujos[i].volumen);
}

void Sonido_SinAltavoz(void)
{
    s32 i;

    sSinAltavoz = 1;
    for (i = 0; i < FLUJOS; i++)
        parar(&sFlujos[i]);
}

/* ---- El lector ---- */

/* voces.bin (Scripts/exportar_menu.py): todas las voces en un archivo que no se cierra, con sus cabeceras delante. Abrir uno
 * para cada voz obligaba a buscarlo en la carpeta con la CPU a cada movimiento del cursor. Si falta, o la voz no está, vale el
 * archivo suelto. */
#define VOCES_MAX 4096

typedef struct {
    u32 id, pos, tam, cero;
    u8 cabecera[0x40];
} Ficha;

static struct {
    u32 marca, n;
    Ficha ficha[VOCES_MAX];
} sPaquete __attribute__((aligned(64)));
static s32 sPaqueteArchivo = -1, sPaqueteLeido, sPaqueteNoHay;
static u32 sPaqueteTam;

static void cerrar(Flujo *f)
{
    if (f->archivo >= 0 && !f->en_paquete)
        Sonido_ArchivoCerrar(f->archivo);
    f->archivo = -1;
}

/* Lo dejan sin archivo los flujos que lo usaban: lo vuelven a pedir ellos. */
static void cerrar_paquete(void)
{
    s32 i;

    if (sPaqueteArchivo >= 0)
        Sonido_ArchivoCerrar(sPaqueteArchivo);
    sPaqueteArchivo = -1;
    for (i = 0; i < FLUJOS; i++)
        if (sFlujos[i].en_paquete)
            sFlujos[i].archivo = -1;
}

static void olvidar_paquete(void)
{
    cerrar_paquete();
    sPaqueteLeido = sPaqueteNoHay = 0;
}

/* 1 si está abierto y con las fichas leídas; 0 si no hay que contar con él; -1 si la tarjeta no responde. */
static s32 abrir_paquete(void)
{
    char ruta[sizeof sCarpeta + 48];
    s32 tam = -1, n;

    if (sPaqueteNoHay)
        return 0;
    if (sPaqueteArchivo >= 0)
        return 1;
    if (!Mods_Ruta(ruta, sizeof ruta, "voces.bin"))
        Rutas_De(ruta, sizeof ruta, sCarpeta, "voces.bin");
    n = Sonido_ArchivoAbrir(ruta, &tam);
    if (n == SONIDO_NO_EXISTE) {        /* si la tarjeta está volviendo, el archivo suelto tampoco aparece, y se reintenta */
        sPaqueteNoHay = !Sonido_Despertando();
        return 0;
    }
    if (n < 0)
        return -1;
    sPaqueteArchivo = n;
    if (sPaqueteLeido)
        return 1;
    n = Sonido_ArchivoLeer(sPaqueteArchivo, 0, &sPaquete, sizeof sPaquete);
    if (tam < 0 || n < 0) {
        cerrar_paquete();
        return -1;
    }
    sPaqueteTam = tam;
    if (n < 8 || memcmp(&sPaquete, "VOZ1", 4) != 0 || sPaquete.n > VOCES_MAX || (u32)n < 8 + sPaquete.n * sizeof(Ficha)) {
        fallo(0, "bin", "voces.bin incompleto o de otra clase");
        cerrar_paquete();
        sPaqueteNoHay = 1;
        return 0;
    }
    sPaqueteLeido = 1;
    return 1;
}

static const Ficha *buscar_voz(s32 id)
{
    u32 desde = 0, hasta = sPaqueteLeido ? sPaquete.n : 0, medio;

    while (desde < hasta) {             /* van de menor a mayor */
        medio = (desde + hasta) / 2;
        if (sPaquete.ficha[medio].id == (u32)id)
            return &sPaquete.ficha[medio];
        if (sPaquete.ficha[medio].id < (u32)id)
            desde = medio + 1;
        else
            hasta = medio;
    }
    return NULL;
}

/* Lo último de una petición, si no hay otra. */
static void acabar(Flujo *f, s32 estado)
{
    u32 antes = Sonido_Bloquear();

    if (f->serie == f->serie_lector)
        f->estado = estado;
    Sonido_Soltar(antes);
    cerrar(f);
    f->leido_todo = 1;
}

static s32 leer_cabecera(CabeceraAdx *c, const u8 *b, u32 tam)
{
    u32 muestras = be32(b + 0xC);

    c->datos = be16(b + 2) + 4;
    c->canales = b[7];
    c->hz = be32(b + 8);
    if (be16(b) != 0x8000 || b[4] != 3 || b[5] != 18 || b[6] != 4 || c->canales < 1 || c->canales > 2 || b[0x12] != 4
        || b[0x13] != 0 || c->hz == 0 || c->hz > 48000 || muestras == 0 || muestras > 0x10000000)
        return 0;
    c->unidad = 18 * c->canales;
    c->ini = 0;
    c->fin = muestras;
    c->bucle = c->datos >= 0x38 && be32(b + 0x24) != 0;
    if (c->bucle) {
        c->ini = be32(b + 0x28);
        c->fin = be32(b + 0x30);
    }
    if (c->ini >= c->fin || c->fin > muestras || c->datos + (c->fin + 31) / 32 * c->unidad > tam)
        return 0;
    Sonido_CoeficientesAdx(be16(b + 0x10), c->hz, &c->c1, &c->c2);
    return 1;
}

/* Lee lo siguiente en el búfer que toca. El trozo solo pasa al mezclador si la petición sigue en pie. */
static s32 leer_trozo(Flujo *f)
{
    u32 cabe = f->canal != ADX_CH_BGM ? (f->empezado ? BUFER : PRIMERO_VOZ) : f->empezado ? BUFER_MUSICA : BUFER;     /* el primero, corto: empieza antes */
    u32 n = f->fin_datos - f->pos < cabe ? f->fin_datos - f->pos : cabe, antes;
    u32 ini = (f->base + f->pos) & ~(SECTOR - 1), sobra = f->base + f->pos - ini;

    /* al final del archivo vienen menos bytes de los pedidos */
    if (Sonido_ArchivoLeer(f->archivo, ini, f->bufer[f->escribe], (sobra + n + SECTOR - 1) & ~(SECTOR - 1)) < (s32)(sobra + n))
        return 0;
    f->intentos = 0;
    antes = Sonido_Bloquear();
    sCuenta.lecturas++;         /* dentro: Sonido_Anotar, en el hilo del juego, puede entrar en cualquier otro punto */
    if (f->serie == f->serie_lector) {
        f->desde[f->escribe] = sobra;
        f->lleno[f->escribe] = n;
    }
    Sonido_Soltar(antes);
    f->escribe ^= 1;
    f->pos += n;
    if (f->pos >= f->fin_datos) {
        if (f->cab.bucle) {
            f->pos = f->cab.datos + f->cab.ini / 32 * f->cab.unidad;
        } else {
            f->leido_todo = 1;
            cerrar(f);
        }
    }
    return 1;
}

static s32 abrir(Flujo *f, s32 *tam)
{
    char ruta[sizeof sCarpeta + 48];
    const Ficha *ficha;

    f->en_paquete = 0;
    f->base = 0;
    if (f->canal != ADX_CH_BGM) {
        if (abrir_paquete() < 0)
            return -1;
        ficha = buscar_voz(f->id_lector);
        if (ficha != NULL) {
            f->en_paquete = 1;
            f->base = ficha->pos;
            *tam = ficha->tam;
            f->archivo = sPaqueteArchivo;
            return f->archivo;
        }
    }
    ruta_de(ruta, sizeof ruta, f->id_lector, "adx");
    *tam = -1;
    f->archivo = Sonido_ArchivoAbrir(ruta, tam);
    return f->archivo;
}

/* Tras cada fallo de la tarjeta se cierra el archivo y se prueba otra vez más tarde, un número limitado de veces. */
static void reintentar(Flujo *f)
{
    if (f->en_paquete)
        cerrar_paquete();
    cerrar(f);
    f->espera = ENTRE_REINTENTOS;
    if (++f->intentos > REINTENTOS) {
        fallo(f->id_lector, "adx", "no se pudo leer");
        acabar(f, SONIDO_PARADO);
    }
}

/* Con el archivo recién abierto: la cabecera y el primer trozo. */
static void empezar_flujo(Flujo *f, s32 tam)
{
    u8 b[0x40] __attribute__((aligned(64)));
    s32 corto = tam >= 0 && tam < (s32)sizeof b;
    u32 antes;

    if (f->en_paquete) {
        const Ficha *ficha = buscar_voz(f->id_lector);

        corto = corto || ficha->pos > sPaqueteTam || ficha->tam > sPaqueteTam - ficha->pos;     /* a medio copiar */
        memcpy(b, ficha->cabecera, sizeof b);
    } else if (tam < 0 || (!corto && Sonido_ArchivoLeer(f->archivo, 0, b, sizeof b) != (s32)sizeof b)) {
        reintentar(f);
        return;
    }
    /* mientras el estado sea CABECERA el mezclador no toca nada de esto */
    if (corto || !leer_cabecera(&f->cab, b, tam)) {
        fallo(f->id_lector, "adx", "incompleto o no es un ADX");
        acabar(f, SONIDO_TERMINADO);
        return;
    }
    memset(&f->origen, 0, sizeof f->origen);
    memset(f->historia, 0, sizeof f->historia);
    f->escribe = f->lee = f->saltar = f->hay_historia_bucle = f->bloques = 0;
    f->en = f->muestra = 0;
    f->lleno[0] = f->lleno[1] = 0;
    f->pos = f->cab.datos;
    f->fin_datos = f->cab.datos + (f->cab.fin + 31) / 32 * f->cab.unidad;
    f->origen.paso = f->cab.hz * FRACCION / SONIDO_HZ;
    if (!leer_trozo(f)) {
        reintentar(f);
        return;
    }
    f->empezado = 1;
    f->calma = f->canal == ADX_CH_BGM ? 0 : TRAS_EMPEZAR_VOZ;
    antes = Sonido_Bloquear();
    if (f->serie == f->serie_lector) {
        f->ganancia_ahora[0] = f->ganancia[0];
        f->ganancia_ahora[1] = f->ganancia[1];
        f->estado = SONIDO_PREPARADO;
    }
    Sonido_Soltar(antes);
}

static s32 atender(Flujo *f)
{
    s32 tam, r;
    u32 antes;

    if (f->serie != f->serie_lector) {
        cerrar(f);
        antes = Sonido_Bloquear();
        f->serie_lector = f->serie;
        f->id_lector = f->id;
        Sonido_Soltar(antes);
        f->empezado = f->intentos = f->espera = 0;
        f->leido_todo = f->id_lector < 0 || sSinAltavoz;
    }
    if (f->leido_todo)
        return 0;
    if (f->archivo < 0) {           /* al empezar, tras dormir la consola, o tras un fallo de la tarjeta */
        if (f->espera > 0) {
            f->espera--;
            return 0;
        }
        r = abrir(f, &tam);
        if (r == SONIDO_NO_EXISTE && !f->empezado && !Sonido_Despertando()) {
            fallo(f->id_lector, "adx", "falta");
            acabar(f, SONIDO_TERMINADO);
            return 0;
        }
        if (r < 0) {
            reintentar(f);
            return 0;
        }
        if (!f->empezado) {
            empezar_flujo(f, tam);
            return 1;
        }
        antes = Sonido_Bloquear();
        sCuenta.reaperturas++;      /* se sigue por la misma posición */
        Sonido_Soltar(antes);
        f->calma = 0;
    }
    if (f->calma > 0) {
        f->calma--;
        return 0;
    }
    if (f->lleno[f->escribe] != 0)
        return 0;
    if (leer_trozo(f))
        return 1;
    reintentar(f);
    return 0;
}

/* Lee dos datos que cambian los hilos del sonido: da igual que sean de un momento antes. */
s32 Sonido_MusicaLlena(void)
{
    const Flujo *f = &sFlujos[0];

    if (f->id < 0 || f->pausado || f->leido_todo || (f->estado != SONIDO_PREPARADO && f->estado != SONIDO_SONANDO))
        return 1;
    return f->lleno[0] != 0 && f->lleno[1] != 0 && f->en < f->lleno[f->lee] / 2;
}

s32 Sonido_Leer(void)
{
    s32 i, hecho = 0;

    if (sSuspendido)
        return 0;
    if (sReanudar) {
        sPaciencia = TRAS_REANUDAR;
        sReanudar = sPausa = 0;
        cerrar_paquete();
        for (i = 0; i < FLUJOS; i++) {
            cerrar(&sFlujos[i]);
            sFlujos[i].intentos = sFlujos[i].espera = 0;
        }
    }
    if (sPausa > 0) {
        sPausa--;
        return 0;
    }
    if (sPaciencia > 0)
        sPaciencia--;
    for (i = 0; i < FLUJOS; i++)
        hecho |= atender(&sFlujos[i]);
    return hecho;
}

void Sonido_CerrarArchivos(void)
{
    s32 i;

    cerrar_paquete();
    for (i = 0; i < FLUJOS; i++)
        cerrar(&sFlujos[i]);
}

/* ---- En el mezclador ---- */

static s32 mas_adx(void *p)
{
    Flujo *f = p;
    const CabeceraAdx *c = &f->cab;
    const u8 *b;
    u32 ch;

    if (f->muestra >= c->fin) {
        if (!c->bucle)
            return FIN;
        f->muestra = c->ini & ~31u;
        f->saltar = c->ini & 31;
        memcpy(f->historia, f->historia_bucle, sizeof f->historia);
    }
    if (f->lleno[f->lee] == 0)
        return VACIO;
    if (!f->hay_historia_bucle && f->muestra == (c->ini & ~31u)) {
        memcpy(f->historia_bucle, f->historia, sizeof f->historia);
        f->hay_historia_bucle = 1;
    }
    b = f->bufer[f->lee] + f->desde[f->lee] + f->en;
    for (ch = 0; ch < c->canales; ch++)
        if (!Sonido_BloqueAdx(b + 18 * ch, c->c1, c->c2, f->historia[ch], f->origen.pcm, ch))
            return FIN;
    f->en += c->unidad;
    if (f->en >= f->lleno[f->lee]) {
        f->lleno[f->lee] = 0;
        f->lee ^= 1;
        f->en = 0;
    }
    f->origen.i = f->saltar;
    f->origen.n = c->fin - f->muestra < 32 ? c->fin - f->muestra : 32;
    f->saltar = 0;
    f->muestra += 32;
    return HAY;
}

static void mezclar_flujo(Flujo *f, s32 *acum, s32 n)
{
    s32 hasta[2] = { f->ganancia[0], f->ganancia[1] }, por_que = HAY;

    if (f->pausado)
        return;
    switch (f->estado) {
    case SONIDO_PREPARADO:
    case SONIDO_SONANDO:
        mezclar(&f->origen, mas_adx, f, acum, n, f->ganancia_ahora, hasta, &por_que);
        f->ganancia_ahora[0] = hasta[0];
        f->ganancia_ahora[1] = hasta[1];
        if (por_que == VACIO)
            sCuenta.huecos++;
        if (por_que == FIN) {
            f->estado = SONIDO_ACABANDO;
            f->bloques = 0;
        }
        break;
    }
}

/* Al empezar un bloque. En ese momento el altavoz empieza el bloque anterior, así que lo mezclado en él se oye desde ahora,
 * y lo de dos bloques atrás se ha oído ya entero. */
static void avanzar_estado(Flujo *f)
{
    if (f->estado == SONIDO_PREPARADO && ++f->bloques == 2) {
        f->estado = SONIDO_SONANDO;
    } else if (f->estado == SONIDO_ACABANDO && ++f->bloques == 2) {
        f->estado = SONIDO_TERMINADO;
        if (f->canal != ADX_CH_BGM)
            sCuenta.voces_enteras++;
    }
}

/* ==== El mezclador ==== */

void Sonido_Mezclar(s16 *salida, s32 muestras)
{
    static s32 acum[2 * TROZO];
    s32 i, n, por_que;

    for (i = 0; i < sNPendientes; i++)
        empezar_voz(&sPendientes[i]);
    sNPendientes = 0;
    for (i = 0; i < FLUJOS; i++)
        avanzar_estado(&sFlujos[i]);
    for (; muestras > 0; muestras -= n, salida += 2 * n) {
        n = muestras < TROZO ? muestras : TROZO;
        memset(acum, 0, sizeof acum);
        for (i = 0; i < VOCES; i++) {
            Voz *v = &sVoces[i];

            if (v->activa && mezclar(&v->origen, mas_vag, v, acum, n, v->ganancia, v->ganancia, &por_que) < n)
                v->activa = 0;
        }
        for (i = 0; i < FLUJOS; i++)
            mezclar_flujo(&sFlujos[i], acum, n);
        for (i = 0; i < 2 * n; i++)
            salida[i] = recortar(acum[i]);
    }
}
