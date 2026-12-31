/* Pruebas de sonido.c con archivos inventados, que se escriben en una carpeta temporal. El lector y el mezclador se llaman
 * a mano, así que el orden entre ellos lo decide cada prueba. Con los datos del juego se prueba en prueba_logica.c. */
#include <assert.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#include "../../psp/programa.h"
#include "../../psp/sonido.h"
#include "../sonido_pc.h"
#include "sys/adx.h"
#include "sys/save.h"
#include "sys/snd.h"

#define VOZ 0x9000
#define VOZ_CORTA 0x9001
#define MUSICA_2 0x10B17
#define MUSICA 0x10B16
#define ROTO 0x9002
#define NO_ESTA 0x9003
#define VOZ_2 0x9005
#define BANCO 0x14C

#define N_MUSICA 70000          /* más de dos búferes: 896 bloques de 32 en cada uno */
#define BUCLE_INI 1000          /* ni el principio ni el fin caen en el principio de un bloque */
#define BUCLE_FIN 69990
#define N_MUSICA_2 80000        /* el trozo de antes de la vuelta dura más que la pausa del botón, como en la del título */
#define N_VOZ 150000            /* tres lecturas */
#define N_CORTA 100

static SaveData partida;
static char carpeta[] = "/tmp/bt3sonidoXXXXXX";
static char registro[8192];
static void (*al_registrar)(void);
static s16 salida[2 * 200000], otra[2 * 200000];

void Registro(const char *formato, ...)
{
    size_t usado = strlen(registro);
    va_list args;

    va_start(args, formato);
    usado += vsnprintf(registro + usado, sizeof registro - usado, formato, args);
    va_end(args);
    assert(usado + 1 < sizeof registro);
    strcat(registro, "\n");
    if (al_registrar != NULL)
        al_registrar();
}

void Error_Archivo(const char *nombre)
{
    fprintf(stderr, "Error_Archivo: %s\n", nombre);
    exit(1);
}

/* ---- Archivos inventados ---- */

static void be(u8 *p, u32 v, s32 bytes)
{
    while (bytes-- > 0) {
        p[bytes] = v;
        v >>= 8;
    }
}

static void le(u8 *p, u32 v, s32 bytes)
{
    s32 i;

    for (i = 0; i < bytes; i++, v >>= 8)
        p[i] = v;
}

static u8 sBancoBueno[0x400];

static void escribir(const char *nombre, const u8 *d, s32 tam)
{
    char ruta[64];
    FILE *f;

    snprintf(ruta, sizeof ruta, "%s/%s", carpeta, nombre);
    f = fopen(ruta, "wb");
    assert(f != NULL && fwrite(d, 1, tam, f) == (size_t)tam);
    fclose(f);
}

#define DATOS_ADX 0x40

static s32 bytes_adx(s32 canales, s32 muestras)
{
    return DATOS_ADX + (muestras + 31) / 32 * 18 * canales;
}

/* A 44 100 Hz, para que cada muestra del archivo sea una de la salida. */
static u8 *hacer_adx(s32 canales, s32 muestras, s32 ini, s32 fin)
{
    s32 tam = bytes_adx(canales, muestras), i;
    u8 *d = calloc(1, tam);
    u32 azar = 12345 + muestras;

    be(d, 0x8000, 2);
    be(d + 2, DATOS_ADX - 4, 2);
    d[4] = 3;
    d[5] = 18;
    d[6] = 4;
    d[7] = canales;
    be(d + 8, SONIDO_HZ, 4);
    be(d + 0xC, muestras, 4);
    be(d + 0x10, 500, 2);
    d[0x12] = 4;
    if (fin != 0) {
        be(d + 0x24, 1, 4);
        be(d + 0x28, ini, 4);
        be(d + 0x30, fin, 4);
    }
    for (i = DATOS_ADX; i < tam; i++) {
        azar = azar * 1103515245 + 12345;
        d[i] = azar >> 16;
        if ((i - DATOS_ADX) % 18 < 2)       /* escala de 256 a 511 */
            d[i] = (i - DATOS_ADX) % 18 == 0 ? 1 : d[i];
    }
    return d;
}

static void escribir_adx(s32 id, const u8 *d, s32 tam)
{
    char nombre[24];

    snprintf(nombre, sizeof nombre, "a%04x.adx", (unsigned)id);
    escribir(nombre, d, tam);
}

/* Banco con dos muestras a 44 100 Hz y la forma de los del juego: 0, tres marcos constantes a 28672; 1, lo mismo en bucle.
 * La secuencia 0 usa el timbre 1, y el timbre 1, la muestra 0: hay que seguir las tablas. */
