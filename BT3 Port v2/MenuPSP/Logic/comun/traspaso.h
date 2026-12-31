/* Archivo de traspaso: contrato binario entre el EBOOT del menú y el del combate. Explicado en Docs/TRASPASO.md.
 * Tiene la misma disposición en PC (gcc -m32) y en PSP (psp-gcc). */
#ifndef TRASPASO_H
#define TRASPASO_H

#include <stddef.h>
#include <stdint.h>

#define TRASPASO_VERSION 1

enum { TR_OK = 0, TR_NO_EXISTE = -1, TR_CORTO = -2, TR_MAGIA = -3, TR_VERSION = -4, TR_SUMA = -5, TR_ESCRITURA = -6,
       TR_REPETICION = -7 };
enum { TR_A_COMBATE = 1, TR_A_MENU = 2 };
/* Lo que acompaña al bloque en repeticion.bin: nada, o el BtlReplayData de una pelea (para verla o para guardarla). A la vuelta,
 * TR_REP_NO_VALE dice que la que se quería ver la grabó otra versión del combate, que no la puede repetir. */
enum { TR_REP_NADA = 0, TR_REP_NO_VALE = 1, TR_REP_TAM = 0x1A5F0 };

typedef struct Traspaso {
    char magia[4];                      /* "BT3T" */
    uint32_t version, tam, suma;        /* suma: CRC-32 de todo lo que va detrás de este campo */
    uint32_t sentido, vuelta;           /* TR_A_*, contador de idas y vueltas */
    uint64_t tic;                       /* no se usa: se escribe 0 (solo lo ponía la prueba de la fase 0) */
    uint8_t configuracion[0x5A8];       /* BattleSetup */
    uint8_t cola[0x1390];               /* BattleMemberPool */
    uint8_t progreso[0x7FC];            /* gProgress */
    uint8_t partida[0x4000];            /* SaveData */
    uint32_t azar[624]; int32_t azar_indice;
    uint8_t resultado[0x48];            /* BattleResult */
    uint8_t eventos[0x70];              /* BattleEvents */
    uint32_t repeticion_tam;            /* TR_REP_* */
    uint32_t reservado;                 /* hasta múltiplo de 8: MIPS rellenaría aquí y x86 no */
} Traspaso;

_Static_assert(offsetof(Traspaso, tic) == 24, "disposición de Traspaso");
_Static_assert(sizeof(Traspaso) == 27608, "disposición de Traspaso");

/* Rellena magia, version, tam y suma en *t y lo guarda. TR_OK o TR_ESCRITURA. */
int32_t Traspaso_Escribir(const char *ruta, Traspaso *t);
/* TR_OK o el motivo del rechazo. Si no devuelve TR_OK, *t no es utilizable. */
int32_t Traspaso_Leer(const char *ruta, Traspaso *t);
/* A cero todo lo que solo vale en el programa que escribe: en configuracion y cola, BattleMember.data y buf[2]; en progreso, los
 * tres búferes de la pantalla de carga; en eventos, los dos campos del guion cargado. */
void Traspaso_LimpiarPunteros(Traspaso *t);

#endif
