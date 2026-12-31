/* Prueba de dib_ge.c en la PSP o en PPSSPP, sin datos del juego: dibuja, lee el búfer de pantalla y lo compara con lo que
 * daría la PS2, calculado aquí aparte. Deja el resultado en resultado.txt, junto al EBOOT, y en la pantalla.
 *
 * Todo lo que se dibuja en los cuadros de comparar se dibuja también en sRef, con enteros y en la escala de la PS2. */
#define PSP_LEGACY_TYPES_DEFINED
#include <pspdebug.h>
#include <pspdisplay.h>
#include <pspge.h>
#include <pspgu.h>
#include <pspkernel.h>
#include <psppower.h>
#include <pspsdk.h>

#include <malloc.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "battle/col_c.h"
#include "dib.h"
#include "dib_ge.h"
#include "programa.h"
#include "recoloca.h"
#include "sys/gfxm_b_b.h"
#include "sys/gfxm_c.h"
#include "trozos.h"

PSP_MODULE_INFO("BT3MENUPRUEBA", 0, 1, 0);
PSP_MAIN_THREAD_ATTR(PSP_THREAD_ATTR_USER | PSP_THREAD_ATTR_VFPU);
PSP_HEAP_SIZE_KB(1024);

#define DIFERENCIA 3            /* por canal */
#define GRIS 0x80
#define N_LISTA_LLENA 5000

static FILE *sSalida;
static s32 sFallos, sHechas;
static s32 sAvisosLista, sAvisosMarca, sAvisosRechazo, sAvisosOtros;

/* ---- Salida ---- */

static void escribir(const char *formato, ...)
{
    va_list args;

    if (sSalida == NULL)
        return;
    va_start(args, formato);
    vfprintf(sSalida, formato, args);
    va_end(args);
    fputs("\r\n", sSalida);
}

static void anotar(const char *nombre, s32 bien, const char *formato, ...)
{
    char detalle[160];
    va_list args;

    va_start(args, formato);
    vsnprintf(detalle, sizeof detalle, formato, args);
    va_end(args);
    escribir("%s %-31s %s", bien ? "PASS" : "FAIL", nombre, detalle);
    sHechas++;
    sFallos += !bien;
}

void Registro(const char *formato, ...)
{
    char linea[200];
    va_list args;

    va_start(args, formato);
    vsnprintf(linea, sizeof linea, formato, args);
    va_end(args);
    escribir("     registro: %s", linea);
    if (strstr(linea, "lista llena"))
        sAvisosLista++;
    else if (strstr(linea, "sin la marca"))
        sAvisosMarca++;
    else if (strstr(linea, "no acepta la lista"))
        sAvisosRechazo++;
    else
        sAvisosOtros++;
}

/* ---- Referencia: las fórmulas de la PS2 ---- */

static u8 sRef[REC_ALTO][REC_ANCHO][3];

static s32 tope(s32 v)
{
    return v < 0 ? 0 : v > 255 ? 255 : v;
}

/* Cv = ((A - B) * alfa >> 7) + D, con 0x80 = 1,0 */
static void ref_punto(s32 x, s32 y, const s32 c[4], u32 flags)
{
    s32 i;

    for (i = 0; i < 3; i++) {
        s32 d = sRef[y][x][i];

        if (flags & FLASH_QUAD_ADD)
            d += c[i] * c[3] >> 7;
        else if (flags & FLASH_QUAD_SUB)
            d += -c[i] * c[3] >> 7;
        else
            d += (c[i] - d) * c[3] >> 7;
        sRef[y][x][i] = tope(d);
    }
}

static void ref_plano(s32 x0, s32 y0, s32 x1, s32 y1, const s32 c[4], u32 flags)
{
    s32 x, y;

    for (y = y0; y < y1; y++)
        for (x = x0; x < x1; x++)
            ref_punto(x, y, c, flags);
}

/* ---- Texturas inventadas, en el formato del exportador ---- */

typedef struct {
    s32 log_ancho, log_alto;    /* de 1 << n */
    s32 bits;                   /* 8 o 4 */
    u8 indice[64][64];
    s32 paleta[256][4];         /* en la escala de la PS2 */
    u8 *pixeles, *clut;         /* paquetes: los datos, en + 0x60 */
    TexEntry entrada;
    FontTex fuente;
} Textura;

static Textura sT8, sT4, sLisa, sLetra, sCambia;

static u64 tex0(const Textura *t)
{
    return (u64)(t->bits == 8 ? 0x13 : 0x14) << 20 | (u64)t->log_ancho << 26 | (u64)t->log_alto << 30;
}

static void *paquete(s32 bytes)
{
    void *p = memalign(16, 0x60 + bytes);

    memset(p, 0xEE, 0x60 + bytes);
    return p;
}

/* Otra vez con la misma textura: escribe encima, en las mismas direcciones. */
static void empaquetar(Textura *t, s32 n_colores)
{
    s32 ancho = 1 << t->log_ancho, alto = 1 << t->log_alto;
    s32 fila = ancho * t->bits / 8;
    u32 marca = DIB_MARCA;
    s32 x, y, i;

    if (t->pixeles == NULL) {
        t->pixeles = paquete(fila * alto);
        t->clut = paquete(n_colores * 4);
    }
    memset(t->pixeles + 0x60, 0, fila * alto);
    for (y = 0; y < alto; y++)
        for (x = 0; x < ancho; x++) {
            s32 b = x * t->bits / 8;
            /* bloques de 16 bytes x 8 filas */
            u8 *p = t->pixeles + 0x60 + (y / 8 * (fila / 16) + b / 16) * 128 + y % 8 * 16 + b % 16;

            *p |= t->bits == 8 ? t->indice[y][x] : (t->indice[y][x] & 15) << (x & 1) * 4;
        }
    for (i = 0; i < n_colores; i++) {
        u8 *c = t->clut + 0x60 + i * 4;

        c[0] = t->paleta[i][0];
        c[1] = t->paleta[i][1];
        c[2] = t->paleta[i][2];
        c[3] = tope(t->paleta[i][3] * 2);
    }
    t->entrada.pix = t->pixeles;
    t->entrada.clut = t->clut;
    t->entrada.pixSize = fila * alto + 0x80;
    t->entrada.tex0 = t->fuente.tex0 = tex0(t);
    t->fuente.pixelsPtr = (s32)t->pixeles;
    t->fuente.clutPtr = (s32)t->clut;
    memcpy(t->entrada.unk28, &marca, 4);
    memcpy(t->fuente.unk28, &marca, 4);
}

