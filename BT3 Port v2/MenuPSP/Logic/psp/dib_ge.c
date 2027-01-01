/* dib.h con el GE de la PSP.
 *
 * Cuadro: la CPU arma la lista k mientras el GE dibuja la k - 1. Al terminar, espera a que el GE acabe la k - 1, pide que se
 * muestre en el siguiente retrazo y envía la k. Con tres búferes de pantalla no hay que esperar a que se muestre: el de la k
 * es el de hace tres cuadros, y entre dos cambios pasa siempre un retrazo como mínimo.
 *
 * Los vértices van en la propia lista, que sceGu escribe sin pasar por la caché. */
#define PSP_LEGACY_TYPES_DEFINED        /* los tipos u8, s32... son los del juego (port_compat.h) */
#include <pspdisplay.h>
#include <pspge.h>
#include <pspgu.h>
#include <pspkernel.h>

#include <stdio.h>
#include <string.h>

#include "ajustes.h"
#include "battle/col_c.h"
#include "dib.h"
#include "dib_ge.h"
#include "programa.h"
#include "depura.h"
#include "filtro.h"
#include "recoloca.h"
#include "sys/gfxm_b_b.h"
#include "sys/gfxm_c.h"
#include "trozos.h"

#define LISTA_BYTES (256 * 1024)
#define LISTA_TOPE (LISTA_BYTES / 10 * 9)       /* lo que queda sobra para un dibujo con todos sus cambios de estado */
/* Con técnicas, la lista solo lleva órdenes y los vértices van detrás. Estos sí pasan por la caché: se vuelca entera al terminar */
#define MANDOS_BYTES (128 * 1024)
#define MANDOS_TOPE (MANDOS_BYTES - 8 * 1024)
#define VERTICES_MAX ((LISTA_BYTES - MANDOS_BYTES) / (s32)sizeof(Vertice))
#define PASO 512                                /* píxeles por fila de los búferes de pantalla */
#define BUFER_BYTES (PASO * REC_ALTO * 4)
#define BUFERES 3
#define VRAM_SIN_CACHE 0x44000000
#define DATOS 0x60                              /* de los paquetes exportados: píxeles y paleta */
#define PSMT8 0x13                              /* formatos de TEX0 */
#define PSMT4 0x14

#define FORMATO_VERTICE (GU_TEXTURE_32BITF | GU_COLOR_8888 | GU_VERTEX_32BITF | GU_TRANSFORM_3D)
typedef struct {
    f32 u, v;
    u32 color;
    f32 x, y, z;
} Vertice;

/* El registro abre y cierra un archivo: cada aviso sale una sola vez. */
#define AVISAR(...)                     \
    do {                                \
        static s32 dicho;               \
        if (!dicho) {                   \
            dicho = 1;                  \
            Registro(__VA_ARGS__);      \
        }                               \
    } while (0)

static u32 sListas[2][LISTA_BYTES / 4] __attribute__((aligned(64)));

static s32 sIniciado;
static s32 sEnCuadro;                   /* entre Dib_EmpezarCuadro y Dib_TerminarCuadro */
static s32 sLlena;                      /* la lista de este cuadro pasó del tope */
static s32 sLista;                      /* la que arma la CPU */
static s32 sBufer;                      /* el del cuadro que arma la CPU */
static s32 sRecorte[4];                 /* en coordenadas del original */

static s32 sPendiente;                  /* hay un cuadro enviado que aún no se ha mostrado */
static s32 sBuferEnviado;
static u32 sVsyncsEnviado;
static s32 sSeguido;                    /* el enviado salió detrás de otro, sin un Dib_Esperar del programa en medio */
static u32 sCambio;                     /* retrazo en el que se pidió el último cambio de búfer */

static u32 sInicioCpu, sEnvio;
static volatile u32 sFin;
static volatile s32 sAcabado;
static u32 sQuads, sTexturas;
static DibMedida sMedida;

static u32 sTecnicas = DIB_TODO, sTecnicasPedidas = DIB_TODO;
static u32 sCuadro;                     /* cuadros empezados */
static u32 sVelo, sVeloEnviado;
static u32 sMarca;

static void (*sUtilidad)(void);
static s32 sUtilidadDibuja;
static const volatile u32 *sVigilado;
static u32 sVigiladoCpu, sVigiladoGe;   /* lo que valía al empezar */
static volatile u32 sVigiladoFin;

/* Rectángulos con el mismo estado, que se mandan en una sola orden */
static struct {
    Vertice *vertices;                  /* los de este cuadro */
    s32 usados, desde;                  /* y los que faltan por mandar */
} sLote;

/* Lo que el GE tiene puesto en este cuadro. */
static struct {
    s32 textura;                        /* 1 con textura, 0 sin ella, -1 sin saber */
    s32 repetir;
    s32 mezcla;
    s32 caja[4];
    const u8 *pixeles, *paleta;
    u32 formato;
} sPuesto;

/* ---- Arranque y cierre ---- */

/* En la interrupción de FINISH: la hora exacta, aunque la CPU siga ocupada con el cuadro siguiente. */
static void ge_fin(int id)
{
    (void)id;
    sFin = sceKernelGetSystemTimeLow();
    sVigiladoFin = sVigilado != NULL ? *sVigilado : 0;
    sAcabado = 1;
}

void Dib_Vigilar(const volatile u32 *contador)
{
    sVigilado = contador;
}

void Dib_Utilidad(void (*paso)(void), s32 dibuja)
{
    sUtilidad = paso;
    sUtilidadDibuja = dibuja;
}

static u32 vigilado(void)
{
    return sVigilado != NULL ? *sVigilado : 0;
}

void Dib_Tecnicas(u32 cuales)
{
    sTecnicasPedidas = cuales;
}

static u32 *pixeles_bufer(s32 bufer)
{
    return (u32 *)(VRAM_SIN_CACHE + bufer * BUFER_BYTES);
}

