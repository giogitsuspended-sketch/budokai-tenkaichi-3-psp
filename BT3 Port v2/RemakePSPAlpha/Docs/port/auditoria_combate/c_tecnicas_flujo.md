# Audit C: techniques, clashes, transformations, battle flow and AI (port vs decomp)

Read-only audit, 2026-12-21. This report was written by Claude.

- Decomp: `/tmp/ref/df387f03-Tenkaichi3Decomp-main_1/Tenkaichi3Decomp-main` (shortened below to `src/...`).
- Port: `Logic/src` (shortened to `combate/...`, `ia/...`, `main.rs`).
- Scope: gameplay logic only. Visuals, camera, HUD, sound and voice belong to other developers. They get a
  one-line mention ("needs effect / cam / voice") where the gameplay side has to raise a flag for them.
- Difficulty: 1 = trivial, 5 = a whole subsystem. Entries are sorted from easiest to hardest.
- I wrote "unverified" wherever I could not confirm a point without running the game. I did not run anything.

---

## Answers to the six user-reported problems

1. **Missing intro / win / lose animations.** Confirmed MISSING. The port has no `BtlSeq` states 0, 1, 4 and 5.
   It also has no actions 1 / 2 / 3 (animations 0x180..0x184). Only the Ready/Fight wait (state 2) is ported.
   A K.O. never ends the battle: the downed fighter gets back up after 5 s (test code). See entries C-15 and C-16.
2. **The AI's grab does not work.** Several causes add up; I could not prove which one dominates.
   - (a) Every grab-type and rush-type Blast 2 / Ultimate is turned off for the CPU on purpose (`KitTec::usable`).
     This is the most likely meaning of "grab doesn't work".
   - (b) The normal grab 0xB4 only comes from a DASH double tap that the AI sends during a rush step
     (option 6 of `BtlAiAtk_PickOption`, or `PickLastStep`). The "close" test uses a fixed 1.8 m opponent height.
   - (c) The thrown fighter and the thrower are not synchronised, and the throw damage is applied when the grab
     connects instead of over the throw.

   See entries C-4, C-9 and C-20.
3. **Transforming takes a minute.** The game streams the new form in the background while the 0x178 / 0x190
   loop plays. The opponent is frozen (hit-stop flag 0x125) and the clock is stopped (flag 0x128).
   The port loads everything synchronously on the frame after the loop: model, animations, params,
   `calcular_plazos`, effects, camtec, body volumes and face. See entry C-21.
4. **Clashes.** Clash B (0xFA) is a faithful port. Clash C (0xFB/0xFC) is faithful in its sequence, but its
   stage paths are approximated and the hidden-model flag is missing. Clash A (beam struggle, 0x130..0x132,
   plus 0x104) is MISSING entirely. See entries C-6, C-7, C-12 and C-24.
5. **CPU transformations and Blast use.** The CPU can transform (with the same synchronous-load stall) and uses
   beam / shot techniques and skills. It never uses rush or grab techniques, never answers technique button
   prompts, never fuses and never switches members. See entries C-20, C-22 and C-23.
6. **No vanish effect.** The gameplay side never raises fx bits 0xC (vanish out) and 0xD (re-appear). The port
   has no generic fx-bit channel apart from `tr_fx` / `fx_brillo`. It does set the hidden flag (`oculto`, game
   flag 0xB / 0x30) correctly in most vanish actions. See entry C-3.

---

## Findings (easiest first)

### C-1 Clash: the 0xFB/0xFC model is not hidden (flag 0xB)
- Status: WRONG
- Decomp: `src/battle/btl_act_e.c:1466` `BtlAct_ClashVanishHandler` raises flag 0xB once 0xF6 ends.
  `btl_act_e.c:1502` `BtlAct_ClashExchangeHandler` raises 0xB during the wait (`counter < wait`), while
  progress < 0.1, and again after 0.7.
- Port: `combate/batalla.rs:8968` (ChoqueDesv) and `:8975-9000` (ChoqueIntercambio). The comment says
  "flag 0xB (oculto, sin portar)".
- Game vs port: in the game the pair vanishes and pops in at each path point. In the port both models stay
  visible the whole time.
- Fix: set `self.oculto = true` under the same conditions.
- Difficulty: 1

### C-2 Ki charge: no water rate, no push-down and no stat/ability bonuses
- Status: PARTIAL
- Decomp: `src/battle/btl_act_c.c:660` `BtlAct_ChargeHandler`.
  - Flag 0x11 (water) switches to `BtlParam_GetRateB` (param +0x34).
  - `BtlAct_PushDir(dir(-sin yaw,-1,-cos yaw),0.3,3)` applies unless param word0 == 0x80.
  - A fighter that cannot fly sinks while airborne (`MoveVertical`).
  - `btl_tech_a.c:1669` `GetRateA` = (param+0x30)/30 + `BtlStat_GetKiChargeBonus` + rateBonus/30, then
    `ScaleKiCharge` (abilities 0x2F..0x31, 0x75), minimum 200.
