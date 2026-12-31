/* El transporte ad hoc de los menús, el mismo que el de la pelea (RemakePSPAlpha/Logic/src/red/adhoc.rs) en C: el mismo código de producto y
 * el mismo grupo, con otro puerto. Ninguna función espera, salvo abrir y cerrar. En el PC, red_pc.c. Escrito por Claude. */
#ifndef RED_ADHOC_H
#define RED_ADHOC_H

#include "types.h"

enum { RED_CERRADA, RED_BUSCANDO, RED_CONECTADA, RED_ERROR };

/* grupo: ocho caracteres. Devuelve el estado. */
s32 Red_Abrir(s32 anfitrion, const char *grupo);
/* Una vez por cuadro: mira quién hay en el grupo. RED_CONECTADA: hay alguien, aunque aún no se sepa si es el otro jugador. */
s32 Red_Avanzar(void);
/* La consola ha entrado en el grupo (por internet, ha llegado al servidor), haya alguien más o no. */
s32 Red_EnGrupo(void);
s32 Red_Estado(void);
/* En un grupo puede haber más de dos. Hasta Red_Fijar se envía a todos y se recibe de cualquiera; después se envía solo al otro jugador, y
 * quien recibe mira Red_DelOtro: así se puede contestar a un tercero que la sala está llena. */
void Red_Enviar(const void *datos, s32 tam);
/* Lo que mide un paquete, 0 si está vacío o -1 si no hay. */
s32 Red_Recibir(void *datos, s32 tam);
/* El otro jugador es quien envió el último paquete recibido. */
void Red_Fijar(void);
void Red_Soltar(void);
s32 Red_Fijado(void);
/* El último paquete recibido es del otro jugador (0 si no se ha fijado). */
s32 Red_DelOtro(void);
/* A quien envió el último paquete recibido, sea quien sea. */
void Red_Responder(const void *datos, s32 tam);
void Red_Cerrar(void);
/* Qué falló y con qué código. */
const char *Red_Fallo(s32 *codigo);
/* El interruptor del wifi está puesto. */
s32 Red_HayWifi(void);

u32 Red_Ms(void);
/* Para el código de una sala: el reloj en microsegundos, que depende de cuándo se pulsa. */
u32 Red_Azar(void);
void Red_Dormir(u32 us);

#endif
