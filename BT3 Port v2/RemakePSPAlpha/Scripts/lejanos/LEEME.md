# Modelos de lejos hechos con Blender (31-12-2026, escrito por Claude a petición del usuario)

Edificios, rocas y vehículos rompibles de los 34 escenarios que los tienen. Los árboles y las piezas que llevan siempre el modelo del juego no cambian.

`sh generar_todo.sh lejanos` lo hace todo: `lejanos.py extraer` (los modelos del juego, que siguen dentro de `e<NN>_obj.bin`), `objetos_blender.py` (la forma), `lejanos.py montar`
(imagen, luz y archivo) y `lejanos.py instalar` (a `data/stages`, a `data/stages_low` con las texturas a la mitad y a `BT3Assets/psp/assets`; lo de antes queda en `BT3Assets/lejanos/antes`).

- **Distancia**: los dos límites de cada modelo (`ancho` y `alto` de la parte) x 1,7 (`LEJANIA`). Los que eran un cartel plano no tenían esos límites: (14 + 2,2 x tamaño) x 1,7.
- **Forma**: Decimate (colapso por error cuadrático), con 2 px de error como mucho a la distancia de cambio, medidos en los dos sentidos.
- **Nada superpuesto**: a esa distancia, los 16 bits de profundidad confunden lo que está a menos de d² / (plano cercano x 65535). Las piezas sueltas a menos de 0,45 m de otra superficie quedan
  pintadas en ella. Lo macizo de menos de 8 m (coches) pasa por una carcasa cerrada: vóxeles tallados desde fuera y pegados a la malla.
- **Imagen**: una textura por escenario, horneada con rayos, en una sola capa. Las rocas con vetas y lo que tiene recortes llevan las del juego (`export_psp_sencillos.AJUSTES`).
- Los trozos de pared parecidos comparten sitio. La comparación mira también el peor rincón: con la media sola, una casa perdió su puerta.
- La marca `LOD1` en la cabecera evita pasar dos veces por lo mismo. Tras exportar un escenario hay que repetir `lejanos`.

Las excepciones, al principio de `lejanos.py`: árboles ya sencillos de Namek (2), postes de la Hyperbolic Time Chamber (8), rocas gigantes de Ruined Earth (15) y el templo de Kami's Lookout (5), que
pasa de un modelo por trozos a uno por objeto.

## Sombras (`sombras.py`, 31-12-2026)

Van detrás, sobre los mapas ya instalados. Solo datos: el programa ya dibujaba las de `rota` = 3. Edificios, rocas y vehículos: la silueta de su modelo desde la luz, en un contorno de pocos lados y sin textura. Árboles, también los
de decoración: la silueta de su impostor. Rumbo y largo, los de la sombra del peleador (`sombra_suelo.rs`, CAIDA). 5, 9, 29 y 30 ya las tenían; 14 (placas de hielo en el agua) y 16 (los objetos son la nave que se pisa) no llevan.

Para que los 16 bits de profundidad no las hagan parpadear: cada una va recortada contra los triángulos del terreno, en su mismo plano y 7 cm por encima; `escenario.rs` la acerca al ojo según la distancia (`SOMBRA_CERCA`). No hay
sombra bajo la huella de un objeto (acercada, taparía el pie de sus paredes) ni dos de edificios en el mismo sitio. Dos árboles muy juntos sí pueden sumar las suyas. La marca `SOM1` evita ponerlas dos veces.
La sombra sigue el terreno de calidad normal; en «Map Quality: Low», con el suelo simplificado, no se ha mirado.