- Port: `combate/batalla.rs:8290-8320` uses only `max(ki_carga/30, 200)`.
- Fix: add RateB with the water flag, the push, the no-fly sink, and the curve bonus once C-17 exists.
- Difficulty: 2

### C-3 Vanish fx bits 0xC / 0xD are never raised
- Status: MISSING (gameplay → effects interface)
- Decomp: `BtlChar_SetFxBit(chr,0xC)` / `0xD` in:
  - `btl_act_a.c:714` SmashCharge, `:1433` / `:1483` SmashVanish, `:2073` AttackHandler,
    `:2243` AttackDash, `:2343` AttackVolleyDash
  - `btl_act_d.c:268` KiVolley95
  - `btl_act_e.c:492/552` VanishStep, `:596` VanishBehind, `:748` VanishAttack, `:788` VanishAttackQuick,
    `:1242` RushDash, `:1472/1572` clash C
  - `btl_act_f.c:797/831` SuperWarpBeam
  - `btl_act_h_b.c:1287` switch, `:2059/2090` SkillTeleport
- Port: comments say "sin el efecto 0xC / 0xD" (`combate/batalla.rs:4531`, `:4704`, `:4718`, `:4733`, `:4854`,
  `:8983`). `oculto` is set (`:8565`, `:8609`, `:9142`, `:9194`, ...), so the model does disappear.
- Fix: add a per-update `fx_bits: u64` to `Batalla`, filled at every decomp `SetFxBit` site, and hand it to the
  effects owner. Then the vanish/afterimage effect can be driven 1:1. Needs effect (other team).
- Difficulty: 2 (mechanical, many sites)

### C-4 "Close" test uses a constant opponent height
- Status: WRONG (small)
- Decomp: `BtlChar_GetSpacing(chr,0)` = own height + opponent height + 30 (+40 if already close),
  `btl_char_flag.c` `BtlChar_UpdateLockOn`.
- Port: `combate/batalla.rs:5930` uses `self.altura + ALTURA_RIVAL(1.8) + hueco`. It ignores `opp_altura`,
  which `cpu.rs` does fill in (`b.opp_altura = Some(jug.altura)`).
- Effect: the grab 0xB4/0xB6 (mask 0x40 needs "close"), dash steps and the AI's "close" bits are wrong
  whenever P2 is a different-size character. This contributes to issue 2.
- Fix: use `self.opp_altura.unwrap_or(1.8)`.
- Difficulty: 1

### C-5 Grab input ignores the CHARGE-held exclusion
- Status: WRONG (small)
- Decomp: `src/battle/btl_input.c:1146`, condition 92 = `!H CHARGE && P DASH_TAP2`.
- Port: `combate/batalla.rs:2636` (`dash_toque2`) and its uses at `:6341`, `:6618`, `:7072`, `:7148` do not
  check `e.carga`.
- Fix: `ev.dash_toque2 = ev.dir == 0 && self.dash_desde < 14 && !e.carga`.
- Difficulty: 1

### C-6 Clash C: point choice does not exclude the previous point; level is always 1
- Status: PARTIAL
- Decomp: `src/battle/btl_char_flag_clash.c:450` `BtlClash_UpdateC`.
  - On a new point on the same path: `point = rand % (end-first-1) + first; if point >= prev: point++`.
  - On a new path: the path must differ from the previous one (`n+1` / `n+2`).
  - Level = `gProgress->unk3C` in story mode, else 1.
- Port: `combate/choque.rs:373` `nuevo_camino` and `:382` `nuevo_punto` (random, no exclusion), `:307`
  `nivel = 1`.
- Fix: keep the previous point and path and exclude them. The level being 1 is correct outside story mode
  (out of scope).
- Difficulty: 1 (excluding paths properly depends on C-12)

### C-7 Clash hit-stop (stopLen 6 / 2) not applied
- Status: MISSING
- Decomp: `src/battle/btl_char_hit.c:824` `BtlHit_CheckClash`: stopLen 6 for B, 2 for C, plus flags 0x44..0x46.
- Port: `combate/choque.rs:139` ("stopLen 6 / 2 ... sin portar"). The port has no per-hit hit-stop at all.
- Fix: a per-fighter `parada` counter that skips action updates. The same system is needed by the throw, by
  C-21 (flag 0x125) and by C-16.
- Difficulty: 2

### C-8 Skills (Blast 1): health changes, special ids and timers are not applied
- Status: PARTIAL
- Decomp: `src/battle/btl_act_h_b.c:1762` `BtlSkill_Apply` does all of the following:
  - health > 0 → `AddHealth`; health < 0 → `Damage(...,0x41B)`; id 0x17 → −3000.
  - ids 0x0C/0x32/0x33/0x37/0x41 → dodge/auto counters `skillStackA/B`, `skillTimer`, `skillCount3`.
  - attr 0x800 → `skillTimerC` / `kind2On` / `kind3On`; attr 0x400 → `skillTimerD`.
  - `valE` / `valF` with timers; `skillUses[slot]++`; `slotOn`.