#define MARCOS 3
static void escribir_banco(void)
{
    static u8 d[0x400];
    u8 *hd = d + 0xC0, *vagi = hd + 0x50, *setb = vagi + 0x40, *seq = d + 0x200, *sesq = seq + 0x30;
    s32 i, k;

    memset(d, 0, sizeof d);
    le(d + 4, 0x40, 4);
    le(d + 8, 0xC0, 4);
    le(d + 0xC, 0x200, 4);
    le(d + 0x10, 0x400, 4);
    for (k = 0; k < 2; k++)
        for (i = 0; i < MARCOS; i++) {
            u8 *m = d + 0x40 + (k * MARCOS + i) * 16;

            m[1] = (i == MARCOS - 1 ? (k ? 3 : 1) : 0) | (i == 1 && k ? 4 : 0);
            memset(m + 2, 0x77, 14);
        }
    memcpy(hd, "IECSsreV", 8);
    memcpy(hd + 0x10, "IECSdaeH", 8);
    le(seq + 0x28, 0x30, 4);
    le(hd + 0x30, 0x50, 4);
    le(hd + 0x34, 0x90, 4);
    memcpy(vagi, "IECSigaV", 8);
    le(vagi + 0xC, 1, 4);
    for (k = 0; k < 2; k++) {
        le(vagi + 0x10 + 4 * k, 0x18 + 8 * k, 4);
        le(vagi + 0x18 + 8 * k, k * MARCOS * 16, 4);
        le(vagi + 0x1C + 8 * k, SONIDO_HZ, 2);
        vagi[0x1E + 8 * k] = k;
    }
    memcpy(setb, "IECSbteS", 8);
    setb[0x20] = 50;
    setb[0x22] = 1;
    for (k = 0; k < 2; k++) {
        setb[0x24 + 50 * k] = 1 - k;
        setb[0x24 + 50 * k + 3] = 100;
    }
    memcpy(sesq, "IECSqseS", 8);
    le(sesq + 0x24, 1, 4);
    for (k = 0; k < 2; k++) {
        u8 *s = sesq + 0x40 + 0x20 * k;

        le(sesq + 0x34 + 4 * k, s - sesq, 4);
        s[4] = 100;
        s[0x11] = 0x90;
        s[0x13] = 1 - k;
        s[0x14] = 100;
    }
    escribir("a014c.bin", d, sizeof d);
    memcpy(sBancoBueno, d, sizeof d);
}

/* Lo que tiene que sonar: decodificado de una vez, con el bucle deshecho. */
static s32 *esperar_adx(const u8 *d, s32 canales, s32 ini, s32 fin, s32 total)
{
    s32 *todo = malloc(sizeof(s32) * (fin + 32)), *sal = malloc(sizeof(s32) * total);
    s32 c1, c2, hist[2][2] = { { 0 } }, b, ch, i, pos = 0;

    Sonido_CoeficientesAdx(500, SONIDO_HZ, &c1, &c2);
    for (b = 0; b * 32 < fin; b++)
        for (ch = 0; ch < canales; ch++)
            assert(Sonido_BloqueAdx(d + DATOS_ADX + (b * canales + ch) * 18, c1, c2, hist[ch], todo + b * 32, ch));
    for (i = 0; i < total; i++) {
        sal[i] = pos < fin ? todo[pos] : 0;
        if (++pos >= fin && ini >= 0)
            pos = ini;
    }
    free(todo);
    return sal;
}

/* ---- Ayudas ---- */

/* Como en la consola: el lector pasa varias veces por bloque. */
static void sonar(s16 *donde, s32 bloques)
{
    s32 i;

    for (i = 0; i < bloques; i++) {
        Sonido_Leer();
        Sonido_Leer();
        Sonido_Mezclar(donde + 2 * SONIDO_BLOQUE * i, SONIDO_BLOQUE);
    }
}

static s32 silencio(const s16 *p, s32 muestras)
{
    s32 i;

    for (i = 0; i < 2 * muestras; i++)
        if (p[i] != 0)
            return 0;
    return 1;
}

static s32 anotado(const char *texto)
{
    s32 n = 0;
    const char *p = registro;

    while ((p = strstr(p, texto)) != NULL) {
        n++;
        p++;
    }
    return n;
}

static void empezar(void)
{
    Adx_StopAll();
    Snd_UnloadBank(2);
    Sonido_Leer();
    assert(gSonidoPcAbiertos == 0);
    gSonidoPcFalla = 0;
    partida.bgmVolume = partida.seVolume = SAVE_VOLUME_DEFAULT;
    Snd_SetStereo(1);
    Sonido_Anotar();
    registro[0] = 0;
    memset(salida, 0x55, sizeof salida);
}

/* ---- Las cinco del plan ---- */

static void bloque_vag(void)
{
    u8 b[16] = { 0x10, 5, 0xF1, 0x70, 0x07 };   /* filtro 1 (60/64), sin desplazar; nibbles 1, -1, 0, 7, 7, 0... */
    static const s32 bien[] = { 4096, -256, -240, 28447, 32767, 32767 };
    s32 h[2] = { 0, 0 }, pcm[28];

    assert(Sonido_BloqueVag(b, h, pcm) == 5);
    assert(memcmp(pcm, bien, sizeof bien) == 0);
    memset(b, 0, sizeof b);
    b[0] = 0x2C;                                /* filtro 2 (115/64 y -52/64), desplazado 12 */
    b[2] = 0x07;
    h[0] = h[1] = 0;
    assert(Sonido_BloqueVag(b, h, pcm) == 0 && pcm[0] == 7 && pcm[1] == 12 && pcm[2] == 15);
    b[0] = 0x70;                                /* un filtro que no existe calla */
    assert(Sonido_BloqueVag(b, h, pcm) == 0 && pcm[0] == 0 && pcm[27] == 0);
}

