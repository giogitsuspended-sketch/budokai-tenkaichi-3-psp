#include "medidas.h"

#include <stddef.h>
#include <string.h>

#include "programa.h"

typedef struct {
    u32 n, suma, peor, cual, pasan;
} Cuenta;

static struct {
    const char *nombre;
    u32 cuadros, carga, heap, libre, dibujos, perdidos, envio;
    Cuenta cpu[MEDIDA_CLASES], ge[MEDIDA_CLASES];
} sPantalla;

static void contar(Cuenta *c, u32 us, u32 cual)
{
    c->n++;
    c->suma += us;
    c->pasan += us > MEDIDAS_TOPE;
    if (us > c->peor) {
        c->peor = us;
        c->cual = cual;
    }
}

static u32 media(const Cuenta *c)
{
    return c->n > 0 ? c->suma / c->n : 0;
}

static s32 clase(const MedidaTiempo *t)
{
    return t->fundido ? MEDIDA_FUNDIDO : t->tarjeta ? MEDIDA_TARJETA : MEDIDA_NORMAL;
}

void Medidas_Pantalla(const char *nombre, u32 carga, u32 heap, u32 libre)
{
    memset(&sPantalla, 0, sizeof sPantalla);
    sPantalla.nombre = nombre;
    sPantalla.carga = carga;
    sPantalla.heap = heap;
    sPantalla.libre = libre;
}

void Medidas_Cuadro(const MedidaCuadro *m)
{
    sPantalla.cuadros++;
    if (m->cpu_vale) {
        contar(&sPantalla.cpu[clase(&m->cpu)], m->cpu.us, sPantalla.cuadros);
        sPantalla.perdidos += m->perdidos;
    }
    if (m->ge_vale) {
        contar(&sPantalla.ge[clase(&m->ge)], m->ge.us, sPantalla.cuadros);
        sPantalla.envio = m->envio > sPantalla.envio ? m->envio : sPantalla.envio;
    }
    sPantalla.dibujos = m->dibujos > sPantalla.dibujos ? m->dibujos : sPantalla.dibujos;
}

static void anotar_clases(const char *que, const Cuenta c[MEDIDA_CLASES])
{
    static const char *const CLASES[MEDIDA_CLASES] = { "normal", "con lectura de la tarjeta", "fundidos" };
    s32 i;

    for (i = 0; i < MEDIDA_CLASES; i++)
        if (c[i].n > 0)
            Registro("  %s, %s: %u cuadros, media %u us, max %u us (cuadro %u), pasan de %u: %u", que, CLASES[i], c[i].n,
                     media(&c[i]), c[i].peor, c[i].cual, MEDIDAS_TOPE, c[i].pasan);
}

void Medidas_Anotar(void)
{
    u32 contados = 0;
    s32 i;

    if (sPantalla.cuadros == 0)
        return;
    for (i = 0; i < MEDIDA_CLASES; i++)
        contados += sPantalla.cpu[i].n;
    Registro("%s: %u cuadros, carga %u ms, cuadros perdidos %u de %u, dibujos max %u, envio max %u us, heap libre %u KB, "
             "memoria libre %u KB", sPantalla.nombre, sPantalla.cuadros, sPantalla.carga / 1000, sPantalla.perdidos,
             contados, sPantalla.dibujos, sPantalla.envio, sPantalla.heap, sPantalla.libre);
    anotar_clases("CPU", sPantalla.cpu);
    anotar_clases("GE", sPantalla.ge);
    sPantalla.cuadros = 0;
}

/* ---- Comparar maneras de dibujar ---- */

#define MANERAS_MAX 12

static struct {
    s32 cual, cuadro, rondas, saltar, anotado;
    Cuenta cpu[MANERAS_MAX], ge[MANERAS_MAX];
    u32 perdidos[MANERAS_MAX];
} sComparar = { .saltar = COMPARAR_SALTAR };

s32 Comparar_Acabado(void)
{
    return sComparar.rondas >= COMPARAR_RONDAS;
}

u32 Comparar_Cuadro(const ManeraDibujo *maneras, s32 n, s32 quieto, const MedidaCuadro *m)
{
    s32 i = sComparar.cual;

    if (n > MANERAS_MAX)
        n = MANERAS_MAX;
    if (Comparar_Acabado())
        return maneras[n - 1].tecnicas;
    if (quieto < COMPARAR_QUIETO) {
        sComparar.saltar = COMPARAR_SALTAR + 1;         /* y este, que aún se dibuja con la normal */
        return maneras[n - 1].tecnicas;
    }
    sComparar.cuadro++;
    if (sComparar.saltar > 0) {
        sComparar.saltar--;
    } else {
        if (m->cpu_vale) {
            contar(&sComparar.cpu[i], m->cpu.us, 0);
            sComparar.perdidos[i] += m->perdidos;
        }
        if (m->ge_vale)
            contar(&sComparar.ge[i], m->ge.us, 0);
    }
    if (sComparar.cuadro >= COMPARAR_CUADROS) {
        sComparar.cuadro = 0;
        sComparar.saltar = COMPARAR_SALTAR;
        sComparar.cual = (i + 1) % n;
        sComparar.rondas += sComparar.cual == 0;
    }
    return maneras[Comparar_Acabado() ? n - 1 : sComparar.cual].tecnicas;
}

void Comparar_Anotar(const ManeraDibujo *maneras, s32 n)
{
    s32 i;

    if (sComparar.anotado)
        return;
    sComparar.anotado = 1;
    Registro("medir: %s", Comparar_Acabado() ? "comparacion completa, con el menu quieto"
                                             : "SIN ACABAR: se salio antes de completar las dos rondas");
    for (i = 0; i < n && i < MANERAS_MAX; i++) {
        const Cuenta *c = &sComparar.cpu[i], *g = &sComparar.ge[i];

        if (g->n > 0)
            Registro("medir %s: %u cuadros, perdidos %u, CPU media %u us, max %u us; GE media %u us, max %u us, pasan de %u: %u",
                     maneras[i].nombre, g->n, sComparar.perdidos[i], media(c), c->peor, media(g), g->peor, MEDIDAS_TOPE, g->pasan);
    }
}