- Port: `combate/batalla.rs:3999` `aplicar_habilidad` handles only ki, 0x18, attr 0x200, attr 0x800000, stat
  kinds and blast cost. `puede_habilidad` (`:3984`) skips the counters and the attr 0x10 lock.
- Game vs port: healing / self-damage skills do nothing to health in the port. The player's health lives in
  `cpu.jug.salud` and the rival's in `riv.salud`, so the skill needs a path to them. Auto-dodge skills (Wild Sense
  etc.) do nothing.
- Fix: route the health change to the owner's `Rival` health. Port the counters, then the consumers
  (`BtlHit_CheckDodge` +0x1060 / +0x1064, listed as missing in `FALTANTES_COMBATE.md`).
- Difficulty: 2-3

### C-9 Throw: thrower and thrown not synchronised; damage at grab instead of over the throw; no edge turn
- Status: PARTIAL
- Decomp:
  - `src/battle/btl_act_h_b.c:21` `BtlAct_Throw`: same-frame start; blend 0 if `react.unk10`;
    `BtlActThrow_SetupDamage(chr,0)` (`btl_act_f.c:3223`, damage spread over animation events); turn by 180°
    if within 200 units of the inner radius and the launch angle is below 90°; drain sound/fx between
    drainFrom..drainTo.
  - `:99` `BtlAct_Thrown`: `BtlActThrow_TurnByRootYaw`; release heading when flag 0x23 drops.
- Port:
  - `combate/batalla.rs:8831-8870` (thrower) only switches to 0x96 on the next step, after
    `cpu.rs:333 b.rival_agarrado` is seen.
  - `combate/rival.rs:1024-1033` applies all the damage at grab time (`dano_golpe`).
  - `combate/rival.rs:1517-` holds the thrown pose from the previous frame's nodes.
- Effect: the CPU's grab often looks like "nothing happens / player stuck in the CPU". Damage numbers appear
  early. The pair can be thrown out of the stage. This contributes to issue 2.
- Fix: start 0xB7 on the same step (decide in `Cpu::golpear_jugador` when the result is Agarrado). Port
  `SetupDamage` event damage, the edge turn and `TurnByRootYaw`.
- Difficulty: 3

### C-10 Technique cannot be cancelled into from the rush / attack chain; missing backstep pre-queue and once-per-battle lock
- Status: MISSING
- Decomp:
  - `src/battle/btl_act_j.c:561` `BtlAct_CheckTechniqueInput`. It checks `techDelay`, the inputs 0x6C/0x6D/0x6E
    and `CanUseTechnique` (`:519`: member+0x70, flag 5, flag 6 for slot 4, ki, `techLock[slot]` for flag 0x2000).
    When close (flag 0x13) and the technique has no flag 0x200 and is not kind 10, it queues 0x1B (backstep)
    first. For slot 4 it queues 0x105. It is called from `BtlDecide_Attack` mask 0x100000, i.e. during combos.
- Port:
  - `combate/batalla.rs:3932` `empezar_tecnica` starts only from free actions.
  - `:4362-4364` notes the input from mask 0x100000 is not ported.
  - There is no 0x1B pre-step and no `techLock`.
- Game vs port: in the game you can end a rush combo with a Blast 2. Close to the opponent the fighter first
  steps back. Self-destruct-type (0x2000) techniques can be used once.
- Fix: call the technique check inside `ataque_100000` / the combo decision, add the 0x1B queue, and add
  `techLock`.
- Difficulty: 3

### C-11 Max Power activation burst (flag 0x4A → contact 0x65) missing
- Status: MISSING
- Decomp:
  - `src/battle/btl_act_c.c:733-743`: in 0x36, unless param flags & 0x10, flag 0x4A from 25 % of the animation.
  - `src/battle/btl_char_hit.c:307` `BtlHit_CheckNear`: 0x4A raises contact 0x65 if the opponent's node 3 is
    within 5 × height (clamped 20..150).
  - `btl_char_hit.c:1050`: 0x65 runs the hit test with the 0x36 attack record.
- Port: `combate/batalla.rs:8308-8322` plays 0x36 with no hit. Flag 0x65 is listed as missing in
  `FALTANTES_COMBATE.md`.
- Game vs port: activating Max Power next to the opponent knocks them away in the game. Unverified: whether every
  character's 0x36 has an attack record.
- Fix: implement `BtlHit_CheckNear` (0x4A / 0x4B) and contact-driven hits.
- Difficulty: 3

### C-12 Clash C stage paths approximated
- Status: PARTIAL
- Decomp: `BtlStage_GetPath`, `BtlStage_GetPathCount` and `btl_char_ctl_d.c:228` `BtlChar_PlaceOnPath`.
- Port: `combate/choque.rs:373-408` uses straight lines through random points within 15 m of the pair.
- Also: grepping the decomp, flag 0x48 is only raised by action 6 (`src/battle/btl_char_action.c:1496`,
  `BtlAct_Action05` handler, a scripted dash). So clash C may really be story-only in the original too.
  The port's claim that it is unreachable in VS matches this. Verify before spending effort.
