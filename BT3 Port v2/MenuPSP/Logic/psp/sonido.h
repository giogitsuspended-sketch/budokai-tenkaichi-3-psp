/* Sonido del menú: efectos (Snd_*, sys/snd.h), música y voces (Bgm_*, Voice_*, Adx_StopAll, sys/adx.h).
 *
 * sonido.c decodifica y mezcla sin llamar a la consola: se prueba en el PC. Lo de la consola está en sonido_psp.c (hilos,
 * altavoz, archivos) y, en las pruebas, en Logic/pc/sonido_pc.c.
 *
 * Tres hilos, de más a menos prioridad: el mezclador (Sonido_Mezclar), que no espera a nada; el juego, que solo deja peticiones; y
 * el lector (Sonido_Leer), el único que toca los archivos de música y voces, que trabaja mientras el juego espera al GE o al
 * retrazo. Uno no puede interrumpir a otro de más prioridad (la PSP tiene un núcleo para los programas): por eso basta con una
 * sección crítica en los de menos. Una petición del juego puede llegar en cualquier punto del lector, que solo da algo por bueno
 * dentro de una sección crítica y si la petición sigue siendo la suya. */
#ifndef SONIDO_H
#define SONIDO_H

#include "types.h"

#define SONIDO_HZ 44100
#define SONIDO_BLOQUE 1024          /* muestras de cada bloque que se manda al altavoz */

/* Estados de Voice_GetStat, los de la biblioteca ADXT del original. El juego mira 0, 3 y 5. */
enum {
    SONIDO_PARADO,      /* no se ha pedido nada, se paró o dejó de poder leerse */
    SONIDO_CABECERA,    /* pedido; aún no se ha abierto el archivo */
    SONIDO_PREPARADO,   /* ya se mezcla, pero todavía no se oye */
    SONIDO_SONANDO,
    SONIDO_ACABANDO,    /* mezclado hasta el final; falta que se oiga */
    SONIDO_TERMINADO    /* se ha oído entero (o el archivo falta o está mal) */
};

/* ---- Lo que usa el programa ---- */

void Sonido_Datos(const char *carpeta);             /* carpeta de los archivos; antes de Common_LoadBoot */
void Sonido_Mezclar(s16 *salida, s32 muestras);     /* un bloque para el altavoz, a 44 100 Hz en estéreo */
s32 Sonido_Leer(void);                              /* una pasada del lector; distinto de 0 si ha hecho algo */
s32 Sonido_MusicaLlena(void);                       /* 1: no suena, o tiene leído casi todo lo que cabe (más de 3 s) */
void Sonido_CerrarArchivos(void);                   /* cuando el lector ya no se va a llamar */
void Sonido_Suspendido(void);                       /* estos dos solo ponen un aviso para el lector */
void Sonido_Reanudado(void);
s32 Sonido_Despertando(void);                       /* 1: un archivo que no aparece puede ser cosa de la tarjeta */
void Sonido_BotonApagado(void);                     /* puede que se duerma y puede que no: el lector deja la tarjeta un momento */
void Sonido_SinAltavoz(void);                       /* nadie va a mezclar: las voces se dan por terminadas al pedirlas */
void Sonido_Anotar(void);                           /* en el registro: los fallos nuevos y lo sonado desde la vez anterior */

/* Solo en la consola (sonido_psp.c) */
void Sonido_Iniciar(void);
void Sonido_Cerrar(void);                           /* para los hilos; se puede llamar siempre y más de una vez */
void Sonido_Resumen(void);                          /* Sonido_Anotar y lo que tarda el mezclador */

extern volatile u32 gSonidoTarjeta;                 /* impar mientras se usa la tarjeta; cambia con cada uso */

/* ---- Lo que da la consola ---- */

u32 Sonido_Bloquear(void);                          /* sección crítica; devuelve lo que pide Sonido_Soltar */
void Sonido_Soltar(u32 antes);
#define SONIDO_NO_EXISTE (-2)
/* SONIDO_NO_EXISTE, u otro negativo si es la tarjeta la que no responde. *tam es negativo si no se pudo saber. */
s32 Sonido_ArchivoAbrir(const char *ruta, s32 *tam);
s32 Sonido_ArchivoLeer(s32 archivo, s32 pos, void *destino, s32 bytes);     /* bytes leídos, o negativo */
void Sonido_ArchivoCerrar(s32 archivo);
void Sonido_Esperar(s32 us);                        /* solo en el hilo del juego */

/* ---- Decodificadores, para las pruebas ---- */

/* 18 bytes de un canal -> 32 muestras, que se suman a pcm si `sumar`. 0 si es la marca del final. */
s32 Sonido_BloqueAdx(const u8 *b, s32 c1, s32 c2, s32 *historia, s32 *pcm, s32 sumar);
void Sonido_CoeficientesAdx(u32 corte, u32 hz, s32 *c1, s32 *c2);
/* 16 bytes -> 28 muestras. Devuelve las marcas: 1 fin, 2 repetir, 4 inicio del bucle. */
u32 Sonido_BloqueVag(const u8 *b, s32 *historia, s32 *pcm);
/* Décimas de dB (0 a -960, que es silencio) -> ganancia, 16384 = 1. */
s32 Sonido_Ganancia(s32 volumen);

#endif
