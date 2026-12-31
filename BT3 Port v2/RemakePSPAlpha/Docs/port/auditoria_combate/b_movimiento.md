# Audit B: movement, lock-on, dashes, steps, vanishes, guard, hit reactions and recovery

Read-only audit of the port against the decompilation. Source reading only: nothing was built or run on a PSP / emulator.

- Decomp paths are relative to `Tenkaichi3Decomp-main/src/battle/`; port paths to `Logic/src/combate/`
  (batalla.rs dated 18 Dec, rival.rs 17 Dec). Lines may drift, so function names are given.
- "Update" = one 30 Hz game frame. "World" = port units (game x 0.1). Input numbers are decimal `BtlInput_TestAction` ids.
- The reaction machine in rival.rs also drives the **player** when hit (`cpu.rs::paso_reaccion`), so its gaps affect both.
- Difficulty: 1 trivial, 5 big subsystem. Findings are ordered easiest first.

## 1. Answers to the reported problems

### 1.1 "X alone does nothing from far; stick forward does not go to the opponent"
- **X alone on the ground: already fixed in this source** (`paso`, batalla.rs:6261 accepts `e.dash` without a direction).
  The same old rule survives in the jump: finding 2.
- X alone in the game does **not** aim at the opponent. `BtlMove_TurnYaw` mode 0 keeps the current heading without a stick
  direction, and pitch mode 2 is multiplied by max(0, -stickY), so it flies level. The port does the same.
- Stick forward: yaw = stick angle + camera yaw, and the lock-on camera turns 25% of the way to the opponent per update.
  Pitch aims at the opponent **only in flight with lock-on**; on the ground the dash stays level (mode 5). Port matches.
- So the likely causes left are **R having switched lock-on off** (finding 1), X during a jump (2) and the missing orbit (3).
- To aim straight at the opponent the game uses L2+X with no direction (0x19). "Close" (flag 0x13) = 3D distance < both
  heights + 30, or + 40 when already close. Port matches, except that it assumes the opponent is 1.8 tall (finding 13).

### 1.2 "I send them up and dash, it never locks on and I go below"
Several confirmed differences add up; which one dominates needs an on-screen test:
1. The chase is refused on the second smash of a chain (finding 4).
2. R can turn lock-on off, and then every chase is refused (finding 1).
3. Steering ignores the opponent's own speed, so it levels the pitch too early (finding 11).
4. The opponent's knock-back 0xD4 has no X follow-up (finding 6).
5. The strikes 0x6B..0x6F after a circle dash fly level (finding 5).

Game rule: after a charged smash, X gives 0x19 only when the opponent is in **0xD5**. If it is in **0xCE** (popped up), the
smash allows only the rush combo; X gives the chase 0x34 only after the up finisher 0x5E. The port already follows that.
Ceiling: both fighters are clamped at ceiling - half height in both versions. **No fault found there.**

### 1.3 "It does not tell me to smash circle"
The game raises flag 0xE7 and the HUD draws the icon of button bit 0 = **Circle** (`btl_tech_a.c:542`
BtlCtrl_GetChangePrompt, `btl_capi_b.c:1962` GetButtonIcon). Any of the four face buttons counts. The port has no prompt
(finding 19) and reads presses only in 0xD5 and 0xD8. Exact windows are in section 4.

### 1.4 "Sonic Sway looks stiff"
Ids: 0x67 (stance, anim 0xF7, first 10 updates carry flag 0x4E) -> 0x41 (anims 0x193 / 0x194 / 0x195 in turn, 0.15 s
blend, then idle 0x26 / 0) -> 0x6A counter. The attacker goes to 0x45 (step 3 instead of 2).
**Order, blends, restart per dodged hit, turning and speeds match** (`Accion::Vaiven41`). I did not find the cause in the
state machine. Known differences: the camera cut is always 0x11 (the game picks 0x11 / 0x12 by side) and sound 0x1F is
missing. Worth checking on screen: whether 0x193..0x195 are opened in time, and the pose sampling / interpolation.