static void hacer_texturas(void)
{
    s32 x, y, i;

    sT8.log_ancho = sT4.log_ancho = sLetra.log_ancho = 6;
    sT8.log_alto = sT4.log_alto = sLetra.log_alto = 5;
    sLisa.log_ancho = sLisa.log_alto = 4;
    sT8.bits = sLisa.bits = 8;
    sT4.bits = sLetra.bits = 4;
    for (y = 0; y < 32; y++)
        for (x = 0; x < 64; x++) {
            sT8.indice[y][x] = x * 7 + y * 13 + x * y;
            sT4.indice[y][x] = (x * 5 + y * 3 + x * y / 4) & 15;
            sLetra.indice[y][x] = (x + y * 3) & 15;
        }
    for (i = 0; i < 256; i++) {
        sT8.paleta[i][0] = i * 37 & 0xFF;
        sT8.paleta[i][1] = (i * 91 + 40) & 0xFF;
        sT8.paleta[i][2] = 255 - i;
        sT8.paleta[i][3] = i % 5 == 0 ? 0x40 : 0x80;
        sLisa.paleta[i][0] = 0x90;
        sLisa.paleta[i][1] = 0x50;
        sLisa.paleta[i][2] = 0x20;
        sLisa.paleta[i][3] = 0x80;
    }
    for (i = 0; i < 16; i++) {
        sT4.paleta[i][0] = i * 17;
        sT4.paleta[i][1] = i * 85 & 0xFF;
        sT4.paleta[i][2] = 255 - i * 17;
        sT4.paleta[i][3] = 0x80;
    }
    /* letras: gris 0x80 y el dibujo en el alfa; la tercera de las cuatro paletas, distinta de las demás */
    for (i = 0; i < 64; i++) {
        sLetra.paleta[i][0] = sLetra.paleta[i][1] = sLetra.paleta[i][2] = 0x80;
        sLetra.paleta[i][3] = i / 16 == 2 ? (i & 15) * 8 : (15 - (i & 15)) * 8;
    }
    empaquetar(&sT8, 256);
    empaquetar(&sLisa, 256);
    empaquetar(&sT4, 16);
    empaquetar(&sLetra, 64);
}

/* ---- Dibujar en los dos sitios, en píxeles de la PSP ---- */

/* Inversas de ANC_IZQUIERDA, que está puesto en todos los cuadros de comparar */
static f32 orig_x(f32 px)
{
    return px * 24.0f / 17.0f;
}

static f32 orig_y(f32 py)
{
    return py * 28.0f / 17.0f;
}

static void esquinas(DibVert v[4], f32 x0, f32 y0, f32 x1, f32 y1, f32 u0, f32 v0)
{
    s32 i;

    for (i = 0; i < 4; i++) {
        v[i].x = orig_x(i & 1 ? x1 : x0);
        v[i].y = orig_y(i & 2 ? y1 : y0);
        v[i].u = i & 1 ? u0 + (x1 - x0) : u0;
        v[i].v = i & 2 ? v0 + (y1 - y0) : v0;
    }
}

static void plano_ge(f32 x0, f32 y0, f32 x1, f32 y1, const s32 c[4], u32 flags)
{
    DibVert v[4];
    f32 pt[4][2];
    s32 i;

    esquinas(v, x0, y0, x1, y1, 0, 0);
    for (i = 0; i < 4; i++) {
        pt[i][0] = v[i].x;
        pt[i][1] = v[i].y;
    }
    Dib_Plano((const f32(*)[2])pt, c, flags);
}

static void plano(s32 x, s32 y, s32 ancho, s32 alto, const s32 c[4], u32 flags)
{
    plano_ge(x, y, x + ancho, y + alto, c, flags);
    ref_plano(x, y, x + ancho, y + alto, c, flags);
}

static s32 envolver(s32 n, s32 total, u32 flags)
{
    if (flags & FLASH_QUAD_REPEAT)
        return n & (total - 1);
    return n < 0 ? 0 : n >= total ? total - 1 : n;
}

/* Un téxel por píxel, con u0, v0 en la esquina. color: 0x80 = 1,0, como el alfa */
static void ref_textura(const Textura *t, s32 x0, s32 y0, s32 ancho, s32 alto, s32 u0, s32 v0, const s32 c[4], u32 flags,
                        s32 paleta)
{
    s32 x, y, i;

    for (y = 0; y < alto; y++)
        for (x = 0; x < ancho; x++) {
            s32 iu = envolver(u0 + x, 1 << t->log_ancho, flags), iv = envolver(v0 + y, 1 << t->log_alto, flags);
            const s32 *texel = t->paleta[paleta * 16 + t->indice[iv][iu]];
            s32 color[4];

            for (i = 0; i < 4; i++)
                color[i] = tope(texel[i] * c[i] >> 7);
            ref_punto(x0 + x, y0 + y, color, flags);
        }
}

static void textura(const Textura *t, s32 x, s32 y, s32 ancho, s32 alto, s32 u0, s32 v0, const s32 c[4], u32 flags)
{
    DibVert v[4];

    esquinas(v, x, y, x + ancho, y + alto, u0, v0);
    Dib_Textura(&t->entrada, &t->entrada, v, c, flags);
    ref_textura(t, x, y, ancho, alto, u0, v0, c, flags, 0);
}