s32 Dib_Iniciar(void)
{
    s32 r;

    if (sIniciado)
        return 0;
    /* ninguna línea de la caché puede volcarse más tarde encima de las listas */
    sceKernelDcacheWritebackInvalidateAll();
    memset(pixeles_bufer(0), 0, BUFERES * BUFER_BYTES);
    r = sceGuInit();
    if (r < 0) {
        Registro("sceGuInit devolvio 0x%08X", (unsigned)r);
        return r;
    }
    sceGuSetCallback(GU_CALLBACK_FINISH, ge_fin);
    /* sceGuClear toma de aquí el formato */
    sceGuStart(GU_DIRECT, sListas[0]);
    sceGuDrawBuffer(GU_PSM_8888, (void *)0, PASO);
    sceGuFinish();
    sceGuSync(GU_SYNC_FINISH, GU_SYNC_WAIT);

    sceDisplaySetMode(0, REC_ANCHO, REC_ALTO);
    sceDisplaySetFrameBuf(pixeles_bufer(BUFERES - 1), PASO, PSP_DISPLAY_PIXEL_FORMAT_8888, PSP_DISPLAY_SETBUF_IMMEDIATE);
    sCambio = sceDisplayGetVcount();
    sLista = sBufer = 0;
    sBuferEnviado = BUFERES - 1;
    sPendiente = sEnCuadro = 0;
    memset(&sMedida, 0, sizeof sMedida);
    sInicioCpu = sceKernelGetSystemTimeLow();
    sIniciado = 1;
    return 0;
}

void Dib_Cerrar(void)
{
    if (!sIniciado)
        return;
    sIniciado = 0;
    if (sEnCuadro) {
        sceGuFinish();                  /* la lista a medias no se envía */
        sEnCuadro = 0;
    }
    Dib_Esperar();
    sceGuSync(GU_SYNC_FINISH, GU_SYNC_WAIT);
    sceGuTerm();
    /* La pantalla se queda enseñando uno de los búferes hasta que otro programa ponga el suyo, y puede ser uno con un menú de antes.
     * La VRAM entera a negro, por fuera de la caché: ya no la usa nadie. */
    memset((void *)(0x40000000 | (u32)sceGeEdramGetAddr()), 0, sceGeEdramGetSize());
}

const DibMedida *Dib_Medida(void)
{
    return &sMedida;
}

/* ---- Rectángulos ---- */

static void cerrar_lote(void)
{
    s32 n = sLote.usados - sLote.desde;

    if (n > 0)
        sceGuDrawArray(GU_SPRITES, FORMATO_VERTICE, n, NULL, sLote.vertices + sLote.desde);
    sLote.desde = sLote.usados;
}

static inline void rectangulo(const Trozo *t, u32 color)
{
    Vertice *s = sLote.vertices + sLote.usados;

    s[0] = (Vertice){ t->u0, t->v0, color, t->x0, t->y0, 0.0f };
    s[1] = (Vertice){ t->u1, t->v1, color, t->x1, t->y1, 0.0f };
    sLote.usados += 2;
}

/* ---- Texturas en la memoria de vídeo ---- */

/* Lo que queda detrás de los búferes de pantalla. El GE lee de ahí más deprisa que de la memoria principal, y sin competir con la
 * CPU ni con la tarjeta. Se quedan las primeras que caben: las que se usan en todos los cuadros no se mueven. */
#define VRAM_BYTES (2 * 1024 * 1024)
#define TROZO_VRAM (32 * 1024)
#define TROZOS_VRAM ((VRAM_BYTES - BUFERES * BUFER_BYTES) / TROZO_VRAM)
#define COPIA_MAX 4                     /* trozos por cuadro */
#define CUADROS_EN_USO 3                /* uno se arma, otro se dibuja; y uno de margen */

static struct {
    const u8 *pixeles;                  /* NULL: nada que valga */
    s32 trozos;                         /* los que ocupa, contando este */
    u32 ultimo;                         /* cuadro en que se usó */
} sVram[TROZOS_VRAM];
static s32 sCopiados;                   /* en este cuadro */
#define PROFUNDIDAD_BYTES (PASO * REC_ALTO * 2)
#define PAGINA_BYTES (DIB_PAGINA_ANCHO * DIB_PAGINA_ALTO * 2)
static s32 sTrozos = TROZOS_VRAM;       /* los que quedan para texturas */

static u8 *direccion_vram(s32 trozo)
{
    return (u8 *)VRAM_SIN_CACHE + BUFERES * BUFER_BYTES + trozo * TROZO_VRAM;
}

/* Las texturas pueden cambiar: hay que copiarlas otra vez. Los sitios usados hace poco siguen ocupados. */
static void olvidar_vram(void)
{
    s32 i;

    for (i = 0; i < TROZOS_VRAM; i++)
        sVram[i].pixeles = NULL;
}

void Dib_Despertar(void)
{
    olvidar_vram();
}

/* De dónde tiene que leer el GE. leidos: téxeles que se leen de ella en este dibujo. */
static const u8 *en_vram(const u8 *pixeles, s32 bytes, s32 texeles, f32 leidos)
{
    s32 n = (bytes + TROZO_VRAM - 1) / TROZO_VRAM, i, k;

    if (!(sTecnicas & DIB_VRAM) || bytes < TROZO_VRAM)
        return pixeles;
    for (i = 0; i < TROZOS_VRAM; i++)
        if (sVram[i].pixeles == pixeles) {
            for (k = 0; k < n; k++)
                sVram[i + k].ultimo = sCuadro;
            return direccion_vram(i);
        }
    if (leidos * 2 < texeles || sCopiados + n > COPIA_MAX)
        return pixeles;
    for (i = 0; i + n <= sTrozos; i++) {
        for (k = 0; k < n && (sVram[i + k].ultimo == 0 || sCuadro - sVram[i + k].ultimo >= CUADROS_EN_USO); k++)
            ;
        if (k == n)
            break;
        i += k;
    }
    if (i + n > sTrozos)
        return pixeles;
    /* la que empezara antes y siguiera hasta aquí, y las que empiecen dentro, dejan de valer */
    for (k = 0; k < i + n; k++)
        if (sVram[k].pixeles != NULL && k + sVram[k].trozos > i)
            sVram[k].pixeles = NULL;
    memcpy(direccion_vram(i), pixeles, bytes);
    sCopiados += n;
    sVram[i].pixeles = pixeles;
    sVram[i].trozos = n;
    for (k = 0; k < n; k++)
        sVram[i + k].ultimo = sCuadro;
    return direccion_vram(i);
}

/* ---- Cuadro ---- */