- Fix: export the stage path tables with the stage team.
- Difficulty: 3

### C-13 Blast 2 / Ultimate handler variety collapsed into generic phases
- Status: PARTIAL
- Decomp: `src/battle/btl_act_f.c:13-27` and `:1595-1620` list the dedicated handlers:
  - beam 0x106
  - warp-beam 0x109 (`BtlAct_SuperWarpBeamHandler:741`)
  - two-stage 0x10C (`:928`)
  - chargeable 0x10F
  - repeat 0x112 (`:1229`, each shot paid with health)
  - quick 0x115 / 0x118 (`:1504`)
  - rush dash / strike / fly 0x124 / follow 0x127 / finish 0x12A (`:2459`, `:2618`, `:2751`)
  - caught 0x133 (`:2823`) and launched-up 0x136 (`:3152`)
  - helpers `BtlSuper_Recoil` (`:324`), `BtlSuper_RequestHitStop` (`:189`), `BtlSuper_FitAnimToEvent` (`:286`)
- Port: `combate/batalla.rs:3932` (phases Pose / Inicio / ... / Secuencia). None of `SuperWarpBeam`,
  `SuperLongBeam`, `SuperRepeat`, `SuperQuickLongBeam`, `SuperRushFly` / `Follow` / `Finish` / `Caught`,
  `SuperLaunchedUp`, `FitAnimToEvent`, `Recoil` or `RequestHitStop` is referenced. Type 8 (0x124) is "simplified"
  (`:9863`).
- Game vs port: warp beams don't teleport in front of the opponent. Repeat techniques don't cost health.
  Two-stage beams lack the second stage. Victims of non-sequence catches / launch-ups use generic reactions.
- Fix: port each handler (they are self-contained in `btl_act_f.c`).
- Difficulty: 4

### C-14 Technique hits all land at once; techniques fly as a port projectile; no button-prompt (0x9C)
- Status: PARTIAL
- Decomp:
  - Hits are spread by beam / shot events (`EftShot`, `BtlColl_HitByRush`).
  - `BtlAct_SuperBeamHandler` (`btl_act_f.c:581`) runs input 0x6F during the beam (prompt rows) → flag 0x9C
    (+10 % damage).
  - The AI answers the prompt (`BtlAiPick_PromptButton`, `btl_ai_seq.c:731`).
- Port: `combate/batalla.rs:4030-4045` (doc of `dano_tecnica`). `FALTANTES_COMBATE.md` "Golpes de las técnicas
  en el tiempo". `promptRows` are not exported, and the AI's `GetPromptButtons` = 0.
- Fix: export `promptRows`, drive hits from effect events (with the effects owner), and feed the prompt to the AI.
- Difficulty: 4

### C-15 Intro (entrance) sequence: stage intro, entrance poses, talk
- Status: MISSING
- Decomp: `src/battle/btl_seq.c`.
  - State 0 `BtlSeqStageIntro_*` (`:1131-1200`): 3 stage camera cuts.
  - State 1 `BtlSeqIntroTalk_*` (`:818-972`):
    - The speaker order comes from `talkTbl` (`:818` Setup: special pair line +6 or random 0/1).
    - Each speaker in turn: flag 0xEF → action 1 (`src/battle/btl_char_action.c:779`, `:1214` `BtlAct_Action01`:
      anim 0x180 → 0x181 loop; aura fx bit 7 + charge-loop sound between events 0x200..0x400; fx bit 7 + 0x41 and
      Max Power sound at event 0x400).
    - The line ends at voice end or 10 s (Ramp 10.0), but only once `BtlCtrl_IsPoseReached`
      (`src/battle/btl_capi_b.c:1220`: anim 0x181/0x183, or 0x184 + flag 0x31).
    - Cross-fade 1 s between speakers.
    - Exit: flag 0xF0 → action 0xB for both. The poll callback (START) skips.
    - Mode 1 (story) waits for a script skip instead.
  - `BATTLE_FLAG_DEMO` blocks input through states 0..2.
- Port: none. `main.rs:1265-1300` jumps straight to state 2 (Ready).
- Fix: add a `Secuencia` state machine in `main.rs` with states 0..6.
  - Gameplay part: a forced `Accion::Entrada` running anim 0x180 → 0x181 in place with gravity
    (`BtlMove_Step(6,6,7,0,0.926)`) and the fx-bit requests; `pose_alcanzada()`; flag 0xF0 → Neutral.
  - Camera cuts / voices / cross-fade belong to the other teams.
  - The port needs anims 0x180/0x181 per character (check they are exported).
- Difficulty: 3

