#include "menu_mods.h"

#include <stdio.h>
#include <string.h>

#include "ajustes.h"
#include "dib.h"
#include "menu_mods_letras.h"
#include "mods.h"
#include "programa.h"
#include "recoloca.h"
#include "battle/col_c.h"
#include "sys/pad.h"

extern FontStyle gFontStyle;
void Font_PrintAsciiAt(s32 x, s32 y, char *texto);
s32 Font_GetWidthAscii(char *texto);
void Font_FlushAll(void);
void Snd_PlaySe(s32 banco, s32 n);

#define FILA_LIBRE 3            /* debajo de «Shenron» */
#define LINEA 0x20              /* la primera de «Dragon Net Battle», que el juego no enseña nunca */
#define VISTAS 7                /* las filas que caben */
#define ALTO_FILA 34

/* r en el byte bajo */
#define BLANCO 0x80F8F8F8u
#define GRIS 0x80C8B8A8u
#define AMARILLO 0x8060D8FFu
#define VERDE 0x8070F078u

/* Lo que se dice debajo de la lista. */
enum { D_NADA, D_CAMBIADO, D_MUCHOS, D_SIN_ESCRIBIR };

#define PARRAFOS 3              /* de tres líneas como mucho: así los parte Scripts/idiomas_textos.py en los demás idiomas */
static const struct { char *titulo, *texto[PARRAFOS]; } AYUDA[] = {
    { "How to install a mod",
      { "1. In the Memory Stick, open the\nfolder of the game (in PSP/GAME) and\nmake a folder called mods in it.",
        "2. Copy the mod there, in a folder of\nits own: mods/MyMod. Its files, right\ninside, not in one more folder.",
        "3. Start the game. New mods are ON:\nin this screen, Cross turns each one\nOFF and ON." } },
    { "What a mod needs",
      { "Each file replaces one of the game.\nIt needs the same name and the same\nformat, the one of this PSP version.",
        "Files of the fights go in the folder of\nthe mod itself. For example:\nmods/MyMod/c0_n0.bin",
        "Files of the menus, their music and the\nmovies go in a folder called menu:\nmods/MyMod/menu/a0004.bin" } },
    { "Sizes and limits",
      { "Files of the menus must measure exactly\nthe same as the original.",
        "Files of the fights should not be\nbigger than the original: the memory\nof the PSP may not be enough.",
        "The folder name: up to 39 letters, and\nnot starting with _ or a dot. If two\nmods change a file, the first one wins." } },
    { "If something fails",
      { "If the game does not start with a mod,\ndelete its folder from mods.",
        "Mods for the PS2 do not work as they\nare: their files have to be converted\nto this version first.",
        "Online and in ad hoc, both players need\nthe same mods ON." } },
};
#define PAGINAS (s32)(sizeof AYUDA / sizeof AYUDA[0])

static s32 sAbierta, sCuantos, sFila, sTope, sDice;
static s32 sAyuda;              /* 0, cerrada; si no, la página, desde 1 */

/* Los campos de TexEntry (sys/gfxm_b_b.h) que hacen falta: la marca en 0x28, TEX0 en 0x30 y los píxeles en 0x38. */
void MenuMods_Preparar(void *ent, s32 marcada)
{
    u32 marca, tex0[2];
    u8 *pix;
    s32 x, y;

    memcpy(&marca, (u8 *)ent + 0x28, 4);
    memcpy(tex0, (u8 *)ent + 0x30, 8);
    memcpy(&pix, (u8 *)ent + 0x38, sizeof pix);
    if (marca != DIB_MARCA || (tex0[0] >> 20 & 63) != 0x13 || (tex0[0] >> 26 & 15) != 9 || ((tex0[0] >> 30) | (tex0[1] & 3) << 2) != 7) {
        Registro("mods: la textura del menú principal no es la esperada");
        return;
    }
    memset(pix, 0, 4);          /* la marca de «qué partes se ven» (trozos.c): ahora se ven más */
    for (y = 0; y < 32; y++)
        for (x = 0; x < MODS_ANCHO; x++) {
            const s32 ty = FILA_LIBRE * 32 + y;

            pix[0x60 + (ty / 8 * 32 + x / 16) * 128 + ty % 8 * 16 + x % 16] = LETRAS_MODS[marcada][y * MODS_ANCHO + x];
        }
}

