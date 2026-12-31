#include "anclajes.h"

#include <stddef.h>

#include "bordes.h"
#include "recoloca.h"

/* Los fondos (Sprite_DrawPicture) llenan siempre la pantalla. Lo que no está aquí va al centro. */

/* La ventana de los avisos y de las preguntas del guardado. Se dibuja encima de cualquier pantalla y tiene dibujos sueltos y clips con
 * nombres que la pantalla también usa: Dialog_Draw la envuelve en un solo clip, como MsgWin_Draw la de los mensajes. */
#define DIALOGO { "Dialog", ANC_MEDIO, 0 }

static const AnclajeClip gAnclajesTitulo[] = {
    { "mc_kumo_1", ANC_REPETIR, 0 },           /* las dos capas de nubes, que se desplazan */
    { "mc_kumo_2", ANC_REPETIR, 0 },
    /* Los personajes y el logotipo, que queda en el centro. Los personajes entran desde fuera de la pantalla: repartidos, siguen
     * saliendo de fuera de los 480 píxeles */
    { REC_SUELTO, ANC_REPARTIR, 0 },
    { "mc_chara_db", ANC_REPARTIR, 0 },        /* la bola de dragón, que acaba en la mano de Goku */
    { "mc_press_start_plate", ANC_REPARTIR, 0 },
    { "mc_menu_plate_1", ANC_REPARTIR, 0 },    /* esperan aparcadas a los lados */
    { "mc_menu_plate_2", ANC_REPARTIR, 0 },
    DIALOGO,
};

/* El primer arranque: la comprobación de la tarjeta, sobre negro. */
static const AnclajeClip gAnclajesArranque[] = {
    DIALOGO,
};

/* Las opciones. Como en el menú principal, el título, las placas y el mensaje van a la izquierda. Las placas del original salen por el
 * borde derecho: aquí se alargan hasta él. */