static void bloque_adx(void)
{
    u8 b[18] = { 0x01, 0x00, 0x12, 0xF0 };      /* escala 256; nibbles 1, 2, -1, 0 */
    static const s32 bien[] = { 256, 930, 1091, 1161 };
    s32 c1, c2, h[2] = { 0, 0 }, pcm[32], i;

    Sonido_CoeficientesAdx(500, 24000, &c1, &c2);
    assert(c1 == 6688 && c2 == -2730);
    assert(Sonido_BloqueAdx(b, c1, c2, h, pcm, 0));
    assert(memcmp(pcm, bien, sizeof bien) == 0);
    h[0] = h[1] = 0;
    assert(Sonido_BloqueAdx(b, c1, c2, h, pcm, 1) && pcm[2] == 2182);
    memset(b, 0x77, sizeof b);                  /* escala 0x7777 y todo 7: se recorta */
    for (i = 0; i < 4; i++)
        assert(Sonido_BloqueAdx(b, c1, c2, h, pcm, 0));
    assert(pcm[31] == 32767);
    b[0] = 0x80;
    assert(!Sonido_BloqueAdx(b, c1, c2, h, pcm, 0));
}

static void efectos_con_saturacion(void)
{
    s32 uno, i, dura = 28 * MARCOS;

    Snd_LoadBankFile(2, BANCO);
    /* suena tras el Snd_Update siguiente, no antes, y acaba con su última muestra */
    assert(Snd_PlaySe(2, 0) >= 0);
    sonar(salida, 1);
    assert(silencio(salida, SONIDO_BLOQUE));
    Snd_Update();
    sonar(salida, 1);
    uno = salida[2 * 40];
    /* 28672 por lo de Snd_ScaleVolume (0x40 y 0xE0: 112 de 127) y por secuencia, nota y timbre a 100 de 127 y la mitad */
    assert(abs(uno - (s32)(28672 * (112 / 127.0) * (100 / 127.0) * (100 / 127.0) * (100 / 127.0) / 2)) <= 3);
    assert(salida[2 * 40 + 1] == uno && salida[2 * (dura - 1)] == uno);
    assert(silencio(salida + 2 * (dura + 2), SONIDO_BLOQUE - dura - 2));

    Snd_PlaySe(2, 0);
    Snd_PlaySe(2, 0);
    Snd_Update();
    sonar(salida, 1);
    assert(abs(salida[2 * 40] - 2 * uno) <= 1);
    for (i = 0; i < 12; i++)
        Snd_PlaySeEx(2, 0, 0x7F, 0, 0);
    Snd_Update();
    sonar(salida, 1);
    assert(salida[2 * 40] == 32767);

    /* la opción de volumen, el lado y el tono */
    partida.seVolume = 0;
    Snd_PlaySe(2, 0);
    Snd_Update();
    sonar(salida, 1);
    assert(silencio(salida, SONIDO_BLOQUE));
    partida.seVolume = 9;
    Snd_PlaySeEx(2, 0, 0x40, -0x40, 64);        /* todo a la izquierda y una octava más arriba */
    Snd_Update();
    sonar(salida, 1);
    assert(salida[2 * 20] > uno && salida[2 * 20 + 1] == 0);
    assert(silencio(salida + 2 * (dura / 2 + 2), 100));

    /* la que tiene bucle no acaba hasta quitar el banco, y sin banco no suena nada */
    Snd_PlaySe(2, 1);
    Snd_Update();
    sonar(salida, 4);
    assert(salida[2 * 4 * SONIDO_BLOQUE - 2] == uno);
    for (i = 0; i < SND_QUEUE_MAX; i++)
        assert(Snd_PlaySe(2, 0) >= 0);
    assert(Snd_PlaySe(2, 0) == -1);
    Snd_UnloadBank(2);
    Snd_Update();
    assert(Snd_PlaySe(2, 0) == -1);
    sonar(salida, 1);
    assert(silencio(salida, SONIDO_BLOQUE));
}

static s32 pico(const s16 *p, s32 muestras)
{
    s32 i, m = 0;

    for (i = 0; i < 2 * muestras; i++)
        if (abs(p[i]) > m)
            m = abs(p[i]);
    return m;
}

static void fundido(void)
{
    s32 i, antes, ahora;

    Bgm_Play(MUSICA);
    sonar(salida, 4);
    antes = pico(salida + 2 * 3 * SONIDO_BLOQUE, SONIDO_BLOQUE);
    assert(antes > 100);
    /* 12 dB por paso, desde los -12,9 dB del volumen normal: 7 pasos hasta -96,9, o sea, silencio */
    for (i = 0; i < 7; i++) {
        Bgm_FadeOutStep();
        sonar(salida, 2);
        ahora = pico(salida + 2 * SONIDO_BLOQUE, SONIDO_BLOQUE);
        assert(i > 2 || abs(ahora * 1000 / antes - 251) < 30);
        assert(ahora < antes || ahora == 0);
        antes = ahora;
    }
    assert(antes == 0);
    Bgm_FadeOutStep();
    sonar(salida, 1);
    assert(silencio(salida, SONIDO_BLOQUE));
    /* la siguiente vuelve a su volumen, sin subir desde el silencio */
    Bgm_Play(MUSICA);
    sonar(salida, 1);
    assert(pico(salida, 64) > 100);
    Bgm_SetVolume(0);
    sonar(salida, 2);
    assert(silencio(salida + 2 * SONIDO_BLOQUE, SONIDO_BLOQUE));
}