s32 MenuMods_Linea(u32 *tabla)
{
    static const char TEXTO[] = "Mods: turn your mods ON or OFF.\nPress L there to see how to\ninstall them.";
    static u16 ancho[sizeof TEXTO + 1] __attribute__((aligned(16)));
    u32 i;

    ancho[0] = 0xFEFF;
    for (i = 0; i < sizeof TEXTO; i++)
        ancho[i + 1] = (u8)TEXTO[i];
    if (LINEA + 1 < tabla[0])
        tabla[LINEA + 1] = (u32)((u8 *)ancho - (u8 *)tabla);
    return LINEA;
}

void MenuMods_Abrir(void)
{
    sAbierta = 1;
    sCuantos = Mods_Listar();
    sFila = sTope = sAyuda = 0;
    sDice = D_NADA;
    Snd_PlaySe(1, 1);
}

s32 MenuMods_Abierto(void)
{
    return sAbierta;
}

static void paso_ayuda(u32 pulsado)
{
    if (pulsado & (PADG_L1 | PADG_TRIANGLE | PADG_CIRCLE)) {
        sAyuda = 0;
        Snd_PlaySe(1, 2);
    } else if (pulsado & (PADG_RIGHT | PADG_CROSS | PADG_R1)) {
        sAyuda = sAyuda % PAGINAS + 1;
        Snd_PlaySe(1, 0);
    } else if (pulsado & PADG_LEFT) {
        sAyuda = (sAyuda + PAGINAS - 2) % PAGINAS + 1;
        Snd_PlaySe(1, 0);
    }
}

void MenuMods_Paso(void)
{
    const u32 pulsado = gPad[0].gamePressed, repite = gPad[0].gameRepeat;

    if (sAyuda) {
        paso_ayuda(pulsado);
    } else if (pulsado & PADG_L1) {
        sAyuda = 1;
        Snd_PlaySe(1, 1);
    } else if (pulsado & (PADG_TRIANGLE | PADG_CIRCLE)) {
        sAbierta = 0;
        Snd_PlaySe(1, 2);
    } else if (sCuantos > 0 && (repite & (PADG_UP | PADG_DOWN))) {
        sFila = (sFila + (repite & PADG_DOWN ? 1 : sCuantos - 1)) % sCuantos;
        sDice = D_NADA;
        Snd_PlaySe(1, 0);
    } else if (sCuantos > 0 && (pulsado & (PADG_CROSS | PADG_LEFT | PADG_RIGHT))) {
        s32 r = MODS_HECHO;

        if (!gAjustes.mods)     /* apagados todos en PSP Settings: lo primero es volver a usarlos */
            Ajustes_PonerMods(1);
        else
            r = Mods_Cambiar(sFila);
        sDice = r == MODS_HECHO ? D_CAMBIADO : r == MODS_MUCHOS ? D_MUCHOS : D_SIN_ESCRIBIR;
        Snd_PlaySe(1, r == MODS_HECHO ? 1 : 2);
    }
    if (sFila < sTope)
        sTope = sFila;
    if (sFila >= sTope + VISTAS)
        sTope = sFila - VISTAS + 1;
}

/* ---- Dibujo ---- */

static void caja(f32 x0, f32 y0, f32 x1, f32 y1, u32 rgb, s32 a)
{
    const f32 pt[4][2] = { { x0, y0 }, { x1, y0 }, { x0, y1 }, { x1, y1 } };
    const s32 color[4] = { rgb >> 16 & 0xFF, rgb >> 8 & 0xFF, rgb & 0xFF, a };

    Dib_Plano(pt, color, 0);
}

/* La fuente guarda el puntero hasta Font_FlushAll, y con él busca la traducción: los textos, siempre fijos. */
static void letras(s32 x, s32 y, f32 escala, s32 alinea, u32 color, const char *texto)
{
    const FontStyle antes = gFontStyle;

    gFontStyle.scale = escala;
    gFontStyle.align = alinea;
    gFontStyle.color = color;
    gFontStyle.shadowMode = FONT_SHADOW_DROP;     /* con contorno son nueve dibujos por letra, y una página de la ayuda no cabe en un cuadro (dib_ge.c) */
    gFontStyle.shadowColor = 0x80301808;
    gFontStyle.shadowDx = gFontStyle.shadowDy = 1;
    Font_PrintAsciiAt(x, y, (char *)texto);
    gFontStyle = antes;
}

/* Hay más filas hacia arriba (-1) o hacia abajo (1). */
static void flecha(f32 x, f32 y, s32 hacia)
{
    static const s32 COLOR[4] = { 255, 232, 150, 0x80 };
    const f32 pt[4][2] = { { x - 11, y - 6 * hacia }, { x + 11, y - 6 * hacia }, { x, y + 6 * hacia }, { x, y + 6 * hacia } };

    Dib_Plano(pt, COLOR, 0);
}

