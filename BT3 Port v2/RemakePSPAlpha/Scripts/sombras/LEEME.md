# Sombras ligeras del suelo, hechas con Blender (31-12-2026, escrito por Claude a petición del usuario)

La sombra de los luchadores con el ajuste «Low» (`graficos/sombra_simple.rs`). Antes el juego la calculaba al cargar, llevando cada vértice al centro de una celda de 8 cm. Ahora cada modelo trae la
suya en `<modelo>_suelo.bin`, con un 10 % más de triángulos como mucho. La detallada («High») no cambia.

`sh generar_todo.sh sombras` lo hace todo, tras `datos-pelea`: `sombras.sh` (medir, Blender, elegir con `elegir.py`) e `instalar.py` (a los paquetes del juego).

- **Forma** (`sombras_blender.py`, dentro de Blender): los lotes soldados en una malla, a la que se le quitan vértices por error cuadrático, sumado en cinco posturas.
- **Sin agujeros**, pedido del usuario. El Decimate de Blender los abría: mueve los vértices de las articulaciones, encoge los bordes y pliega las capas. Aquí un vértice solo va a otro del modelo que une
  las mismas partes, los bordes y los filos de tela se reducen a lo largo, y ninguna cara se da la vuelta. La segunda vuelta protege lo que tapaba los agujeros de la primera.
- **En el suelo**: con la ligera, el corte de alfa de la página es más bajo (`modelo::sombra_suelo`). Cierra los huecos de un píxel y no cuesta nada.
- **Medida** (`comprobar.rs`, con el mismo código que carga el juego): silueta de 128 x 128 en 24 posturas, 20 de ellas con cada hueso girado al azar hasta 29 grados. Es más duro que una pelea.
- **En tiras**, para que el GE lea menos vértices que antes y quepa en el mismo hueco de la memoria. El lote que no cabe se dibuja entero, como ya pasaba.
- **Si falta el archivo, o el modelo es otro (mods)**, el juego calcula la de antes. Tras exportar de nuevo los modelos hay que repetir `sombras`.