### C-16 Battle end: K.O., time-up, finish wait, win / lose poses, result
- Status: MISSING
- Decomp: `src/battle/btl_seq.c`.
  - `BtlSeq_CheckBattleEnd` (`:1246`):
    - It returns early while paused, loading, or while any fighter has flag 0x128 (transform, clash, rush
      sequences, win poses).
    - It ticks the clock (`BtlClock_Tick` 34/32/34 ms, `:740`; `BtlSeq_TickClocks` `:778`).
    - Time-up → `JudgeByHealth` (`:1211`; equal health: event flag, draw only in mode 0 on time-up, else
      `rand()&1`).
    - Flag 7 (surrender / forced) and team dead (`BtlCtrl_IsTeamDead`) end the battle.
  - `BtlSeqFinish_*` (`:1503`): holds the fighters 3.5 s and shows the K.O. / Perfect / Time / other notice.
  - `BtlSeqWinTalk_*` (`:976-1129`):
    - If the player won: winner flag 0xF1 → action 2 (`src/battle/btl_char_action.c:1258` `BtlAct_Action02`:
      0x182 → 0x183 loop).
    - Otherwise: loser flag 0xF2 → action 3 (`:1301` `BtlAct_Action03`: 0x184 once).
    - Both actions hold flags 0x42..0x46, 0x125, 0xBB, 0x3F, 0x12A, 0xF3, 0x24 and fx 0x3B (+0x14 for the loser).
      Action 2 also resets the color mode when obj flags & 0x40000.
    - Wait for the voice or 10 s, then hold 1.5 s → state 6.
    - **Only one fighter poses**: the winner when the human won, else the losing human.
    - The line comes from `talkTbl[+2]` + 0x1E, or random 3..4; on a loss, line 0x2A.
  - `BtlSeqEnd_*` (`:1450`): result menu (mode 0) or a 1.2 s fade, then exit / rematch.
  - Rounds / KO member switch: action 0xEB (`btl_act_c.c:456`), `BtlActB_TickMemberChange`
    (`btl_act_a.c:2589`) → 0xF6..0xF8, round reset 0xF9 (`btl_act_h_b.c:1699`).
- Port:
  - `combate/rival.rs:316` `KO_SEGUNDOS_TEST = 5` and `:1909-1919`: the KO'd fighter revives with full health,
    ki 40000 and 1 bar.
  - `main.rs:3662-3690` only shows the KO notice.
  - `main.rs:3717` debug "K.O." text.
  - No clock, no time limit, no judge, no win/lose poses, no result.
- Fix:
  - Clock + `CheckBattleEnd` with the 0x128 gate.
  - The port must expose a "flag 0x128" per fighter: transformation, clash actions, rush sequences, actions 2/3.
  - Finish wait 3.5 s, with the fighters held by `BATTLE_FLAG_DEMO`.
  - Forced actions 2/3 with the held flags. 0x125 means the other fighter is frozen; it needs hit-stop (C-7).
  - Then a result/rematch menu.
  - Remove the 5 s revive.
- Difficulty: 3

### C-17 Stat curves (gBtlStatCurve) and Z-item abilities not applied
- Status: MISSING
- Decomp: `src/battle/btl_char_status.c:203-395`.
  - `BtlStat_GetMod`: table modifiers + 3 per lost health bar with abilities 0x58/0x71/0x72/0x73, stage bonuses
    0x59/0x5A/0x5B, clamped −20..20.
  - `GetLevel0..6` add `BattleMember.bonus[]` (Z-items), clamped −20..80.
  - `EvalCurve` uses 13 rows. Callers:
    - `btl_tech_a.c:983/999` melee damage, `:1045` guard ki cost, `:1137` speed, `:1672-1774` ki charge /
      regen / recover / blast gain / Max Power time.
    - `btl_tech_b.c:491-561` ki blast damage, `:900` speed, `:1143/1162` Blast 2 / Ultimate damage.
  - `BtlMember_HasAbility` gates dozens of rules: clash counts 0x12..0x14 / 0x68..0x6A, ki charge 0x2F..0x31 /
    0x75, vanish costs 0x23/0x24, regen 0x3C, blast gain 0x1A/0x32/0x33, and more.
- Port: `combate/estadisticas.rs:1-18`: modifiers are tracked for the HUD only ("la curva gBtlStatCurve: el port
  aún no la aplica"). Every scale is taken as 1 and every bonus as 0 (`combate/batalla.rs:4037`,
  `combate/rival.rs:882`, `:1249`). There are no Z-items.
- Caution: at level 0 the curve gives `gBtlStatCurve[row][BASE]`, not necessarily 1.0 / 0. The table sits at
  0x2EE7C0 in SLUS .rodata (`config/symbols/btl_char_status.txt:70`, size 0x9C). No ELF was available here to
  check the BASE values. If any BASE ≠ 1 / 0, then **every** port damage / speed / ki rate is currently off even
  without items.
- Fix: extract the 13 × 3 floats from the SLUS. Implement `GetMod` / `GetLevelN` / `EvalCurve`. Apply them at the
  listed call sites. Add a `HasAbility` stub driven by an (empty) Z-item list.
- Difficulty: 3 (curves) / 4 (the full ability set)

