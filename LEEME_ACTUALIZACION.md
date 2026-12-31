# Update_Mfz_2 (30-12-2026, escrita por Claude a petición de mofazz)

Es el código completo de BT3 Port v2, el mismo con el que se compiló la última versión puesta en la PSP (30-12-2026, 02:44), con el generador
(`generar_todo.sh`) y el conversor de Windows (`Conversor/`). Sustituye a `Update_Mfz_1.zip`. No lleva datos del juego ni programas compilados del port.

## Qué hacer

1. Si has cambiado algo después de `Update_Mfz_1.zip`, no copies encima: une a tres bandas con ese zip como base. Al final está la lista de archivos.
2. Si no, copia `BT3 Port v2` encima de la tuya y borra los 5 archivos de «Archivos borrados».
3. Compila, en WSL:
   - Si ya sacaste los datos con `Update_Mfz_1`, no hace falta exportarlos otra vez, porque no cambia ningún exportador:
     `sh generar_todo.sh pelea`, `sh generar_todo.sh menu`, `sh generar_todo.sh union` y `sh generar_todo.sh juntar`.
     `juntar` crea además el paquete nuevo `data/packs/comunes.bin`.
   - Si no: `sh generar_todo.sh todo <carpeta del disco>`.
4. Aparte, los archivos ligeros de «Preset: Performance», que `generar_todo.sh` no hace (apartado siguiente). Sin ellos el juego funciona, pero va más lento.

## Los archivos ligeros (`mods/Rendimiento`)

Salen de tus propios datos. En WSL, desde `RemakePSPAlpha/Scripts/efectos_rendimiento`:

```sh
A=../../BT3Assets/psp/assets
python3 aligerar.py $A ~/ligeros/Rendimiento
python3 cielos.py $A ~/ligeros/Rendimiento
python3 humos.py $A ~/ligeros/Rendimiento
python3 comprobar_tamanos.py $A ~/ligeros/Rendimiento
python3 empaquetar_ligeros.py ~/ligeros/Rendimiento ~/ligeros/para_la_PSP/Rendimiento
```

`comprobar_tamanos.py` tiene que decir «no caben: 0». La carpeta `para_la_PSP/Rendimiento` va en `mods/`, junto al `EBOOT.PBP`. Si en `mods/Rendimiento` había archivos
`c*_*.bin` sueltos, bórralos: mandan sobre los paquetes.

El terreno ligero de City Ruins (`e09`, `e29` y `e30`) va aparte y necesita Blender 5: las órdenes están al principio de `ciudad_lejos.py`. Hazlo antes de `empaquetar_ligeros.py`.

## Qué hay de nuevo

- **Menos CPU con la misma imagen**: poses, terreno cercano, efectos de los ataques y cuadros que se salen de la pantalla.
- **Archivos ligeros** para la PSP real: efectos, cielos, humo y terreno de City Ruins. En la PSP, prueba de City Ruins: de 35,0 a 44,1 FPS con ellos, y 45,4 con el terreno nuevo.
- **Transformaciones** más cortas y con menos parones, y sin el decorado borroso del mapa (`decorado*.rs`).
- **Arreglado al transformarse**: desaparecían los efectos y el rival (tope de 10 archivos abiertos de la PSP), y faltaban técnicas por la memoria partida.
- **Ropa rota**: ya no para las técnicas. 30 FPS mientras se carga una forma y en las escenas de las técnicas.
- **Página «Video»** en PSP Settings, con presets Fidelity y Performance y cada opción por separado. «Quality: Auto» solo viene puesto con Performance, y el filtro no se quita nunca.
- **«1P VS 2P»**: Local u Online dentro de Versus Menu. Online usa salas con código de 5 letras o números, por ad hoc con un servidor con repetidor (`RemakePSPAlpha/Docs/port/EN_LINEA.md`).
- **Sonido**: el ambiente del escenario ya no tapa la música, y la canción elegida suena en las peleas y se guarda.
- **Auras** que no se apagaban, la voz de Goku en la Genkidama y las bocas a la vez que la voz.
- **Menú**: no se frena al guardar solo. «Saving...» solo sale con Debug Info.

El detalle está en `RemakePSPAlpha/Docs/port/CAMBIOS.md`, y el plan para seguir optimizando en `Instrucciones.md`.

## Ten en cuenta

