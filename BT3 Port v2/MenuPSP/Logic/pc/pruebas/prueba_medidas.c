/* Pruebas de medidas.c: qué se cuenta, en qué grupo y cuándo se escribe. */
#include <assert.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

#include "../../psp/medidas.h"
#include "../../psp/programa.h"
#include "../dib_anota.h"

static char registro[8192];

void Registro(const char *formato, ...)
{
    size_t usado = strlen(registro);
    char linea[400];
    va_list args;

    va_start(args, formato);
    vsnprintf(linea, sizeof linea, formato, args);
    va_end(args);
    assert(strlen(linea) < 280);        /* lo que cabe en el registro de sistema.c */
    assert(usado + strlen(linea) + 2 < sizeof registro);
    strcat(strcat(registro, linea), "\n");
}

void Anota_CuadroTerminado(void)
{
}

static MedidaCuadro cuadro(u32 cpu, u32 ge)
{
    MedidaCuadro m = { { cpu, 0, 0 }, { ge, 0, 0 }, 1, 1, 10, 0, 5 };

    return m;
}

static s32 esta(const char *texto)
{
    return strstr(registro, texto) != NULL;
}

static void grupos(void)
{
    MedidaCuadro m;

    registro[0] = 0;
    Medidas_Anotar();
    assert(registro[0] == 0);
    Medidas_Pantalla("menu", 184999, 1000, 2000);
    m = cuadro(1000, 2000);
    Medidas_Cuadro(&m);
    m = cuadro(3000, 17000);
    m.dibujos = 50;
    m.envio = 77;
    Medidas_Cuadro(&m);
    m = cuadro(30000, 24000);           /* la CPU ha coincidido con la tarjeta; el GE, no */
    m.cpu.tarjeta = 1;
    m.perdidos = 2;
    Medidas_Cuadro(&m);
    m = cuadro(9000, 9500);             /* los fundidos, aparte aunque haya tarjeta */
    m.cpu.tarjeta = m.cpu.fundido = m.ge.fundido = 1;
    Medidas_Cuadro(&m);
    m = cuadro(99999, 99999);           /* ha escrito en el registro */
    m.cpu_vale = m.ge_vale = 0;
    m.perdidos = 9;
    Medidas_Cuadro(&m);
    assert(registro[0] == 0);           /* nada mientras se mueve */
    Medidas_Anotar();
    assert(esta("menu: 5 cuadros, carga 184 ms, cuadros perdidos 2 de 4, dibujos max 50, envio max 77 us, heap libre 1000 KB, "
                "memoria libre 2000 KB\n"));
    assert(esta("  CPU, normal: 2 cuadros, media 2000 us, max 3000 us (cuadro 2), pasan de 16600: 0\n"));
    assert(esta("  CPU, con lectura de la tarjeta: 1 cuadros, media 30000 us, max 30000 us (cuadro 3), pasan de 16600: 1\n"));
    assert(esta("  CPU, fundidos: 1 cuadros, media 9000 us"));
    assert(esta("  GE, normal: 3 cuadros, media 14333 us, max 24000 us (cuadro 3), pasan de 16600: 2\n"));
    assert(!esta("GE, con lectura") && esta("  GE, fundidos: 1 cuadros, media 9500 us"));
    registro[0] = 0;
    Medidas_Anotar();                   /* una sola vez */
    assert(registro[0] == 0);
}

static const ManeraDibujo MANERAS[] = { { "antes", 0 }, { "letras", 1 }, { "todo", 31 } };
#define TANDA (COMPARAR_CUADROS - COMPARAR_SALTAR)

/* Todo en una sola pasada, porque se compara una sola vez por ejecución. */
static void comparar(void)
{
    char linea[200];
    MedidaCuadro m;
    u32 t;
    s32 i, k, n = 0;

    /* mientras no lleve quieto lo bastante, la manera normal, y no cuenta */
    registro[0] = 0;
    for (i = 0; i < COMPARAR_QUIETO; i++) {
        m = cuadro(70000, 70000);
        t = Comparar_Cuadro(MANERAS, 3, i, &m);
        assert(t == 31 && !Comparar_Acabado());
    }
    m = cuadro(70000, 70000);           /* este se dibujó aún con la normal */
    t = Comparar_Cuadro(MANERAS, 3, COMPARAR_QUIETO, &m);
    for (i = 1; i < COMPARAR_RONDAS * 3 * COMPARAR_CUADROS; i++) {
        k = i / COMPARAR_CUADROS % 3;
        assert(t == MANERAS[k].tecnicas && !Comparar_Acabado());
        /* los primeros de cada tanda, disparatados: no cuentan */
        m = cuadro(i % COMPARAR_CUADROS < COMPARAR_SALTAR ? 90000 : 1000 * (k + 1), 5000 + k * 100);
        m.perdidos = i % COMPARAR_CUADROS < COMPARAR_SALTAR ? 50 : i % 100 == 99 ? 1 : 0;
        if (i == COMPARAR_CUADROS + 100) {          /* se mueve el cursor: se espera con la normal y se sigue por donde iba */
            for (n = 0; n < 500; n++) {
                MedidaCuadro mal = cuadro(80000, 80000);

                assert(Comparar_Cuadro(MANERAS, 3, n % 50, &mal) == 31);
            }
        }
        t = Comparar_Cuadro(MANERAS, 3, COMPARAR_QUIETO + i, &m);
    }
    /* justo dos rondas: con la normal para siempre, y nada más cuenta */
    assert(Comparar_Acabado() && t == 31 && registro[0] == 0);
    for (i = 0; i < 5000; i++) {
        m = cuadro(60000, 60000);
        assert(Comparar_Cuadro(MANERAS, 3, i, &m) == 31);
    }
    Comparar_Anotar(MANERAS, 3);
    assert(esta("medir: comparacion completa"));
    snprintf(linea, sizeof linea, "medir antes: %d cuadros, perdidos 6, CPU media 1000 us, max 1000 us; GE media 5000 us, max 5000 us, "
             "pasan de 16600: 0\n", 2 * TANDA - 1);
    assert(esta(linea));
    /* tras la interrupción se saltan otros cuantos */
    snprintf(linea, sizeof linea, "medir letras: %d cuadros, perdidos 6, CPU media 2000 us, max 2000 us", 2 * TANDA - COMPARAR_SALTAR - 1);
    assert(esta(linea));
    snprintf(linea, sizeof linea, "medir todo: %d cuadros, perdidos 6, CPU media 3000 us, max 3000 us", 2 * TANDA);
    assert(esta(linea));
    registro[0] = 0;
    Comparar_Anotar(MANERAS, 3);        /* una sola vez */
    assert(registro[0] == 0);
}

/* Se sale antes de acabar */
static void sin_acabar(void)
{
    MedidaCuadro m = cuadro(1000, 2000);
    s32 i;

    registro[0] = 0;
    for (i = 0; i < 400; i++)
        Comparar_Cuadro(MANERAS, 3, COMPARAR_QUIETO, &m);
    Comparar_Anotar(MANERAS, 3);
    assert(esta("medir: SIN ACABAR") && esta("medir antes: ") && esta("medir letras: ") && !esta("medir todo"));
}

int main(void)
{
    pid_t hijo;
    int estado;

    grupos();
    fflush(stdout);
    hijo = fork();                      /* la comparación es una por programa */
    if (hijo == 0) {
        sin_acabar();
        _exit(0);
    }
    assert(hijo > 0 && waitpid(hijo, &estado, 0) == hijo && estado == 0);
    comparar();
    printf("3 pruebas OK\n");
    return 0;
}