### C-18 Transformation variants 0xEE / 0xEF / 0xF0 and the CanTransform conditions
- Status: PARTIAL
- Decomp: `src/battle/btl_act_h_b.c`:
  - `:817` `TransformC` (0xEE: no loop; holds the last frame of 0x177; gravity; flags 0xF4 / 0xD7 / 0x12F /
    0x12D / 0x132 / 0x133)
  - `:897` `TransformD` (0xEF: extra object; rises at 800 km/h; 61-frame minimum loop 0x17E)
  - `:1006` `TransformE` (0xF0: long presentation)
  - `BtlAct_QueueTransform` picks the action from param +0xA0.
  - `BtlAct_CanTransform` / `CheckTransformInput` (`src/battle/btl_act_j.c:194` / `:236`) also check
    form.allowed, ability 0x5E, flag 0xAF, member +0x70 and the moon for type 3.
  - On leaving: `BtlChar_AddStageTimer(2.0f)`, flags 0x37 / 0xF5 / 0x55.
- Port: `combate/batalla.rs:5736-5850` handles only 0xEC / 0xED ("all six exported characters use sequence
  0 / 1", `:6211`).
  - Player input: `FALTANTES_COMBATE.md` row "Transformación". ← / ↑ / → map to plantel forms 1/2/3 and ignore
    slot destination +0x98. ← from c5 goes to c4 free of charge. → with Gohan picks the last form without paying
    (`main.rs:2088-2102`).
  - The CPU filters its input (`combate/cpu.rs:540`).
- Fix: use the CPU's `entrada_transformacion` logic for the player too (it already implements
  `CheckTransformInput` + `CanTransform` with +0x98 / +0x9C / +0xAC). Port 0xEE..0xF0 when more characters are
  exported.
- Difficulty: 2 (input fix) / 3 (variants)

### C-19 AI: missing action marks and stubbed sensors
- Status: PARTIAL
- Decomp: `src/battle/btl_char_coll_b.c:1676` `BtlColl_AddActionBit`; `src/battle/btl_ai_cond.c:1453`
  `AiThCond_ActRateByFlags` tests mark bits (e.g. 0x800000000 = action 0x34, cond 0x4B; 0x2000000000 = 0x6B..0x6F;
  0x800 = 0x53..0x57).
- Port: `combate/batalla.rs:10463` `marcar`. The mapping is complete, but `marcar(0x55)` / `marcar(0x6D)` /
  `marcar(0x34)` / 0x24 / 0x42 / 0x25 / 0x26 / 0x28 / 0xD7 are never called (grep). Recoveries live in
  `rival.rs`, which has no marks at all.
- Other stubs, from `ia/sentido.rs`:
  - `:174` opponent attack attribute = 0
  - `:290` `IsInClashA` = 0
  - `:151` `CanFuse` = 0
  - the switch-member check = 0
- Other stubs, from `ia/ia.rs`:
  - `:437` dodge counters
  - `:782` the line-of-sight object id
- AI RNG: own fixed seed (`FALTANTES_COMBATE.md` AI table). The game uses the shared MT seeded from the clock.
- Fix: add the missing `marcar` calls at the corresponding decision groups, and mark recoveries in `rival.rs`.
  The rest follows other systems.
- Difficulty: 2-3

### C-20 AI never uses rush or grab techniques (the main "AI grab doesn't work" cause)
- Status: MISSING (deliberate port restriction)
- Decomp: `AiThink_TestSkill` picks any slot (`src/battle/btl_ai_cond.c`) and `BtlAiStep_FireSkill`
  (`src/battle/btl_ai_seq.c:1274`) fires it. No kind is excluded.
- Port: `combate/cpu.rs:876-912` `kit_de`: `usable: !d.es_rush() && !d.es_agarre()`. `ia/ia.rs:303-305` and
  `ia/reglas.rs:291` treat those slots as empty. The reason given: the port cannot put the *player* as victim
  into a CPU rush / grab sequence (`Rival` has `Victima` for the rival only).
- Game vs port: Goku / Vegeta-type rush Blast 2s and grab Ultimates never come from the CPU. The AI's skill-rate
  tables are also renormalised without them.
- Fix: generalise the victim side of `BtlAct_SuperRushSequenceHandler` (`btl_act_f.c:2126`, victim actions
  0x139..0x13B) so `cpu.jug` can follow the CPU's sequence, the same way `rival.rs::paso(.., Some(Victima))` does.
  Then set `usable = true`.
- Difficulty: 4