### 1.5 "The game runs too fast"
**No speed error found in this scope.** The game runs one update per 2 vsyncs (`battle.c:358`) with animation step 2.0; the
port runs 60 steps/s with step 1.0. The main loop waits for a vblank per frame, so it cannot run extra steps.
The missing speed-stat curve is not it either: row 8 of `gBtlStatCurve` is 1.0 at level 0 (1.3 at +80, 0.925 at -20). I
read those values from the user's uploaded PCSX2 savestate, at 0x2EE7C0.
Normal hits have **no hit-stop in the game** (only guard results 7 / 8 and clashes), so that is not missing speed.
What can feel fast or abrupt: hit pushes stop too soon (12) and recoveries / turns are skipped (17, 22, 25).

## 2. Findings

### Difficulty 1

**1. R switches lock-on off - WRONG**
- Decomp: `btl_char_mgr.c:334` / `:548` (flag 5 held from reset), `btl_char_flag.c:153` BtlChar_UpdateLockOn.
- Port: `paso`, batalla.rs:6145; re-lock at :5943.
- Game: no button clears flag 5; L1 only feeds input 46 (double tap, action 0x42). Being close sets it again. Port:
  `fijado = !fijado`, and being close re-locks only when `perdido`.
- Fix: remove the toggle, and set `fijado = true` whenever close and not `rival_oculto`.

**2. X in a jump needs a direction - WRONG**
- Decomp: `btl_act_d.c:895` JumpStart, `:954` JumpAir (input 7: X pressed, no charge -> flight + 0xF).
- Port: `decidir_accion`, `Accion::Salto`, batalla.rs:6990 (`&& hay_dir`). Also reached during landing 0x22, as in the game.
- Fix: drop `hay_dir`.

**3. Orbit missing in most movement actions - WRONG**
- Decomp: BtlMove_RequestOrbit(near, far) in 0x10..0x16, 0xB0, 0xB1 and get-up 0xE1..0xE5 (20, 50); 0x19, 0x1A (50, 100);
  steps 0x1B..0x1D and vanish steps 0x20..0x23 (5, 10).
- Port: `pedir_orbita` is called only for 0xD, 0xE, 0xF and 0x35.
- Effect: side steps, vanish steps and sideways dashes leave in a straight line instead of rounding the opponent.
- Fix: call `pedir_orbita` with the values / 10 in `ejecutar`. The get-up needs its own orbit in rival.rs.

**4. Chase counter is not reset by a charged smash - WRONG**
- Decomp: `btl_char_action.c` BtlAct_UpdateTimers zeroes +0xD68 / +0xD70 in any action that does not raise flag 0x89.
  Only 0x19, 0x33, 0x53..0x57, 0x5A..0x5D and 0x6B..0x6F raise it. **Charged smashes 0x47..0x52 do not.**
- Port: `paso`, batalla.rs:6383 keeps the counters in Smash, and drops them in DashCircular and GolpeCircular.
- Effect: smash -> X chase -> smash -> X is refused outside Max Power (limit 1). The game allows it.
- Fix: the list must be AtaqueDesv, DashDragon only with id 0x19, DashSmash, DashCircular, GolpeCircular.

**5. Circle-dash strikes fly level - WRONG**
- Decomp: `btl_act_a.c:2435` Action6Bto6F: `BtlMove_Step(2, 1, 3, 1500 km/h)`, i.e. pitch at the opponent.
- Port: `ejecutar`, `Accion::GolpeCircular`, batalla.rs:8485 never sets `dy`.
- Also: follow-ups exist only against 0xD5 (0x19 / vanish attack) and 0xC6 (step-in or rush); the port allows rush on anything.
- Fix: `cabeceo_rival(1, ..)` then `dy = sin(cabeceo)`; restrict the follow-up by `rival_id`.

**6. Smash follow-ups against 0xD4 and the wrong set for 0xD5 - PARTIAL**
- Decomp: `btl_act_a.c:807` SmashCharge: 0xD5 -> chase / vanish attack (0.7); 0xD4 -> BtlDecide_Main(8), X held -> dash 0xF
  (0.7); otherwise rush (0.6). DashSmash (`:1140`): 0xD5, or 0xC6 with step-in / rush.
