/* El sustituto del combate mientras el port no se incorpora: pregunta cómo acaba la pelea y deja escrito el resultado. */
#ifndef SIMULADO_H
#define SIMULADO_H

/* motivo: por qué no se abre el combate de verdad; NULL si no se sabe. */
void Simulado_Correr(const char *motivo);
extern s32 gSimuladoElige;      /* para las pruebas: 0 gana y 1 pierde, sin preguntar; -1, lo de siempre */

#endif
