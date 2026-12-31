/* Guardar y cargar la partida, sin decir dónde: en la consola, con la utilidad de la PSP (guardado_psp.c); en las pruebas, con
 * archivos del PC (guardado_pc.c). Una operación cada vez: se pide y se avanza una vez por cuadro hasta que da un resultado.
 *
 * Una lectura que da GUA_BIEN trae siempre una partida entera y con la suma buena. Si la guardada está dañada se usa la copia de
 * respaldo (respaldo.h), y solo si tampoco vale el resultado es GUA_DANADA. Nada se borra. */
#ifndef GUARDADO_H
#define GUARDADO_H

#include "types.h"

enum { GUA_EXISTE = 1, GUA_LEER, GUA_ESCRIBIR };                                   /* operaciones */
enum { GUA_EN_CURSO = 0, GUA_BIEN = 1, GUA_NO_HAY = -1, GUA_SIN_TARJETA = -2,
       GUA_LLENA = -3, GUA_DANADA = -4, GUA_FALLO = -5 };                          /* resultados */

#define PARTIDA_TAM 0x4000

/* datos: de donde se escribe (se copia antes de volver) o donde se lee; en GUA_EXISTE no se usa. 0 si ya hay otra en curso. */
s32 Guardado_Pedir(s32 op, void *datos, s32 tam);
/* Una vez por cuadro. El resultado se da una sola vez; sin nada pedido, GUA_FALLO. */
s32 Guardado_Paso(void);
/* 1 mientras haya una operación en curso: el programa no puede salir ni dormirse a medias. */
s32 Guardado_Ocupado(void);
s32 Guardado_HayTarjeta(void);
/* Lo que cabe, en KB, para una partida nueva. Lo mide la última GUA_EXISTE que dio GUA_NO_HAY, que es cuando hace falta: la primera vez,
 * con una tarjeta grande, la consola tarda más de un segundo en contestar, y no puede ser con la imagen parada. */
s32 Guardado_LibreKB(void);

#ifdef __PSP__
/* base: la carpeta del EBOOT, con la barra final, para la copia; icono: el PNG de la partida. nombre: cuatro cifras que distinguen
 * esta partida de otras del mismo programa (la del menú es "0000"). */
void Guardado_Iniciar(const char *base, const char *icono, const char *nombre);
/* Del aviso de que la consola se duerme y del de que ha despertado: la operación en curso se repite entera, una vez. */
void Guardado_Suspendido(void);
void Guardado_Reanudado(void);
/* Escribe en el registro una línea por cada operación acabada desde la última vez: al dejar cada pantalla y al salir. */
void Guardado_Anotar(void);
/* De la última operación acabada: el código que dio la utilidad (0 si no la usó) y la memoria libre mínima, en KB. */
u32 Guardado_Codigo(void);
s32 Guardado_MemoriaMinima(void);
#else
void GuardadoPc_Carpeta(const char *ruta);
/* La próxima vez y todas las siguientes, `op` tarda esos cuadros y acaba con `resultado`; con GUA_BIEN, solo tarda.
 * op = 0 es la tarjeta: GUA_SIN_TARJETA la quita, GUA_LLENA la deja sin sitio y GUA_BIEN la devuelve. */
void GuardadoPc_Fallar(s32 op, s32 resultado, s32 cuadros);
#endif

#endif