- Port: batalla.rs:7303 and :7340. No 0xD4 case, and rush is accepted in every state. `rival_volando` also covers 0xD6 and
  0xDF (main.rs:1825), which the game does not.
- Fix: switch on `rival_id`.

**7. Homing dash start after an attack - WRONG**
- Decomp: `btl_act_d.c:1397` phase 0. After table attacks 0x70..0xAD, 0x47..0x57, 0x5A..0x5D and 0x6B..0x6F it starts in
  the loop 0x19 and adds 1 to +0xD68. After 0x1A, 0x28, 0x2A, 0xD7: loop, no count. After 0x17 / 0x18: 0x2D. Else 0x18.
- Port: `entrar`, batalla.rs:5201 / :5206 handle only Smash and AtaqueDesv. DashSmash, GolpeCircular and AtaqueTabla get the
  standing wind-up 0x18 and are not counted.
- Fix: add those three to both matches.

**8. Mashing is not read in 0xCB / 0xCC / 0xCD - WRONG**
- Decomp: `btl_act_a.c:2564` BtlActB_UpdateMashRate: each press adds `add` to the step (1..4), which drifts to 2 x add at 4/s.
- Port: `ritmo_machacar`, rival.rs:606 never looks at `self.mando.cara_p`, although it is filled in for player and CPU.
- Fix: `if self.libre() && self.mando.cara_p { self.tasa += add }` before the clamp.

**9. Mashing is not read when out of ki - WRONG**
- Decomp: `btl_char_action.c:858` UpdateGauges, flag 0xBE: on a press the recovery of that update is x4.
- Port: `barras`, rival.rs:926 uses the plain rate. Fix: multiply by 4 on `mando.cara_p`.

**10. Guard details - WRONG (three small ones)**
- Decomp: `btl_act_c.c:774` GuardHandler, `btl_act_h_b.c` BtlDecide_Main 0x2000000.
- a) The heading is set once on entry. The port keeps turning to the opponent (`girar(yaw_rival)`, batalla.rs:8276);
  rival.rs is right (`yaw_guardia`).
- b) Deflect 0x3C (Circle pressed with a charged ki blast at most 5 updates away, flags2 & 0x20) is also available from
  neutral, walk and close walk, and wins over guard. The port offers it only in 0x1F, although `blast_cargado_llega` exists.
- c) 0x3C itself accepts BtlDecide_Main(0x1C6A) (jump, dash, dragon dash, fast up / down); the port decides nothing.

### Difficulty 2

**11. Homing steering is simplified - WRONG**
- Decomp: `btl_char_move.c:553` SteerAtOpponent. Closing speed = own speed - the opponent's speed projected on own motion;
  target = opponent + half-height difference; the stick limits use the gap minus both radii.
- Port: `guiar` / `dirigir`, batalla.rs:5371 / :5385 use the full own speed, feet to feet, and the plain distance.
- Effect: with the opponent flying away, "time to contact" is too short. Below 1 update the pitch is multiplied by it, so
  the dash levels out early and arrives low. Also affects 0x53..0x57, the dash ki blasts and rush techniques.
- Fix: subtract the projection of `rival_vel * 2`, use `opp_altura`, and use `(dist - 0.9).max(0) * 0.1`.

**12. Hit push merged into the action's speed - WRONG**
- Decomp: `btl_char_move.c:1488` SetImpulse, `:1558` ApplyImpulse. A separate vector added every update that loses
  2000/30 = 66.7 km/h per update; a new push replaces it only if stronger.
- Port: rival.rs `recibir` / `parar` write it into `self.v`: it loses 100 km/h per update in staggers (about a third less
  distance), and 0xD4 / 0xD5 overwrite it at once.
- Fix: an `impulso: [f32; 2]` integrated apart. Push-back on the attacker, if any, was not checked.

**13. Opponent height assumed 1.8 - PARTIAL**
- Decomp: `btl_char_ctl_d.c:348` GetSpacing, `btl_char_move.c:1148` IsBlockedByOpponent use both real heights.
- Port: `ALTURA_RIVAL` (batalla.rs:30, used at :5930), `bloqueado_empuje` (own height twice), 0.9 / 1.8 literals in rival.rs
  (`Volando`, `Retroceso`, `Tumbado`). Fix: use `opp_altura` and `self.altura`. Only matters between different sizes.