static const AnclajeClip gAnclajesOpciones[] = {
    { "mc_menu_plate_1", ANC_BANDA, 0 },
    { "mc_menu_plate_2", ANC_BANDA, 0 },
    { "mc_menu_plate_3", ANC_BANDA, 0 },
    { "mc_menu_plate_4", ANC_BANDA, 0 },
    { "mc_menu_plate_5", ANC_BANDA, 0 },       /* las de la página que se va */
    { "mc_menu_plate_6", ANC_BANDA, 0 },
    { "mc_menu_plate_7", ANC_BANDA, 0 },
    { "mc_menu_plate_8", ANC_BANDA, 0 },
    { "mc_menu_text_off", ANC_PLACA, 0 },      /* sus textos, que miden tanto como ellas */
    { "mc_menu_text_on", ANC_PLACA, 0 },
    { "mc_bottom_plate_1", ANC_IZQUIERDA, 0 }, /* EXIT y Default, que vienen de la izquierda */
    { "mc_bottom_plate_2", ANC_IZQUIERDA, 0 },
    { "mc_guide_dende", ANC_IZQUIERDA, 0 },    /* el guía va donde la ventana de los mensajes le hace el hueco */
    { "mc_pikkoro", ANC_DERECHA, 0 },
    /* las ventanas de elección, al centro, con todas sus piezas; sueltos están también el velo y el panel de las canciones */
    { REC_SUELTO, ANC_MEDIO, 0 },
    { "mc_select_plate_1", ANC_MEDIO, 264 },
    { "mc_select_plate_2", ANC_MEDIO, 446 },
    { "mc_select_plate_3", ANC_MEDIO, 264 },
    { "mc_select_plate_4", ANC_MEDIO, 446 },
    { "mc_type_image_1", ANC_MEDIO, 0 },
    { "mc_type_image_2", ANC_MEDIO, 0 },
    { "mc_type_text_1", ANC_MEDIO, 0 },
    { "mc_type_text_2", ANC_MEDIO, 0 },
    { "mc_yajirusi_left", ANC_MEDIO, 0 },
    { "mc_yajirusi_right", ANC_MEDIO, 0 },
    { "mc_vol_window", ANC_MEDIO, 343 },
    { "mc_vol_now_bgm", ANC_MEDIO, 0 },          /* su sitio depende del volumen */
    { "mc_vol_now_se", ANC_MEDIO, 0 },
#define VOLUMEN(n) { "mc_vol_plate_bgm_" #n, ANC_MEDIO, 166 + 35 * (n) }, { "mc_vol_plate_se_" #n, ANC_MEDIO, 166 + 35 * (n) }
    VOLUMEN(0), VOLUMEN(1), VOLUMEN(2), VOLUMEN(3), VOLUMEN(4), VOLUMEN(5), VOLUMEN(6), VOLUMEN(7), VOLUMEN(8), VOLUMEN(9),
    { "mc_button_mark_off", ANC_MEDIO, 0 },
    { "mc_button_mark_on", ANC_MEDIO, 0 },
    { "mc_button_text_0", ANC_MEDIO, 0 },
    { "mc_button_text_1", ANC_MEDIO, 0 },
    { "mc_button_text_2", ANC_MEDIO, 0 },
    { "mc_button_text_3", ANC_MEDIO, 0 },
    { "mc_button_text_4", ANC_MEDIO, 0 },
    { "mc_button_text_5", ANC_MEDIO, 0 },
    { "mc_button_text_6", ANC_MEDIO, 0 },
    { "mc_button_text_7", ANC_MEDIO, 0 },
    /* la lista de canciones, de lado a lado: la barra, con la medida del panel que lleva detrás su canal */
    { "mc_bgm_plate_1", ANC_BANDA, 0 },
    { "mc_bgm_plate_2", ANC_BANDA, 0 },
    { "mc_bgm_plate_3", ANC_BANDA, 0 },
    { "mc_bgm_plate_4", ANC_BANDA, 0 },
    { "mc_bgm_plate_5", ANC_BANDA, 0 },
    { "mc_bgm_plate_6", ANC_BANDA, 0 },
    { "mc_bgm_plate_7", ANC_BANDA, 0 },
    { "mc_bgm_text_off", ANC_PLACA, 0 },
    { "mc_bgm_text_on", ANC_PLACA, 0 },
    { "mc_bgm_scroll_bar", ANC_REPETIR, 0 },
    { "mc_yajirusi_up", ANC_MEDIO, 0 },
    { "mc_yajirusi_down", ANC_MEDIO, 0 },
    /* lo mismo que en el menú principal */
    { "mc_window_up_01", ANC_IZQUIERDA, 0 },
    { "mc_window_up_02", ANC_DERECHA, 0 },
    { "mc_icon", ANC_IZQUIERDA, 0 },
    { "mc_title", ANC_IZQUIERDA, 0 },
    { "MsgWin", ANC_VENTANA, 0 },
    DIALOGO,
};