/* Todo el estado se pone en cada cuadro: no depende de lo que dejara el anterior ni otro programa. */
static void estado_comun(void)
{
    static const s32 APAGADOS[] = {
        GU_ALPHA_TEST, GU_DEPTH_TEST, GU_STENCIL_TEST, GU_CULL_FACE, GU_DITHER, GU_FOG, GU_CLIP_PLANES, GU_LIGHTING,
        GU_LINE_SMOOTH, GU_COLOR_TEST, GU_COLOR_LOGIC_OP,
    };
    static const ScePspFMatrix4 IDENTIDAD = {
        { 1, 0, 0, 0 }, { 0, 1, 0, 0 }, { 0, 0, 1, 0 }, { 0, 0, 0, 1 },
    };
    /* Ortográfica: x, y en píxeles de la PSP. El área de visión mide 512 x 512 y no 480 x 272 para que todos los factores
     * sean potencias de dos: el GE trabaja con 24 bits, y así un borde en un píxel entero cae justo en él. */
    static const ScePspFMatrix4 PROYECCION = {
        { 1.0f / 256, 0, 0, 0 }, { 0, -1.0f / 256, 0, 0 }, { 0, 0, 1, 0 }, { -1, 1, 0, 1 },
    };
    u32 i;

    sceGuDrawBufferList(GU_PSM_8888, (void *)(sBufer * BUFER_BYTES), PASO);
    sceGuOffset(2048 - 256, 2048 - 256);
    sceGuViewport(2048, 2048, 512, 512);
    sceGuDepthRange(0, 65535);
    sceGuDepthMask(GU_TRUE);
    sceGuPixelMask(0);
    for (i = 0; i < sizeof APAGADOS / sizeof APAGADOS[0]; i++)
        sceGuDisable(APAGADOS[i]);
    sceGuEnable(GU_SCISSOR_TEST);
    sceGuEnable(GU_BLEND);
    sceGuShadeModel(GU_SMOOTH);
    sceGuSetMatrix(GU_PROJECTION, &PROYECCION);
    sceGuSetMatrix(GU_VIEW, &IDENTIDAD);
    sceGuSetMatrix(GU_MODEL, &IDENTIDAD);
    sceGuTexFunc(GU_TFX_MODULATE, GU_TCC_RGBA);
    sceGuTexFilter(GU_LINEAR, GU_LINEAR);
    sceGuTexLevelMode(GU_TEXTURE_CONST, 0.0f);
    sceGuTexMapMode(GU_TEXTURE_COORDS, 0, 0);
    sceGuTexOffset(0.0f, 0.0f);
    sceGuClutMode(GU_PSM_8888, 0, 0xFF, 0);

    memset(&sPuesto, 0xFF, sizeof sPuesto);
}

/* El recorte del GE, en píxeles de la PSP, con x1 e y1 fuera. */
static void poner_caja(s32 x0, s32 y0, s32 x1, s32 y1)
{
    s32 *c = sPuesto.caja;

    if (c[0] == x0 && c[1] == y0 && c[2] == x1 && c[3] == y1)
        return;
    cerrar_lote();
    c[0] = x0;
    c[1] = y0;
    c[2] = x1;
    c[3] = y1;
    sceGuScissor(x0, y0, x1 - x0, y1 - y0);
}

void Dib_EmpezarCuadro(void)
{
    if (!sIniciado || sEnCuadro)
        return;
    if (!Rec_Equilibrado()) {
        AVISAR("dib_ge: el cuadro anterior dejo un clip o un anclaje abierto");
        Rec_Reiniciar();
    }
    Dib_Recorte(0, 0, DIB_ANCHO, DIB_ALTO);
    sEnCuadro = 1;
    sLlena = 0;
    sQuads = sTexturas = 0;
    sTecnicas = sTecnicasPedidas;
    sCuadro++;
    sCopiados = 0;
    sVelo = 0;
    sLote.vertices = (Vertice *)((u8 *)sListas[sLista] + MANDOS_BYTES);
    sLote.usados = sLote.desde = 0;
    sceGuStart(GU_SEND, sListas[sLista]);
    estado_comun();
    poner_caja(0, 0, REC_ANCHO, REC_ALTO);
    sceGuClearColor(0xFF000000);
    sceGuClear(GU_COLOR_BUFFER_BIT | GU_FAST_CLEAR_BIT);
}

static void esperar_y_mostrar(void)
{
    u32 pasados;

    if (sPendiente) {
        sceGuSync(GU_SYNC_SEND, GU_SYNC_WAIT);
        if (!sAcabado) {
            sFin = sceKernelGetSystemTimeLow();
            sVigiladoFin = vigilado();
        }
        sMedida.ge_us = sFin - sEnvio;
        sMedida.ge_vigilado = (sVigiladoGe & 1) || sVigiladoFin != sVigiladoGe;
        sMedida.ge_velo = sVeloEnviado;
        while (sceDisplayGetVcount() - sCambio < sVsyncsEnviado)
            sceDisplayWaitVblankStart();
        sceDisplaySetFrameBuf(pixeles_bufer(sBuferEnviado), PASO, PSP_DISPLAY_PIXEL_FORMAT_8888,
                              PSP_DISPLAY_SETBUF_NEXTFRAME);
        pasados = sceDisplayGetVcount() - sCambio;
        sCambio += pasados;
        if (sSeguido)
            sMedida.cuadros_perdidos += pasados - sVsyncsEnviado;
        sPendiente = 0;
    }
}

static void olvidar_textos(void);

const u32 *Dib_Esperar(void)
{
    esperar_y_mostrar();
    olvidar_vram();
    olvidar_textos();
    sMedida.esperas++;
    sMedida.espera_en = sceKernelGetSystemTimeLow();
    return pixeles_bufer(sBuferEnviado);
}

static void dibujar_marca(void);
static void dibujar_franjas(void);

void Dib_Marca(u32 rgba)
{
    sMarca = rgba;
}

static char sAviso[48];
static s32 sAvisoCuadros;

void Programa_Aviso(const char *texto, s32 cuadros)
{
    sAvisoCuadros = texto != NULL ? cuadros : 0;
    if (texto != NULL)
        snprintf(sAviso, sizeof sAviso, "%s", texto);
}