- Las repeticiones guardadas con versiones anteriores ya no sirven.
- Para jugar entre dos consolas, las dos necesitan esta versión.
- `ajustes_psp.txt` pasa a `version=2`; el anterior se convierte solo.
- `Instrucciones.md` y `CAMBIOS.md` nombran carpetas del PC de mofazz (`PRUEBA_CITY_PSP`, `EFECTOS_RENDIMIENTO_PSP`, copias en WSL) que no van aquí.

## Sin comprobar

- Online por internet, y las salas en la PSP real.
- En la PSP real: los últimos cambios de auras, voces, bocas, sonido, ropa rota y transformaciones.
- El humo ligero de los mapas 3, 6 y 28, y la mayoría de las 672 técnicas ligeras: se han visto ocho.
- `prueba_opciones filas_desactivadas` y el enlazado de `prueba_guardado` (pruebas del menú en el PC) fallan desde antes de estos cambios.
## Archivos nuevos (60)

- `Instrucciones.md`
- `MenuPSP/Logic/pc/pruebas/prueba_sala.c`
- `MenuPSP/Logic/psp/ajustes_letras_versus.h`
- `MenuPSP/Logic/psp/ajustes_letras_video.h`
- `MenuPSP/Logic/psp/versus.c`
- `MenuPSP/Logic/psp/versus.h`
- `RemakePSPAlpha/Logic/src/animacion/pista.rs`
- `RemakePSPAlpha/Logic/src/sonido/remuestra.rs`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/LEEME.md`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/aligerar.py`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/cielos.py`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/ciudad_blender.py`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/ciudad_lejos.py`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/colocar_ventana.ps1`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/comprobar_pistas.rs`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/comprobar_pistas.sh`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/comprobar_tamanos.py`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/empaquetar_ligeros.py`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/humos.py`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/leer_prueba.py`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/medir_relleno.py`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/medir_tecnicas.ps1`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/prueba_city.py`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/prueba_city.sh`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/prueba_imagenes.py`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/prueba_tope.py`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/prueba_tope.sh`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/recetas.py`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/test_aligerar.py`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/test_cielos.py`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/guion.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/guion_aura.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/guion_aurar1.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/guion_aurar2.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/guion_aurar3.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/guion_aurar4.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/guion_bocas.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/guion_dragon.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/guion_gohan.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/guion_propia.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/guion_relevo.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/guion_remate.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/guion_voz.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/guion_vuelo.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/guion_vuelo2.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/pruebas.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/pruebas_aura.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/pruebas_aurar1.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/pruebas_aurar2.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/pruebas_aurar3.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/pruebas_aurar4.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/pruebas_bocas.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/pruebas_dragon.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/pruebas_gohan.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/pruebas_propia.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/pruebas_relevo.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/pruebas_remate.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/pruebas_voz.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/pruebas_vuelo.txt`
- `RemakePSPAlpha/Scripts/efectos_rendimiento/tope/pruebas_vuelo2.txt`

## Archivos cambiados (73)

- `MenuPSP/Docs/ESTADO.md`
- `MenuPSP/Docs/PROCEDENCIA.md`
- `MenuPSP/Docs/TRASPASO.md`
- `MenuPSP/Logic/combate/traspaso.rs`
- `MenuPSP/Logic/construir.sh`
- `MenuPSP/Logic/juego/src/menu/menu_c_e.c`
- `MenuPSP/Logic/juego/src/menu/menu_e_b.c`
- `MenuPSP/Logic/juego/src/menu/menu_g_b.c`
- `MenuPSP/Logic/juego/src/menu/menu_g_c.c`
- `MenuPSP/Logic/juego/src/menu/menu_x_c.c`
- `MenuPSP/Logic/pc/pruebas/prueba_opciones.c`
- `MenuPSP/Logic/pc/red_pc.c`
- `MenuPSP/Logic/psp/ajustes.c`
- `MenuPSP/Logic/psp/ajustes.h`
- `MenuPSP/Logic/psp/autoguardado.c`
- `MenuPSP/Logic/psp/autoguardado.h`
- `MenuPSP/Logic/psp/depura.c`
- `MenuPSP/Logic/psp/dib_ge.c`
- `MenuPSP/Logic/psp/dib_ge.h`
- `MenuPSP/Logic/psp/faltantes.c`
- `MenuPSP/Logic/psp/guardado_psp.c`
- `MenuPSP/Logic/psp/red_adhoc.c`
- `MenuPSP/Logic/psp/red_adhoc.h`
- `MenuPSP/Logic/psp/sala.c`
- `MenuPSP/Logic/psp/sala.h`
- `MenuPSP/Logic/psp/teclado_psp.c`
- `MenuPSP/Scripts/generar_letras_ajustes.py`
- `Porcentaje de elementos portados.md`
- `RemakePSPAlpha/Docs/port/CAMBIOS.md`
- `RemakePSPAlpha/Docs/port/DECORADO_TRANSFORMACION_DISENO.md`
- `RemakePSPAlpha/Docs/port/DECORADO_TRANSFORMACION_PLAN.md`
- `RemakePSPAlpha/Docs/port/EN_LINEA.md`
- `RemakePSPAlpha/Logic/src/animacion/anim.rs`
- `RemakePSPAlpha/Logic/src/animacion/cara.rs`
- `RemakePSPAlpha/Logic/src/combate/batalla.rs`
- `RemakePSPAlpha/Logic/src/combate/colision_golpe.rs`
- `RemakePSPAlpha/Logic/src/combate/contacto.rs`
- `RemakePSPAlpha/Logic/src/combate/destructibles.rs`
- `RemakePSPAlpha/Logic/src/combate/formas.rs`
- `RemakePSPAlpha/Logic/src/combate/lucha.rs`
- `RemakePSPAlpha/Logic/src/combate/sonidos.rs`
- `RemakePSPAlpha/Logic/src/datos/carpeta.rs`
- `RemakePSPAlpha/Logic/src/datos/lector.rs`
- `RemakePSPAlpha/Logic/src/datos/lector_esc.rs`
- `RemakePSPAlpha/Logic/src/datos/medida_lectura.rs`
- `RemakePSPAlpha/Logic/src/datos/mods.rs`
- `RemakePSPAlpha/Logic/src/datos/paquetes.rs`
- `RemakePSPAlpha/Logic/src/efectos/arena.rs`
- `RemakePSPAlpha/Logic/src/efectos/dibujo/aire.rs`
- `RemakePSPAlpha/Logic/src/efectos/dibujo/humo.rs`
- `RemakePSPAlpha/Logic/src/efectos/dibujo/ptcl.rs`
- `RemakePSPAlpha/Logic/src/efectos/emisor.rs`
- `RemakePSPAlpha/Logic/src/efectos/humo.rs`
- `RemakePSPAlpha/Logic/src/efectos/tecnicas.rs`
- `RemakePSPAlpha/Logic/src/graficos/aura.rs`
- `RemakePSPAlpha/Logic/src/graficos/escenario.rs`
- `RemakePSPAlpha/Logic/src/graficos/lejania_ge.rs`
- `RemakePSPAlpha/Logic/src/graficos/modelo.rs`
- `RemakePSPAlpha/Logic/src/graficos/profundidad.rs`
- `RemakePSPAlpha/Logic/src/graficos/ptcl.rs`
- `RemakePSPAlpha/Logic/src/graficos/reserva_esc.rs`
- `RemakePSPAlpha/Logic/src/graficos/superficies.rs`
- `RemakePSPAlpha/Logic/src/graficos/texpack.rs`
- `RemakePSPAlpha/Logic/src/interfaz/barra_depuracion.rs`
- `RemakePSPAlpha/Logic/src/interfaz/pruebas.rs`
- `RemakePSPAlpha/Logic/src/interfaz/registro.rs`
- `RemakePSPAlpha/Logic/src/main.rs`
- `RemakePSPAlpha/Logic/src/red/adhoc.rs`
- `RemakePSPAlpha/Logic/src/red/red.rs`
- `RemakePSPAlpha/Logic/src/sonido/mezclador.rs`
- `RemakePSPAlpha/Scripts/pack_data.py`
- `RemakePSPAlpha/Scripts/simulador_batalla/sim/src/main.rs`
- `generar_todo.sh`

## Archivos borrados (5)

- `RemakePSPAlpha/Logic/src/graficos/decorado.rs`
- `RemakePSPAlpha/Logic/src/graficos/decorado_ge.rs`
- `RemakePSPAlpha/Logic/src/graficos/decorado_juego.rs`
- `RemakePSPAlpha/Logic/src/graficos/escenario_suelo.rs`
- `RemakePSPAlpha/Logic/src/graficos/escenario_vuelta.rs`