/* Suspender en el bloque `cuando`: se tiene que oír exactamente lo mismo que sin suspender. */
static void suspender(void)
{
    s32 cuando, i, aperturas;

    Bgm_Play(MUSICA);
    sonar(otra, 100);
    for (cuando = 1; cuando < 80; cuando += 13) {
        Adx_StopAll();
        Bgm_Play(MUSICA);
        aperturas = gSonidoPcAperturas;
        sonar(salida, cuando);
        Sonido_Suspendido();
        SonidoPc_Invalidar();
        gSonidoPcFalla = 1;
        for (i = 0; i < 5; i++)
            Sonido_Leer();
        Sonido_Reanudado();
        Sonido_Leer();                          /* la tarjeta tarda en volver: el primer intento falla */
        gSonidoPcFalla = 0;
        sonar(salida + 2 * cuando * SONIDO_BLOQUE, 100 - cuando);
        assert(memcmp(salida, otra, 100 * SONIDO_BLOQUE * 4) == 0);
        assert(gSonidoPcAperturas == aperturas + 2 && gSonidoPcAbiertos == 1);
    }
    /* sin avisos: al fallar la lectura también se reabre */
    Adx_StopAll();
    Bgm_Play(MUSICA);
    sonar(salida, 1);
    SonidoPc_Invalidar();
    sonar(salida + 2 * SONIDO_BLOQUE, 99);
    assert(memcmp(salida, otra, 100 * SONIDO_BLOQUE * 4) == 0);
}

static void reabrir_falla(void)
{
    s32 i;

    Bgm_Play(MUSICA);
    Voice_Play(0, VOZ, 0x80, 0);
    sonar(salida, 2);
    assert(Voice_GetStat(0) == SONIDO_SONANDO);
    Sonido_Suspendido();
    SonidoPc_Invalidar();
    gSonidoPcFalla = 1;
    Sonido_Reanudado();
    for (i = 0; i < 2000; i++)
        Sonido_Leer();
    assert(gSonidoPcAbiertos == 0);
    assert(Voice_GetStat(0) == SONIDO_PARADO);
    sonar(salida, 3);
    assert(silencio(salida, 3 * SONIDO_BLOQUE));
    Sonido_Anotar();
    assert(anotado("a9000.adx") == 1 && anotado("a10b16.adx") == 1);
    /* si la tarjeta vuelve, lo siguiente que se pide suena */
    gSonidoPcFalla = 0;
    Voice_Play(0, VOZ, 0x80, 0);
    sonar(salida, 2);
    assert(Voice_GetStat(0) == SONIDO_SONANDO && !silencio(salida, 2 * SONIDO_BLOQUE));
}

/* ---- Las demás ---- */

/* Muestra a muestra: el orden de los búferes, la mezcla de los dos canales y las uniones del bucle. */
static void bucle_exacto(void)
{
    s32 total = 190 * SONIDO_BLOQUE, i, g = Sonido_Ganancia(-129);
    u8 *d = hacer_adx(2, N_MUSICA, BUCLE_INI, BUCLE_FIN);
    s32 *bien = esperar_adx(d, 2, BUCLE_INI, BUCLE_FIN, total);

    Bgm_Play(MUSICA);
    assert(Sonido_Leer());
    sonar(salida, 190);
    /* la interpolación va una muestra por detrás */
    assert(salida[0] == 0);
    for (i = 1; i < total; i++)
        assert(salida[2 * i] == (bien[i - 1] * g) >> 14 && salida[2 * i + 1] == salida[2 * i]);
    free(d);
    free(bien);
    /* volver a pedir la misma la empieza de nuevo, como en el original */
    Bgm_Play(MUSICA);
    sonar(otra, 3);
    assert(memcmp(otra, salida, 3 * SONIDO_BLOQUE * 4) == 0);
}

static void estados_de_la_voz(void)
{
    s32 bloques = 0;

    assert(Voice_GetStat(0) == SONIDO_PARADO);
    Voice_Play(0, VOZ, 0x80, 0);
    assert(Voice_GetStat(0) == SONIDO_CABECERA && Voice_GetStat(1) == SONIDO_PARADO);
    Sonido_Mezclar(salida, SONIDO_BLOQUE);      /* el lector aún no ha pasado */
    assert(silencio(salida, SONIDO_BLOQUE) && Voice_GetStat(0) == SONIDO_CABECERA);
    Sonido_Leer();
    assert(Voice_GetStat(0) == SONIDO_PREPARADO);
    while (Voice_GetStat(0) != SONIDO_SONANDO) {
        sonar(salida, 1);
        bloques++;
    }
    assert(bloques == 2);                       /* el primero se oye mientras se mezcla el segundo */
    while (Voice_GetStat(0) == SONIDO_SONANDO) {
        sonar(salida, 1);
        bloques++;
    }
    assert(Voice_GetStat(0) == SONIDO_ACABANDO && bloques == N_VOZ / SONIDO_BLOQUE + 1);
    sonar(salida, 1);
    assert(Voice_GetStat(0) == SONIDO_ACABANDO);
    sonar(salida, 1);
    assert(Voice_GetStat(0) == SONIDO_TERMINADO && gSonidoPcAbiertos == 0);
    sonar(salida, 3);
    assert(Voice_GetStat(0) == SONIDO_TERMINADO && silencio(salida, 3 * SONIDO_BLOQUE));

    /* otra petición encima: los estados vuelven a empezar; y parar, en cualquier momento */
    Voice_Play(0, VOZ, 0x80, 0);
    sonar(salida, 3);
    Voice_Play(0, VOZ_CORTA, 0x80, 0);
    assert(Voice_GetStat(0) == SONIDO_CABECERA);
    sonar(salida, 3);
    assert(Voice_GetStat(0) == SONIDO_TERMINADO);
    Voice_Play(0, VOZ, 0x80, 0);
    Voice_Stop(0);
    sonar(salida, 2);
    assert(Voice_GetStat(0) == SONIDO_PARADO && silencio(salida, 2 * SONIDO_BLOQUE) && gSonidoPcAbiertos == 0);
}