void Dib_TerminarCuadro(s32 vsyncs)
{
    s32 seguido = sPendiente;
    s32 r;

    if (!sEnCuadro)
        return;
    dibujar_franjas();
    dibujar_marca();
    cerrar_lote();
    Filtro_Dibujar(gAjustes.filtro, pixeles_bufer(sBufer));
    if (gAjustes.depura)
        Depura_Dibujar(sMedida.cpu_us > sMedida.ge_us ? sMedida.cpu_us : sMedida.ge_us);
    if (sAvisoCuadros > 0) {
        sAvisoCuadros--;
        Depura_Aviso(sAviso);
    }
    sceGuFinish();
    sEnCuadro = 0;
    /* Las texturas se cargan con la CPU. La caché es de 16 KB: volcarla entera cuesta menos que saber cuáles son nuevas */
    sceKernelDcacheWritebackAll();
    sMedida.cpu_us = sceKernelGetSystemTimeLow() - sInicioCpu;
    sMedida.cpu_vigilado = (sVigiladoCpu & 1) || vigilado() != sVigiladoCpu;
    sMedida.quads = sQuads;
    sMedida.texturas = sTexturas;
    sMedida.velo = sVelo;

    esperar_y_mostrar();
    if (sUtilidad != NULL && !sUtilidadDibuja)      /* el GE ha acabado el cuadro anterior y aún no tiene este */
        sUtilidad();
    sAcabado = 0;
    sVigiladoGe = vigilado();
    sEnvio = sceKernelGetSystemTimeLow();
    r = sceGuSendList(GU_TAIL, sListas[sLista], NULL);
    sMedida.envio_us = sceKernelGetSystemTimeLow() - sEnvio;
    if (r < 0) {
        AVISAR("dib_ge: el GE no acepta la lista: 0x%08X", (unsigned)r);
        /* no hay cuadro que mostrar, y el siguiente Dib_Esperar no esperaría: sin esto el juego iría sin freno */
        do
            sceDisplayWaitVblankStart();
        while (--vsyncs > 0);
    } else {
        sPendiente = 1;
        sSeguido = seguido;
        sVeloEnviado = sVelo;
        sVsyncsEnviado = vsyncs > 1 ? vsyncs : 1;
        sBuferEnviado = sBufer;
        sBufer = (sBufer + 1) % BUFERES;
        sLista ^= 1;
    }
    if (sUtilidad != NULL && sUtilidadDibuja) {
        if (sPendiente)
            sceGuSync(GU_SYNC_SEND, GU_SYNC_WAIT);
        sUtilidad();
    }
    sVigiladoCpu = vigilado();
    sInicioCpu = sceKernelGetSystemTimeLow();
}

/* ---- Estado de cada dibujo ---- */

static void poner_mezcla(u32 flags)
{
    s32 mezcla = flags & (FLASH_QUAD_ADD | FLASH_QUAD_SUB);

    if (sPuesto.mezcla == mezcla)
        return;
    cerrar_lote();
    sPuesto.mezcla = mezcla;
    if (mezcla == 0)
        sceGuBlendFunc(GU_ADD, GU_SRC_ALPHA, GU_ONE_MINUS_SRC_ALPHA, 0, 0);
    else        /* la resta inversa es fondo - dibujo */
        sceGuBlendFunc(mezcla & FLASH_QUAD_ADD ? GU_ADD : GU_REVERSE_SUBTRACT, GU_SRC_ALPHA, GU_FIX, 0, 0xFFFFFF);
}

/* Con textura, el doble de fragmento: en la PS2 0x80 es 1,0 y en el GE lo es 0xFF. Solo dobla el color, no el alfa. */
static void poner_modo(s32 textura)
{
    if (sPuesto.textura == textura)
        return;
    cerrar_lote();
    sPuesto.textura = textura;
    sceGuSetStatus(GU_TEXTURE_2D, textura);
    sceGuSetStatus(GU_FRAGMENT_2X, textura);
}

/* formato: los bits 20 a 33 de TEX0 */
static void poner_textura(const u8 *pixeles, const u8 *paleta, u32 formato, s32 repetir)
{
    s32 t8 = (formato & 0x3F) == PSMT8;
    s32 ancho = 1 << (formato >> 6 & 0xF);
    s32 alto = 1 << (formato >> 10 & 0xF);

    poner_modo(1);
    if (sPuesto.paleta != paleta || sPuesto.formato != formato || sPuesto.pixeles != pixeles || sPuesto.repetir != repetir) {
        cerrar_lote();
        sTexturas++;
    }
    if (sPuesto.paleta != paleta || sPuesto.formato != formato) {
        sPuesto.paleta = paleta;
        sceGuClutLoad(t8 ? 256 / 8 : 16 / 8, paleta);
    }
    if (sPuesto.pixeles != pixeles || sPuesto.formato != formato) {
        sPuesto.pixeles = pixeles;
        sPuesto.formato = formato;
        sceGuTexMode(t8 ? GU_PSM_T8 : GU_PSM_T4, 0, 0, GU_TRUE);
        sceGuTexImage(0, ancho, alto, ancho, pixeles);
        sceGuTexScale(1.0f / ancho, 1.0f / alto);       /* u, v van en téxeles */
    }
    if (sPuesto.repetir != repetir) {
        sPuesto.repetir = repetir;
        sceGuTexWrap(repetir ? GU_REPEAT : GU_CLAMP, repetir ? GU_REPEAT : GU_CLAMP);
    }
}

/* ---- Dibujos ---- */

static s32 hay_sitio(void)
{
    if (!sEnCuadro || sLlena)
        return 0;
    if (sTecnicas == 0 ? sceGuCheckList() <= LISTA_TOPE
                       : sceGuCheckList() <= MANDOS_TOPE && sLote.usados + 2 * TROZOS_MAX <= VERTICES_MAX)
        return 1;
    sLlena = 1;
    AVISAR("dib_ge: lista llena, %d bytes y %u dibujos: el resto del cuadro no se dibuja", sceGuCheckList(),
           (unsigned)sQuads);
    return 0;
}

/* El recorte de la PSP. 0 si está vacío. Un texto son cientos de dibujos seguidos con el mismo, y calcularlo son ocho divisiones. */
static s32 recortar(s32 c[4])
{
    static s32 de[4], caja[4], vale;
    static Anclaje con;
    Anclaje a = Rec_Actual();

    if (!vale || a != con || de[0] != sRecorte[0] || de[1] != sRecorte[1] || de[2] != sRecorte[2] || de[3] != sRecorte[3]) {
        Rec_Caja(a, sRecorte[0], sRecorte[1], sRecorte[2], sRecorte[3], &caja[0], &caja[1], &caja[2], &caja[3]);
        memcpy(de, sRecorte, sizeof de);
        con = a;
        vale = 1;
    }
    c[0] = caja[0];
    c[1] = caja[1];
    c[2] = caja[2];
    c[3] = caja[3];
    return c[0] < c[2] && c[1] < c[3];
}