**14. Reaction strength fixed at 1.0 - WRONG**
- Decomp: `btl_char_hit.c:1244`: attacker's charge level (+0xD78) x defender parameter +0x60; 1.0 only for throws.
  It scales 0xD4 time (x 15 updates), 0xCE launch (0.7 + 0.3 x) and mashing past 20%.
  +0xD78 is zeroed on every action change and the rush handler never sets it, so plain combo hits carry 0.
- Port: `FUERZA_REACCION`, rival.rs:21. Weak smashes throw as far as full ones, and combo stuns are harder to mash.
- Fix: carry the charge in `Golpe`, read parameter +0x60. (That react.scale is the field at +0xFC8 is inferred.)

**15. Launched victims do not turn - WRONG**
- Decomp: `btl_char_hit.c:1326` + `btl_char_action.c:665` ApplyFlag94: attack flag 0x100 sets heading **and model** to hit yaw
  + angle A + 180 degrees (without the 180 when hit from behind). Also on repeated reactions (-> 0x10) and on death (-> 0xF).
- Port: `recibir`, rival.rs:968 changes `mdir` only; `yaw` stays, so the body can fly sideways. From behind, or in an "air"
  animation, the launch pitch is also dropped (stated in its own comment).
- Fix: set `self.yaw` there, and handle the back / air cases.

**16. "Air" animation sets missing - PARTIAL**
- Decomp: BtlAct_IsAirMotion picks the second set: 0xD4 0xC0..0xC2, 0xD5 / 0xD6 0xC4, 0xDF 0xC7, 0xD9 0xC7, 0xCF 0xBC,
  0xD1 0x17D, 0xD8 0xD3 / 0xD6, 0xDA..0xDE 0xBA / 0xCB / 0xCD / 0xCF. It also flips the travel direction, and 0xCC leans +45.
- Port: `aplicar_reaccion`, `suelo`, `anim_tumbado` always use the ground set. Fix: choose with `self.aire` / `anim_aire()`.

**17. Turn-around 0x3A - MISSING**
- Decomp: `btl_act_c.c:934`; queued by BtlDecide_Main 0x80000 and the rush / ki blast rows when locked on and the opponent is
  more than 1.7 rad off the facing. Anim 0xEE, then guard / rush / blast. Leaving raises 0x33: the animation's own turn
  is added to the heading (BtlChar_ApplyRootYaw, `btl_char_ctl_d.c:132`), which the port lacks everywhere.
- Port: none; it snaps or slides round. Fix: new action plus root yaw on exit (also needed by staggers, 0xE6, 0x25..0x2A).

**18. What follows a recovery - WRONG**
- Decomp: `btl_act_e.c:651` Recover: 0x28 / 0x2A -> homing dash 0x19; 0x26 -> dash 0xF past 40%; 0x25 / 0x27 / 0x29 -> neutral.
  `btl_act_a.c:3348` BlowRecover 0xD7: UP held at the end -> 0x19.
- Port: `RecuperaSuelo`, `Recupera` in rival.rs all end in neutral.
- Fix: a "next action" field read by `cpu.rs::paso_reaccion` after `retomar`.

**19. Mash prompt - MISSING**
- See 1.3. Fix: a `machacar` flag from the reaction machine under the conditions of section 4, and a Circle icon in the HUD.

**20. Landing recovery - MISSING**
- Decomp: `btl_act_a.c:2833` Launched and `:3488` Fall. Landing with **any direction held** (free, no flag 0x1E) -> 0x27
  (0x25 for a non-flyer) instead of 0xDC. A wall in 0xCE -> 0xE7, or 0x29 with a direction.
- Port: `Lanzado`, `Cayendo` always 0xDC. The recovery exists only from 0xD5. Fix: reuse `RecuperaSuelo`.

