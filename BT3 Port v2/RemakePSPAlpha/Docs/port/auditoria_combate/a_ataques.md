# Melee attacks and hits: audit against the decompilation

Scope: `btl_act_a.c`, `btl_char_hit.c`, the `BtlAtk_*` getters in `btl_tech_a.c`, and what they call.
Port lines: Logic/src/combate as of 21-12-2026 17:20 (batalla.rs 00:49, rival.rs / cpu.rs 12:18). Function names are given because lines will move.

Evidence tags:
- **[SIM]** reproduced by running the port's `rival.rs` in a scratch copy of the simulator (/tmp/aud_sim), real `c0_param.bin`, invented animation lengths.
- **[DATA]** read from the exported records / animations of all 161 characters.
- **[READ]** code comparison only.

Nothing in /tmp/w47 was edited. Nothing was run on PSP or PPSSPP.

## Answers to the user's five reports

| # | Report | Verdict |
|---|---|---|
| 1 | Cannot send left / right | Port wrong: the offset sign is mirrored (F1) and is dropped completely on hits from behind (F2) |
| 2 | Stiff when sent to the ground | Port wrong: the floor contact is never detected (F3) |
| 3 | Up smash only ~30 degrees | **Port right.** Record +0x16 is 30 for the full charge (0x1F), 45 for the medium (0x1A), 50 for the perfect / Max Power one (0x69), identical in all 161 characters. Reaction 17 (0xD5) or 19 (0xD4), not 0xCE. 0xCE comes only from reaction 10: records 0x48..0x4A, finisher 0x5E (up + triangle). Do not "fix" the angle |
| 4 | Smash follow-ups | X, O and the 0.7 window are right. Wrong: triangle with no direction (F4), chain counters (F9), follow-ups after a guarded or medium smash (F10, F11), dash smash without height (F16). 0x34 is not a smash follow-up: it follows finisher 0x5E with the rival in 0xCE, and its inputs match |
| 5 | Grabs | Start, break and slam thrower present. Wrong: release angle (F12), slam victim (F6), immunity (F7), giant throw from behind (F8), damage timing (F19). The AI's grab uses the same `Batalla` / `Rival` code, so it has the same faults; I read that path but did not run it |

## Findings, easiest first (ids are fixed, so they are not in numeric order)

### F1. Left / right launch is mirrored - WRONG - difficulty 1 [SIM] [DATA]
- Decomp: btl_char_hit.c:1329-1343 `BtlHit_ApplyHit`, attack flag 0x100: heading = attacker yaw + A; btl_tech_a.c:1141 `BtlAtk_GetLaunchAngleA`.
- Port: rival.rs:1043 `recibir`, `rumbo = ang(rumbo + lanz_a)`.
- Records: left 0x18 / 0x1D A=-45, right 0x19 / 0x1E A=+45, perfect 0x67 / 0x68 and vanish 0x43 / 0x44 A=-/+50. Port yaw = pi - game yaw, so +A in the game is -A in the port. `chispa.rs::direccion` already converts it properly.
- Sim: attacker facing +z (right hand is -x), left smash 0x1D ends at x = -37.7, i.e. on the right.
- Fix: `ang(rumbo - A)`. With it the same run ends at x = +37.7.

### F3. Down smash: floor contact never detected - WRONG - difficulty 1 [SIM]
- Decomp: btl_char_move.c:162 `BtlMove_TestContact` compares the floor normal with `pose->dir`, the heading direction. `BtlAct_BlowAwayHandler` (btl_act_a.c:3148) then does 500 damage, camera shake and 0xDD.
- Port: rival.rs:1753 `paso`, Volando, needs `self.vy < 0`. The end of `paso` zeroes `vy` at floor level and `aplicar_reaccion(17)` starts with `vy = 0`, so it never holds.
- Sim: record 0x20 on a grounded rival slides 100 steps (1.7 s) in the rigid 0xC3 pose, ~40 m, then 0xD9 / 0xDC. No 500 damage. From 4 m up it reaches the floor and slides the same way.
- Fix: `let suelo = h <= 0.0 && -sin(self.cabeceo_vuelo) > 0.342;` (flat floors; use the normal on slopes). With it the rival enters 0xDD (anim 0xCE) on the first step, or on landing at step 18 from 4 m.
- The test `recuperarse_al_llegar_al_suelo` hides the bug by writing `vy = -0.5` by hand. It fails after the fix and must set `cabeceo_vuelo` instead.