/* Pone el recorte. 0 si estos vértices, ya en la PSP, no tocan la pantalla o no caben en la lista. */
static s32 visible(const DibVert sal[4], const s32 c[4])
{
    f32 x0, y0, x1, y1;
    s32 i;

    if (!hay_sitio())
        return 0;
    x0 = x1 = sal[0].x;
    y0 = y1 = sal[0].y;
    for (i = 1; i < 4; i++) {
        x0 = sal[i].x < x0 ? sal[i].x : x0;
        x1 = sal[i].x > x1 ? sal[i].x : x1;
        y0 = sal[i].y < y0 ? sal[i].y : y0;
        y1 = sal[i].y > y1 ? sal[i].y : y1;
    }
    if (!(x0 < REC_ANCHO && x1 > 0 && y0 < REC_ALTO && y1 > 0))
        return 0;
    poner_caja(c[0], c[1], c[2], c[3]);
    return 1;
}

static s32 colocar(const DibVert ent[4], DibVert sal[4])
{
    s32 c[4];

    if (!recortar(c))
        return 0;
    Rec_Vertices(Rec_Actual(), 0, ent, sal);
    return visible(sal, c);
}

static u32 color_ge(const s32 rgba[4])
{
    u32 alfa = (rgba[3] & 0xFF) * 2;

    return (rgba[0] & 0xFF) | (rgba[1] & 0xFF) << 8 | (rgba[2] & 0xFF) << 16 | (alfa < 0xFF ? alfa : 0xFF) << 24;
}

static void emitir(const DibVert v[4], const s32 rgba[4], u32 flags)
{
    Vertice *s;
    u32 color[2];
    s32 i;

    color[0] = color[1] = color_ge(rgba);
    if (flags & DIB_ES_DEGRADADO) {
        const s32 izq[4] = { rgba[0], rgba[1], rgba[2], flags >> 8 & 0xFF }, der[4] = { rgba[0], rgba[1], rgba[2], flags >> 16 & 0xFF };

        color[0] = color_ge(izq);
        color[1] = color_ge(der);
    }
    poner_mezcla(flags);
    cerrar_lote();
    s = sceGuGetMemory(4 * sizeof *s);
    for (i = 0; i < 4; i++) {
        s[i].u = v[i].u;
        s[i].v = v[i].v;
        s[i].color = color[i & 1];
        s[i].x = v[i].x;
        s[i].y = v[i].y;
        s[i].z = 0.0f;
    }
    sceGuDrawArray(GU_TRIANGLE_STRIP, FORMATO_VERTICE, 4, NULL, s);
    sQuads++;
}

static s32 tiene_marca(const void *entrada)
{
    u32 marca;

    memcpy(&marca, (const u8 *)entrada + 0x28, 4);
    return marca == DIB_MARCA;
}

/* Los bits 20 a 33 de TEX0, o 0 si no es algo que el exportador haya podido dejar. */
static u32 formato_valido(const void *pix, const void *clut, const u8 *pixeles, const u8 *paleta, u64 tex0)
{
    u32 formato = (u32)(tex0 >> 20) & 0x3FFF;
    u32 psm = formato & 0x3F;

    if (!tiene_marca(pix) || !tiene_marca(clut)) {
        AVISAR("dib_ge: textura sin la marca PSP1 (%p, %p): no se dibuja", pix, clut);
        return 0;
    }
    if (pixeles == (const u8 *)DATOS || paleta == (const u8 *)DATOS || ((u32)pixeles & 15) || ((u32)paleta & 15) ||
        (psm != PSMT8 && psm != PSMT4) || (formato >> 6 & 0xF) > 9 || (formato >> 10 & 0xF) > 9) {
        AVISAR("dib_ge: textura %p no valida (pixeles %p, paleta %p, formato 0x%X): no se dibuja", pix, pixeles, paleta,
               (unsigned)formato);
        return 0;
    }
    return formato;
}

/* Un dibujo, o una de sus piezas, con los vértices ya en la PSP. */
static void pieza(const u8 *pixeles, const u8 *paleta, u32 formato, const DibVert sal[4], const s32 rgba[4], u32 flags)
{
    const Ocupacion *ocu = (const Ocupacion *)(pixeles - DATOS);
    Trozo trozos[TROZOS_MAX];
    s32 repetir = (flags & FLASH_QUAD_REPEAT) != 0, n = -1, i;
    s32 ancho = 1 << (formato >> 6 & 0xF), alto = 1 << (formato >> 10 & 0xF);
    f32 leidos = 0;

    if ((sTecnicas & (DIB_COLUMNAS | DIB_RECORTAR)) && !(flags & DIB_ES_DEGRADADO)) {
        n = Trozos_Cortar(sal, sPuesto.caja, ancho, alto, repetir, sTecnicas & DIB_COLUMNAS ? TROZO_COLUMNA : 0,
                          sTecnicas & DIB_RECORTAR ? ocu : NULL, trozos);
        if (n == 0)
            return;
    }
    for (i = 0; i < n; i++)
        leidos += (trozos[i].u1 - trozos[i].u0) * (trozos[i].v1 - trozos[i].v0);
    if (n < 0)
        leidos = (sal[3].u - sal[0].u) * (sal[3].v - sal[0].v);
    leidos = leidos < 0 ? -leidos : leidos;
    poner_textura(en_vram(pixeles, (formato & 0x3F) == PSMT8 ? ancho * alto : ancho * alto / 2, ancho * alto, leidos), paleta,
                  formato, repetir);
    if (n < 0) {
        emitir(sal, rgba, flags);
        return;
    }
    poner_mezcla(flags);
    for (i = 0; i < n; i++)
        rectangulo(&trozos[i], color_ge(rgba));
    sQuads++;
}

/* La máscara va en el alfa de la pantalla, que para el GE es la plantilla. Los umbrales son los de FlashDraw_MaskQuad, 0x3C de 0x80,
 * con el alfa de la PSP, de 0 a 255. */
static void mascara(u32 flags)
{
    cerrar_lote();
    if (flags & FLASH_QUAD_MASK_SET) {
        sceGuClearStencil(0);
        sceGuClear(GU_STENCIL_BUFFER_BIT | GU_FAST_CLEAR_BIT);
        sceGuPixelMask(0x00FFFFFF);
        sceGuStencilFunc(GU_ALWAYS, 0xFF, 0xFF);
        sceGuStencilOp(GU_KEEP, GU_KEEP, GU_REPLACE);
    } else {
        sceGuStencilFunc(GU_EQUAL, 0xFF, 0xFF);
        sceGuStencilOp(GU_KEEP, GU_KEEP, GU_KEEP);
    }
    sceGuAlphaFunc(GU_GREATER, 0x78, 0xFF);
    sceGuEnable(GU_ALPHA_TEST);
    sceGuEnable(GU_STENCIL_TEST);
}