### C-21 Transformation load: synchronous stall instead of the in-loop asynchronous load
- Status: WRONG (this is the user's "takes a minute")
- Decomp: `src/battle/btl_act_h_b.c:651` `BtlAct_TransformA` (0xEC) and `:745` `TransformB` (0xED).
  - `BtlChange_RequestChara` is called on `actionFrame == 1` (0xEC) or on enter (0xED). It starts a background
    load.
  - The loop anim 0x178 / 0x190 plays (`AdvanceLoop`) until `BtlChange_IsLoadedFor`. Only then come
    `SubBlast(cost)`, `SetReady` → 0x179 / 0x191 and `SetDone` on its first frame.
  - Every frame, `BtlActChange_SetFlags` (`:516`) raises:
    - 0x125: hit-stop level 2, the opponent freezes
    - 0x128: no end check, the clock stops
    - 0x42..0x46: untouchable
    - 0x1A, 0x1B, 0x136, and `holdAction`
  - 0xEC also shows camera cut 5 while waiting with no cut active.
- Port:
  - `combate/batalla.rs:1929-1932` `tr_listo` is "always true".
  - `:5767-5826` the loop lasts exactly one cycle, then sends the event.
  - `main.rs:2088` the player's event → `app.recargar`; `main.rs:1694-1740` reloads synchronously:
    - `modelo::cargar`, `anim::cargar`, `cargar_params`, `llenar_lugar`
    - `calcular_plazos` (opens animations)
    - `cargar_carga`, `cargar_tecnicas`, `cargar_camtec`, `cuerpo::cargar`, `cargar_cara`
  - The rival's transform goes through `app.recargar_p2` (`main.rs:1745-1790`), plus `cpu.recargar_ia`.
  - The opponent is not frozen (`FALTANTES_COMBATE.md` AI table, "Sin congelar al jugador").
- Game vs port: the game hides the load behind the 0x178 loop and the frozen opponent. The port freezes the whole
  program for the full PSP memory-stick read of every file.
- Fix:
  - Issue the load at `tr_total == 1` (0xEC) or at entry (0xED) on a worker thread or with
    `sceIoReadAsync` into the inactive buffer set.
  - Set `tr_listo` when it completes. Keep looping 0x178 / 0x190.
  - Swap pointers at the loop → closing transition.
  - Freeze the opponent (flag 0x125, see C-7) and the clock (C-16).
  - Cache `calcular_plazos` results per character, or precompute them offline.
  - Optionally preload all forms at battle start if memory allows.
- Difficulty: 4

### C-22 Fusion, member switch, KO member switch, round reset
- Status: MISSING
- Decomp:
  - `src/battle/btl_act_h_b.c:1120` `BtlAct_Fusion` (0xF1 / 0xF2)
  - `:1246` `SwitchLeave` (0xF3), `:1480-1697` 0xF4..0xF8 (switch arrive, KO switch load / enter / fly-in)
  - `:1699` 0xF9 round reset
  - `src/battle/btl_act_a.c:2589` `BtlActB_TickMemberChange`
  - AI: bits 57 / 58 (`src/battle/btl_ai_act.c:876/901`), `BtlAiPick_FusionSlot` / `SwitchMember`
    (`btl_ai_seq.c:622/646`), `BtlAiStep_SwitchQueued` (`:1138`)
- Port: none (`ia/sentido.rs:151`, `ia/secuencia.rs:439`, `FALTANTES_COMBATE.md` P3).
- Fix: needs teams in `main.rs` first, then the actions on top of the async loader (C-21).
- Difficulty: 5

### C-23 AI: clash A, prompt buttons and the CPU struggle
- Status: MISSING (depends on C-24 and C-14)
- Decomp:
  - `btl_ai_act.c` sense bit for `IsInClashA`
  - `btl_ai_seq.c:731` `BtlAiPick_PromptButton`
  - step 14 / choice 12 for clashes
- Port: clash B is played by the AI (step 14, `Luchador::choques_b`). `IsInClashA`, `clashCountA` and
  `GetPromptButtons` = 0.
- Fix: comes for free once C-24 / C-14 exist, because the AI code is already ported.
- Difficulty: 2 once C-24 is done

### C-24 Clash A (beam struggle / rush-vs-rush) and action 0x104
- Status: MISSING
- Decomp:
  - Detection: technique effect vs technique effect, `EftDet_ClashPass` + `EftHit_Clash` (`eft_det_a.c:1135`),
    raises flag 0xAA on both → actions 0x12E + slot = 0x130..0x132.
  - `src/battle/btl_act_f.c:2975` `BtlAct_ClashStruggleHandler`:
    - clashPower = `BtlSuper_GetUnk1E/20` ± abilities, +1 per frame with input 51 (direction pressed) from
      frame 16
    - push back 1.0 km/h-ish (`PushAngle` 1.0 / 5.0)
    - flags 0x128 / 0x134 / 0x42..0x46
    - winner flag 0xC3 → 0xB, loser 0xC2 → 0x104, 0x72 → rush sequence `slot + 0x12B`
  - `src/battle/btl_char_flag_clash.c:236` `BtlClash_UpdateA`:
    - 0x6A frames: orbit cuts, then the lead accumulates per frame by comparing counts
    - 0x10-frame decision, then a ±4/frame lead run until |lead| ≥ 0x47
    - result: throw techniques → `BtlColl_StartThrow`; else
      `damage = winner GetDamage + loser GetDamage / 2` with flags 0x800000 / 0x1000000 / 0x2000000 by class
  - `btl_act_f.c:3076` `BtlAct_ClashLostHandler` (0x104):
    - anim 0x172, under 0x125
    - reloads the damaged model (variant 1) asynchronously when still variant 0
    - → 0xD9, +4 s stage timer
    - also used by the effect scene's "finishing technique" flag 0xAB (`btl_char_api.c:217`)
- Port: `combate/choque.rs:9-11` ("La secuencia A ... no se alcanza en el port"). Port techniques are projectiles
  tested only against the rival, never against each other. There is no 0x104 / 0x172.
- Fix:
  - Technique-vs-technique overlap in the port's projectile system (or the effects team's detector).
  - Struggle actions 0x130..0x132 in `Batalla`.
  - `BtlClash_UpdateA` in `choque.rs`.
  - Damage and throw result, then 0x104 with the async damaged-model swap (C-21).
  - Needs struggle effect / cam / voices (other teams).