**21. Ground bounce and knock-back exits - MISSING**
- 0xCD (`btl_act_a.c:2758`): at the end UP / DOWN -> 0x25, LEFT -> 0xE2, RIGHT -> 0xE3. Port `Rebote`: always 0xDB.
- 0xCF..0xD1 (`:2935`): at the end UP -> 0x26, DOWN -> 0x25 on the ground / 0xE6 in the air. Port `Empujado`: none.
- 0xDA..0xDE (`btl_act_c.c:165`): the get-up input also works here once the combo reached **10 hits** (+0xD44). Port `Suelo`:
  none. Flags 0x1D / 0x1E, which forbid recoveries after some attacks (attack flag 0x400000, techniques), are not modelled.

**22. Dying and falling states - MISSING**
- 0xD2 (`btl_act_a.c:3034`): a fighter that dies standing plays 0xD9 and then lies down. Port `tumbar()` goes straight to lying.
- BtlDecide_Common mask 1: off the ground and not flying -> fall 0x11. The port stays in its idle animation while dropping.

**23. Dash 0xF inputs - PARTIAL**
- Decomp: `btl_act_d.c:677`, BtlDecide_Main(0x20001C64): ascend **and descend** held in flight leave the dash at any point.
- Port: batalla.rs:6848 accepts ascend only while braking (0xE) and never descend.
- Steps 0x1B..0x1D: at the end the game reads walk, and dash if DOWN is held (mask 0x11); the port goes to neutral first.

### Difficulty 3

**24. Stun 0xD3 / 0xE0 - MISSING (wrong action today)**
- Decomp: `btl_act_j.c:903`, `btl_act_c.c:475` / `:493`, countdown in `btl_char_action.c:1013`. Reactions 23 / 24 / 25 -> 0xD3
  (anim 0xB7 loop), 26 / 27 / 28 -> 0xE0 (0xD2 / 0xD3): 15 / 30 / 45 updates, -1 per update, -3 more per press, only in
  animations with flag 0x10000. The fighter is not free meanwhile. 0xD8 also yields to 0xE0.
- Port: these fall into the default arm of `aplicar_reaccion`: a plain stagger 0xC0.

**25. Air recovery 0xE6 - MISSING**
- Decomp: `btl_act_c.c:330`: anim 0xEA / 0xEB, sets flight, faces the opponent, accepts dash, dragon dash, guard and attacks
  from 40%. Entries are in section 4. This is the main way out of a long fall.
- Port: none. During 0xD9 a button does nothing.

**26. Dash / jump deflect 0x3E / 0x3F - MISSING**
- Decomp: `btl_act_c.c:1070` / `:1126`. Circle pressed (input 44) in a dash (not braking) -> 0x3E, anim 0xFB, keeps the dash
  speed, repeatable past 40%, back to 0xF. In a jump -> 0x3F, anim 0xFC. Both raise flags 0x50 / 0x51 (blast related: guess).

**27. Vanish behind 0x24 - MISSING**
- Decomp: `btl_act_e.c:590`, `btl_act_h_b.c` BtlDecide_Main 0x40000. Circle, locked on, close, ki >= cost B, while the opponent is
  in a vanish step made out of a rush (flag 0x85), and +0x1080 > 0 (no Circle press in the last 15 updates).
  Available from neutral, close walk **and while staggering** (0xBD, 0xC0..0xCA).
- Port: only the timer `t1080` exists. The warp can reuse `AparecerDetras`.

**28. Deflects 0x3B / 0x3D - MISSING**
- Decomp: `btl_act_c.c:963` / `:1031`; from guard with Circle + side and a ki blast coming, or forced by flag 0x6B. Port: none.

**29. Action 0x42 - MISSING**
- Decomp: `btl_act_c.c:1245`: double tap of L1 with 5000 health or more. Anim 0x192 in 25 updates, costs 5000 health, flag 0x4B for
  the first half. Accepted from staggers (only when close), 0xCB..0xD1, 0xD4 and 0xD5. R is free for it after finding 1.

**30. Skills while staggering - MISSING**
- Decomp: `btl_act_a.c:2684` / `:2745`: skill inputs work in 0xBD, 0xC0..0xCC. BtlAct_CheckSkillInput also requires skill flag 8
  when the animation has flag 0x10. Port: the reacting player only passes face buttons and directions (`MandoVictima`).