static const AnclajeClip gAnclajesMenuPrincipal[] = {
    /* el mar y el suelo, con las proporciones del fondo para que el horizonte coincida. El suelo se mece */
    { "mc_bg_sea", ANC_LLENAR, 0 },
    { "mc_bg_road", ANC_LLENAR, 0 },
    { "mc_bg_cloud", ANC_REPETIR, 0 },
    { "mc_bg_cloud_a", ANC_REPETIR, 0 },
    /* el anillo, con su cursor y sus flechas, a la izquierda, como en la PS2 (decisión del dueño): el borde de la pantalla corta la
     * banda de la opción elegida igual que allí */
    { "mc_menu_plate_1", ANC_IZQUIERDA, 0 },
    { "mc_menu_plate_2", ANC_IZQUIERDA, 0 },
    { "mc_menu_plate_3", ANC_IZQUIERDA, 0 },
    { "mc_menu_plate_4", ANC_IZQUIERDA, 0 },
    { "mc_menu_plate_5", ANC_IZQUIERDA, 0 },
    { "mc_menu_plate_6", ANC_IZQUIERDA, 0 },
    { "mc_menu_plate_7", ANC_IZQUIERDA, 0 },
    { "mc_menu_yajirusi", ANC_IZQUIERDA, 0 },
    { "mc_guide_ghn_bdl", ANC_DERECHA, 0 },    /* los cuatro guías */
    { "mc_guide_gtn_trks", ANC_DERECHA, 0 },
    /* las siete bolas de dragón y su marco, el único dibujo suelto */
    { REC_SUELTO, ANC_IZQUIERDA, 0 },
    { "mc_ch_a_db_1", ANC_IZQUIERDA, 0 },
    { "mc_ch_a_db_2", ANC_IZQUIERDA, 0 },
    { "mc_ch_a_db_3", ANC_IZQUIERDA, 0 },
    { "mc_ch_a_db_4", ANC_IZQUIERDA, 0 },
    { "mc_ch_a_db_5", ANC_IZQUIERDA, 0 },
    { "mc_ch_a_db_6", ANC_IZQUIERDA, 0 },
    { "mc_ch_a_db_7", ANC_IZQUIERDA, 0 },
    /* el rótulo de arriba (IconWin), con un adorno en cada esquina */
    { "mc_window_up_01", ANC_IZQUIERDA, 0 },
    { "mc_window_up_02", ANC_DERECHA, 0 },
    { "mc_icon", ANC_IZQUIERDA, 0 },
    { "mc_title", ANC_IZQUIERDA, 0 },
    { "MsgWin", ANC_VENTANA, 0 },              /* la ventana de los mensajes, de lado a lado, con su texto a la izquierda */
};

/* Las demás pantallas. El rótulo y la ventana de los mensajes, como en el menú principal; lo demás, al centro mientras se ve, y lo que
 * el original aparca fuera de la pantalla, fuera. */
#define COMUNES                                 \
    { "mc_window_up_01", ANC_IZQUIERDA, 0 },    \
    { "mc_window_up_02", ANC_DERECHA, 0 },      \
    { "mc_icon", ANC_IZQUIERDA, 0 },            \
    { "mc_title", ANC_IZQUIERDA, 0 },           \
    { "MsgWin", ANC_VENTANA, 0 },               \
    { REC_SUELTO, ANC_MEDIO, 0 },               \
    { REC_GUIAS, ANC_LADO, 0 },     /* donde la ventana de los mensajes les hace el hueco */ \
    { REC_RESTO, ANC_MEDIO, 0 },                \
    DIALOGO

/* Duel: sus placas y paneles salen del borde izquierdo. Las de la derecha esperan fuera, y ahí siguen. */
static const AnclajeClip gAnclajesDuelo[] = {
    { "mc_menu_plate_1", ANC_IZQUIERDA, 0 },
    { "mc_menu_plate_2", ANC_IZQUIERDA, 0 },
    { "mc_menu_plate_3", ANC_IZQUIERDA, 0 },
    { "mc_menu_plate_4", ANC_IZQUIERDA, 0 },
    { "mc_mode_1", ANC_IZQUIERDA, 0 },
    { "mc_mode_2", ANC_IZQUIERDA, 0 },
    { "mc_mode_3", ANC_IZQUIERDA, 0 },
    { "mc_kumo", ANC_LLENAR, 0 },
    { "mc_kemuri_1", ANC_LLENAR, 0 },
    { "mc_kemuri_2", ANC_LLENAR, 0 },
    { "mc_kemuri_3", ANC_LLENAR, 0 },
    { "mc_kemuri_4", ANC_LLENAR, 0 },
    { "mc_kemuri_5", ANC_LLENAR, 0 },
    { "mc_kemuri_6", ANC_LLENAR, 0 },
    COMUNES,
};

/* Dragon World Tour: el reloj, y el helicóptero que tiene encima, contra el borde derecho. */
static const AnclajeClip gAnclajesTorneo[] = {
    { "mc_heri_body", ANC_DERECHA, 0 },
    { "mc_timer", ANC_DERECHA, 0 },
    COMUNES,
};

/* Los adornos que son parte del paisaje van con las proporciones del fondo, para que encajen con él. Videl y Goten no, en el
 * entrenamiento: así se saldrían por arriba. */
