/* Lo que define cada programa que enlaza la lógica del menú (el EBOOT y cada prueba), además de lo de archivos.h. */
#ifndef PROGRAMA_H
#define PROGRAMA_H

#include "types.h"

/* Una línea del registro, sin salto de línea al final. */
void Registro(const char *formato, ...) __attribute__((format(printf, 1, 2)));
/* Unas letras pequeñas abajo a la derecha durante esos cuadros; NULL las quita. */
void Programa_Aviso(const char *texto, s32 cuadros);
/* Botones pulsados ahora en el mando 1: bits PAD_* de sys/pad.h. Se llama una vez por cuadro. */
u32 Mando_LeerBotones(void);

/* Para lo que se llama mientras algo se mueve en la pantalla. En la PSP no se anota: cada línea abre y cierra el archivo del
 * registro, que en la tarjeta tarda más que un cuadro, y se vería un tirón. */
#ifdef __PSP__
#define TRAZA(...)                  \
    do {                            \
        if (0)                      \
            Registro(__VA_ARGS__);  \
    } while (0)
#else
#define TRAZA(...) Registro(__VA_ARGS__)
#endif

#endif
