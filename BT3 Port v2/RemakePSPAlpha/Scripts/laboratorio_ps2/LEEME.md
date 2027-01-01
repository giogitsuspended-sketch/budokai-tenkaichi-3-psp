# Laboratorio PS2: el juego original y el port con las mismas entradas

Compara el combate del port con el de *Budokai Tenkaichi 3* (SLUS-21678) actualización a actualización (30 Hz):
acción, animación, fotograma, posición, rumbo, velocidad, vida y ki de los dos luchadores.

**Los savestates (`.p2s`) llevan la memoria del juego: nunca se comparten ni se suben.** Aquí solo hay código propio.

## Cómo funciona

- **PS2**: `lab.py prep tN.py` escribe en las ranuras 2..9 de PCSX2 copias de un combate de partida (`BASE_P2S`) con un
  trocito de código (`stub.c`, en 0x98000) enganchado a la llamada a `BtlChars_SampleInput` (0x1C2A28): mete las
  entradas del guion en los dos luchadores y apunta su estado en cada actualización. En PCSX2 se carga cada ranura (F3),
  se espera a que acabe (unos 7 s sin límite de cuadros), se guarda en la misma (F1) y `lab.py csv` saca la traza.
  **La ranura 1 es del usuario: no se toca.** Mira en pantalla el número de ranura antes del primer F1.
- **Port**: `comparar.py` convierte los mismos guiones en `guion.txt` (`Logic/src/combate/guion.rs`) y los pasa en
  PPSSPP sin ventana (`PPSSPPHeadless`); el port deja `traza.txt`.

```
export SSTATES=.../PCSX2/sstates BASE_P2S=.../base_lejos.p2s
sh hacer.sh                          # stub.bin (clang para mips64el, lld, llvm-objcopy)
python3 lab.py prep t5.py            # ranuras 2..9
python3 lab.py csv ps2/t5 02 03 04   # después de pasarlas en PCSX2
export PORT_ASSETS=.../assets PPSSPP_HEADLESS=.../PPSSPPHeadless
python3 comparar.py t5.py ps2/t5     # port + tabla; ranuras sueltas al final: 02 05
python3 resumen.py t5 ps2/t5         # una línea por luchador
python3 disp.py ps2/t5 08 90 110     # paso a paso
PS2_TRAZAS=ps2 python3 nota.py /tmp/lab/port      # PASS / PARTIAL / FAIL de cada prueba
python3 espejo.py EBOOT.PBP /tmp/espejo t12:04    # la misma prueba con los lados cambiados
```

Sin manos: `pasar_pcsx2.ps1 -Pcsx2 <copia portátil> -Iso <iso>` carga y guarda las ranuras 2..9 por PINE en una copia de PCSX2 con su propia carpeta `sstates` (`portable.ini` junto al
programa). El stub también sale con el compilador de la PSP: `psp-gcc -march=mips2 -mabi=32 -msoft-float -mno-abicalls -fno-pic -G0 -O2 -ffreestanding -fno-builtin -fno-jump-tables -c stub.c`,
`psp-ld -Ttext=0x98000 -e stub stub.o` y `psp-objcopy -O binary -j .text`.

## Guion de una prueba

`dict(n=nombre, dist=, rumbo=, alto=, p0=[(de, a, 'S+up')], p1=[...], gauge=[(lado, desplazamiento, valor)], poke=[...])`:
botones O X T S L2 R1 R2 L1 R1x2 R2x2 R3 y direcciones up dn lf rt. `rumbo=160` da terreno abierto (con 140 hay una
ladera hacia t85). `gauge`: 0 vida, 4 vida máxima, 0xC ki, 0x10 ki máximo, 0x14 blast, 0x18 blast máximo, 0x1C Max Power.
Max Power: `poke=[(0, 0x1085, 'B', 0x68)]` y `gauge=[(0, 0x1C, 30000)]`.

El combate de partida es Goku (Early) (0) contra Gohan (Kid) (13) en el escenario 0. Ejes: x del port = x / 10, y = −y / 10,
z = −z / 10, rumbo del port = 180° − rumbo del juego.

## Los sonidos

El stub apunta también, en cada actualización, la lista de sonidos que pide el juego (`roster + 0xA0`, cuatro como mucho)
y el contador de cuadros (`+0x14`), que decide las variantes. Salen en el csv como comentarios: `# f cuadro` una vez y
`# s t dueño clase id ...` por actualización con sonidos (dueño −1 = ninguno; clase 0 banco común de combate, 1
escenario, 2 y 3 banco del luchador, 4 efecto largo, 5 y 6 frase). `comparar.py` y `nota.py` se los saltan.

## Al leer las trazas

- El estado en `t` es el resultado de la actualización `t − 1`. La vida baja en la del golpe y la reacción empieza en la
  siguiente: el port la enseña una antes, con el fotograma 0 (no es un adelanto).
- La variante del tambaleo (0x9E, 0x9F, 0xA0, 0xA1; 0xB5 / 0xB6) sale de un contador que en la PS2 ya venía empezado.
- La burla 0x185 del port a los 3 s en neutral no sale en la PS2 porque sale una vez por luchador (+0xA0 del miembro):
  en los dos combates de partida ya la habían hecho (leído de los savestates).