void Dib_Textura(const struct TexEntry *pix, const struct TexEntry *clut, const DibVert v[4], const s32 rgba[4],
                 u32 flags)
{
    const u8 *pixeles, *paleta;
    DibVert sal[REC_PIEZAS][4];
    u32 formato;
    s32 c[4], n, i;

    if (pix == NULL || clut == NULL) {
        AVISAR("dib_ge: textura nula: no se dibuja");
        return;
    }
    pixeles = (const u8 *)pix->pix + DATOS;
    paleta = (const u8 *)clut->clut + DATOS;
    formato = formato_valido(pix, clut, pixeles, paleta, pix->tex0);
    if (formato == 0 || (sTecnicas != 0 && rgba[3] == 0) || !recortar(c))
        return;
    n = Rec_Piezas(Rec_Actual(), flags, v, sal);
    if (flags & (FLASH_QUAD_MASK | FLASH_QUAD_MASK_SET))
        mascara(flags);
    for (i = 0; i < n; i++)
        if (visible(sal[i], c))
            pieza(pixeles, paleta, formato, sal[i], rgba, flags);
    if (flags & (FLASH_QUAD_MASK | FLASH_QUAD_MASK_SET)) {
        cerrar_lote();
        sceGuDisable(GU_ALPHA_TEST);
        sceGuDisable(GU_STENCIL_TEST);
        sceGuPixelMask(0);
    }
}

/* ---- Textos repetidos ---- */

#define TEXTOS 4                        /* a la vez no hay más de tres: el mensaje, y el título y el texto de una pregunta */
#define TEXTO_HOJAS 3                   /* las dos fuentes del juego y la del idioma */
#define TEXTO_LETRAS 1000               /* con contorno; uno más largo se dibuja siempre entero */

static struct {
    u8 clave[DIB_CLAVE];
    s32 tam;                            /* de la clave; 0: nada que valga */
    s32 tam_pedido;                     /* lo que será tam cuando acabe de guardarse */
    s32 n;
    u32 ultimo;                         /* cuadro en que se usó */
    struct { const u8 *pixeles, *paleta; u32 formato; } hoja[TEXTO_HOJAS];
    s32 hojas;
    s32 caja[4];
    Vertice vertices[2 * TEXTO_LETRAS]; /* ya colocados y con su color */
    u8 cual[TEXTO_LETRAS];              /* la hoja y su subpaleta: hoja * 4 + subpaleta */
} sTextos[TEXTOS];
static s32 sGraba = -1;                 /* el que se está guardando, o -1 */
static s32 sGrabaDesde;                 /* dónde empieza en sLote.vertices */

static void olvidar_textos(void)
{
    s32 i;

    for (i = 0; i < TEXTOS; i++)
        sTextos[i].tam = 0;
    sGraba = -1;
}

s32 Dib_TextoEmpezar(const void *clave, s32 tam)
{
    s32 i, k, j, viejo = 0;

    sGraba = -1;
    if (!(sTecnicas & DIB_LETRAS) || tam <= 0 || tam > DIB_CLAVE || !hay_sitio())
        return 0;
    for (i = 0; i < TEXTOS; i++) {
        if (sTextos[i].tam == tam && memcmp(sTextos[i].clave, clave, tam) == 0)
            break;
        if (sTextos[i].ultimo < sTextos[viejo].ultimo)
            viejo = i;
    }
    if (i == TEXTOS) {
        sGraba = viejo;
        sGrabaDesde = sLote.usados;
        sTextos[viejo].tam = 0;
        sTextos[viejo].n = sTextos[viejo].hojas = 0;
        sTextos[viejo].ultimo = sCuadro;
        memcpy(sTextos[viejo].clave, clave, tam);
        sTextos[viejo].tam_pedido = tam;
        return 0;
    }
    sTextos[i].ultimo = sCuadro;
    if (sTextos[i].n == 0)
        return 1;
    if (sLote.usados + 2 * (sTextos[i].n + TROZOS_MAX) > VERTICES_MAX)
        return 0;                       /* que lo dibuje letra a letra hasta donde quepa */
    poner_caja(sTextos[i].caja[0], sTextos[i].caja[1], sTextos[i].caja[2], sTextos[i].caja[3]);
    poner_mezcla(0);
    for (k = 0; k < sTextos[i].n; k = j) {
        const s32 cual = sTextos[i].cual[k];

        for (j = k + 1; j < sTextos[i].n && sTextos[i].cual[j] == cual; j++)
            ;
        poner_textura(sTextos[i].hoja[cual / 4].pixeles, sTextos[i].hoja[cual / 4].paleta + cual % 4 * 0x40, sTextos[i].hoja[cual / 4].formato, 0);
        memcpy(sLote.vertices + sLote.usados, sTextos[i].vertices + 2 * k, 2 * (j - k) * sizeof(Vertice));
        sLote.usados += 2 * (j - k);
    }
    sQuads += sTextos[i].n;
    return 1;
}

/* Una letra del texto que se guarda, recién puesta en la lista. */
static void grabar_letra(const u8 *pixeles, const u8 *paleta, u32 formato, s32 subpaleta)
{
    s32 n = sTextos[sGraba].n, h;

    for (h = 0; h < sTextos[sGraba].hojas && sTextos[sGraba].hoja[h].pixeles != pixeles; h++)
        ;
    if (n >= TEXTO_LETRAS || h >= TEXTO_HOJAS) {
        sGraba = -1;
        return;
    }
    if (h == sTextos[sGraba].hojas) {
        sTextos[sGraba].hoja[h].pixeles = pixeles;
        sTextos[sGraba].hoja[h].paleta = paleta;
        sTextos[sGraba].hoja[h].formato = formato;
        sTextos[sGraba].hojas = h + 1;
    }
    sTextos[sGraba].cual[n] = h * 4 + subpaleta;
    sTextos[sGraba].n = n + 1;
}

