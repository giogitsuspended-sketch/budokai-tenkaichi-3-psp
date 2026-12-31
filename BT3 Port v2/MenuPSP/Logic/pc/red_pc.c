/* Sin red en las pruebas del PC. */
#include "../psp/red_adhoc.h"

s32 Red_Abrir(s32 anfitrion, const char *grupo) { (void)anfitrion; (void)grupo; return RED_ERROR; }
s32 Red_Avanzar(void) { return RED_CERRADA; }
s32 Red_Estado(void) { return RED_CERRADA; }
s32 Red_EnGrupo(void) { return 0; }
void Red_Fijar(void) { }
void Red_Soltar(void) { }
s32 Red_Fijado(void) { return 0; }
s32 Red_DelOtro(void) { return 0; }
void Red_Responder(const void *datos, s32 tam) { (void)datos; (void)tam; }
u32 Red_Azar(void) { return 12345; }
void Red_Enviar(const void *datos, s32 tam) { (void)datos; (void)tam; }
s32 Red_Recibir(void *datos, s32 tam) { (void)datos; (void)tam; return -1; }
void Red_Cerrar(void) { }
const char *Red_Fallo(s32 *codigo) { *codigo = 0; return "PC"; }
s32 Red_HayWifi(void) { return 0; }
u32 Red_Ms(void) { static u32 t; return t += 16; }
void Red_Dormir(u32 us) { (void)us; }
