# El sonido y la memoria: como mucho 1 MB

El límite lo pone el combate: **todo el sonido junto no puede pasar de 1 MB (1024 KB) de RAM**. Ahora, en el peor caso, ocupa **965 KB**.
Quedan 59 KB. Un sonido nuevo que no quepa hay que comprimirlo (menos muestras por segundo) o leerlo del Memory Stick mientras suena.

| Qué | Dónde está mientras se pelea |
|---|---|
| Sonidos comunes (`snd_14a.bin`, `snd_14b.bin`) | En RAM, enteros: 576,704 bytes |
| Sonidos del escenario (`snd_e<NN>.bin`) | En RAM, el de ese escenario: hasta 80,576 bytes |
| Voces de los golpes (`snd_voz_c<N>.bin`) | En RAM solo el primer KB de cada muestra; el resto se lee en trozos de 2 KB mientras suena |
| Frases, efectos largos y música (`voces_c<N>.bin`, `se_largos.bin`, `bgm_*.adx`) | Se leen mientras suenan |

Enteros, los bancos de voz de dos luchadores pueden sumar 1.1 MB (c72 y otro grande): por eso no se cargan.

**Comprobarlo** (falla si se pasa del límite), con el ELF recién compilado y la carpeta de datos:

```sh
python3 Logic/herramientas/ram_sonido.py Logic/target/mipsel-sony-psp/release/test1-mapa <carpeta assets>
```

El menú es otro programa (`MenuPSP`) y no está en memoria a la vez que el combate: su banco `snd_14c.bin` (679,360 bytes) no cuenta aquí,
pero tampoco se puede cargar en el combate.

Código: `sonido/cabezas.rs` (los comienzos en RAM), `sonido/mezclador.rs` (`BANCOS_VOZ`, `adelantar_voces`) y `sonido/banco.rs` (`secciones`).
Falta escucharlo en una PSP de verdad: la lectura desde una tarjeta lenta solo se ha probado en PPSSPP.
