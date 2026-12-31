# Por hacer

## Transformaciones y efectos (22-12-2026)

Ver la sección «Transformación de Goku a SSJ frente al original» de `Docs/port/CAMBIOS.md`.

- [x] `comun_eft.bin` (impactos) regenerado desde el AFS original (662 320 bytes).
- [ ] Actualizar las huellas de `comun_eft.bin` y `tr_eft.bin`.
- [ ] La carga del modelo al empezar 0x179 detiene el juego unos 40 vblanks (PPSSPP).
- [ ] El efecto de la transformación solo sale en el jugador, no en el rival de la CPU.
- [ ] Capas 2 y 3 de la tabla de orden (resta y multiplicación) en los demás dibujos de efectos: quads, anillos, rayos, cintas,
      cadenas y trazos las aproximan (partículas y sprites, hechas). La transformación a SSJ no las usa ahí.
- [x] Onda de pantalla de la carga al llenarse el Máximo Poder (`eft_r.c`).
- [x] Onda de pantalla del dragón (`view_b_d.c`), en la pantalla de los deseos.

Por comprobar:

- [ ] La transformación en la PSP real (imagen, FPS y memoria).
- [ ] El brillo del SSJ y los rayos del SSJ2 en la PSP real y en el rival.
- [ ] El resplandor del movimiento rápido en la PSP real, en el rival y en las acciones que no son el dash dragón.
- [ ] La pausa durante la transformación y las demás transformaciones frente al original.

- [ ] El golpe cargado, romper la defensa y Máximo Poder en la PSP real (sobre todo los FPS del fogonazo) y en el rival; y el
      blanco de la transformación tras el cambio de la capa 3.

## Elementos no portados (22-12-2026)

Encontrados al portar los efectos del golpe cargado, romper la defensa y Máximo Poder. **No hacer todavía: a la espera de que lo
pida el usuario.** Aquí queda cómo recrearlos.

### 1. Empuje al rival cercano al entrar en Máximo Poder

- [x] Portado con la fusión de la _54 (23-12-2026): `Batalla::alcance_explosion`, registro 0x66. Falta verlo en la PSP real.

**Qué se ve.** Unas 8 actualizaciones (de 30 Hz) después de llenarse la barra, si el rival está cerca, sale empujado hacia atrás de pie, sin
daño ni chispa.

**Cómo lo hace el juego:**

1. `BtlAct_ChargeHandler` (`btl_act_c.c`), animación 0x36: pasado el 25 % (`BtlAnim_PassedRatio(chr, 0.25f)`) levanta el flag 0x4A
   en cada actualización. No lo hace si el parámetro +0x10 del personaje tiene el bit 0x10. Los flags 0xBB y 0x59 van en toda la 0x36.
2. `BtlHit_CheckNear` (`btl_char_hit.c:308`): con el 0x4A, si el nodo 3 del rival está a menos de 5 alturas del atacante (mínimo 20,
   máximo 150 unidades del juego; 10 unidades = 1 m del port) levanta el flag 0x65, «contacto». No actúa si el rival tiene el
   flag 0x42 (invulnerable).
3. `BtlHit_TestHit` (`btl_char_hit.c:1033`) trata ese contacto como un golpe normal, una sola vez (flag 0x60). `BtlAtk_GetId` da el
   **registro de ataque 0x66** para las acciones 0x37 y 0x42.
4. Registro 0x66 (leído en Goku (End); los demás se leen igual de `c<N>_param.bin`): flags 0x10000008 (0x8 = vale en cualquier
   dirección, 0x10000000 = empuja hacia el rival y no hacia donde mira), daño 0, empuje 100 (1000 km/h), sacudida 5 / 0,3 s,
   reacción 0x30, prioridad 100, resultado de guardia 3 en todas (la guardia no lo para), sin chispa ni sonido de golpe.

**Medido en PCSX2** (Goku (End) contra Goku (End), a unas 12 unidades): el rival pasa a la acción 0xC6 con la animación 0xB6 y vuelve
a neutral (0xB). El primer paso es de 9,26 unidades y cada uno siguiente baja unas 0,62; en total recorre unas 74 unidades (7,4 m) en unas 16 actualizaciones.
El atacante apenas se mueve.

**Cómo recrearlo en el port:**

1. `Logic/src/combate/batalla.rs`, brazo `Accion::Carga`, con `self.anim == 0x36`: cuando `self.f` pase del 25 % de `self.largo`, y
   una sola vez por entrada en Máximo Poder, comprobar la distancia al rival entre los nodos 3 (o entre las posiciones, si no están a mano)
   contra `(altura * 5.0).clamp(2.0, 15.0)` metros. Mantener la prueba hasta que acabe la 0x36: el rival puede entrar en el alcance más tarde.
   No hacerlo con `params.flags & 0x10`.