/* ---- Comparar ---- */

static const u32 *sPixeles;

static void comparar(const char *nombre, s32 x0, s32 y0, s32 ancho, s32 alto)
{
    s32 peor = -1, px = 0, py = 0, malos = 0;
    s32 x, y, i;
    const u8 *e;
    u32 o;

    for (y = y0; y < y0 + alto; y++)
        for (x = x0; x < x0 + ancho; x++) {
            s32 mayor = 0;

            o = sPixeles[y * 512 + x];
            for (i = 0; i < 3; i++) {
                s32 d = abs((s32)(o >> i * 8 & 0xFF) - sRef[y][x][i]);

                mayor = d > mayor ? d : mayor;
            }
            malos += mayor > DIFERENCIA;
            if (mayor > peor) {
                peor = mayor;
                px = x;
                py = y;
            }
        }
    e = sRef[py][px];
    o = sPixeles[py * 512 + px];
    anotar(nombre, malos == 0, "peor en (%d, %d): esperado %02X%02X%02X obtenido %02X%02X%02X dif %d; malos %d de %d",
           (int)px, (int)py, e[0], e[1], e[2], (unsigned)(o & 0xFF), (unsigned)(o >> 8 & 0xFF),
           (unsigned)(o >> 16 & 0xFF), (int)peor, (int)malos, (int)(ancho * alto));
}

/* ---- Cuadros ---- */

static const s32 ALFAS[3] = { 0x20, 0x40, 0x80 };
static const u32 MODOS[3] = { 0, FLASH_QUAD_ADD, FLASH_QUAD_SUB };
static const char *const MODO[3] = { "normal", "suma", "resta" };
static const s32 BLANCO[4] = { 0x80, 0x80, 0x80, 0x80 };

static void empezar_sin_fondo(void)
{
    memset(sRef, 0, sizeof sRef);
    Dib_EmpezarCuadro();
    Rec_Fijar(ANC_IZQUIERDA);
}

static void empezar(void)
{
    static const s32 FONDO[4] = { GRIS, GRIS, GRIS, 0x80 };

    empezar_sin_fondo();
    plano(0, 0, REC_ANCHO, REC_ALTO, FONDO, 0);
}

static void terminar(void)
{
    Rec_Quitar();
    Dib_TerminarCuadro(1);
}