static void archivo_que_falta(void)
{
    s32 i;

    for (i = 0; i < 3; i++) {
        Voice_Play(0, NO_ESTA, 0x80, 0);
        sonar(salida, 1);
        assert(Voice_GetStat(0) == SONIDO_TERMINADO && silencio(salida, SONIDO_BLOQUE));
    }
    Voice_Play(0, ROTO, 0x80, 0);
    sonar(salida, 1);
    assert(Voice_GetStat(0) == SONIDO_TERMINADO && gSonidoPcAbiertos == 0);
    Snd_LoadBankFile(1, 0x14B);
    assert(Snd_PlaySe(1, 0) == -1);
    Sonido_Anotar();
    Sonido_Anotar();
    assert(anotado("a9003.adx") == 1 && anotado("a9002.adx") == 1 && anotado("a014b.bin") == 1);
}

/* La tarjeta va lenta: silencio, se cuenta y sigue por donde iba. */
static void lector_lento(void)
{
    s32 n = 896 * 32 / SONIDO_BLOQUE;           /* bloques que caben en un búfer: 28 justos */

    Bgm_Play(MUSICA);
    sonar(otra, n + 4);
    Bgm_Play(MUSICA);
    Sonido_Leer();
    Sonido_Mezclar(salida, SONIDO_BLOQUE * n);
    assert(memcmp(salida, otra, n * SONIDO_BLOQUE * 4) == 0);
    Sonido_Mezclar(salida, SONIDO_BLOQUE);
    assert(silencio(salida + 2, SONIDO_BLOQUE - 1));
    sonar(salida, 2);
    assert(memcmp(salida + 2, otra + 2 * (n * SONIDO_BLOQUE + 1), 2 * SONIDO_BLOQUE - 4) == 0);
    Sonido_Anotar();
    assert(anotado("huecos 4") == 1);           /* trozos de 256 muestras */
}

static void opciones(void)
{
    s32 normal;

    partida.bgmVolume = 0;
    Bgm_Play(MUSICA);
    sonar(salida, 2);
    assert(silencio(salida, 2 * SONIDO_BLOQUE));
    partida.bgmVolume = 9;
    Voice_Play(0, VOZ, 0x80, 0x40);             /* a la derecha: queda (15 - 15) / 15 a la izquierda */
    sonar(salida, 2);
    normal = pico(salida, 2 * SONIDO_BLOQUE);
    assert(normal > 100 && salida[2 * 700] == 0 && salida[2 * 702] == 0);
    Snd_SetStereo(0);                           /* en mono, los lados no cuentan */
    sonar(salida, 2);
    assert(salida[2 * 1700] == salida[2 * 1700 + 1] && !silencio(salida, 2 * SONIDO_BLOQUE));
}

/* Con cualquier byte de las cabeceras cambiado puede sonar mal, pero ni se sale de la memoria (lo vigila el analizador) ni
 * se queda atascado. */
static void archivos_danados(void)
{
    static u8 d[0x400];
    u8 *adx = hacer_adx(2, N_CORTA, 10, 90);
    s32 i, k, cargados = 0;

    srand(1);
    for (i = 0; i < 3000; i++) {
        memcpy(d, sBancoBueno, sizeof d);
        k = rand() % 3 == 0 ? rand() % 0x14 : 0xC0 + rand() % 0x240;
        d[k] = rand();
        escribir("a014c.bin", d, sizeof d);
        Snd_LoadBankFile(2, BANCO);
        if (Snd_PlaySe(2, 0) >= 0 && Snd_PlaySe(2, 1) >= 0)
            cargados++;
        Snd_Update();
        sonar(salida, 1);
        Snd_UnloadBank(2);
        registro[0] = 0;
    }
    assert(cargados > 100 && cargados < 2990);
    escribir("a014c.bin", sBancoBueno, sizeof d);
    for (i = 0; i < 1000; i++) {
        u8 antes = adx[k = rand() % DATOS_ADX];

        adx[k] = rand();
        escribir_adx(ROTO, adx, bytes_adx(2, N_CORTA));
        adx[k] = antes;
        Voice_Play(0, ROTO, 0x80, 0);
        sonar(salida, 2);
        registro[0] = 0;
    }
    free(adx);
}