2. Si está dentro, dar el golpe por la vía que ya existe en `batalla.rs` para los contactos sin volumen (`por_toque`, junto a
   `Evento::Golpe(Golpe { .. })`): hacer que `por_toque` valga en la 0x36 y que `id_ataque()` devuelva 0x66 en `Accion::Carga`. Esa
   vía ya lee el flag 0x8 (cualquier dirección). Ojo: `ventana_hecha` se borra en cada paso sin ventana de golpe, como la 0x36, así que
   hace falta una bandera propia de un solo uso (como `toque`), que se arma al llenarse la barra y se baja al golpear.
   En `rival.rs` ya están el empuje con el flag 0x10000000 (`g.rumbo`) y la reacción 0x30 (48: animación 0xB5 o 0xB6; 0xB1 en el aire).
3. Revisar que el golpe no choque con lo que ya hace `main.rs` con `Evento::Golpe`: no debe parar al atacante, contar en el combo del HUD
   ni gastar la esquiva como un golpe normal sin mirarlo en el original (`BtlHit_IsVoid`, `BtlHit_CheckDodge`, `BtlHit_CheckArmor`).
4. La CPU usa la misma `Batalla`: su golpe llega al jugador por `cpu.golpear_jugador`. Probar los dos sentidos.
5. Pruebas en el simulador: empuja dentro del alcance y no fuera; una sola vez; daño 0; atraviesa la guardia; recorrido de unos 7,4 m.
   En PPSSPP: `modo = pasivo`, `p1_ki = max`, `p1_blast = max`, acercarse y mantener L.

La acción 0x42 (animación 0x192) usa el mismo registro con el flag 0x4B: alcance de 2 alturas en vez de 5. Si se porta, sirve lo mismo.

### 2. Sonidos de estos efectos

- [ ] Sin portar: el port solo carga el banco común de menús (`snd_14b.bin`) y el combate no reproduce efectos de sonido.

| Momento | Sonido común (`BtlCharSnd_PlayCommon`) | Función |
|---|---|---|
| Romper la defensa | 0x46, en el defensor | `BtlFx_SpawnFlashReq20` |
| Rush contra la guardia | 0x42, en el atacante | `BtlHit_CheckRush` |
| Empezar a cargar (0x34 a 0x35) | 0x15 (y 0x3E) | `BtlParam_GetChargeStartSound` |
| Bucle de carga (0x35) | 0x16 (y 0x3F), cada actualización | `BtlParam_GetChargeLoopSound` |
| Máximo Poder | 0x17 (y 0x40) y voz 0x13 | `BtlParam_GetMaxPowerSound` |
| Golpes | el que ya calcula `chispa::tipo` | `BtlChar_SpawnHitFx` |

Los sonidos entre paréntesis suenan además si el parámetro +0x00 tiene el bit 0x100.

**Cómo recrearlo:** el banco de combate ya está exportado (`snd_14a.bin`, 540 KB). Mirar primero si cabe en memoria junto a lo demás;
cargarlo con `mezclador::cargar_banco` y tocarlo con `mezclador::tocar`. Confirmar en `BtlCharSnd_Request` qué banco y qué id
corresponden a cada número de la tabla. El juego los atenúa entre 200 y 1500 unidades de distancia y suenan en el nodo 3.

## Expresiones faciales (22-12-2026)

Lo que falta para igualar el original después de la corrección de la ultimate 0x2E8 (ver la sección «Expresiones faciales
frente al original» de `Docs/port/CAMBIOS.md`). Código: `Logic/src/animacion/cara.rs`; en el juego, `src/battle/bobj_a.c`
y `src/battle/btl_char_fx.c` / `btl_char_fx_c.c`.

- [x] Ojos cerrados por estado: flag 0x137.
- [x] Espera mínima entre dos quejas (`BtlCharVoice.timer`).
- [x] Boca de dolor (flag 0x96) con poca vida, tumbado y en las acciones libres.
- [x] Quejas de los golpes que no pasan por los eventos de impacto 0x80 / 0x100 del atacante.
- [ ] Voces de esfuerzo del que ataca (tipos 5, 6, 7, 0xC, 0xD, 0xE...) y frases de combate (tipos 0xF en adelante: guardia,
      choques, agarre roto): en el juego también mueven la boca (`BtlChar_PlayVoice`).
- [ ] Contadores +0xE14 / +0xE18 de las habilidades (anulan la boca de poca vida) y cuenta chr + 0xFF8 (ceguera: ojos
      cerrados y boca de dolor); no se ha encontrado qué inicia la segunda.

Por comprobar:

- [ ] Las caras en la PSP real (hasta ahora, solo PPSSPP).
- [ ] Las caras en un combate completo y en otras técnicas (hasta ahora, solo la 0x2E8 y el simulador).
- [ ] Los ojos cerrados en la postura de la habilidad 1, frente al original (solo leído en la descompilación).