### F4. Triangle with no direction gives the wrong vanish attack - WRONG - difficulty 1 [READ]
- Decomp: btl_input.c:341-350 `BtlInput_BuildCommands`: BLAST takes the first of UP, LEFT, RIGHT, **else DOWN**. So no direction -> input 69 -> 0x5D (down); btl_act_h_b.c, mask 0x100000.
- Port: batalla.rs:4378 `ataque_100000` tests down, left, right, else 0x5C (up). Up+left gives 0x5A; the game gives 0x5C.
- Fix: up -> 0x5C, left -> 0x5A, right -> 0x5B, else 0x5D.

### F5. "Blown away" also accepts 0xD6 and 0xDF - WRONG - difficulty 1 [READ]
- Decomp: `BtlOpp_GetSeenAction(chr) == 0xD5` in all smash, vanish and circle strikes.
- Port: main.rs:1825 and cpu.rs:327 set `rival_volando` for any `RAccion::Volando`.
- Fix: use `rival_id == 0xD5`.

### F6. Slam throw victim uses the wrong state - WRONG - difficulty 1 [DATA]
- Decomp: btl_char_hit.c:1213: reaction 0x14 becomes 0x25 when the **attacker's** parameter has flag 0x200.
- Port: the thrower goes to 0xBB from the flag (batalla.rs `ejecutar`, Agarre), but rival.rs:1030 only sets `estampa` when the record itself says 37, so the victim plays the ordinary 0xB8.
- Affects c82, c83, c87, c119, c160. FALTANTES_COMBATE.md says no exported character has the flag; that is out of date.
- Fix: in `recibir`, `if reaccion == 20 && p.flags & 0x200 != 0 { 37 }`.

### F7. Grab immunity missing in passive mode - PARTIAL - difficulty 1 [READ] [DATA]
- Decomp: btl_char_hit.c:763 `BtlHit_CheckThrowBreak`: parameter +2 == 4, or parameter and attack flags 0x4000 -> flag 0x7A, 0x9D.
- Port: only in `Rival::esquiva`, which main.rs:2123 calls only with `agresivo`. 14 characters have +2 == 4.
- Fix: run the two immunity tests in passive mode too.

### F8. Giant throw from behind is not void - MISSING - difficulty 1 [READ]
- Decomp: btl_char_hit.c:462 `BtlHit_IsVoid`: 0x56 from behind, or against animation flags 0x800 + 0x8000 -> held 0x5C.
- Port: none in `recibir` / `esquiva`.
- Fix: early miss for `g.id == 0x56`.

### F9. Follow-up chain counters reset in the wrong actions - WRONG - difficulty 1 [READ]
- Decomp: btl_char_action.c:989 zeroes +0xD68 / +0xD70 without flag 0x89. Only homing dash 0x19, circle dash 0x33, 0x53..0x57, 0x5A..0x5D and 0x6B..0x6F raise it. **Charged smashes do not.** btl_act_d.c:1417-1436: +0xD68 also increments when 0x19 starts from 0x53..0x57, 0x6B..0x6F or any table attack, all with start motion 0x19.
- Port: batalla.rs:6383 keeps them in Smash, clears them in DashCircular / GolpeCircular, and also keeps them in the free dash 0x1A. batalla.rs:5201 increments only from Smash / AtaqueDesv.
- Effects: after a homing dash follow-up, a new charged smash cannot be followed by X; the circle strike always uses weak records 0x34.. (reaction 48) instead of 0x3E.. (17); dashes from other strikes use the slow 0x18 start.
- Fix: list = DashDragon with id 0x19, DashCircular, DashSmash, AtaqueDesv, GolpeCircular; add DashSmash, GolpeCircular and AtaqueTabla to the increment and to motion 0x19.

### F15. Dash smash ignores the homing chain record - WRONG - difficulty 1 [DATA]
- Decomp: btl_tech_a.c:843-882: with +0xD68 > 0, records 0x3E..0x42 at any charge.
- Port: batalla.rs:9565 `id_ataque` uses 0x34.. (590, reaction 48) or 0x39.. (1050); the game uses 1170, reaction 17. `GolpeCircular` already tests it.
- In the X-after-smash chain a quick dash smash should always launch again; here it only staggers.
- Fix: test `cadena_hd > 0` first. The full tier is also `>= 0.99`, not `>= 1.0`.

### F2. Launch angles are dropped on hits from behind; back-hit animations chosen wrongly - WRONG - difficulty 2 [SIM] [DATA]
- Decomp: `HitReact` is at fighter+0xFB0, so +0xFBC, the "saved motion" of `BtlAct_IsAirMotion(chr, 1)` (btl_char_action.c:423), **is `react.back`**. The "air" animation sets are the hit-from-behind sets.
  - Front: heading yaw+A+pi, pitch -B, direction mode 5 (reverse). Behind: heading yaw+A, pitch B, mode 3 (forward). Both travel along yaw+A rising B.