/* La tarjeta deja de responder justo antes de la operación `corte` de un archivo que empieza: abrir, leer la cabecera o leer
 * el primer trozo. */
static s32 operacion, corte, con_aviso;

static void cortar(void)
{
    if (operacion++ != corte)
        return;
    SonidoPc_Invalidar();
    gSonidoPcFalla = 1;
    if (con_aviso)
        Sonido_Suspendido();
}

static void corte_al_empezar(void)
{
    s32 i, vuelve;

    Voice_Play(0, VOZ_2, 0x80, 0);
    sonar(otra, 150);
    for (vuelve = 1; vuelve >= 0; vuelve--)     /* primero las que no deben anotar ningún fallo */
        for (corte = 0; corte < 3; corte++)
            for (con_aviso = 0; con_aviso < 2; con_aviso++) {
                Adx_StopAll();
                Sonido_Leer();
                operacion = 0;
                gSonidoPcAntes = cortar;
                Voice_Play(0, VOZ_2, 0x80, 0);
                for (i = 0; i < 20; i++)
                    Sonido_Leer();
                assert(operacion > corte && Voice_GetStat(0) == SONIDO_CABECERA);
                if (con_aviso)
                    Sonido_Reanudado();
                for (i = 0; i < (vuelve ? 30 : 2000); i++)
                    Sonido_Leer();
                gSonidoPcFalla = 0;
                gSonidoPcAntes = NULL;
                if (vuelve) {           /* empieza desde el principio, sin perder nada */
                    for (i = 0; i < 15; i++)
                        Sonido_Leer();
                    assert(Voice_GetStat(0) == SONIDO_PREPARADO);
                    sonar(salida, 150);
                    assert(memcmp(salida, otra, 150 * SONIDO_BLOQUE * 4) == 0);
                    assert(Voice_GetStat(0) == SONIDO_TERMINADO);
                    Sonido_Anotar();
                    assert(anotado("a9005") == 0);
                } else {
                    assert(Voice_GetStat(0) == SONIDO_PARADO && gSonidoPcAbiertos == 0);
                }
            }
    Sonido_Anotar();
    assert(anotado("a9005.adx: no se pudo leer") == 1);
}

/* Un archivo que no existe acaba en el acto, y uno que existe pero no se ve porque la tarjeta está volviendo, no. */
static void falta_al_despertar(void)
{
    char de[64], a[64];
    s32 i;

    snprintf(de, sizeof de, "%s/a9001.adx", carpeta);
    snprintf(a, sizeof a, "%s/fuera", carpeta);
    assert(rename(de, a) == 0);
    Sonido_Suspendido();
    Sonido_Reanudado();
    Voice_Play(0, VOZ_CORTA, 0x80, 0);
    for (i = 0; i < 100; i++)
        Sonido_Leer();
    assert(Voice_GetStat(0) == SONIDO_CABECERA);
    assert(rename(a, de) == 0);
    for (i = 0; i < 15; i++)
        Sonido_Leer();
    assert(Voice_GetStat(0) == SONIDO_PREPARADO);
    for (i = 0; i < 500; i++)
        Sonido_Leer();
    Voice_Play(0, NO_ESTA + 1, 0x80, 0);
    Sonido_Leer();
    assert(Voice_GetStat(0) == SONIDO_TERMINADO);
}

/* El banco lo carga el hilo del juego: la tarjeta falla unas veces, o siempre. */
static s32 vuelve_en;

static void volver(void)
{
    if (++operacion == vuelve_en)
        gSonidoPcFalla = 0;
}

static void banco_con_fallos(void)
{
    operacion = 0;
    vuelve_en = 6;
    gSonidoPcFalla = 1;
    gSonidoPcAntes = volver;
    Snd_LoadBankFile(2, BANCO);
    assert(Snd_PlaySe(2, 0) >= 0);
    Snd_UnloadBank(2);

    operacion = 0;
    corte = 1;                  /* se abre, pero no se lee; y ya no vuelve */
    con_aviso = 0;
    gSonidoPcAntes = cortar;
    Snd_LoadBankFile(2, BANCO);
    assert(Snd_PlaySe(2, 0) == -1 && operacion > 10 && operacion < 100 && gSonidoPcAbiertos == 0);
    Sonido_Anotar();
    assert(anotado("a014c.bin: no se pudo leer") == 1);

    gSonidoPcFalla = 0;         /* si no existe, a la primera */
    operacion = 0;
    corte = -1;
    Snd_LoadBankFile(1, 0x14A);
    assert(operacion == 1);
    gSonidoPcAntes = NULL;
}

/* Otro hilo que entra al pedir una pista no oye la anterior con el volumen de la nueva. */
static void nada_debe_sonar(void)
{
    static s16 b[2 * SONIDO_BLOQUE];

    Sonido_Mezclar(b, SONIDO_BLOQUE);
    assert(silencio(b, SONIDO_BLOQUE));
}

static void sin_golpe_al_cambiar(void)
{
    s32 i;

    Bgm_Play(MUSICA);
    sonar(salida, 2);
    for (i = 0; i < 8; i++)
        Bgm_FadeOutStep();
    sonar(salida, 2);
    gSonidoPcInterrumpe = nada_debe_sonar;
    Bgm_Play(MUSICA);
    gSonidoPcInterrumpe = NULL;
    sonar(salida, 1);
    assert(!silencio(salida, SONIDO_BLOQUE));
}