static const AnclajeClip gAnclajesPaisaje[] = {
    { "mc_kumo", ANC_LLENAR, 0 },
    { "mc_kumo_1", ANC_LLENAR, 0 },
    { "mc_kumo_2", ANC_LLENAR, 0 },
    { "mc_kumo_3", ANC_LLENAR, 0 },
    { "mc_kumo_4", ANC_LLENAR, 0 },
    { "mc_taki", ANC_LLENAR, 0 },
    { "mc_sakana", ANC_LLENAR, 0 },
    { "mc_yuragi_1", ANC_LLENAR, 0 },
    { "mc_yuragi_2", ANC_LLENAR, 0 },
    { "mc_yuragi_3", ANC_LLENAR, 0 },
    { "mc_bg_cloud", ANC_LLENAR, 0 },
    { "mc_bg_cloud_1", ANC_LLENAR, 0 },
    { "mc_bg_cloud_2", ANC_LLENAR, 0 },
    { "mc_bg_nose_lantern", ANC_LLENAR, 0 },
    { "mc_bg_move_obj_kumo", ANC_LLENAR, 0 },
    { "mc_bg_no_move", ANC_LLENAR, 0 },
    { "mc_bg_tree", ANC_LLENAR, 0 },
    { "mc_ch_uron", ANC_LLENAR, 0 },
    { "mc_ch_gohan", ANC_LLENAR, 0 },
    COMUNES,
};

/* Dentro de una saga de la historia, y su final: lo que se mueve en el paisaje de cada una, con las proporciones del fondo. */
static const AnclajeClip gAnclajesSaga[] = {
    { "mc_kumo", ANC_LLENAR, 0 },
    { "mc_kumo_1", ANC_LLENAR, 0 },
    { "mc_kumo_2", ANC_LLENAR, 0 },
    { "mc_kemuri_1", ANC_LLENAR, 0 },
    { "mc_kemuri_2", ANC_LLENAR, 0 },
    { "mc_umi", ANC_LLENAR, 0 },
    { "mc_tama_a", ANC_LLENAR, 0 },
    { "mc_tama_b", ANC_LLENAR, 0 },
    { "mc_tama_c", ANC_LLENAR, 0 },
    { "mc_tama_d", ANC_LLENAR, 0 },
    { "mc_tama_e", ANC_LLENAR, 0 },
    { "mc_tama_f", ANC_LLENAR, 0 },
    { "mc_gil", ANC_LLENAR, 0 },
    { "mc_hunsui_oku", ANC_LLENAR, 0 },
    { "mc_hunsui_naka", ANC_LLENAR, 0 },
    { "mc_hunsui_mae", ANC_LLENAR, 0 },
    COMUNES,
};

/* El resultado de una pelea de la historia. En la PS2 las placas salen del borde izquierdo y el personaje llega al derecho: aquí cada cosa va con
 * su borde. En medio y alargadas, el dibujo del personaje, que se acaba en ese borde, se veía estirado en rayas. */
static const AnclajeClip gAnclajesResultado[] = {
    { "mc_line_1", ANC_REPETIR, 0 },
    { "mc_line_2", ANC_REPETIR, 0 },
    { "mc_line_3", ANC_REPETIR, 0 },
    { "mc_line_4", ANC_REPETIR, 0 },
    { "mc_chara_1", ANC_DERECHA, 0 },
    { "mc_chara_2", ANC_DERECHA, 0 },
    { "mc_chara_3", ANC_DERECHA, 0 },
    { "mc_chara_4", ANC_DERECHA, 0 },
    { "mc_chara_5", ANC_DERECHA, 0 },
    { "mc_chara_6", ANC_DERECHA, 0 },
    { "mc_chara_7", ANC_DERECHA, 0 },
    { "mc_chara_8", ANC_DERECHA, 0 },
    { "GetWin", ANC_MEDIO, 0 },
    DIALOGO,
    { REC_SUELTO, ANC_IZQUIERDA, 0 },
    { REC_RESTO, ANC_IZQUIERDA, 0 },
};