- Port, rival.rs `recibir`:
  - :1042 applies A / B only with `!espalda && !self.aire`, on the mistaken note that the game inverts the direction.
  - :990 `self.aire = st & 0x8000`, the old animation's flag, instead of `espalda`.
- Port, `aplicar_reaccion`: 17 / 18 always 0xC3, 40 always 0xC6, 19 always 0xBD, 15 always 0xBB, 38 always 0x17C. Back variants are 0xC4, 0xC7, 0xC0, 0xBC, 0x17D (0xC4, 0xC0 and 0xBC confirmed with flag 0x8000 in the table).
- The model yaw is not set either; `BtlMove_SetHeading` sets rot.y too.
- Sim: left smash from behind goes straight ahead, x = 0.
- Fix: drop the gate; `aire = espalda` for melee reactions (attack flag 0x1000 for reactions 20 / 21 / 22 / 37 / 49); add the variants; `self.yaw` = travel yaw (behind) or +pi (front). Every match on 0xBD..0xBF, 0xC3, 0xC6 needs the +3 / +1 variant too: `paso` (Retroceso), `id_juego`, and `en_df` at :999, which tests only 0xC6.

### F10. Follow-ups are accepted after a guarded hit - WRONG - difficulty 2 [READ]
- Decomp: flag 0x5B is set only in `BtlHit_ApplyHit`; a guard sets 0x5D, a dodge or reaction 1 sets 0x5C. After a guard the only cancel is `BtlAct_CancelOnOppC9` (btl_act_a.c:209): rival in 0xC9 (guard crushed), rush only, past 60%. Used by the smash, finishers, flying kick and rising attack.
- Port: `acierto` is set on touch (batalla.rs:6093); `golpe_parado` / `golpe_esquivado` only set `parado`. Smash, DashSmash, Remate, PatadaDash, Picado, GolpeCircular, Contra6A and the rush's 0x1F step test `acierto` alone. The C9 cancel does not exist.
- `rush_mitad` (held flag 0x86) is also set on touch (:6103). In the game a guarded hit sets it only with guard result 5.
- Reaction 1 (`recibir` returns 0) also stays a hit.
- Fix: clear `acierto` in `golpe_parado` / `golpe_esquivado` and on reaction 1; set `rush_mitad` once the result is known; add the C9 cancel. Then check the movement code that reads `acierto`: the game also has separate 0x5C / 0x5D braking.

### F11. Smash follow-ups ignore the rival's state - WRONG - difficulty 2 [READ]
- Decomp:
  - 0x47..0x4C (btl_act_a.c:797-825): rival 0xD5 -> 0x180000 only, 0.7; rival **0xD4 -> `BtlDecide_Main(8)`**, X held and not close -> dash 0xF, 0.7; anything else -> rush, 0.6.
  - 0x4D..0x52 (:962): 0xD5 only, no rush.
  - 0x53..0x57 (:1149) and 0x6B..0x6F (:2502): 0xD5 -> 0x180000; **0xC6** -> step-in 0x1E or rush, 0.6; nothing otherwise.
- Port: Smash (batalla.rs:7257), DashSmash (:7326) and GolpeCircular allow the rush in other states. The chase dash after a medium smash and the step-in are missing.
- Fix: branch on `rival_id` as above.

### F12. Throw release direction missing - MISSING - difficulty 2 [DATA]
- Decomp: btl_act_h.c:32 `BtlActThrow_SetReleaseHeading`: release along yaw + A, pitch B x cos(rootRot.y).
- Port: rival.rs `paso`, Agarrado: `mdir` = thrower's yaw, no angle. `recibir` returns before clearing `cabeceo_vuelo`, so a throw after an angled smash inherits the old pitch.
- Data: the ordinary throw 0x55 is A = B = 0 in only 88 characters; 73 differ (e.g. B=-45 in 14, A=45 in 8, B=-30 in 6). The giant throw 0x56 is B=40 in all 161.
- Fix: keep the record's A / B when grabbed; on release rumbo = yaw - A, cabeceo_vuelo = B. Needs F3 for downward throws. The cos(rootRot.y) factor needs the thrown animation's root pitch; I assumed the victim faces the thrower.

