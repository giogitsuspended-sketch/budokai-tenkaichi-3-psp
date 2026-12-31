# Guion de pruebas en la PSP real (EXPORTAR_TODO)

Escrito por Claude (equipo de escenarios), `Docs/port/EXPORTAR_TODO_PLAN.md` tarea 11 paso 4. Lo ejecuta el equipo en
una PSP real (PSP-1000 si se puede: es la de menos memoria); los resultados se añaden a la sección "PSP real" de
`Docs/escenarios/RENDIMIENTO_ESCENARIOS.md`. PPSSPP no mide la CPU igual que la PSP real: la regla de 1000 µs
(`REGLAS_DEL_PROYECTO.md` §7) se decide aquí.

## 1. Qué copiar

1. En el PC: `sh Scripts/exportar_psp/exportar_todo.sh <PZS3US1.AFS>` (o `BT3Extractor.exe` + la cadena de
   escenarios, ver `INSTRUCCIONES.txt` §3) y `sh Logic/build.sh`.
2. Copiar **todo** el contenido de `BT3Assets\psp\` (`EBOOT.PBP` y la carpeta `assets`, ~0,7 GB, ~3000 archivos) a
   `PSP\GAME\BudokaiTenkaichi 3 Dev\` en la Memory Stick. Si ya había una versión, borrar antes la carpeta `assets`
   vieja (el índice `escenarios.bin` / `roster.bin` debe ser el de esta exportación).
3. `BT3Assets/` no se comparte ni se sube: se copia solo a la Memory Stick propia.

## 2. Qué medir

Con **Mostrar Debug: Si** (menú principal). La línea que se apunta es la tercera del OSD:

```
Map <µs terreno> S<µs cielo>/<tris cielo> P<µs poses> C<µs CPU del cuadro> G<µs GE> E<µs espera> D.. L<µs lógica>
```

y de la primera, `RAM <KB>`; de la segunda, `FPS`. **C** es el número de la regla (≤ 1000 µs).

Para cada escenario de la lista:

1. Menú principal > **Mapa** > **Elegir mapa** > el escenario (está paginado: "Siguiente >" al final de la página).
2. Volver (O, O) > **Test de batalla** > **Oponente pasivo**.
3. Esperar 5 s sin tocar nada y apuntar FPS, Map, S, P, C, G y RAM. Luego girar la cámara (L/R) hacia la zona más
   cargada del escenario y apuntar el peor C que se vea.
4. START vuelve al menú.

Escenarios a medir (de `RENDIMIENTO_ESCENARIOS.md`; primero los de referencia y los más caros en PPSSPP):

- **e00 Wasteland - Noon**: referencia (ya medido en la PSP real antes de EXPORTAR_TODO).
- **e08 Hyperbolic Time Chamber** y **e04 World Tournament Stage - Noon**: las reservas más grandes (memoria).
- Los más caros en PPSSPP (columna Δ e00): **e08** (terreno 6,4 ms en PPSSPP), **e16 Outer Space** (4,6 ms),
  **e12 Kame House**, **e28 Cell Game - Noon** y **e06 Cell Games Arena - Evening** (~1,6–1,7 ms).
- **e13 Planet - Night** y **e34 Planet - Evening**: tienen una textura rellenada (128 texeles); mirar si se ve rara.

Además, una vez:

- Cambiar de escenario 20 veces seguidas (Elegir mapa, alternando dos escenarios grandes) y apuntar `RAM` al final:
  debe volver al valor del principio (la reserva se libera; en PPSSPP vuelve a 9465 KB sin escenario).
- Si algún escenario no carga, el aviso del menú lo dice ("Mapa: sin memoria para el escenario") y `registro.txt` de
  la carpeta del juego tiene la línea "escenario: reserva de N bytes": apuntarla.

## 3. Cómo apuntar

Una fila por escenario, añadida a la sección "PSP real" de `RENDIMIENTO_ESCENARIOS.md`:

| Esc | Nombre | Modelo de PSP | FPS | Map | S | P | C | G | RAM KB | Peor C girando | Notas |
|---|---|---|---|---|---|---|---|---|---|---|---|

Un escenario con C > 1000 en la PSP real va con ✘ y una nota al equipo de escenarios (no se quita del índice sin
decidirlo: el terreno tiene sus propias palancas, `LOD_PLAN.md`).