static void otra_voz(void)
{
    al_registrar = NULL;
    Voice_Play(0, NO_ESTA, 0x80, 0);
}

static void cuentas_enteras(void)
{
    al_registrar = otra_voz;            /* se pide mientras se escribe el resumen */
    Sonido_Anotar();
    assert(anotado("voces 0 ") == 1);
    Sonido_Anotar();
    assert(anotado("voces 1 ") == 1);
}

static s32 operaciones;

static void contar(void)
{
    operaciones++;
}

/* El botón de apagar que no acaba en dormir: se deja la tarjeta un momento y no se nota. */
static void boton_sin_dormir(void)
{
    s32 cuando, i, aperturas;

    Bgm_Play(MUSICA_2);
    sonar(otra, 100);
    for (cuando = 1; cuando < 60; cuando++) {
        Adx_StopAll();
        Bgm_Play(MUSICA_2);
        sonar(salida, cuando);
        aperturas = gSonidoPcAperturas;
        operaciones = 0;
        gSonidoPcAntes = contar;
        Sonido_BotonApagado();
        for (i = 0; i < 20; i++)        /* 40 pasadas: unos 400 ms */
            sonar(salida + 2 * (cuando + i) * SONIDO_BLOQUE, 1);
        assert(operaciones == 0);
        sonar(salida + 2 * (cuando + 20) * SONIDO_BLOQUE, 80 - cuando);
        gSonidoPcAntes = NULL;
        assert(operaciones > 0 && gSonidoPcAperturas == aperturas);
        assert(memcmp(salida, otra, 100 * SONIDO_BLOQUE * 4) == 0);
    }
    Sonido_Anotar();
    assert(anotado("huecos 0") == 1);
}

/* Las voces, juntas en un archivo: suenan igual que sueltas, y ese archivo se abre una sola vez. */
#define VOZ_P 0x9100
#define VOZ_P_CORTA 0x9101
#define VOZ_P_MAL 0x9102
#define FICHA 0x50

static s32 escribir_paquete(s32 quitar)
{
    static u8 d[200000];
    const s32 ids[3] = { VOZ_P, VOZ_P_CORTA, VOZ_P_MAL };
    s32 pos = 8 + 3 * FICHA + 13, i, tam;       /* sin alinear: también tiene que valer */
    u8 *adx;

    memset(d, 0, sizeof d);
    memcpy(d, "VOZ1", 4);
    le(d + 4, 3, 4);
    for (i = 0; i < 3; i++) {
        adx = hacer_adx(1, i == 0 ? N_VOZ : N_CORTA, 0, 0);
        tam = bytes_adx(1, i == 0 ? N_VOZ : N_CORTA);
        le(d + 8 + i * FICHA, ids[i], 4);
        le(d + 8 + i * FICHA + 4, i == 2 ? 0x7FFFFF00 : pos, 4);
        le(d + 8 + i * FICHA + 8, tam, 4);
        memcpy(d + 8 + i * FICHA + 16, adx, 0x40);
        memcpy(d + pos, adx, tam);
        pos += tam;
        free(adx);
    }
    escribir("voces.bin", d, pos - quitar);
    return pos;
}

static void paquete_de_voces(void)
{
    s32 i, aperturas, tam;

    Voice_Play(0, VOZ_2, 0x80, 0);
    sonar(otra, 150);
    tam = escribir_paquete(0);
    Sonido_Datos(carpeta);
    aperturas = gSonidoPcAperturas;
    Voice_Play(0, VOZ_P, 0x80, 0);
    sonar(salida, 150);
    assert(memcmp(salida, otra, 150 * SONIDO_BLOQUE * 4) == 0 && Voice_GetStat(0) == SONIDO_TERMINADO);

    /* moviendo el cursor deprisa: una lectura por voz */
    gSonidoPcAntes = contar;
    for (i = 0; i < 10; i++) {
        operaciones = 0;
        Voice_Play(0, i & 1 ? VOZ_P_CORTA : VOZ_P, 0x80, 0);
        sonar(salida, 8);
        assert(operaciones == 1);
    }
    gSonidoPcAntes = NULL;
    assert(gSonidoPcAperturas == aperturas + 1 && gSonidoPcAbiertos == 1);
    Voice_Play(0, VOZ_CORTA, 0x80, 0);          /* no está en él: suelta */
    sonar(salida, 3);
    assert(Voice_GetStat(0) == SONIDO_TERMINADO && gSonidoPcAperturas == aperturas + 2 && gSonidoPcAbiertos == 1);
    Voice_Play(0, VOZ_P_MAL, 0x80, 0);
    sonar(salida, 1);
    assert(Voice_GetStat(0) == SONIDO_TERMINADO && silencio(salida, SONIDO_BLOQUE));

    /* dos a la vez, y la consola se duerme: se reabre y sigue */
    Voice_Play(0, VOZ_P, 0x80, 0);
    Voice_Play(1, VOZ_P, 0x80, 0);
    sonar(otra, 150);
    for (i = 1; i < 60; i += 11) {
        Voice_Play(0, VOZ_P, 0x80, 0);
        Voice_Play(1, VOZ_P, 0x80, 0);
        sonar(salida, i);
        Sonido_Suspendido();
        SonidoPc_Invalidar();
        gSonidoPcFalla = 1;
        Sonido_Leer();
        Sonido_Reanudado();
        Sonido_Leer();
        gSonidoPcFalla = 0;
        sonar(salida + 2 * i * SONIDO_BLOQUE, 150 - i);
        assert(memcmp(salida, otra, 150 * SONIDO_BLOQUE * 4) == 0 && gSonidoPcAbiertos == 1);
    }
    /* sin avisos */
    Voice_Play(0, VOZ_P, 0x80, 0);
    Voice_Play(1, VOZ_P, 0x80, 0);
    sonar(salida, 20);
    SonidoPc_Invalidar();
    sonar(salida + 2 * 20 * SONIDO_BLOQUE, 130);
    assert(memcmp(salida, otra, 150 * SONIDO_BLOQUE * 4) == 0);
    Sonido_CerrarArchivos();
    assert(gSonidoPcAbiertos == 0);

    /* a medio copiar: lo que está entero suena, y lo demás se da por terminado */
    escribir_paquete(tam - 8 - 3 * FICHA - 13 - bytes_adx(1, N_VOZ) + 1);
    Sonido_Datos(carpeta);
    Voice_Play(0, VOZ_P, 0x80, 0);
    sonar(salida, 1);
    assert(Voice_GetStat(0) == SONIDO_TERMINADO);
    escribir("voces.bin", (const u8 *)"VOZ1\3\0\0\0abc", 11);
    Sonido_Datos(carpeta);
    Voice_Play(0, VOZ_CORTA, 0x80, 0);
    sonar(salida, 2);
    assert(!silencio(salida, 2 * SONIDO_BLOQUE));
    Sonido_Anotar();
    assert(anotado("voces.bin incompleto") == 1 && anotado("a9102.adx") == 1 && anotado("a9100.adx") == 1);
    Adx_StopAll();
    Sonido_CerrarArchivos();
}