### F13. Multi-hit animations deal full damage per hit - WRONG - difficulty 2 [DATA] [READ]
- Decomp: btl_tech_a.c:977 / 993 / 1024 / 1055: damage, guard damage, ki gain and gauge are each divided by the animation's hit count (`BtlObjAnim_QueryEvent(obj, 1, 0, 3)`).
- Port: hits once per window (`paso`, ventanas) but rival.rs:1015 and `parar` use the whole record; `ganar_por_golpe` adds the whole gain every time. The comment "cuenta como uno" is out of date.
- Data: animation 0x93 (finisher 0x63) has 3 or more hits in 151 of 161 characters; 0x19B (finisher 0x66) has 5 in all; rush, kick and rising animations have 2-3 in some characters. Finisher 0x66 therefore does about 5x the damage before combo scaling.
- Fix: put the window count (`ventanas.2`) in `Golpe`; divide after the attack scales and before the +20% back bonus.

### F14. Last-hit records are never used - WRONG - difficulty 2 [DATA]
- Decomp: btl_tech_a.c:702 `BtlAtk_GetId`. 0x93: 0x11 -> 0x12. 0x6D: 0x22/24/26 -> 0x23/25/27. 0x70: 0x28/2A/2C -> 0x29/2B/2D, once `frame >= last` hit event. 0x19B by hit number: first 0x7E/81/84, middle 0x7F/82/85, last 0x80/83/86.
- Port: batalla.rs:9547-9553 `id_ataque` always returns the first.
- With a single hit window the last event is the first one, so the strike should use the second record.
- Effects: kick gives reaction 48 instead of 9; finisher 0x63 never ends in reaction 45; finisher 0x66 gives 46 five times instead of 46, 4, 4, 4 and 16 / 17. The full one (0x86, B=20) never sends the rival flying, so follow-up 0x93 (which needs it) cannot come out.
- Fix: compare `f` with the start of the last window; use `ventana` for 0x19B.

### F16. Dash smash and perfect smash fly level - PARTIAL - difficulty 2 [READ]
- Decomp: btl_act_a.c:1101: the dash smash steers with `BtlMove_SteerAtOpponent` in yaw and pitch, direction mode 3, through the strike until it connects. :727: the perfect smash uses pitch mode 4 and mode 3 at 3500 km/h.
- Port: DashSmash (batalla.rs:8509) turns yaw only, not during the strike, `dy` stays 0. `ejecutar_smash` is horizontal too. The homing dash before it does use pitch, via `guiar`.
- A rival launched upward is missed by the dash smash.
- Fix: reuse `guiar` + `dy = sin(cabeceo)` in both; keep steering in the strike while there is no hit or guard.

### F17. Attacks do not rise to the rival's height - MISSING - difficulty 2 [READ]
- Decomp: btl_char_move.c:1457 `BtlMove_BeginRiseToOpponent` -> `BtlMove_AimVerticalAtOpponent` (:1441) sets the vertical speed that ends at the rival's height. Used by the rush, smashes, finishers, table attacks and grabs. It happens once per chain (flag 0x8A), renewed when an attack hits or is guarded. Attack flag 0x20 repeats it on a hit (records 0x54, 0x6C, 0x73, 0x8C, 0x98, 0x99, 0x9D in at least one character).
- Port: batalla.rs:5446 `empezar_hacia_rival` turns and sets `vuelo` but gives no vertical speed, and has no 0x8A latch, so whiffed attacks re-aim every time.
- Fix: port `BtlMove_CalcVerticalSpeed` (just above :1440) and the latch; apply flag 0x20 on a hit.

### F18. Reaction strength and super armour are constants - WRONG - difficulty 2 [DATA]
- Strength: btl_char_hit.c:1245: +0xFC8 = attacker's charge (+0xD78) x defender's parameter +0x60; 1.0 for reaction 20. Port: rival.rs:21 `FUERZA_REACCION = 1.0`. +0x60 runs from 0.5 to 1.5 and is already in `c*_param.bin`. It sets knock-back time (x15 updates), height of 0xCE (70% + 30%) and mashing. The charge is 0 for the rush, so those hits have strength 0.
- Armour: btl_char_hit.c:1159-1200: level = defender flag 4 (+1), flag 8 (-1), attacker flag 4 (-1), flag 8 (+1), Max Power skills 0x40 / 0x100, abilities 0x46 / 0x47 / 0x70, skill timer +0xE14, minus record +0x2C. Port: rival.rs:1003 uses only -(+0x2C), which cannot be positive in this data.
- 14 characters have flag 4: they should take flag-4 hits (rush, weak smashes, some finishers) without flinching and pay 2000 ki. They flinch in the port.
- Also absent: with +0xE18 > 0 every non-throw reaction becomes 2.
- Fix: pass the defender's `Params` to `recibir` and the charge in `Golpe`.