void Dib_TextoAcabar(void)
{
    s32 n;

    if (sGraba < 0)
        return;
    n = sTextos[sGraba].n;
    if (!sLlena && sLote.usados == sGrabaDesde + 2 * n) {       /* si no, había algo más que letras */
        memcpy(sTextos[sGraba].vertices, sLote.vertices + sGrabaDesde, 2 * n * sizeof(Vertice));
        memcpy(sTextos[sGraba].caja, sPuesto.caja, sizeof sPuesto.caja);
        sTextos[sGraba].tam = sTextos[sGraba].tam_pedido;
    }
    sGraba = -1;
}

/* Las letras son la mayor parte de los dibujos: un texto con contorno lleva nueve por letra, y con una pregunta encima de otro texto
 * pasan de 1500. Lo que no cambia de una a otra (la fuente comprobada, el recorte) se calcula una vez. 0: hay que ir por el camino largo. */
static s32 letra_deprisa(const struct FontTex *tex, s32 subpaleta, const DibVert v[4], const s32 rgba[4])
{
    static const struct FontTex *fuente;
    static const u8 *pixeles, *paleta;
    static u32 formato, cuadro;
    Anclaje a = Rec_Actual();
    s32 c[4];
    Trozo t;

    if (tex == NULL || !Rec_Simple(a))
        return 0;
    if (tex != fuente || cuadro != sCuadro) {
        fuente = NULL;
        pixeles = (const u8 *)tex->pixelsPtr + DATOS;
        paleta = (const u8 *)tex->clutPtr + DATOS;
        formato = formato_valido(tex, tex, pixeles, paleta, tex->tex0);
        if (formato == 0)
            return 1;
        fuente = tex;
        cuadro = sCuadro;
    }
    if (rgba[3] == 0 || !recortar(c))
        return 1;
    Rec_Punto(a, v[0].x, v[0].y, &t.x0, &t.y0);
    Rec_Punto(a, v[3].x, v[3].y, &t.x1, &t.y1);
    if (!(t.x0 < REC_ANCHO && t.x1 > 0 && t.y0 < REC_ALTO && t.y1 > 0) || !hay_sitio())
        return 1;
    poner_caja(c[0], c[1], c[2], c[3]);
    t.u0 = v[0].u - 0.5f;
    t.v0 = v[0].v - 0.5f;
    t.u1 = v[3].u - 0.5f;
    t.v1 = v[3].v - 0.5f;
    poner_textura(pixeles, paleta + subpaleta * 0x40, formato, 0);
    poner_mezcla(0);
    rectangulo(&t, color_ge(rgba));
    sQuads++;
    if (sGraba >= 0)
        grabar_letra(pixeles, paleta, formato, subpaleta);
    return 1;
}

void Dib_Letra(const struct FontTex *tex, s32 subpaleta, const DibVert v[4], const s32 rgba[4])
{
    const u8 *pixeles, *paleta;
    DibVert sal[4];
    u32 formato;
    s32 i;

    if ((sTecnicas & DIB_LETRAS) && letra_deprisa(tex, subpaleta, v, rgba))
        return;
    sGraba = -1;                        /* por el camino largo no se guarda */
    if (tex == NULL) {
        AVISAR("dib_ge: fuente nula: no se dibuja");
        return;
    }
    pixeles = (const u8 *)tex->pixelsPtr + DATOS;
    paleta = (const u8 *)tex->clutPtr + DATOS;
    formato = formato_valido(tex, tex, pixeles, paleta, tex->tex0);
    if (formato == 0 || (sTecnicas != 0 && rgba[3] == 0) || !colocar(v, sal))
        return;
    /* Las letras traen medio téxel de más porque la PS2 toma la textura en la esquina de cada píxel; el GE, en el centro */
    for (i = 0; i < 4; i++) {
        sal[i].u -= 0.5f;
        sal[i].v -= 0.5f;
    }
    poner_textura(pixeles, paleta + subpaleta * 0x40, formato, 0);
    if (sTecnicas & DIB_LETRAS) {       /* siempre son rectángulos derechos */
        const Trozo t = { sal[0].u, sal[0].v, sal[0].x, sal[0].y, sal[3].u, sal[3].v, sal[3].x, sal[3].y };

        poner_mezcla(0);
        rectangulo(&t, color_ge(rgba));
        sQuads++;
        return;
    }
    emitir(sal, rgba, 0);
}

void Dib_Plano(const f32 pt[4][2], const s32 rgba[4], u32 flags)
{
    DibVert v[4];
    s32 i;

    for (i = 0; i < 4; i++) {
        v[i].x = pt[i][0];
        v[i].y = pt[i][1];
        v[i].u = v[i].v = 0.0f;
    }
    if (!colocar(v, v))
        return;
    poner_modo(0);
    emitir(v, rgba, flags);
}

void Dib_Recorte(s32 x0, s32 y0, s32 x1, s32 y1)
{
    sRecorte[0] = x0;
    sRecorte[1] = y0;
    sRecorte[2] = x1;
    sRecorte[3] = y1;
}

void Dib_Imagen(const u32 *pixeles, s32 fila, s32 x)
{
    if (!sEnCuadro)
        return;
    cerrar_lote();
    sceGuCopyImage(GU_PSM_8888, x, 0, REC_ANCHO, REC_ALTO, fila, (void *)pixeles, 0, 0, PASO, pixeles_bufer(sBufer));
    sceGuTexSync();
}

void Dib_ImagenLlena(const u32 *pixeles, s32 fila, s32 x, s32 ancho)
{
    typedef struct { f32 u, v, x, y, z; } Punto;
    enum { TIRAS = 15 };                /* de 32 columnas: el GE lee la textura por bloques */
    Punto *p;
    s32 i;

    if (!sEnCuadro)
        return;
    cerrar_lote();
    p = sceGuGetMemory(TIRAS * 2 * sizeof *p);
    for (i = 0; i < TIRAS; i++) {
        const f32 a = (f32)(REC_ANCHO * i) / TIRAS, b = (f32)(REC_ANCHO * (i + 1)) / TIRAS;

        p[2 * i] = (Punto){ x + a * ancho / REC_ANCHO, 0, a, 0, 0 };
        p[2 * i + 1] = (Punto){ x + b * ancho / REC_ANCHO, REC_ALTO, b, REC_ALTO, 0 };
    }
    sceGuScissor(0, 0, REC_ANCHO, REC_ALTO);
    sceGuEnable(GU_TEXTURE_2D);
    sceGuDisable(GU_BLEND);
    sceGuDisable(GU_FRAGMENT_2X);
    sceGuTexFunc(GU_TFX_REPLACE, GU_TCC_RGB);
    sceGuTexMode(GU_PSM_8888, 0, 0, GU_FALSE);
    sceGuTexImage(0, 512, 512, fila, pixeles);
    sceGuTexWrap(GU_CLAMP, GU_CLAMP);
    sceGuDrawArray(GU_SPRITES, GU_TEXTURE_32BITF | GU_VERTEX_32BITF | GU_TRANSFORM_2D, TIRAS * 2, NULL, p);
    /* lo que se da por puesto en los demás dibujos (estado_comun) */
    sceGuEnable(GU_BLEND);
    sceGuTexFunc(GU_TFX_MODULATE, GU_TCC_RGBA);
    memset(&sPuesto, 0xFF, sizeof sPuesto);
}