/* El cuadro del torneo es más ancho que la pantalla y se desplaza: todo junto, y a los lados se ve lo que sigue. */
static const AnclajeClip gAnclajesCuadro[] = {
    { "mc_menu_title_plate", ANC_MEDIO, 0 },
    { "mc_single_chara_l", ANC_MEDIO, 0 },
    { "mc_single_chara_r", ANC_MEDIO, 0 },
    { "mc_name_plate_l", ANC_MEDIO, 0 },
    { "mc_name_plate_r", ANC_MEDIO, 0 },
    { "mc_form_plate_l", ANC_MEDIO, 0 },
    { "mc_form_plate_r", ANC_MEDIO, 0 },
    { "mc_bg_move_obj_kumo", ANC_LLENAR, 0 },
    { "mc_bg_no_move", ANC_LLENAR, 0 },
    { REC_SUELTO, ANC_CENTRO, 0 },
    { REC_RESTO, ANC_CENTRO, 0 },
    COMUNES,
};

/* Evolution Z y Data Center, sus menús de entrada: además, los dibujos sueltos (la palmera, el balcón, la pantalla de Bulma). */
static const AnclajeClip gAnclajesPaisajeSuelto[] = {
    { REC_SUELTO, ANC_LLENAR, 0 },
    { "mc_bg_cloud", ANC_LLENAR, 0 },
    { "mc_bg_cloud_1", ANC_LLENAR, 0 },
    { "mc_bg_cloud_2", ANC_LLENAR, 0 },
    { "mc_bg_nose_lantern", ANC_LLENAR, 0 },
    COMUNES,
};

#define PONER(tabla) Rec_Pantalla(tabla, sizeof(tabla) / sizeof((tabla)[0]))

void Anclajes_Titulo(void)
{
    Rec_Amplio(0);
    gBordesCaso = BORDES_NADA;
    PONER(gAnclajesTitulo);
}

void Anclajes_MenuPrincipal(void)
{
    Rec_Amplio(0);
    gBordesCaso = BORDES_NADA;
    PONER(gAnclajesMenuPrincipal);
}

void Anclajes_Arranque(void)
{
    Rec_Amplio(0);
    gBordesCaso = BORDES_NADA;
    PONER(gAnclajesArranque);
}

/* Enteros y sin deformar, en medio: llenando la pantalla se cortaría el texto de abajo del último. Logo_Show pone blanco a los
 * lados. */
void Anclajes_Logotipos(void)
{
    Rec_Amplio(0);
    gBordesCaso = BORDES_NADA;
    Rec_Pantalla(NULL, 0);
    Rec_PonerFondo(ANC_CENTRO);
}

void Anclajes_Opciones(void)
{
    Rec_Amplio(0);
    gBordesCaso = BORDES_NADA;
    PONER(gAnclajesOpciones);
}

void Anclajes_Modo(s32 modo)
{
    if (modo == 38)
        PONER(gAnclajesDuelo);
    else if (modo == 33)
        PONER(gAnclajesTorneo);
    else if (modo == 35)
        PONER(gAnclajesCuadro);
    else if (modo == 7 || modo == 9)
        PONER(gAnclajesSaga);
    else if (modo == 8)
        PONER(gAnclajesResultado);
    else if (modo == 48 || modo == 53)
        PONER(gAnclajesPaisajeSuelto);
    else
        PONER(gAnclajesPaisaje);
    Rec_Amplio(1);
    gBordesCaso = modo == 70 ? BORDES_COMPLETOS : modo == 60 ? BORDES_ENCICLOPEDIA : modo == 55 ? BORDES_CATALOGO
                : modo == 6 ? BORDES_HISTORIA : modo == 7 || modo == 9 ? BORDES_SAGA : modo == 8 ? BORDES_NADA
                : modo == 38 ? BORDES_DUELO : BORDES_NORMAL;
}

void Anclajes_Ninguno(void)
{
    Rec_Pantalla(NULL, 0);
    Rec_PonerFondo(ANC_LLENAR);
}
