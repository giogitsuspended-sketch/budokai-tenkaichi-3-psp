/* Las escenas en 3D del menú: el dragón de los deseos (ShenScene) y el visor de personajes (ChrView). Las funciones que llama el juego
 * están declaradas en battle/view_a.h y battle/view_b.h. Los datos: Scripts/exportar_escenas3d.py; sin ellos, las pantallas funcionan
 * igual y donde iría el modelo se ve el fondo. */
#ifndef ESCENA3D_H
#define ESCENA3D_H

void Escena3D_Iniciar(const char *base);        /* la carpeta del programa, con data/ */

#endif