### Difficulty 4

**31. Flags +0x1060 / +0x1064, 0x56 / 0x57 automatic dodges - MISSING**
- Decomp: `btl_char_hit.c:499` CheckDodge. Skill-granted dodges, and the counter attack 0x79 (flag 0x77). Port: `esquiva`,
  rival.rs:752 says so in its comment. Needs the skills that grant them.

**32. Water, breakable walls and non-flyers - MISSING**
- Swim variants (flag 0x11), walls with bit 0x40 (0xE8 / 0xE7), and the non-flyer actions 0x16, 0x18B and 0x25. The port notes
  that its six exported characters all fly.

## 3. Every movement / dash action of the game

PSP buttons: L = L2, R = L1, d-pad up / down = R1 / R2.

| Id | PS2 input | What it does | Port |
|---|---|---|---|
| 0xB | none | neutral, keeps its heading | OK (no 0x3A, no 0x11 fall: 17, 22) |
| 0xC | after some missed attacks | idle once, 1 s without input | MISSING (goes to 0xB) |
| 0xD | direction, far | walk / fly | OK |
| 0xE | direction, close | walk facing the opponent | OK |
| 0xF | X held, far | dash; turn-around 0x15, speed bonus up to 1.5 | OK, inputs partial (23) |
| 0x10 / 0x12 | R1 on the ground / in a dash | jump take-off | OK, orbit missing (3) |
| 0x11 / 0x13 | after take-off, or walking off an edge | in the air, landing | PARTIAL (2, 3, 22) |
| 0x14 / 0x15 | R1 / R2 held in flight | ascend / descend | OK, orbit missing (3) |
| 0x16 | R1, cannot fly | short hop | MISSING (32) |
| 0x17 / 0x18 | R1 / R2 double tap | fast ascend / descend, ki drain | OK (also L + d-pad) |
| 0x19 | L2+X, no direction; X after a launching hit | homing dash, ki drain | PARTIAL (3, 4, 7, 11) |
| 0x1A | L2+X + direction | free dragon dash, R1 / R2 change height | OK, orbit missing (3) |
| 0x1B / 0x1C / 0x1D | X + down / left / right, close | step back / left / right | PARTIAL (3, 23) |
| 0x1E | X (or X + up), close | step in, leads to attacks | OK |
| 0x1F | X on the 5th combo hit | step in with table attacks | OK |
| 0x20..0x23 | Circle + down / left / right / up in a combo; timed dodge | vanish step | OK, orbit missing (3) |
| 0x24 | Circle against a vanish step | vanish behind | MISSING (27) |
| 0x25 / 0x26 | down / up at the end of a reaction | recover -> neutral / dash | MISSING (20, 21) |
| 0x27 / 0x28 | down / up hitting the floor in 0xD5 | recover -> neutral / homing dash | PARTIAL (18, 20) |
| 0x29 / 0x2A | down / up hitting a wall in 0xD5 | the same off a wall | PARTIAL (18) |
| 0x2B / 0x2D / 0x2E | queued before an attack | vanish / warp behind / warp ahead | present; details not audited |
| 0x2C | queued before an attack | quick vanish | not ported; docs say no table row uses it |
| 0x2F..0x32 | queued before an attack | slide, rush, hop back | present; details not audited |
| 0x33 | L2+X again in 0x19 | circle dash to the opponent's back | OK, counter wrong (4) |
| 0x34 | X after the up finisher | chase dash, 1800 / 2200 km/h | OK |
| 0x35 | Circle + direction, Max Power skill | vanished dash, 13 updates | OK |
| 0x36 | automatic, lock-on lost | search | OK |
| 0x3A | guard / attack, opponent behind | turn round | MISSING (17) |
| 0x3E / 0x3F | Circle in a dash / jump | deflect step | MISSING (26) |
| 0xB0 / 0xB1 | Triangle in a dash | ki blast while dashing | present, orbit missing (3) |
| 0xB5 | X in 0x34 | dash grab | present (not audited) |
| 0x53..0x57 | Square held in 0x19 | dash smash | steering shared with 11, follow-ups 6 |
| 0x58 | Square in 0xF | flying kick | present (not audited) |
| 0x6B..0x6F | Square after 0x33 | homing strike | WRONG pitch (5) |
| 0xD7 | mash in 0xD5 | stop being blown away | PARTIAL (18) |
| 0xE1..0xE5 | button / direction while down | get up, roll left / right, up / down | OK, orbit missing (3) |
| 0xE6 | see section 4 | air recovery | MISSING (25) |

