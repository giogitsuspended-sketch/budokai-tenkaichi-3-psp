/* El transporte ad hoc de los menús, el mismo que el de la pelea (RemakePSPAlpha/Logic/src/red/adhoc.rs) en C: el mismo código de producto y
 * el mismo grupo, con otro puerto. Ninguna función espera, salvo abrir y cerrar. En el PC, red_pc.c. Escrito por Claude. */
#ifndef RED_ADHOC_H
#define RED_ADHOC_H

#include "types.h"

enum { RED_CERRADA, RED_BUSCANDO, RED_CONECTADA, RED_ERROR };

/* grupo: ocho caracteres. Devuelve el estado. Con el wifi ya encendido no espera: se entra en cuanto se sale del grupo de antes. */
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

/* ---- Varios servidores (linea.c) ----
 * En una PSP con aemu el servidor está en ms0:/seplugins/server.txt, y aquí se cambia. En PPSSPP lo elige el jugador en sus ajustes. */

typedef struct {
    char clave;                         /* su letra en el código de una sala */
    const char *nombre, *lugar;
    s32 ping;                           /* ms, o -1 si no contesta */
} RedServidor;

/* Se puede cambiar de servidor desde el juego. */
s32 Red_Cambia(void);
/* El de server.txt, o "" si no se sabe. */
void Red_Servidor(char *nombre, s32 tam);
/* Medir solo sirve si se puede cambiar: si no, se quedan sin ping. Estas dos tardan segundos: van en otro hilo, y mientras Red_Trabajando no se puede usar nada más. Encienden el wifi si no lo estaba. */
void Red_Medir(RedServidor *s, s32 n);
void Red_Cambiar(const char *servidor);
s32 Red_Trabajando(void);
/* Se deja el grupo sin apagar el wifi. */
void Red_Salir(void);
/* Los grupos que hay en el servidor: Red_Buscar deja el grupo y empieza; Red_Grupos, -1 mientras llegan, -2 si no contesta, o cuántos. */
void Red_Buscar(void);
s32 Red_Grupos(char (*grupos)[9], s32 cuantos);
/* La memoria libre fuera del heap del juego, en KB: es la que usan el wifi y aemu. */
s32 Red_Libre(void);
/* Qué falló y con qué código. */
const char *Red_Fallo(s32 *codigo);
/* El interruptor del wifi está puesto. */
s32 Red_HayWifi(void);

u32 Red_Ms(void);
/* Para el código de una sala: el reloj en microsegundos, que depende de cuándo se pulsa. */
u32 Red_Azar(void);
void Red_Dormir(u32 us);

#endif