/* Devuelve cuántos dibujos deben salir */
static s32 cuadro_a(void)
{
    static const s32 LETRA[4] = { 0xFF, 0xFF, 0xFF, 0x80 };
    static const s32 CAJA[4] = { 0x20, 0xC0, 0xF0, 0x80 };
    static TexEntry sin_marca;
    DibVert v[4];
    s32 i, j;

    empezar();
    for (j = 0; j < 3; j++)
        for (i = 0; i < 3; i++) {
            const s32 c[4] = { 0xE0, 0x60, 0x20, ALFAS[i] };
            const s32 ct[4] = { 0xC0, 0x80, 0x40, ALFAS[i] };

            plano(8 + i * 32, 8 + j * 32, 24, 24, c, MODOS[j]);
            textura(&sLisa, 112 + i * 32, 8 + j * 32, 24, 24, 0, 0, ct, MODOS[j]);
        }
    textura(&sT8, 216, 8, 64, 32, 0, 0, BLANCO, 0);
    textura(&sT4, 288, 8, 64, 32, 0, 0, BLANCO, 0);

    /* como el juego: medio téxel de más, blanco 0xFF y una de las cuatro paletas */
    esquinas(v, 360, 8, 380, 32, 8 + 0.5f, 4 + 0.5f);
    Dib_Letra(&sLetra.fuente, 2, v, LETRA);
    ref_textura(&sLetra, 360, 8, 20, 24, 8, 4, LETRA, 0, 2);

    /* 14 * 24 = 336 -> 238, 16 * 24 -> 272; 3 * 28 = 84 -> 51, 5 * 28 -> 85 */
    Dib_Recorte(336, 84, 384, 140);
    plano_ge(225, 45, 290, 95, CAJA, 0);
    ref_plano(238, 51, 272, 85, CAJA, 0);
    Dib_Recorte(100, 100, 100, 200);
    plano_ge(225, 45, 290, 95, CAJA, 0);
    Dib_Recorte(0, 0, DIB_ANCHO, DIB_ALTO);

    textura(&sT4, 8, 112, 112, 48, -24, -8, BLANCO, FLASH_QUAD_REPEAT);
    textura(&sT4, 128, 112, 96, 48, -16, -8, BLANCO, 0);

    /* medio píxel a la derecha: cada píxel, la media de dos téxeles. El borde no se compara */
    esquinas(v, 240.5f, 112, 304.5f, 144, 0, 0);
    Dib_Textura(&sT4.entrada, &sT4.entrada, v, BLANCO, 0);
    for (j = 0; j < 32; j++)
        for (i = 1; i < 64; i++) {
            const s32 *a = sT4.paleta[sT4.indice[j][i - 1]], *b = sT4.paleta[sT4.indice[j][i]];
            const s32 c[4] = { (a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2, 0x80 };

            ref_punto(240 + i, 112 + j, c, 0);
        }

    /* sin marca y fuera de la pantalla: no se dibujan */
    sin_marca = sT8.entrada;
    memset(sin_marca.unk28, 0, sizeof sin_marca.unk28);
    esquinas(v, 360, 48, 392, 80, 0, 0);
    Dib_Textura(&sin_marca, &sin_marca, v, BLANCO, 0);
    plano_ge(-40, 10, -1, 50, CAJA, 0);
    plano_ge(481, 10, 500, 50, CAJA, 0);
    plano_ge(10, 273, 50, 300, CAJA, 0);
    terminar();
    return 1 + 18 + 2 + 1 + 1 + 2 + 1;
}

static void comparar_a(const char *cual, s32 detalle)
{
    char nombre[40];
    s32 i, j;

    sPixeles = Dib_Esperar();
    if (detalle) {
        for (j = 0; j < 3; j++)
            for (i = 0; i < 3; i++) {
                snprintf(nombre, sizeof nombre, "plano %s a=%02X", MODO[j], (unsigned)ALFAS[i]);
                comparar(nombre, 8 + i * 32, 8 + j * 32, 24, 24);
            }
        for (j = 0; j < 3; j++)
            for (i = 0; i < 3; i++) {
                snprintf(nombre, sizeof nombre, "textura %s a=%02X", MODO[j], (unsigned)ALFAS[i]);
                comparar(nombre, 112 + i * 32, 8 + j * 32, 24, 24);
            }
        comparar("T8 1:1", 216, 8, 64, 32);
        comparar("T4 1:1", 288, 8, 64, 32);
        comparar("letra", 360, 8, 20, 24);
        comparar("recorte", 220, 41, 76, 60);
        comparar("repetir", 8, 112, 112, 48);
        comparar("fijar al borde", 128, 112, 96, 48);
        comparar("medio pixel", 241, 112, 63, 32);
        comparar("sin marca", 360, 48, 32, 32);
    }
    /* todo menos el dibujo a medio píxel, que tiene dos columnas de borde */
    snprintf(nombre, sizeof nombre, "%s, izquierda", cual);
    comparar(nombre, 0, 0, 240, REC_ALTO);
    snprintf(nombre, sizeof nombre, "%s, derecha", cual);
    comparar(nombre, 305, 0, REC_ANCHO - 305, REC_ALTO);
}

/* El velo cubre la pantalla entera aunque haya recorte y anclaje. */
static void cuadro_velo(void)
{
    static const s32 VELO[4] = { 0xF0, 0x40, 0x10, 0x40 };
    static const s32 CLARO[4] = { 0xE0, 0xD0, 0x30, 0x80 };

    empezar();
    /* el GE se queda con el recorte puesto: 238, 51 a 272, 85, como en cuadro_a */
    Dib_Recorte(336, 84, 384, 140);
    plano_ge(200, 40, 300, 100, CLARO, 0);
    ref_plano(238, 51, 272, 85, CLARO, 0);
    Dib_Velo(0x401040F0);
    ref_plano(0, 0, REC_ANCHO, REC_ALTO, VELO, 0);
    terminar();
    sPixeles = Dib_Esperar();
    comparar("velo", 0, 0, REC_ANCHO, REC_ALTO);
}

/* Sin nada que cubra la pantalla: se ve si Dib_EmpezarCuadro la deja en negro o queda lo del cuadro que hubiera en el
 * búfer. Se llama con los tres búferes ya dibujados, y se comprueban los tres. */
static void cuadros_sin_fondo(void)
{
    static const s32 C[4] = { 0xF0, 0xE0, 0x20, 0x80 };
    char nombre[40];
    s32 i;

    for (i = 0; i < 3; i++) {
        empezar_sin_fondo();
        plano(200, 100, 40, 40, C, 0);
        terminar();
        sPixeles = Dib_Esperar();
        snprintf(nombre, sizeof nombre, "sin fondo, en negro, %d", (int)i + 1);
        comparar(nombre, 0, 0, REC_ANCHO, REC_ALTO);
    }
}

/* Lo que pasa al liberar una pantalla y cargar otra en la misma memoria: las mismas direcciones con otros píxeles y otra
 * paleta. En la PSP real fallaría si quedara algo en la caché de texturas del GE o en la de la CPU. */
static void textura_reutilizada(void)
{
    char nombre[40];
    s32 vuelta, x, y, i;

    sCambia.log_ancho = 6;
    sCambia.log_alto = 5;
    sCambia.bits = 8;
    for (vuelta = 0; vuelta < 3; vuelta++) {
        for (y = 0; y < 32; y++)
            for (x = 0; x < 64; x++)
                sCambia.indice[y][x] = x * (3 + vuelta * 2) + y * 11 + vuelta * 77;
        for (i = 0; i < 256; i++) {
            sCambia.paleta[i][0] = (i * 53 + vuelta * 90) & 0xFF;
            sCambia.paleta[i][1] = (i + vuelta * 60) & 0xFF;
            sCambia.paleta[i][2] = (255 - i * (vuelta + 1)) & 0xFF;
            sCambia.paleta[i][3] = 0x80;
        }
        empaquetar(&sCambia, 256);
        empezar();
        textura(&sCambia, 100, 100, 64, 32, 0, 0, BLANCO, 0);
        terminar();
        sPixeles = Dib_Esperar();
        snprintf(nombre, sizeof nombre, "misma direccion, otra textura %d", (int)vuelta + 1);
        comparar(nombre, 100, 100, 64, 32);
    }
}

/* ---- Las técnicas dan la misma imagen que dibujar una tira por dibujo ---- */

/* Una textura de 512 x 256 a 8 bits como las del juego: dibujos sueltos sobre transparente, con su ocupación delante. */
#define GRANDE_ANCHO 512
#define GRANDE_ALTO 256
static struct {
    u8 *paquete, *clut;
    TexEntry entrada;
} sGrande, sFondo;

static s32 grande_indice(s32 x, s32 y, s32 semilla)
{
    s32 cx = 60 + semilla * 30 + (x / 170) * 170, dx = x - cx, dy = y - 90 - (x / 170) * 40;

    return dx * dx + dy * dy < 2500 ? 1 + ((x * 3 + y * 5 + semilla) & 127) : 0;
}

static void hacer_grande(s32 semilla)
{
    u32 marca = DIB_MARCA;
    s32 x, y, i, k, c, f;
    Ocupacion *o;

    if (sGrande.paquete == NULL) {
        sGrande.paquete = paquete(GRANDE_ANCHO * GRANDE_ALTO);
        sGrande.clut = paquete(1024);
        sFondo.paquete = paquete(128 * 256);
        sFondo.clut = paquete(1024);
    }
    o = (Ocupacion *)sGrande.paquete;
    memset(o, 0, sizeof *o);
    o->marca = OCUPACION_MARCA;
    o->log_ancho = 5;
    o->log_alto = 3;
    for (y = 0; y < GRANDE_ALTO; y++)
        for (x = 0; x < GRANDE_ANCHO; x++) {
            i = grande_indice(x, y, semilla);
            sGrande.paquete[0x60 + (y / 8 * 32 + x / 16) * 128 + y % 8 * 16 + x % 16] = i;
            if (i == 0)
                continue;
            for (k = 0; k < 9; k++) {
                c = ((x + k % 3 - 1) & (GRANDE_ANCHO - 1)) >> 5;
                f = ((y + k / 3 - 1) & (GRANDE_ALTO - 1)) >> 3;
                o->fila[f] |= 1 << c;
            }
        }
    o = (Ocupacion *)sFondo.paquete;
    memset(o, 0xFF, sizeof *o);
    o->marca = OCUPACION_MARCA;
    o->log_ancho = o->log_alto = 3;
    for (i = 0; i < 128 * 256; i++)
        sFondo.paquete[0x60 + i] = i * 7 + (i >> 8) * semilla;
    for (i = 0; i < 1024; i++) {
        sGrande.clut[0x60 + i] = i < 4 ? 0 : (i & 3) == 3 ? 255 - (i >> 2) % 3 * 60 : i * 37;
        sFondo.clut[0x60 + i] = (i & 3) == 3 ? 255 : i * 29;
    }
    sGrande.entrada.pix = sGrande.paquete;
    sGrande.entrada.clut = sGrande.clut;
    sGrande.entrada.tex0 = (u64)0x13 << 20 | (u64)9 << 26 | (u64)8 << 30;
    sFondo.entrada.pix = sFondo.paquete;
    sFondo.entrada.clut = sFondo.clut;
    sFondo.entrada.tex0 = (u64)0x13 << 20 | (u64)7 << 26 | (u64)8 << 30;
    memcpy(sGrande.entrada.unk28, &marca, 4);
    memcpy(sFondo.entrada.unk28, &marca, 4);
}

static void poner(const TexEntry *e, f32 x0, f32 y0, f32 x1, f32 y1, f32 u0, f32 v0, f32 u1, f32 v1, const s32 c[4], u32 flags)
{
    DibVert v[4];
    s32 i;

    for (i = 0; i < 4; i++) {
        v[i].x = i & 1 ? x1 : x0;
        v[i].y = i & 2 ? y1 : y0;
        v[i].u = i & 1 ? u1 : u0;
        v[i].v = i & 2 ? v1 : v0;
    }
    Dib_Textura(e, e, v, c, flags);
}

static void cuadro_tecnicas(u32 cuales, s32 paso)
{
    static const s32 MEDIO[4] = { 0x90, 0x60, 0x80, 0x50 }, INVISIBLE[4] = { 0x80, 0x80, 0x80, 0 };
    static const DibVert GIRADO[4] = { { 60, 300, 1, 1 }, { 200, 320, 511, 1 }, { 40, 400, 1, 255 }, { 180, 420, 511, 255 } };
    const TexEntry *g = &sGrande.entrada;
    DibVert v[4];
    s32 i;

    Dib_Tecnicas(cuales);
    Dib_EmpezarCuadro();
    for (i = 0; i < 8; i++)
        poner(&sFondo.entrada, i % 4 * 128, i / 4 * 224, i % 4 * 128 + 128, i / 4 * 224 + 224, 0, 0, 128, 256, BLANCO, 0);
    poner(g, 0, 10, 512, 266, 1, 1, 511, 255, BLANCO, 0);
    poner(g, 400, 150.3f, 100.7f, 300, 1, 1, 511, 255, MEDIO, FLASH_QUAD_ADD);         /* al revés */
    poner(g, -300, 200, 212, 456, 1, 1, 511, 255, BLANCO, FLASH_QUAD_SUB);
    poner(g, 0, 60.5f, 512, 316.5f, 300 + paso, 1, 810 + paso, 255, MEDIO, FLASH_QUAD_REPEAT);
    poner(g, 250, 200, 400, 260, 170, 40, 340, 120, INVISIBLE, 0);
    Dib_Recorte(120, 80, 410, 330);
    poner(g, 90, 60, 460, 380, 511, 255, 1, 1, BLANCO, 0);
    Dib_Recorte(0, 0, DIB_ANCHO, DIB_ALTO);
    Dib_Textura(g, g, GIRADO, BLANCO, 0);
    for (i = 0; i < 60; i++) {
        const s32 c[4] = { i & 1 ? 0xFF : 0x20, 0xFF, i * 4, i % 7 == 0 ? 0 : 0x40 + i };

        esquinas(v, 20 + i * 7, 230 + i % 3, 34 + i * 7, 248 + i % 3, i % 40 + 0.5f, 0.5f);
        v[1].u = v[3].u = v[0].u + 20;
        Dib_Letra(&sLetra.fuente, i / 20, v, c);
    }
    Dib_Velo(0x20304050);
    Dib_TerminarCuadro(1);
}

static void tecnicas(void)
{
    static const struct { u32 cuales; const char *nombre; } LISTA[] = {
        { DIB_LETRAS, "letras" }, { DIB_COLUMNAS, "columnas" }, { DIB_RECORTAR, "recortar" },
        { DIB_VRAM, "vram" }, { DIB_COLUMNAS | DIB_RECORTAR, "columnas y recortar" }, { DIB_TODO, "todo" },
    };
    static u32 antes[REC_ALTO][REC_ANCHO];
    const u32 *p;
    char nombre[40];
    s32 vuelta, x, y, i, k, peor, px, py, malos;
    u32 k2;

    for (vuelta = 0; vuelta < 2; vuelta++) {
        Dib_Esperar();
        hacer_grande(vuelta);               /* en la misma memoria: las copias de antes no valen */
        for (k2 = 0; k2 < sizeof LISTA / sizeof LISTA[0]; k2++) {
            cuadro_tecnicas(0, vuelta * 33);
            p = Dib_Esperar();
            for (y = 0; y < REC_ALTO; y++)
                memcpy(antes[y], p + y * 512, REC_ANCHO * 4);
            for (k = 0; k < 5; k++)         /* las copias se reparten entre varios cuadros */
                cuadro_tecnicas(LISTA[k2].cuales, vuelta * 33);
            /* sin Dib_Esperar, que las olvida: el siguiente cuadro espera a este */
            p = Dib_Esperar();
            peor = px = py = malos = 0;
            for (y = 0; y < REC_ALTO; y++)
                for (x = 0; x < REC_ANCHO; x++)
                    for (i = 0; i < 24; i += 8) {
                        s32 d = abs((s32)(p[y * 512 + x] >> i & 0xFF) - (s32)(antes[y][x] >> i & 0xFF));

                        malos += d > 1;
                        if (d > peor) {
                            peor = d;
                            px = x;
                            py = y;
                        }
                    }
            snprintf(nombre, sizeof nombre, "tecnica %s, %d", LISTA[k2].nombre, (int)vuelta + 1);
            /* al cortar, u y v se redondean aparte y el filtro, que va de 16 en 16 pasos, puede caer en el de al lado: pocos y
             * en un borde. Lo demás, exacto */
            anotar(nombre, LISTA[k2].cuales & (DIB_COLUMNAS | DIB_RECORTAR) ? peor <= 32 && malos < 3916 : malos == 0,
                   "peor en (%d, %d): dif %d; malos %d", (int)px, (int)py, (int)peor, (int)malos);
        }
    }
    Dib_Tecnicas(DIB_TODO);
}

/* La marca de medir.txt va encima de todo, sin que le afecten el recorte ni el velo; con 0 no hay nada. */
static void marca(void)
{
    static const s32 VERDE[4] = { 0, 0xFF, 0, 0x80 }, VELO[4] = { 0xF0, 0x40, 0x10, 0x40 };
    s32 con;

    for (con = 1; con >= 0; con--) {
        Dib_Marca(con ? 0x8000FF00 : 0);
        empezar();
        Dib_Recorte(0, 0, 20, 20);
        Dib_Velo(0x401040F0);
        ref_plano(0, 0, REC_ANCHO, REC_ALTO, VELO, 0);
        if (con)
            ref_plano(REC_ANCHO - 12, REC_ALTO - 12, REC_ANCHO - 4, REC_ALTO - 4, VERDE, 0);
        terminar();
        sPixeles = Dib_Esperar();
        comparar(con ? "marca" : "sin marca de medir", 0, 0, REC_ANCHO, REC_ALTO);
    }
}

/* Al dormir la consola se pierde la memoria de vídeo: aquí se borra. Tras Dib_Despertar se vuelve a copiar de la principal. */
static void despertar(void)
{
    static u32 antes[REC_ALTO][REC_ANCHO];
    const u32 *p;
    s32 y, k, malos = 0, i;

    for (k = 0; k < 5; k++)
        cuadro_tecnicas(DIB_VRAM, 0);
    p = Dib_Esperar();
    for (y = 0; y < REC_ALTO; y++)
        memcpy(antes[y], p + y * 512, REC_ANCHO * 4);
    for (k = 0; k < 5; k++)             /* otra vez en la memoria de vídeo: Dib_Esperar la olvida */
        cuadro_tecnicas(DIB_VRAM, 0);
    sceGuSync(GU_SYNC_FINISH, GU_SYNC_WAIT);
    memset((void *)(0x44000000 + 3 * 512 * REC_ALTO * 4), 0x5A, 2 * 1024 * 1024 - 3 * 512 * REC_ALTO * 4);
    Dib_Despertar();
    for (k = 0; k < 5; k++) {
        cuadro_tecnicas(DIB_VRAM, 0);
        if (k == 0 || k == 4) {         /* sin copias, y con ellas hechas otra vez */
            sceGuSync(GU_SYNC_FINISH, GU_SYNC_WAIT);
            sceKernelDelayThread(20000);
        }
    }
    p = Dib_Esperar();
    for (y = 0; y < REC_ALTO; y++)
        for (i = 0; i < REC_ANCHO; i++)
            malos += (p[y * 512 + i] & 0xFFFFFF) != (antes[y][i] & 0xFFFFFF);
    anotar("despertar", malos == 0, "pixeles distintos %d (esperado 0)", (int)malos);
    Dib_Tecnicas(DIB_TODO);
}

/* Un texto repetido (Dib_TextoEmpezar) queda igual que dibujado letra a letra, con sus paletas; si cambia la clave se dibuja otra vez,
 * y Dib_Esperar lo olvida. */
static s32 cuadro_texto(s32 clave, s32 corrido)
{
    s32 i, repetido;

    empezar();
    Dib_Recorte(20, 0, 400, DIB_ALTO);
    repetido = Dib_TextoEmpezar(&clave, sizeof clave);
    for (i = 0; i < 90 && !repetido; i++) {
        const s32 c[4] = { 0x80, 0x40 + i, 0x80 - i, 0x20 + i };
        DibVert v[4];

        esquinas(v, 10 + i % 30 * 14.3f + corrido, 20 + i / 30 * 40.7f, 10 + i % 30 * 14.3f + 16 + corrido, 20 + i / 30 * 40.7f + 16, 0, 0);
        Dib_Letra(&sLetra.fuente, i / 7 & 3, v, c);
    }
    Dib_TextoAcabar();
    Dib_Recorte(0, 0, DIB_ANCHO, DIB_ALTO);
    terminar();
    return repetido;
}

static void textos_repetidos(void)
{
    static u32 antes[REC_ALTO][REC_ANCHO];
    const u32 *p;
    s32 y, x, malos = 0, distintos = 0, r[5];

    Dib_Tecnicas(DIB_TODO);
    Dib_Esperar();
    r[0] = cuadro_texto(1, 0);
    p = Dib_Esperar();                  /* letra a letra */
    for (y = 0; y < REC_ALTO; y++)
        memcpy(antes[y], p + y * 512, REC_ANCHO * 4);
    r[1] = cuadro_texto(1, 0);          /* lo ha olvidado */
    r[2] = cuadro_texto(1, 0);
    p = Dib_Esperar();                  /* repetido */
    for (y = 0; y < REC_ALTO; y++)
        for (x = 0; x < REC_ANCHO; x++)
            malos += (p[y * 512 + x] ^ antes[y][x]) & 0xFFFFFF ? 1 : 0;
    cuadro_texto(1, 0);
    r[3] = cuadro_texto(2, 5);
    r[4] = cuadro_texto(2, 5);
    p = Dib_Esperar();
    for (y = 0; y < REC_ALTO; y++)
        for (x = 0; x < REC_ANCHO; x++)
            distintos += (p[y * 512 + x] ^ antes[y][x]) & 0xFFFFFF ? 1 : 0;
    anotar("textos repetidos", malos == 0 && distintos > 100 && !r[0] && !r[1] && r[2] && !r[3] && r[4],
           "pixeles distintos %d (esperado 0); con otra clave, %d; repetidos %d%d%d%d%d", (int)malos, (int)distintos, (int)r[0], (int)r[1],
           (int)r[2], (int)r[3], (int)r[4]);
}

static void lista_llena(void)
{
    static const s32 C[4] = { 0x40, 0x80, 0xC0, 0x10 };
    s32 vuelta, i;
    u32 enviados = 0;

    for (vuelta = 0; vuelta < 3; vuelta++) {
        empezar();
        for (i = 0; i < N_LISTA_LLENA; i++) {
            const Textura *t = i & 1 ? &sT8 : &sT4;
            DibVert v[4];

            /* el peor caso: cada dibujo cambia textura, paleta, mezcla, repetición y recorte */
            Dib_Recorte(0, 0, 400 + (i & 1) * 24, DIB_ALTO);
            esquinas(v, i % 250, 100, i % 250 + 16, 116, 0, 0);
            Dib_Textura(&t->entrada, &t->entrada, v, C, i & 1 ? FLASH_QUAD_ADD | FLASH_QUAD_REPEAT : FLASH_QUAD_SUB);
        }
        Dib_Velo(0x40000000);
        terminar();
        enviados = Dib_Medida()->quads;
    }
    Dib_Esperar();
    anotar("lista llena", enviados > 500 && enviados < N_LISTA_LLENA && sAvisosLista == 1,
           "enviados %u de %d; avisos %d en 3 cuadros (esperado 1)", (unsigned)enviados, N_LISTA_LLENA,
           (int)sAvisosLista);
}

/* Cuadros vacíos seguidos: uno cada `vsyncs` retrazos y ninguno perdido. */
static void ritmo(s32 vsyncs)
{
    const DibMedida *m = Dib_Medida();
    u32 perdidos = 0, antes = 0;
    char nombre[40];
    s32 i, pasados;

    for (i = 0; i < 64; i++) {
        if (i == 4) {               /* los primeros aún llevan el ritmo de los anteriores */
            perdidos = m->cuadros_perdidos;
            antes = sceDisplayGetVcount();
        }
        Dib_EmpezarCuadro();
        Dib_TerminarCuadro(vsyncs);
    }
    pasados = sceDisplayGetVcount() - antes;
    snprintf(nombre, sizeof nombre, "un cuadro cada %d retrazos", (int)vsyncs);
    anotar(nombre, pasados == 60 * vsyncs && m->cuadros_perdidos == perdidos,
           "60 cuadros en %d retrazos (esperado %d); perdidos %u (esperado 0)", (int)pasados, (int)(60 * vsyncs),
           (unsigned)(m->cuadros_perdidos - perdidos));
}

/* Un cuadro que tarda casi 3 retrazos en armarse pierde cuadros, y se cuentan. */
static void perdidos(void)
{
    const DibMedida *m = Dib_Medida();
    u32 antes = m->cuadros_perdidos;
    s32 i;

    for (i = 0; i < 5; i++) {
        Dib_EmpezarCuadro();
        sceKernelDelayThread(45000);
        Dib_TerminarCuadro(1);
    }
    Dib_Esperar();
    anotar("cuadros perdidos", m->cuadros_perdidos - antes >= 4 && m->cuadros_perdidos - antes <= 12,
           "5 cuadros de 45 ms: %u perdidos (esperado de 4 a 12)", (unsigned)(m->cuadros_perdidos - antes));
}

/* Si el GE no acepta las listas no se ve nada, pero el juego sigue a su ritmo. -Wl,--wrap en construir.sh */
static s32 sRechazar;
int __real_sceGuSendList(int modo, const void *lista, PspGeContext *contexto);
int __wrap_sceGuSendList(int modo, const void *lista, PspGeContext *contexto);

int __wrap_sceGuSendList(int modo, const void *lista, PspGeContext *contexto)
{
    return sRechazar ? -1 : __real_sceGuSendList(modo, lista, contexto);
}

static void lista_rechazada(void)
{
    s32 vsyncs, i, pasados;
    u32 antes;
    char nombre[40];

    /* el aviso, que sale una sola vez, escribe en la tarjeta: fuera de la cuenta */
    sRechazar = 1;
    Dib_EmpezarCuadro();
    Dib_TerminarCuadro(1);
    sRechazar = 0;
    for (vsyncs = 1; vsyncs <= 2; vsyncs++) {
        Dib_Esperar();
        sceDisplayWaitVblankStart();
        antes = sceDisplayGetVcount();
        sRechazar = 1;
        for (i = 0; i < 20; i++) {
            Dib_EmpezarCuadro();
            Dib_TerminarCuadro(vsyncs);
        }
        sRechazar = 0;
        pasados = sceDisplayGetVcount() - antes;
        snprintf(nombre, sizeof nombre, "lista rechazada, %d retrazos", (int)vsyncs);
        anotar(nombre, pasados == 20 * vsyncs && sAvisosRechazo == 1,
               "20 cuadros en %d retrazos (esperado %d); avisos %d (esperado 1)", (int)pasados, (int)(20 * vsyncs),
               (int)sAvisosRechazo);
    }
}

/* El reloj de las medidas. No se usa sceRtc: en la PSP del dueño devuelve siempre 0. */
static void reloj(void)
{
    u32 t, v;
    s32 us, retrazos;

    sceDisplayWaitVblankStart();
    t = sceKernelGetSystemTimeLow();
    v = sceDisplayGetVcount();
    while (sceDisplayGetVcount() - v < 30)
        sceDisplayWaitVblankStart();
    us = sceKernelGetSystemTimeLow() - t;
    retrazos = sceDisplayGetVcount() - v;
    anotar("reloj", us > 480000 && us < 520000 && retrazos == 30,
           "sceKernelGetSystemTimeLow avanza %d us en %d retrazos (esperado unos 500500)", (int)us, (int)retrazos);
}

/* ---- Programa ---- */

static volatile s32 sSalir;

static int al_salir(int a, int b, void *c)
{
    (void)a;
    (void)b;
    (void)c;
    sSalir = 1;
    return 0;
}

static int hilo_home(SceSize args, void *argp)
{
    (void)args;
    (void)argp;
    pspSdkDisableFPUExceptions();
    sceKernelRegisterExitCallback(sceKernelCreateCallback("salir", al_salir, NULL));
    sceKernelSleepThreadCB();
    return 0;
}

int main(int argc, char **argv)
{
    static char ruta[256];
    s32 mal_escrito;
    const DibMedida *m = Dib_Medida();
    s32 previstos, i;
    SceUID hilo;
    char *barra;

    pspSdkDisableFPUExceptions();
    scePowerSetClockFrequency(333, 333, 166);
    hilo = sceKernelCreateThread("home", hilo_home, 0x11, 0x1000, PSP_THREAD_ATTR_USER, NULL);
    if (hilo >= 0)
        sceKernelStartThread(hilo, 0, NULL);
    snprintf(ruta, sizeof ruta - 16, "%s", argc > 0 ? argv[0] : "");
    barra = strrchr(ruta, '/');
    strcpy(barra ? barra + 1 : ruta, "resultado.txt");
    sSalida = fopen(ruta, "w");

    escribir("Prueba de dib_ge: diferencia maxima %d por canal. Colores en RRGGBB", DIFERENCIA);
    escribir("     memoria libre: %u KB", (unsigned)(sceKernelTotalFreeMemSize() / 1024));
    reloj();
    hacer_texturas();
    i = Dib_Iniciar();
    anotar("Dib_Iniciar", i == 0, "0x%08X", (unsigned)i);
    previstos = cuadro_a();
    anotar("dibujos enviados", (s32)m->quads == previstos, "%u (esperado %d); texturas %u", (unsigned)m->quads,
           (int)previstos, (unsigned)m->texturas);
    comparar_a("pantalla", 1);
    anotar("avisos de la marca", sAvisosMarca == 1, "%d (esperado 1)", (int)sAvisosMarca);
    escribir("     medida del cuadro: cpu %u us, ge %u us", (unsigned)m->cpu_us, (unsigned)m->ge_us);
    cuadro_velo();
    tecnicas();
    despertar();
    textos_repetidos();
    marca();
    Dib_Tecnicas(0);
    lista_llena();
    Dib_Tecnicas(DIB_TODO);
    lista_llena();
    escribir("     medida de la lista llena: cpu %u us, ge %u us", (unsigned)m->cpu_us, (unsigned)m->ge_us);
    /* los tres búferes, uno detrás de otro, después de la lista llena */
    for (i = 0; i < 3; i++) {
        cuadro_a();
        comparar_a("tras la lista llena", 0);
    }
    cuadros_sin_fondo();
    textura_reutilizada();
    lista_rechazada();
    ritmo(1);
    ritmo(2);
    perdidos();
    anotar("medida del GE", m->ge_us > 0 && m->ge_us < 100000, "%u us", (unsigned)m->ge_us);
    anotar("otros avisos", sAvisosOtros == 0, "%d (esperado 0)", (int)sAvisosOtros);
    escribir("%d comprobaciones, %d fallos", (int)sHechas, (int)sFallos);
    escribir("FIN");
    mal_escrito = sSalida == NULL || ferror(sSalida);
    if (sSalida && fclose(sSalida) != 0)
        mal_escrito = 1;
    sSalida = NULL;

    /* unos segundos para verlo; luego, el resumen escrito con la CPU, con un cuadro a medio armar */
    for (i = 0; i < 150 && !sSalir; i++)
        cuadro_a();
    empezar();
    Dib_Cerrar();
    Dib_Velo(0x80FFFFFF);
    Dib_TerminarCuadro(1);
    pspDebugScreenInit();
    pspDebugScreenPrintf("\n  Prueba de dib_ge\n\n  %d comprobaciones, %d fallos\n\n  %s\n\n  HOME para salir\n",
                         (int)sHechas, (int)sFallos, ruta);
    if (mal_escrito)
        pspDebugScreenPrintf("\n  NO SE PUDO ESCRIBIR resultado.txt: haz una foto de esta pantalla\n");
    while (!sSalir)
        sceDisplayWaitVblankStart();
    sceKernelExitGame();
    return 0;
}
