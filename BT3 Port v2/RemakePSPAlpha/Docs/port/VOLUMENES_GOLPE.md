# Volúmenes de golpe: cómo los usa el juego y qué falta para portarlos

Escrito por Claude (03-12-2026) para el área de combate. Todo sale del decomp (rutas relativas a
`Tenkaichi3Decomp-psp-build`). Desde el `_34` el port acierta los golpes por contacto de volúmenes (con `ALCANCE`
solo sin cuerpo cargado, como en el simulador), en cada cuadro de las ventanas de golpe; los pasos hechos están
tachados abajo.

## Cadena del juego (cada cuadro)

1. **Ventana de golpe de la animación** — `BtlObjAnim_UpdateEvents` (src/battle/bobj_a.c). Recorre los eventos del
   movimiento (desde +0x94: atributo de 64 bits, u16 fotograma, u16 `shape`, u32 `arg`):
   - `BOBJ_EV_HIT_BEGIN` abre una ventana: guarda su fotograma, `arg` (máscara de nodos de ataque), el bit 32 del
     atributo (`sphere`: 1 = esfera, 0 = caja orientada) y `shape`.
   - `BOBJ_EV_HIT_END` la cierra. Si el fotograma actual está dentro (`cur >= begin` y `prev < end`), la forma es
     `BobjAnimShape` en `(u32 *)data + shape` (bobj_a.h): `x, y, z` (centro, unidades del juego, relativo al nodo),
     `unk0C`, `r0, r1, r2` (radio de la esfera, o semiejes de la caja), escalados por `hit->scale`.
   - **Estos datos ya están en `c<pers>_anim.bin`**: el port exporta los movimientos tal cual. `anim::evento` ya lee
     el fotograma y el argumento; falta leer `shape` (u16 en +0x0A del evento) y el registro de la forma.
2. **Volúmenes de ataque** — `BtlObjHit_BuildVolumes` (bobj_a.c): por cada bit `i` de la máscara (hasta
   `BOBJ_ATK_NODE_MAX`), el nodo `BtlObj_GetNodeByCode(obj, i)`; centro = matriz del nodo × (x, y, z, 1). Con
   `sphere` una esfera de radio `r0`; si no, una caja orientada `ColObb_Init(centro, r0, r1, r2)` con la rotación del
   nodo. Más la caja que los contiene. El port ya tiene la tabla de máscara a nodo de los eventos
   (`anim::mascara_a_nodo`, la de `BtlObjAnim_MaskToNode`); hay que comprobar que `GetNodeByCode` usa la misma.
3. **Cuerpo del defensor** — `BtlObjBody_Init` / `BtlObjBody_UpdateParts` (bobj_a.c): las partes vienen del bloque de
   cuerpo del modelo (`mdl->body->part`: nodo, desplazamiento local y caja orientada por parte); cada cuadro la caja
   se coloca con la matriz de su nodo (desplazamiento − origen del hueso). **Exportado desde el `_25 + cámara`**:
   es el miembro 1 del archivo del modelo, igual en todos los trajes, como `c<pers>_cuerpo.bin` (22 partes en Goku y
   Gohan, 21 en Goku (Early)); lo lee `cuerpo::cargar` (`Logic/src/datos/cuerpo.rs`: nodo, centro y semiejes). Además, la
   esfera del cuerpo (`BtlObjBody_UpdateSphere`) tiene radio `param->radius` o, si no, **2 × cabecera +0x24 del
   pmdl**: es el valor que ya exporta el `_20 + cámara` (`Cargado::cuerpo_24`): 6.13 unidades del juego en
   Goku / Gohan (0.61 en el port; el port usa 0.45) y 4.81 en Goku (Early).
4. **Contacto** — `BtlBodyHit_Update` / `BtlBodyHit_Test` / `BtlBodyHit_TestVolumes` (src/battle/eft_det_a.c):
   lado 0 contra lado 1 y al revés. Primero la caja de los ataques contra la caja del cuerpo (`ColBox_Overlaps`);
   luego cada esfera de ataque contra cada parte (`ColSphere_ContactObb`) y cada caja de ataque contra cada parte
   (`ColObb_Overlaps`). Si toca: `hitFlags |= 1 << (0x18 + id del defensor)` en el atacante (y `0x1C + id` en el
   defensor). Esa palabra es `work + 0x18020`.