## 4. Recovery and mash inputs

"Free" = alive, not out of ki, not stunned. "Button" = any face button **pressed**. * = the game shows the Circle prompt.

| State | Input and window | Result | Port |
|---|---|---|---|
| 0xCB, 0xCC, 0xCD * | button; step +add per press, range 1..4 | ends sooner | not read (8) |
| 0xD3 / 0xE0 * | button: -3 updates each, of 15 / 30 / 45 | ends sooner | state missing (24) |
| 0xEA out of ki * | button: x4 recovery that update | ki returns sooner | not read (9) |
| 0xD5, 0xD6, 0xDF * | flags2 & 0x40, not flag 0x1D: int((1 - life) x 12) + 4 presses | 0xD7 | OK |
| same, floor / wall | from update 9, ki >= +0x48: down or up **held** at impact | 0x27, 0x28 / 0x29, 0x2A | OK, follow-up wrong (18) |
| 0xCE | from update 9: down held + button | 0xE6 | missing (25) |
| 0xCE | from update 9: up held + button | flight + counter stance 0x68 | missing |
| 0xCE / 0xD9 landing | any direction held | 0x27 | missing (20) |
| 0xD9 falling | button, at any time (not flag 0x1D) | 0xE6 | missing (25) |
| 0xCD end | up / down, left, right held | 0x25, 0xE2, 0xE3 | missing (21) |
| 0xCF..0xD1 end | up / down held | 0x26 / 0x25 or 0xE6 | missing (21) |
| 0xD4 end of loop | any direction held (not flag 0x1D) | 0xE6 | missing (25) |
| 0xD8 lying | direction pressed, or button (+ direction held) | 0xE2..0xE5, 0xE1 | OK |
| 0xD8 lying | nothing for more than 90 updates | 0xE1 | OK |
| 0xDA..0xDE | same as 0xD8, combo of 10 hits or more | the same | missing (21) |
| any downed state * | only with member word +0x28 set: 4 presses first | then the above | missing; what sets +0x28 is unknown |

The formula uses health **lost**: 4 presses at full health, up to 15 when almost dead.

## 5. Verified correct

- Timing base: 30 Hz values over 60 Hz steps, animation step, blend calls, tap (< 7) and hold (6) windows.
- Speed table and 4000 km/h cap, turn rates, ki drains, vertical accelerations, gravity 50 / brake 100 / limit 3000 km/h.
- 0xD, 0xE, 0xF headings and pitch (TurnPitch mode 2, 9 degrees per update in the dash), dash bonus, turn-around conditions.
- Approach and distance speed scaling, orbit formula, lock-on camera yaw (25% per update), ceiling clamp on both fighters.
- 0x1A start / loop / stop, 0x17 / 0x18, 0x33 stop conditions, 0x34, 0x35, 0x36 search window.
- Vanish step: 7 updates, 5 moving, distance limit, following the opponent's motion.
- Defence windows +0x1068..+0x1080, except the 4-update value under flag 0x138 (noted in the port).
- Timed dodge directions, Sonic Sway trigger, Z Counter window.
- 0xD5 / 0xD6 / 0xDF times and speeds, the 500 damage on floor / wall, 0xE7..0xE9, 0xD7 mash count, get-up directions.
- Reaction table except 23..28; second-time reactions -> 0x10; dead -> 0xF.

## 6. Not covered

- Attack handlers beyond their movement follow-ups, throws (0xB4..0xBF), techniques, AI decisions, sounds and effects.
- 0x2B..0x32 were read only briefly. Flag names marked as guesses in the decomp are guesses here too.