### F19. Throw damage is applied at the grab - PARTIAL (known) - difficulty 3 [READ]
- Decomp: btl_act_f.c:3223 `BtlActThrow_SetupDamage`: total / (hits + 5) per animation event, plus health / ki drains (+0x0C / +0x0E) between events 0x20000 and 0x40000.
- Port: rival.rs:1027 takes it all on the grab. Drains are absent (5 characters have them on 0x55).
- Also missing: `BtlAct_Throw` turns the pair round within 200 units of the stage edge.
- Fix: a damage queue fed by the thrower's animation events.

### F20. Timed guards - MISSING (known) - difficulty 3 [READ]
- Decomp: btl_char_hit.c:688-715: defender flag 0x40 against records 0..10 -> result 1; flag 0x41, attack flag 0x10 and circle held -> results 2 / 3 / 4 by up / down / none, which force 0x38.
- Port: `parar` skips both.
- Fix: raise 0x40 in the rush as `BtlAct_RushHandler` does, find what raises 0x41 (not traced), then add both branches before the animation guard.

### F21. Hit-stop - MISSING - difficulty 3 [READ]
- Decomp: stopLen / stopDelay in `BtlHit_ApplyGuard` results 7 / 8 (attacker 2 after 1, defender 3) and `BtlHit_CheckClash` (6 / 2).
- Port: no hit-stop found; choque.rs says it is not ported.
- An ordinary connecting hit sets no stop in `BtlHit_ApplyHit`, so do not add one there.

### Smaller gaps (difficulty 1-2) [READ]
- Finisher 0x63 (`BtlAct_Action63`, btl_act_a.c:1994): takes rush / smash input whether or not it hit, and starts it past 90%. Port: hit only, past 60% (batalla.rs:7397).
- `BtlHit_CheckRepel` (defender flags 0x59 / 0x53) and the dodge counters / flags 0x56 / 0x57 / animation flag 0x200000 are absent. Already in FALTANTES.
- Records 0x75..0x78 gain up to +100% by evasion count (btl_char_hit.c:1375) and do not take the back bonus. Port: absent.
- Records with attack flag 0x400000 (defender held 0x1E, no recovery) are not read by rival.rs.
- Attack-table flag 0x10 (held 0xDD: the camera cut survives the chain) is not applied; `entrar` always ends the cut.
- Launch speed omits `BtlStat_GetSpeedScale`; damage omits `BtlStat_GetMeleeDamageScale` and abilities 4..9.
- +0xD6C / +0xD74 omit the extra dashes / vanishes of abilities 0..3 (btl_char_mgr.c:1033).

## Verified correct
- Charged smash: direction -> action -> animation, charge rate and duration, tiers 0.3 / 0.99, perfect release on the first full frame (6 updates, 3500 km/h, invulnerable), Max Power 0x4D..0x52 conditions and cuts.
- Up / down launch angle values and signs from the front.
- X (0x19: ki >= 5000, limit 1 or +0x70), O (0x9B) and vanish limit (+0x72); order X, O, triangle; window 0.7.
- Vanish attack: 8 updates, animations, records 0x43..0x46, reappearance ahead of the rival using the animation lead.
- 0x5E -> 0x34 window ((hit frame + 20) / length, 0.2..0.8); inside 0x34: triangle 0x9C, square 0x46, X 0xB5.
- Rush 0x44 order, 5th-hit 0x7B / 0x7C (0.4 / 0.6) and 0x1F (0.5), second half; Violent Rush.
- Finisher follow-up lists, flying-kick 0x87 / 0x77, rising-attack 0x5F.
- `BtlDecide_QueueAttack` (skill, rival state, 9 inputs, lead-ins except the unused 9); `BtlAct_DecideAttackFollow`.
- Stances 0x67..0x69 and 0x6A (apart from F10).
- Reaction choice order; guard results 0 / 1 / 2 / 4 -> 0 / 5 / 6 / 7, half push, ki cost, blast gain; trades by priority; timed dodge, Z Counter, Sonic Sway, throw break.
- 0xD5 / 0xD6 / 0xDF times and speeds. Grab inputs 92 / 93 / 94, single hit window.

## Not verified
- Grab pair placement on screen, the AI grab in play, and sound / effects.
- `BtlAct_RushAutoHandler`, `AttackDashHandler` and `AttackVolleyDashHandler`: read in the decomp, port not compared line by line.
- Test baseline: the scratch copy, unmodified, gives 325 passed and 1 failed (`pruebas_cpu::z_counter_contra_la_ia`), so that failure is not caused by F1-F3.

## Suggested order
F1 + F2 + F3 together (they share `recibir` / `paso`), then F4, F9, F15, F16 (the whole smash chain), then F13 + F14, F10 + F11, F12, F17, F18.