5. **Golpe** — `BtlHit_TestHit` (src/battle/btl_char_hit.c): con registro de ataque, volúmenes que tocan
   (`work + 0x18020 & 0xF000000`) o la flag 0x65 ("contacto por cercanía"), y el rival a menos de 90° del frente (o
   el bit 8 del registro); después esquiva / armadura / repulsión, guardia, ruptura de agarre y, si nada aplica, el
   rival queda como objetivo. `BtlHit_ResolveTrades`: dos golpes a la vez, gana la prioridad mayor (iguales: los dos
   se anulan, chispa, temblor 2 / 0.3 y vibración).

## Lo que haría falta, por orden

1. ~~Exportar el bloque de cuerpo del modelo~~ (hecho en el `_25 + cámara`: `c<pers>_cuerpo.bin`, `cuerpo::partes`).
2. ~~Leer `shape` en los eventos y construir los volúmenes de ataque~~ (hecho en el `_25 + cámara`:
   `anim::volumenes_ataque`, `anim::codigo_a_nodo`). **Ojo**: `BtlObj_GetNodeByCode` no es la tabla de
   `BtlObjAnim_MaskToNode` (`anim::mascara_a_nodo`): el código 1 es el nodo 7, no el 4.
3. ~~Las tres pruebas de colisión~~ (hechas en el `_27 + cámara`, reaplicadas sobre el `_32`:
   `Logic/src/combate/colision.rs`, `caja_solapa`,
   `esfera_contacto_obb`, `obb_solapa`, más `Obb::nueva`, las cajas de los volúmenes y `golpe_toca` =
   `BtlBodyHit_Test`; iguales bit a bit al C del decomp en 600 000 casos). **Colocación cada cuadro** (hecha en el
   `_32 + cámara`, `Logic/src/combate/contacto.rs`): `contacto::cuerpo_de` (BtlObjBody_UpdateParts: matriz del nodo
   × (desplazamiento − `origin` del BobjBone, w del desplazamiento), las cajas y su caja común) y `contacto::ataques`
   (los volúmenes de `anim::volumenes_ataque`), los dos en el mundo del port × 10 (unidades del juego) como los dibuja
   `main.rs`, y `contacto::toca` = `BtlBodyHit_Test`. Lee la última pose de cada modelo: en el juego los volúmenes
   salen al final de la fase 4 (BtlChar_UpdateCamera) y la prueba después (BtlChars_UpdateCollision), con la pose del
   mismo cuadro. Para usarlo en `paso` hace falta esa pose antes del bloque del golpe (hoy `main.rs` la calcula al
   dibujar, después de `paso`). Diagnóstico en `main.rs` (`DIAG_CONTACTO`, apagado): con un combo de c1 en PPSSPP,
   volúmenes y `ALCANCE` coinciden en las 30 animaciones de ataque de dos pruebas (22 que conectan y 8 que fallan, con
   esferas y con cajas).
4. ~~Cambiar el bloque "golpe cuerpo a cuerpo" de `paso` para usar el contacto en vez de `ALCANCE`~~ (hecho en el
   `_34`: `Batalla::avanzar_anim` sale de `paso`; `main.rs` posa los dos modelos con `Cargado::posar` cuando
   `Batalla::quiere_contacto` y pone `bat.contacto` = `contacto::toca`; condición de 90° del frente o flag 8 del
   registro; `BtlMove_PushOut` para no atravesar al rival). Queda el flag 0x65 (contacto de agarre/toque, de
   `BtlHit_CheckTouch`), que no tiene ataques portados. Antes, **hecha en el `_29` la parte de las ventanas**:
   `anim::ventanas_golpe` y `Batalla::ventana_abierta` (el `hitIndex` de `BtlObjAnim_UpdateEvents`); el contacto se
   prueba en cada cuadro de una ventana abierta sin el flag 0x60, que cae al cambiar de ventana, y la última ventana
   cerrada sin tocar levanta el 0x5C (`BtlHit_BeginFrame`). Falta sustituir `ALCANCE` por las pruebas del paso 3 y
   las condiciones de 90°, bit 8 y 0x65.
