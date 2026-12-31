# Bajar el tiempo del GE: plan de la fase 2 (fijar)

> **Para agentes:** superpowers:executing-plans. Diseño: `GE_OPTIMIZACION_DISENO.md`. Medidas: `Docs/escenarios/RENDIMIENTO_ESCENARIOS.md`.

**Objetivo:** el terreno se lee siempre en orden, sin índices, con el vértice de 24 B; el de 16 B queda como opción del menú (pedido
del usuario del 22-12-2026). Sombra del suelo con una malla más ligera, elegible en el menú.

**Restricciones:** ningún archivo de `assets` cambia; píxeles del terreno iguales a los de antes con 24 B; C no sube más de 100 µs; todos
los escenarios cargan; sin git: copia en `BT3 PSP/respaldo_ge_fase1`.

- [ ] **1. Cargador** (`escenario.rs`, `terreno_seguido.rs`): el archivo se lee por ventanas en `SALIDA` y cada lote se guarda como
  vértices seguidos + índices + `primeros` (posición en los seguidos del primer uso de cada vértice). La malla con índices no se guarda.
  Igual los árboles. Pruebas: `primeros_apunta_al_primer_uso`, `tam_lote`, `tam_lote_alineado`.
- [ ] **2. Camino de la CPU** (`por_cpu`): transforma cada vértice una vez con `primeros` y dibuja los triángulos enteros por rachas
  seguidas, sin índices. Fuera `INDICES`. Pruebas: `rachas_seguidas`, `racha_cortada`.
- [ ] **3. 16 B opcional:** se convierte desde los vértices seguidos; si no hay memoria, 24 B y aviso en el registro.
- [ ] **4. Sombra ligera** (`graficos/sombra_simple.rs`): cada vértice al centro de su celda de 0,8 unidades (8 cm); fuera los triángulos que
  se aplastan o se repiten; 10 B por vértice, en el hueco que `vertices16` deja en cada lote. Si no cabe, el lote entero de siempre.
  Pruebas: `une_los_vertices_de_una_celda`, `quita_los_repetidos`, `conserva_los_pesos`, `la_tira_da_los_mismos_triangulos`, `si_no_cabe_none`.
- [ ] **5. Menú y medida:** «Terreno: 24 bits… / 16 bits», «Sombra suelo: Si / Ligera / No». Fuera `sin_mezcla`, `cielo_despues`, `detras` e
  `Indices`. Variantes: 16 bits, sombra ligera, sin sombra, sin brillo del sol, con texto, 16 bits + sombra ligera.
- [ ] **6. Comprobar:** simulador; píxeles contra el EBOOT de la fase 1 (escenarios 0, 2, 9, 14, 20); los 35 cargan; captura de las sombras;
  revisor nuevo; copiar a la PSP y repetir la medida.