static void dibujar_ayuda(void)
{
    static char pagina[8];
    s32 i;

    snprintf(pagina, sizeof pagina, "%d / %d", (int)sAyuda, (int)PAGINAS);
    letras(256, 28, 1.35f, FONT_ALIGN_CENTER, AMARILLO, AYUDA[sAyuda - 1].titulo);
    for (i = 0; i < PARRAFOS; i++)
        letras(44, 84 + i * 102, 1.0f, FONT_ALIGN_LEFT, BLANCO, AYUDA[sAyuda - 1].texto[i]);
    letras(44, 404, 0.9f, FONT_ALIGN_LEFT, GRIS, "Left, Right: page");
    letras(300, 404, 0.9f, FONT_ALIGN_CENTER, GRIS, "L: back");
    letras(468, 404, 0.9f, FONT_ALIGN_RIGHT, GRIS, pagina);
}

static const char *lo_que_dice(void)
{
    if (sCuantos == 0)
        return "Press L to see how to install a mod.";
    if (!gAjustes.mods)
        return "All the mods are OFF in PSP Settings.\nCross: use them again.";
    switch (sDice) {
    case D_CAMBIADO:
        return "Saved. The change is used from the\nnext screen or fight.";
    case D_MUCHOS:
        return "Too many mods ON at the same time.\nTurn another one OFF first.";
    case D_SIN_ESCRIBIR:
        return "The change could not be saved in the\nMemory Stick.";
    }
    return NULL;
}

static void dibujar_lista(void)
{
    static char archivos[12];
    const char *dice = lo_que_dice();
    s32 i;

    letras(256, 28, 1.5f, FONT_ALIGN_CENTER, AMARILLO, "Mods");
    if (sCuantos == 0)
        letras(256, 180, 1.1f, FONT_ALIGN_CENTER, BLANCO, "No mods installed");
    for (i = sTope; i < sCuantos && i < sTope + VISTAS; i++) {
        const s32 y = 78 + (i - sTope) * ALTO_FILA, marcada = i == sFila, puesto = gAjustes.mods && Mods_Puesto(i);
        const s32 ancho = Font_GetWidthAscii((char *)Mods_Nombre(i));

        caja(44, y, 468, y + ALTO_FILA - 4, marcada ? 0xF0C840 : 0x5C78C4, 0x80);
        caja(46, y + 2, 466, y + ALTO_FILA - 6, marcada ? 0x7A4A10 : 0x1A2868, 0x80);
        letras(58, y + 4, ancho > 310 ? 310.0f / ancho : 1.0f, FONT_ALIGN_LEFT, marcada ? AMARILLO : BLANCO, Mods_Nombre(i));
        letras(454, y + 4, 1.0f, FONT_ALIGN_RIGHT, puesto ? VERDE : GRIS, puesto ? "ON" : "OFF");
    }
    if (sTope > 0)
        flecha(256, 70, -1);
    if (sTope + VISTAS < sCuantos)
        flecha(256, 78 + VISTAS * ALTO_FILA + 4, 1);
    if (dice != NULL) {
        letras(256, 336, 0.95f, FONT_ALIGN_CENTER, BLANCO, dice);
    } else {
        snprintf(archivos, sizeof archivos, "%d", (int)Mods_Archivos(sFila));
        letras(250, 336, 0.95f, FONT_ALIGN_RIGHT, BLANCO, "Files:");
        letras(262, 336, 0.95f, FONT_ALIGN_LEFT, BLANCO, archivos);
    }
    if (sCuantos > 0)
        letras(44, 404, 0.9f, FONT_ALIGN_LEFT, GRIS, "Cross: ON / OFF");
    letras(256, 404, 0.9f, FONT_ALIGN_CENTER, GRIS, "L: help");
    letras(468, 404, 0.9f, FONT_ALIGN_RIGHT, GRIS, "Triangle: back");
}

void MenuMods_Dibujar(void)
{
    if (!sAbierta)
        return;
    Dib_Recorte(0, 0, DIB_ANCHO, DIB_ALTO);
    Rec_Fijar(ANC_CENTRO);
    caja(-200, 0, 712, DIB_ALTO, 0x080818, 0x50);       /* de lado a lado: el menú se queda detrás, oscurecido */
    caja(24, 14, 488, 434, 0x5C78C4, 0x80);
    caja(27, 17, 485, 431, 0x101838, 0x74);
    if (sAyuda)
        dibujar_ayuda();
    else
        dibujar_lista();
    Font_FlushAll();
    Rec_Quitar();
}