- Difficulty: 5

---

## Verified correct (gameplay side)

- **`BtlSeqReady`** (`btl_seq.c:1395-1434`): 0.8 s with input blocked (`BATTLE_FLAG_DEMO`), "Ready", then 2 s to
  "Fight". The held flag 3 (`pelea`) is set at Fight. Port: `main.rs:1586-1596`, `:3666-3673`.
- **Clash B** (`btl_char_flag_clash.c:387` `UpdateB`, `btl_act_e.c:1338` `ClashBlowsHandler`)
  vs `combate/choque.rs:235-288` and `combate/batalla.rs:8920-8965`:
  - start when both are in 0xFA
  - 0x4C-frame mash phase
  - the higher count wins; a tie goes by `FrameMod(2)`
  - the input-51 count happens every input, else automatically every 4 frames, +1 every 15 when coming from a
    technique
  - the winner gets 0x175 with +1 count and the ki bonus (KiCost/2, or 100000 for an Ultimate) and +30000 Max
    Power in powered mode
  - the loser gets 0x176 with damage = opponent count × 60 at 50 %, then 0xD5
  - early exit raises 0xBF on whoever remains
- **Clash C sequence** (`UpdateC`, `ClashExchangeHandler`), apart from C-1 / C-6 / C-12:
  - ≥ 7 exchanges with unequal counts
  - hold 2 / 1 (70 %), pick = rand & 3
  - the point goes to chr0 if `e58 >= 0`, else to chr1
  - the prevPick-held exception
  - wait / duration per level (18 / 0.5, 15 / 0.4, 12 / 0.3; `combate/batalla.rs:3819`)
  - 2000 km/h after 10 %, 0xC4 after 70 %
  - × 600 damage
  - animations 0x4C / 0x3B / 0x4F / 0x40 in turn
  - 0xC5 / 0xC6 / 0xC7 / 0xC8 handling
- **`BtlHit_CheckClash`** pairing rules (0x47 / 0x48 same / mixed + blocked by opponent) and the 0x47 sources:
  homing dash, circle dash, vanish dash, dash smash, rush-technique dash (`combate/batalla.rs:3758`).
- **Transformation animation chain**: 0x177 → 0x178 → 0x179 and 0x18F → 0x190 → 0x191. Blast cost paid at
  loop → closing. Cuts 4 / 5 / 6 and the shake (5, 0.4). The untouchable fighter. `SetHeading` at entry.
  (`combate/batalla.rs:5736-5850`)
- **AI transformation**: bit 56 → action 0x58 → R3 + direction, filtered by `CheckTransformInput` /
  `CanTransform` (`combate/cpu.rs:540-585`). The AI is reset after the form change, as with
  `BtlAiMgr_ResetSide` (`cpu.rs:217`).
- **AI virtual pad**: `BtlAiPad_Set` (hold, alternating press, once, specials 1..3, L3R3 0x8000, stick
  averaging; `ia/secuencia.rs:62-123`) and the `BtlAiAtk_SetInput` kinds 0..8 (`ia/secuencia.rs:1300-1350`).
  The injected input skips the double-tap synthesis, as in the game.
- **Action-mark bit mapping** in `marcar` matches `BtlColl_AddActionBit` bit for bit (C-19 covers the missing
  call sites).
- **Throw break** (`BtlHit_CheckThrowBreak` → `Esquiva::AgarreRoto` / `AgarreFallido`) and the throw camera cut
  7 / 8 rule (unless record 0x55 has flag 0x8000).
- **Max Power fill and activation**: `GetStepA` 30000 / (+0x50 × 30) only with full ki and a stock; 0x36; the
  stock is spent; held flag 6; shake (4, 0.3); `ClearPenalty` at full ki.
- **Technique damage formula** (`BtlSuper_GetDamage` rounding, +1/5 in Max Power outside the Ultimate, 0x9C
  +1/10, 0x8000 × 0x98 +3/10, charge scale), with the C-17 caveat about curve scale = 1.
- **Skill stat modifiers**: kinds 0..4, penalty, attr 0x200, skill 0x18 drain (`combate/estadisticas.rs`).
  These are tracked correctly, but see C-8 and C-17.