static void sin_altavoz(void)
{
    Sonido_SinAltavoz();
    Voice_Play(0, VOZ, 0x80, 0);
    Bgm_Play(MUSICA);
    assert(Voice_GetStat(0) == SONIDO_TERMINADO);
    Sonido_Leer();
    assert(gSonidoPcAbiertos == 0 && Voice_GetStat(0) == SONIDO_TERMINADO);
}

/* Uso: prueba_sonido [prueba] */
int main(int argc, char **argv)
{
    static const struct {
        const char *nombre;
        void (*prueba)(void);
    } pruebas[] = {
        { "bloque_vag", bloque_vag },
        { "bloque_adx", bloque_adx },
        { "efectos_con_saturacion", efectos_con_saturacion },
        { "fundido", fundido },
        { "suspender", suspender },
        { "reabrir_falla", reabrir_falla },
        { "bucle_exacto", bucle_exacto },
        { "estados_de_la_voz", estados_de_la_voz },
        { "archivo_que_falta", archivo_que_falta },
        { "lector_lento", lector_lento },
        { "opciones", opciones },
        { "banco_con_fallos", banco_con_fallos },       /* antes que la siguiente: cada archivo se anota una vez */
        { "archivos_danados", archivos_danados },
        { "corte_al_empezar", corte_al_empezar },
        { "falta_al_despertar", falta_al_despertar },
        { "sin_golpe_al_cambiar", sin_golpe_al_cambiar },
        { "cuentas_enteras", cuentas_enteras },
        { "boton_sin_dormir", boton_sin_dormir },
        { "paquete_de_voces", paquete_de_voces },
        { "sin_altavoz", sin_altavoz },         /* la última: no se deshace */
    };
    const s32 n = sizeof pruebas / sizeof pruebas[0];
    char orden[64];
    s32 i;
    u8 *d;

    assert(mkdtemp(carpeta) != NULL);
    d = hacer_adx(2, N_MUSICA, BUCLE_INI, BUCLE_FIN);
    escribir_adx(MUSICA, d, bytes_adx(2, N_MUSICA));
    free(d);
    d = hacer_adx(2, N_MUSICA_2, 0, N_MUSICA_2);
    escribir_adx(MUSICA_2, d, bytes_adx(2, N_MUSICA_2));
    free(d);
    d = hacer_adx(1, N_VOZ, 0, 0);
    escribir_adx(VOZ, d, bytes_adx(1, N_VOZ));
    escribir_adx(VOZ_2, d, bytes_adx(1, N_VOZ));
    escribir_adx(ROTO, d, bytes_adx(1, N_VOZ) - 1);
    free(d);
    d = hacer_adx(1, N_CORTA, 0, 0);
    escribir_adx(VOZ_CORTA, d, bytes_adx(1, N_CORTA));
    free(d);
    escribir_banco();

    gSaveData = &partida;
    Sonido_Datos(carpeta);
    for (i = 0; i < n; i++) {
        if (argc > 1 && strcmp(argv[1], pruebas[i].nombre) != 0)
            continue;
        fprintf(stderr, "%s\n", pruebas[i].nombre);
        empezar();
        pruebas[i].prueba();
    }
    snprintf(orden, sizeof orden, "rm -r %s", carpeta);
    assert(system(orden) == 0);
    printf("%d pruebas OK\n", n);
    return 0;
}