void Dib_3DReservar(s32 si)
{
    Dib_Esperar();
    sTrozos = si ? (VRAM_BYTES - PROFUNDIDAD_BYTES - PAGINA_BYTES - BUFERES * BUFER_BYTES) / TROZO_VRAM : TROZOS_VRAM;
}

s32 Dib_3DEmpezar(void)
{
    if (!sEnCuadro || sTrozos == TROZOS_VRAM)
        return 0;
    cerrar_lote();
    sceGuDepthBuffer((void *)(VRAM_BYTES - PROFUNDIDAD_BYTES), PASO);
    sceGuOffset(2048 - REC_ANCHO / 2, 2048 - REC_ALTO / 2);
    sceGuViewport(2048, 2048, REC_ANCHO, REC_ALTO);
    sceGuDepthRange(65535, 0);
    sceGuDepthFunc(GU_GEQUAL);
    sceGuDepthMask(GU_FALSE);
    sceGuEnable(GU_DEPTH_TEST);
    sceGuEnable(GU_TEXTURE_2D);
    sceGuScissor(0, 0, REC_ANCHO, REC_ALTO);
    sceGuClearDepth(0);
    sceGuClearStencil(0);
    sceGuClear(GU_DEPTH_BUFFER_BIT | GU_STENCIL_BUFFER_BIT | GU_FAST_CLEAR_BIT);
    sceGuPixelMask(0xFF000000);
    return 1;
}

void Dib_3DAcabar(void)
{
    sceGuDisable(GU_FRAGMENT_2X);
    sceGuTexScale(1.0f, 1.0f);
    sceGuTexWrap(GU_CLAMP, GU_CLAMP);
    sceGuBlendFunc(GU_ADD, GU_SRC_ALPHA, GU_ONE_MINUS_SRC_ALPHA, 0, 0);
    estado_comun();
    poner_caja(0, 0, REC_ANCHO, REC_ALTO);
}

const void *Dib_3DAhora(void)
{
    return pixeles_bufer(sBufer);
}

const void *Dib_3DPagina(void)
{
    return (const u8 *)VRAM_SIN_CACHE + VRAM_BYTES - PROFUNDIDAD_BYTES - PAGINA_BYTES;
}

void Dib_3DEnPagina(s32 bits)
{
    if (bits == 32) {
        sceGuDrawBufferList(GU_PSM_8888, (void *)(VRAM_BYTES - PROFUNDIDAD_BYTES - PAGINA_BYTES), DIB_PAGINA_ANCHO / 2);
        sceGuScissor(0, 0, DIB_PAGINA_ANCHO / 2, DIB_PAGINA_ALTO);
    } else if (bits == 16) {
        sceGuDrawBufferList(GU_PSM_5650, (void *)(VRAM_BYTES - PROFUNDIDAD_BYTES - PAGINA_BYTES), DIB_PAGINA_ANCHO);
        sceGuScissor(0, 0, DIB_PAGINA_ANCHO, DIB_PAGINA_ALTO);
    } else {
        sceGuDrawBufferList(GU_PSM_8888, (void *)(sBufer * BUFER_BYTES), PASO);
        sceGuScissor(0, 0, REC_ANCHO, REC_ALTO);
    }
}

const void *Dib_3DAnterior(void)
{
    return pixeles_bufer(sBuferEnviado);
}

void Dib_Velo(u32 rgba)
{
    static const DibVert PANTALLA[4] = {
        { 0, 0, 0, 0 }, { REC_ANCHO, 0, 0, 0 }, { 0, REC_ALTO, 0, 0 }, { REC_ANCHO, REC_ALTO, 0, 0 },
    };
    const s32 color[4] = { rgba & 0xFF, rgba >> 8 & 0xFF, rgba >> 16 & 0xFF, rgba >> 24 };

    if (!hay_sitio())
        return;
    sVelo = 1;
    poner_caja(0, 0, REC_ANCHO, REC_ALTO);
    poner_modo(0);
    emitir(PANTALLA, color, 0);
}

/* Los menús en 4:3 (ajustes.h): lo que sobra a los lados, en negro y encima de todo */
static void dibujar_franjas(void)
{
    static const DibVert FRANJAS[2][4] = {
        { { 0, 0, 0, 0 }, { REC_FRANJA, 0, 0, 0 }, { 0, REC_ALTO, 0, 0 }, { REC_FRANJA, REC_ALTO, 0, 0 } },
        { { REC_ANCHO - REC_FRANJA, 0, 0, 0 }, { REC_ANCHO, 0, 0, 0 }, { REC_ANCHO - REC_FRANJA, REC_ALTO, 0, 0 }, { REC_ANCHO, REC_ALTO, 0, 0 } },
    };
    const s32 color[4] = { 0, 0, 0, 0x80 };
    s32 i;

    for (i = 0; gRec43 == 1 && i < 2 && hay_sitio(); i++) {
        poner_caja(0, 0, REC_ANCHO, REC_ALTO);
        poner_modo(0);
        emitir(FRANJAS[i], color, 0);
    }
}

static void dibujar_marca(void)
{
    static const DibVert MARCA[4] = {
        { REC_ANCHO - 12, REC_ALTO - 12, 0, 0 }, { REC_ANCHO - 4, REC_ALTO - 12, 0, 0 },
        { REC_ANCHO - 12, REC_ALTO - 4, 0, 0 }, { REC_ANCHO - 4, REC_ALTO - 4, 0, 0 },
    };
    const s32 color[4] = { sMarca & 0xFF, sMarca >> 8 & 0xFF, sMarca >> 16 & 0xFF, sMarca >> 24 };

    if (sMarca == 0 || !hay_sitio())
        return;
    poner_caja(0, 0, REC_ANCHO, REC_ALTO);
    poner_modo(0);
    emitir(MARCA, color, 0);
}
