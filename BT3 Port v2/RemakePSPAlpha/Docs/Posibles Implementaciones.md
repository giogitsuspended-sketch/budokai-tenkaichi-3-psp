# Posibles Implementaciones

Notas de rendimiento de `test_1` (animaciones en PSP), medidas en PPSSPP con Goku (Mid) el 2026-11-30.

- **La mitad de velocidad no cuesta más.** Se calcula una pose por cuadro igual que antes; solo cambia cuánto avanza.
- **La pose es lo más caro** y es todo cálculo en el procesador (~950 µs en PPSSPP). Estimo que en una PSP real
  costaría entre 1,5 y 3,5 ms, porque el procesador emulado va más rápido que el real. Aun así sobra margen
  (presupuesto de 16,7 ms por cuadro a 60 FPS).
- **Con el oponente:** cuando tenga su propio modelo animado, ese coste se duplica. Si hiciera falta, la parte de
  matemáticas de matrices se puede pasar al coprocesador vectorial de la PSP (VFPU).
- **La memoria aguanta bien:** 2,2 MB reservados cubren el personaje más pesado, y Gohan usa menos.

- **Capa lateral**: con la segunda capa de animación (andar / dash en diagonal) la pose sube a ~1,9 ms en PPSSPP:
  es el primer candidato para la VFPU (muestreo y matrices de las dos capas).
- **Test de batalla, siguientes pasos** (ver `Docs/port/CONTROL_BATALLA.md`): mezcla de 0.15 s entre animaciones,
  salto desde el suelo, media vuelta del dash, posturas de guardia, pasos y desvanecimientos, golpes y daño con los
  registros de ataque extraídos, oponente agresivo con la IA (`docs/ai.md`).

Pendiente de confirmar en una PSP real (PPSSPP no reproduce sus tiempos).
