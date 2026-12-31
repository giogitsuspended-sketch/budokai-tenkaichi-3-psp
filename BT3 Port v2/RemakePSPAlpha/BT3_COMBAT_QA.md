# BT3 combat QA: PS2 original against the PSP port

Same scripted inputs in both games (`Scripts/laboratorio_ps2`), compared update by update (30 per second).

- **Setup:** Goku (Early) against Kid Gohan, stage 0 (Wasteland). t15 and t17: Vegeta Super Saiyan against Frieza 1st Form. t30:
  Kid Gohan attacks. t31, t34, t41: Super Vegeta and Frieza 2nd Form. t32, t37 to t41: Recoome and Janemba, a giant. t33, t35, t36: mixed.
  t43: Vegeta transforming. t44: Trunks (Sword). t45: Great Ape Vegeta. t46: Android #18. PS2: PCSX2, SLUS-21678. Port: PPSSPP headless.
- **Port version:** RemakePSPAlpha_58, 24-12-2026. Every set, t2 to t21 and t30 to t46, was run on this version's code (commit 7753242, in a lab
  build that also records the audio; the EBOOT to play is md5 7cc7d4dc).
- **30 FPS:** t2, t4, t12, t14, t21, t42 and t45 were also run with this version held at 30 FPS. Same grades as at 60 FPS.
- **Left out:** t7/06 and t7/08 (recorded without a flag the real pad sets; t14/07 and t14/08 replace them).
- **PASS** means every action, hit and health value is the same and nothing starts more than 2 updates apart.
- **Position** is not graded: over long steered flights the two drift apart (t9/07: 531 game units after 9 seconds).
- **Sound:** every sound the PS2 asks for was compared in t2 to t21 and t39 to t46: 2,641 of 2,717 (97%) match in time, sound and
  fighter. Most of the rest belong to ki blasts that spread at random.
- **Limits:** each test ran once per game, not three times. Camera and look were not compared. Nothing here ran on a real PSP.
- **Random numbers:** the real game spreads ki blasts and volley shots at random. Those tests can never match every time. PASS* means the
  port gives the PS2's exact result with another random draw (`SEMILLA=n`, the number is in the note), and a different one with the
  normal draw. The table of scripted tests at the end shows the normal draw.

## DBZ BT3 64 (25-12-2026): what was run on this version

The first row ran after the camera, clash, dust and data-folder changes, before the shading, debug bar and settings changes. PPSSPP, 32 MB, about 60 FPS.

| Set | Result |
|---|---|
| t2, t4, t5, t9, t11 to t16 (80 tests) | 73 PASS, 4 PARTIAL, 2 FAIL, 1 empty slot. The 6 that differ are the same as in the _58: ki blasts and shots that spread at random (t2/09, t5/04, t11/02, t11/05, t12/02), and one animation 4 updates late (t9/06) |
| t17, t42, t48, t49, t63d, t63e, t63g (last code but for the Frame Rate option) | 50 PASS, 3 FAIL. The 3 are the Ring Out tests t49/06 to 08, already on the known list |
| Beam and melee clash cameras (t64c/02, 03) | Same cuts and framing as the PS2 captures. Average distance 0.3 to 2 units, the size of the random shake |
| Combo ending in a side vanish | Camera matches the PS2 captures frame by frame |
| Holding up while recovering | Seen: the fighter dashes back at the opponent |
| Pilaf Machine shading | Seen, with 32 MB. Falls back to no shading on the three largest stages |
| Menu, Duel, fight, all from the data folders | Seen, and the return to the menu with a finished-fight file (made by hand from a real one) |
| Frame Rate: 30 FPS | Seen: a fight holds 30. The comparison sets were not run at 30 on this version |
| Auto Save | Seen: saves after the fight; "New Game" without saving leaves the old save untouched |

Not tested: a real PSP, 64 MB Mode on a console, typing a username.

## DBZ BT3 62 (24-12-2026): what was run on this version

This version joins the _58 fight with the _60 effects and stages, and fixes movement. **Only the sets below were run again.** The totals further down
are still those of the _58.

| Set | What | Result |
|---|---|---|
| t2, t4, t9 | attacks, evasion, dashes | 22 PASS, 2 PARTIAL (t2/09 one random ki blast, t9/06 one walk animation 4 updates off) |
| t11, t13, t17 | ki blasts, finishers, Vegeta against Frieza | 21 PASS, 2 PARTIAL (t11/02 and t11/05, random ki blasts) |
| t42 | absorbing ki blasts and beams (Android #19) | 6 PASS |
| t45 | Great Ape Vegeta | 6 PASS, 2 PARTIAL, both already in the _58: t45/06, and t45/09, where the PS2 counts a floor slam worth 100 health and the port keeps rolling |
| t46 | Android #18 | same grades as in the _58: 3 PASS, 3 PARTIAL, 1 FAIL (t46/07, Blast 2 shots that spread at random). In t46/02 two of the five ki blasts still do not land when they do on the PS2 |
| t47 | throws and rushes that drain (new) | 4 PASS, exact health |
| t48 | water (new) | 7 PASS, 104 of 104 sounds; same position as the PS2 within 0.03 units after 190 updates |
| t49 | World Tournament ring (new) | 5 PASS (walk, dash and jump off the ring, charged hit, grab). t49/06 to 08, Ring Out, are not a match: the fighter breaks the arena gate and the port resolves it differently (`Docs/port/PARA_COLISIONES.md`); the test does not reach the end of the round |
| t54 | Hercule, who cannot fly (new) | 7 PASS, 1 PARTIAL, 60 of 60 sounds |
| t55 | technique finisher in Max Power (new) | 2 PASS, 1 PARTIAL (t55/03, one extra reaction), 1 FAIL (t55/04, one random ki blast) |
| t59, first 24 of 72 | Chiaotzu, Saibamen, Kid Buu, Nappa (new) | health exact in 24 of 24. 19 PASS; 5 with a difference: which way a thrown fighter hits a rock (t59_2/02), Nappa's spread shots (t59_3/07, 08), one skipped animation (t59_1/05, t59_3/09) |
| t59, 24 more (sets 4, 6 and 8) | Dodoria, Majin Buu, Broly, Great Ape Nappa, Android #17, Perfect Cell (new) | 21 PASS, 2 PARTIAL (t59_6/04 misses one hit of 350; t59_6/09 two animations), 1 FAIL (t59_4/06: Dodoria's Blast 2 upwards ends far from where it does on the PS2; same damage) |

t47 and t54 were run on a build a few changes older than the packaged one. Nothing here was run at 30 FPS or on a real PSP.

Recorded and not compared yet: t56 (breakable objects), t58 (time limit), the other 24 of t59, and the random numbers of 11 older tests.

## Totals

| | Mechanics (112) | Scripted tests (283) |
|---|---|---|
| PASS | 92 (82%) | 259 |
| PASS*: same result with another random draw | 4 (4%) | |
| PARTIAL: works, with a measured difference | 7 (6%) | 20 |
| FAIL | 0 (0%) | 4 |
| NOT TESTED against the PS2 | 9 (8%) | |

## A. Basic melee

| Mechanic | Status | Test | Difference or note |
|---|---|---|---|
| Rush combo | PASS | t2/07 |  |
| Charged smash, neutral / up / down (3 mechanics) | PASS | t2/02 t2/03 t2/04 |  |
| Charged smash, left | PASS | t2/05 |  |
| Charged smash, right | PASS | t2/06 |  |
| 5th hit step-in | PASS | t4/06 |  |
| Rush finisher, triangle | PASS | t4/08 |  |
| Rush finisher, up + triangle | PASS | t4/09 |  |
| Rush finishers after 1, 2, 4 and 5 hits | PASS | t13/03-06 |  |
| Combo into charged smash | PASS | t4/07 |  |
| Full Power smash | PASS | t12/08 |  |
| Grab, normal throw | PASS | t2/08 t7/09 | also when the CPU throws the player |
| Broken grab | PASS | t13/02 |  |
| Giant throw that misses | PASS | t20/05-06 | on the PS2 it missed in every recording so far, against four body sizes (recorded by Claude Code) |
| Slam throw | PASS | t20/08 | tested by forcing the slam flag on Goku; five characters have it |

## B. Dashing, movement, lock-on

| Mechanic | Status | Test | Difference or note |
|---|---|---|---|
| Dash: forward, back, short, rising, into the opponent | PASS | t9/02-05 t9/09 |  |
| Dash sideways, then forward | PASS | t5/09 |  |
| Side-walk animation while the camera turns | PARTIAL | t9/06 t30/07 t32/07 t34/07 t37/05 t39/08 | same movement; one walk animation starts 4 to 16 updates off, or is skipped for one update |
| Homing dash after a launch | PASS | t6/09 t10/09 |  |
| Dragon dash | PASS | t3/09 t9/07 t9/08 |  |
| Circle dash | PASS | t3/07 t5/08 |  |
| Walk far / walk close | PASS | t8/02-04 |  |
| Jump, short hop, landing | PASS | t8/05 |  |
| Ascend / descend, fast versions | PASS | t8/06-08 |  |
| Falling off an edge | PASS | t8/08 |  |
| Steps: back, left, right, in | PASS | t8/09 |  |
| Orbit around the opponent | PASS | t8/09 |  |
| Lock-on: lose, search, relock | PASS | t6/02-09 |  |
| Dash and dragon dash without lock-on | PASS | t16/02-04 |  |
| Lock-on double tap while being hit (action 0x42) | PASS | t14/05-06 |  |

## C. Vanishing

| Mechanic | Status | Test | Difference or note |
|---|---|---|---|
| Vanishing attack: triangle, up, left, right (4 mechanics) | PASS | t3/02-04 t10/02 |  |
| Vanish after a dash, up or combo smash (3 mechanics) | PASS | t5/06 t5/07 t4/07 |  |
| One vanish per chain, then ki blasts | PASS* | t3/05 | exact with SEMILLA=1 |
| No chase once the opponent bounced | PASS | t5/03 |  |
| Vanish chain in Max Power | PARTIAL | t5/04 | the vanishes match; the ki blasts between them spread at random. None of 40 random draws tried gives the same hits |
| Vanish step in a combo, then attack | PASS | t4/05 |  |
| Vanish behind the opponent (0x24) | PASS | t16/05-07 t17/07-08 | by Claude Code |
| Vanished dash 0x35 | PASS | t20/07 |  |

## D. Dash attacks

| Mechanic | Status | Test | Difference or note |
|---|---|---|---|
| Dash smash, short | PASS | t5/05 |  |
| Dash smash, held, against a slope | PASS | t3/06 |  |
| Circle dash strike | PASS | t3/07 t5/08 |  |
| Flying kick | PASS | t3/08 |  |
| Dragon dash into rush | PASS | t3/09 |  |
| Chase dash | PASS | t4/09 |  |
| Lightning attacks / pursuit chains | PASS | t18/02-08 | same hits, damage and timing. in t18/07 one landing animation is 3 updates off |

## E. Defence

| Mechanic | Status | Test | Difference or note |
|---|---|---|---|
| Sonic Sway | PASS | t4/02 t7/07 |  |
| Sonic Sway counter | PASS | t4/02 |  |
| Blocking | PASS | t11/07-09 |  |
| Guard crush | PASS | t21/08 | a charged smash in Max Power sends a blocking fighter flying |
| Timed dodge | PASS | t4/03 t10/06-08 t14/09 | only the dodge of the charged smash worked, in both games |
| Z counter | PASS | t4/04 t10/03-05 | with the combo guard (flag 0x40) |
| Ki blast deflect (0x3B) | PASS | t16/08-09 t21/05-06 | the deflected blast flies back and can hit the shooter |
| Power Guard | PASS | t19/08-09 | against a combo and a charged smash |
| Timed guards in a stagger | PASS | t19/05-07 t21/02-04 |  |
| Ki blasts bounced by Max Power armour | PASS | t20/03 t21/09 | t20/03 is exact with SEMILLA=1 |
| Ki blast and technique absorb (0x3D) | NOT TESTED |  | from the decompiled code; three characters have it |
| Recoveries | PASS | t14/07 t12/08 |  |
| Mash out of stun | PASS | t14/08 |  |

## F. Ki

| Mechanic | Status | Test | Difference or note |
|---|---|---|---|
| Ki blast, neutral | PASS* | t11/02 | exact with SEMILLA=1 |
| Ki blast against a wall-crashed opponent | PASS* | t2/09 | exact with SEMILLA=1 |
| Ki blast against a downed opponent | PARTIAL | t5/04 | random spread, as above |
| Charged and dash ki blasts | PASS | t11/03-04 |  |
| Jump ki blast | PASS* | t11/05 | exact with SEMILLA=7 |
| Ki charge, Max Power entry | PASS | t11/06 |  |
| Max Power burst | PASS | t14/02-03 | t14/04: also against a guard |
| Wall crash, floor bounce, slide, get up | PASS | t2/02 t5/02 |  |

## G. Specials and clashes

| Mechanic | Status | Test | Difference or note |
|---|---|---|---|
| Fully charged beam | PASS | t12/09 |  |
| Beam, rush super, Ultimate (3 mechanics) | PASS | t12/03 t12/04 t13/09 |  |
| Volley beam | PARTIAL | t12/02 | the first shot matches; the rest spread at random. None of the 12 random draws tried gives the same hits |
| Blast 1 that scares the opponent | PASS | t13/07 |  |
| Blast 1 that stuns | PASS | t15/05-06 | Frieza 1st Form on Vegeta. The stun on the player used to last forever; fixed |
| Blast 1 explosive wave | PASS | t15/02-04 | near, against a guard and from far |
| Beam clash, won and lost (2 mechanics) | PASS | t12/05-06 |  |
| Dash clash | PASS | t12/07 |  |
| Beam, rush super, Ultimate, clashes with a giant and Recoome | PASS | t39/02-09 t40/02-09 |  |
| Technique next to the opponent (steps back first) | PASS | t39/04 |  |
| Ring of shots (Frieza 2nd Form, Janemba) | PASS | t41/02-03 | the other seven ring techniques use the same code |
| Several discs, thrown object, catching rush (3 mechanics) | PASS | t41/05-07 t41/09 | in t41/05, one search animation at the very end differs |
| Sweeping beam | PARTIAL | t41/08 | same hits and damage; the beam ends 9 updates early, probably because of a rock the port does not have |
| Absorbing a technique | PASS | t42/02-07 |  |
| Technique finisher after the vanish chain, Max Power | PASS | t55/02 t55/03 t55/05 | t55/04 differs in one random ki blast. Hercule, Videl and Great Saiyaman 2 do not get this finisher on the PS2 either (t57) |
| Throws and techniques that drain health and ki | PASS | t47/02-05 | exact health |

## H. Characters

| Mechanic | Status | Test | Difference or note |
|---|---|---|---|
| Vegeta (Super Saiyan) against Frieza 1st Form | PASS | t15/07-09 t17/02-09 | combo, finisher, dashes, ki blast, guard, vanish, ascend and descend |
| Small attacker (Kid Gohan) | PASS | t30/02-09 | t30/07: see side walk above |
| Large characters (Frieza 2nd Form, Super Vegeta) | PASS | t31/02-09 t34/02-09 t41/02 |  |
| Giant (Janemba) and Recoome | PASS | t32/02-09 t33/07-09 t37 t38 t40 |  |
| Giants cannot be grabbed or caught | PASS | t33/07-09 t38/02-06 |  |
| Guard break by size and by a Max Power smash | PASS | t33/02-06 t36/04-05 |  |
| Guard heights, Power Guard with other characters | PASS | t35 t36 |  |
| Stage limit: bounce off the edge of the map | PASS | t31/02 t31/05 t35/08 |  |
| Player on the receiving end | PASS | 18 tests of t2, t3, t5 and t18 |  |
| Fighter with a weapon (Trunks, Sword) | PASS | t44/02-08 |  |
| Great Ape | PARTIAL | t45/02-09 | one walk animation differs for one update (t45/06) |
| Android | PARTIAL | t46/02-09 | only charges with full ki and a Blast stock, as on the PS2. In t46/08 one slide animation differs; t46/05 and t46/07 spread at random and no draw tried matches |
| Fighters who cannot fly (11) | PASS | t54/02-08 | Hercule; t54/09 is PARTIAL (a landing animation is skipped after a dash) |
| 12 more fighters: small, big, giant, androids, sword | see the note | t59 | recorded by Claude Code; results in the section "DBZ BT3 62" |
| The rest of the characters | NOT TESTED |  | they use the same code with their own data |

## I. Stages

| Mechanic | Status | Test | Difference or note |
|---|---|---|---|
| Water (7 stages): sinking, swimming, ki charge, floating | PASS | t48/02-08 | 7 of 7, and 104 of 104 sounds |
| World Tournament: ring edge and Ringout | NOT TESTED | t49 (to record) | new in this version, from the decompiled code |
| Breakable rocks and buildings | NOT TESTED |  | missing in the port |

## J. Presentation

| Mechanic | Status | Test | Difference or note |
|---|---|---|---|
| Transformations | PASS | t43/02-08 | the timing of the disc load is taken from the recording |
| Intros, win and lose poses | NOT TESTED |  | in the port, not compared |

## Known bugs and missing parts

**Wrong, measured:**
1. Near the opponent, one side-walk animation can start 4 to 16 updates off while the camera turns (t9/06, t30/07, t32/07, t34/07, t37/05,
   t39/08). Movement, hits and damage are the same.
2. After one steered chase on a slope, a landing animation is 3 updates off (t18/07).

3. Piccolo's ring of shots: one of its hits lands one update late (t41/04). Android #18's Blast 2 upwards adds a short slide (t46/08).

**Fixed in this version:** transformations, weapon hits, throws by armed and giant fighters, androids, absorbing techniques, and the end of a
fight, which froze on the last picture about half of the time. The full list is in `Docs/port/CAMBIOS.md`.

**Missing or simplified:** breakable rocks and buildings (not drawn, no collision), so fights next to them differ; water splashes; the
time limit; technique names, "First Attack!" and "BOOST!" on screen; the models of some techniques; the quick technique finisher of
characters 55, 56, 57 and 110; menu sounds. Fusions, team battles and items (Z-items) are not in the port.

**Missing effects:** see `Docs/port/EFECTOS_PENDIENTES.md`.

## Every scripted test

"Gap" is the largest timing difference in updates (1/30 s). Damage is the total of both fighters, PS2 / port.

| Test | What | Result | Gap | Damage | Animations that differ |
|---|---|---|---|---|---|
| t2/02 | cargado neutro + X | PASS | 0 | -1970 / -1970 |  |
| t2/03 | cargado arriba + X | PASS | 0 | -1420 / -1420 |  |
| t2/04 | cargado abajo | PASS | 0 | -1970 / -1970 |  |
| t2/05 | cargado izquierda | PASS | 0 | -1970 / -1970 |  |
| t2/06 | cargado derecha | PASS | 1 | -1420 / -1420 |  |
| t2/07 | rush x6 | PASS | 0 | -2090 / -2090 |  |
| t2/08 | agarre (X X) | PASS | 1 | -2090 / -2090 |  |
| t2/09 | cargado neutro + T | PARTIAL | 7 | -2100 / -1970 | opponent missing hp-130@96; opponent missing ba@97; opponent extra cb@100 |
| t3/02 | desvanecido neutro | PASS | 0 | -1970 / -1970 |  |
| t3/03 | desvanecido arriba | PASS | 0 | -1970 / -1970 |  |
| t3/04 | desvanecido izquierda | PASS | 0 | -1970 / -1970 |  |
| t3/05 | desvanecidos seguidos | FAIL | 0 | -1970 / -2230 | opponent missing e3@205; opponent missing 0@220; opponent extra hp-130@137 |
| t3/06 | golpe + X + golpe del dash | PASS | 0 | -3170 / -3170 |  |
| t3/07 | golpe + X + L2X + S | PASS | 0 | -3170 / -3170 |  |
| t3/08 | dash + patada | PASS | 0 | -360 / -360 |  |
| t3/09 | dash dragon + S | PASS | 0 | -330 / -330 |  |
| t4/02 | sonic sway | PASS | 1 | -1380 / -1380 |  |
| t4/03 | esquiva a tiempo | PASS | 0 | -1780 / -1780 |  |
| t4/04 | z counter | PASS | 0 | -1500 / -1500 |  |
| t4/05 | combo + desvanecerse + S | PASS | 0 | -1460 / -1460 |  |
| t4/06 | combo + X + S | PASS | 0 | -2730 / -2730 |  |
| t4/07 | combo + golpe cargado + T | PASS | 1 | -4160 / -4160 |  |
| t4/08 | combo + T | PASS | 0 | -1870 / -1870 |  |
| t4/09 | combo + arriba T + X | PASS | 1 | -1680 / -1680 |  |
| t5/02 | desvanecido | PASS | 0 | -3520 / -3520 |  |
| t5/03 | desvanecido + X + S | PASS | 0 | -3520 / -3520 |  |
| t5/04 | desvanecidos en Max Power | FAIL | 6 | -6410 / -6150 | opponent missing hp-130@123; opponent missing hp-130@135; opponent missing d6@201 |
| t5/05 | golpe + X + S corto | PASS | 0 | -2710 / -2710 |  |
| t5/06 | golpe + X + S + T | PASS | 0 | -4810 / -4810 |  |
| t5/07 | golpe arriba + T | PASS | 0 | -3520 / -3520 |  |
| t5/08 | golpe + X + L2X + S | PASS | 0 | -3520 / -3520 |  |
| t5/09 | dash izquierda y vuelta | PASS | 0 | 0 / 0 |  |
| t6/02 | L1 cerca + combo | PASS | 0 | -990 / -990 |  |
| t6/03 | L1 lejos + X | PASS | 0 | 0 / 0 |  |
| t6/04 | golpe + X + S + X + S | PASS | 0 | -2710 / -2710 |  |
| t6/05 | golpe arriba + X + S | PASS | 0 | -2070 / -2070 |  |
| t6/06 | remate arriba + X + S | PASS | 1 | -1680 / -1680 |  |
| t6/09 | golpe + L1 + X | PASS | 0 | -1420 / -1420 |  |
| t7/02 | dash + O | PASS | 0 | 0 / 0 |  |
| t7/03 | dash + O O | PASS | 0 | 0 / 0 |  |
| t7/04 | salto + O | PASS | 0 | 0 / 0 |  |
| t7/05 | rival detras + S | PASS | 0 | -400 / -400 |  |
| t7/07 | sonic sway del rival + arriba | PASS | 1 | -1050 / -1050 |  |
| t7/09 | agarre del rival | PASS | 1 | -910 / -910 |  |
| t8/02 | andar adelante de lejos | PASS | 0 | 0 / 0 |  |
| t8/03 | andar de lado cerca | PASS | 0 | 0 / 0 |  |
| t8/04 | andar atras cerca | PASS | 0 | 0 / 0 |  |
| t8/05 | salto | PASS | 0 | 0 / 0 |  |
| t8/06 | subir y bajar | PASS | 0 | 0 / 0 |  |
| t8/07 | subida rapida | PASS | 0 | 0 / 0 |  |
| t8/08 | bajada rapida | PASS | 0 | 0 / 0 |  |
| t8/09 | pasos | PASS | 0 | 0 / 0 |  |
| t9/02 | X solo de lejos | PASS | 0 | 0 / 0 |  |
| t9/03 | dash atras | PASS | 0 | 0 / 0 |  |
| t9/04 | dash corto y parar | PASS | 0 | 0 / 0 |  |
| t9/05 | dash subiendo | PASS | 0 | 0 / 0 |  |
| t9/06 | dash con giro | PARTIAL | 4 | 0 / 0 |  |
| t9/07 | dash dragon de lado | PASS | 0 | 0 / 0 |  |
| t9/08 | dash dragon sin golpe | PASS | 0 | 0 / 0 |  |
| t9/09 | dash hasta el rival | PASS | 0 | 0 / 0 |  |
| t10/02 | desvanecido derecha | PASS | 1 | -2970 / -2970 |  |
| t10/03 | z counter t=8 | PASS | 0 | -1500 / -1500 |  |
| t10/04 | z counter t=12 | PASS | 0 | -1780 / -1780 |  |
| t10/05 | z counter t=20 | PASS | 0 | -2340 / -2340 |  |
| t10/06 | esquiva t=12 | PASS | 0 | -1780 / -1780 |  |
| t10/07 | esquiva t=20 | PASS | 0 | -1780 / -1780 |  |
| t10/08 | esquiva pagada del golpe cargado | PASS | 0 | -1600 / -1600 |  |
| t10/09 | golpe arriba + X mantenido | PASS | 0 | -1420 / -1420 |  |
| t11/02 | ki blasts seguidos | PARTIAL | 1 | -1250 / -1000 | opponent missing hp-250@25 |
| t11/03 | ki blast cargado | PASS | 1 | -1430 / -1430 |  |
| t11/04 | ki blast en el dash | PASS | 0 | 0 / 0 |  |
| t11/05 | ki blast en el salto | PARTIAL | 5 | -1050 / -700 | opponent missing hp-350@30 |
| t11/06 | cargar ki | PASS | 0 | 0 / 0 |  |
| t11/07 | guardia contra el combo | PASS | 0 | 0 / 0 |  |
| t11/08 | guardia contra el golpe cargado | PASS | 0 | 0 / 0 |  |
| t11/09 | guardia baja contra el combo | PASS | 0 | 0 / 0 |  |
| t12/02 | rayo del rival con el jugador an | FAIL | 5 | -3500 / -4000 | player missing 0@78; player missing 2@79; player missing 3@86 |
| t12/03 | rayo cargable del jugador | PASS | 1 | 0 / 0 |  |
| t12/04 | rush del jugador | PASS | 0 | -8030 / -8030 |  |
| t12/05 | choque de rayos ganando | PASS | 0 | -11480 / -11480 |  |
| t12/06 | choque de rayos perdiendo | PASS | 0 | -10440 / -10440 |  |
| t12/07 | dash dragon contra dash dragon | PASS | 1 | -2710 / -2710 |  |
| t12/08 | smash a tope | PASS | 0 | -2490 / -2490 |  |
| t12/09 | rayo cargable a tope | PASS | 1 | -11220 / -11220 |  |
| t13/02 | agarre roto con X | PASS | 1 | -1540 / -1540 |  |
| t13/03 | remate del combo 1 + T | PASS | 0 | -910 / -910 |  |
| t13/04 | remate del combo 2 + T | PASS | 0 | -1470 / -1470 |  |
| t13/05 | remate del combo 4 + T | PASS | 0 | -2030 / -2030 |  |
| t13/06 | remate del combo 5 + T | PASS | 0 | -2090 / -2090 |  |
| t13/07 | habilidad 1 | PASS | 0 | 0 / 0 |  |
| t13/09 | ultimate | PASS | 1 | -14040 / -14040 |  |
| t14/02 | estallido de Max Power cerca | PASS | 0 | 0 / 0 |  |
| t14/03 | estallido de Max Power a 45 | PASS | 0 | 0 / 0 |  |
| t14/04 | estallido contra la guardia | PASS | 0 | 0 / 0 |  |
| t14/05 | onda 0x42 en un combo | PASS | 0 | -5560 / -5560 |  |
| t14/06 | onda 0x42 en un vuelo | PASS | 0 | -6100 / -6100 |  |
| t14/07 | remate arriba del rival + abajo | PASS | 0 | -1370 / -1370 |  |
| t14/08 | golpe cargado del rival + machac | PASS | 0 | -3190 / -3190 |  |
| t14/09 | esquiva justa | PASS | 0 | -840 / -840 |  |
| t15/02 | onda explosiva cerca | PASS | 1 | -750 / -750 |  |
| t15/03 | onda explosiva contra la guardia | PASS | 0 | -540 / -540 |  |
| t15/04 | onda explosiva a 25 | PASS | 1 | -500 / -500 |  |
| t15/05 | rayo de Frieza al jugador | PASS | 0 | -510 / -510 |  |
| t15/06 | rayo de Frieza contra la guardia | PASS | 0 | -510 / -510 |  |
| t15/07 | combo de 5 | PASS | 0 | -1720 / -1720 |  |
| t15/08 | dash adelante | PASS | 0 | 0 / 0 |  |
| t15/09 | golpe cargado | PASS | 0 | -1680 / -1680 |  |
| t16/02 | dash sin fijar | PASS | 0 | 0 / 0 |  |
| t16/03 | dash sin fijar con giro | PASS | 0 | 0 / 0 |  |
| t16/04 | dash dragon sin fijar | PASS | 0 | 0 / 0 |  |
| t16/05 | desvanecimiento y O del rival a | PASS | 1 | -660 / -660 |  |
| t16/06 | desvanecimiento y O del rival a | PASS | 1 | -660 / -660 |  |
| t16/07 | desvanecimiento y O del rival a | PASS | 1 | -660 / -660 |  |
| t16/08 | guardia y lado contra ki blasts | PASS | 0 | 0 / 0 |  |
| t16/09 | guardia y lado contra ki blast c | PASS | 0 | -260 / -260 |  |
| t17/02 | combo de 3 y remate abajo | PASS | 0 | -1340 / -1340 |  |
| t17/03 | ki blast | PASS | 0 | -410 / -410 |  |
| t17/04 | dash dragon | PASS | 0 | 0 / 0 |  |
| t17/05 | dash atras | PASS | 0 | 0 / 0 |  |
| t17/06 | guardia contra el combo | PASS | 0 | 0 / 0 |  |
| t17/07 | desvanecimiento y O del rival a | PASS | 1 | -540 / -540 |  |
| t17/08 | desvanecimiento y O del rival a | PASS | 1 | -540 / -540 |  |
| t17/09 | subir y bajar | PASS | 0 | 0 / 0 |  |
| t18/02 | cargado y L2X | PASS | 0 | -1420 / -1420 |  |
| t18/03 | cargado, L2X y S | PASS | 2 | -2710 / -2710 |  |
| t18/04 | cargado, L2X y S arriba | PASS | 0 | -2710 / -2710 |  |
| t18/05 | cargado, L2X y S abajo | PASS | 0 | -3260 / -3260 |  |
| t18/06 | cargado y X | PASS | 0 | -1420 / -1420 |  |
| t18/07 | cargado y L2X con direccion | PARTIAL | 3 | -2710 / -2710 |  |
| t18/08 | cadena: L2X y S dos veces | PASS | 1 | -2710 / -2710 |  |
| t18/09 | cargado y ki blast | PASS | 0 | -3520 / -3520 |  |
| t19/02 | ki blast y rush contra O | PASS | 0 | -220 / -220 |  |
| t19/03 | ki blast y rush contra O arriba | PASS | 0 | -220 / -220 |  |
| t19/04 | ki blast y rush contra O abajo | PASS | 0 | -220 / -220 |  |
| t19/05 | combo y cargado corto contra O | PASS | 0 | -560 / -560 |  |
| t19/06 | combo y cargado arriba contra O | PASS | 0 | -560 / -560 |  |
| t19/07 | ki blasts contra O y lado | PASS | 0 | -1100 / -1100 |  |
| t19/08 | power guard contra el combo | PASS | 0 | -1780 / -1780 |  |
| t19/09 | power guard contra el golpe carg | PASS | 0 | -1600 / -1600 |  |
| t20/02 | Max Power sin power guard contra | PASS | 0 | -1780 / -1780 |  |
| t20/03 | ki blasts que rebotan | PARTIAL | 0 | -500 / -250 | opponent missing hp-250@38; opponent missing 9e@39; opponent missing 0@51 |
| t20/04 | guardia rota | PASS | 0 | 0 / 0 |  |
| t20/05 | lanzamiento gigante | PASS | 0 | 0 / 0 |  |
| t20/06 | lanzamiento gigante y machacar | PASS | 0 | 0 / 0 |  |
| t20/07 | dash desvanecido 0x35 | PASS | 0 | 0 / 0 |  |
| t20/08 | lanzamiento en picado | PASS | 1 | -1540 / -1540 |  |
| t20/09 | dos combos a la vez | PASS | 0 | -2090 / -2090 |  |
| t21/02 | remate 4 + T contra O | PASS | 0 | -1660 / -1660 |  |
| t21/03 | remate 4 + T contra O abajo | PASS | 0 | -1660 / -1660 |  |
| t21/04 | remate 4 + T contra O arriba | PASS | 0 | -1230 / -1230 |  |
| t21/05 | desvio a tiempo del segundo ki b | PASS | 0 | -720 / -720 |  |
| t21/06 | desvio a tiempo del tercero | PASS | 0 | -690 / -690 |  |
| t21/07 | ki blast y toque de S | PASS | 0 | -500 / -500 |  |
| t21/08 | cargado en Max Power contra O | PASS | 0 | -2420 / -2420 |  |
| t21/09 | rebote de un ki blast cargado | PASS | 1 | -1430 / -1430 |  |
| t30/02 | cargado neutro + X (t2/02) | PASS | 0 | -1600 / -1600 |  |
| t30/03 | rush x6 (t2/07) | PASS | 0 | -1780 / -1780 |  |
| t30/04 | agarre X X (t2/08) | PASS | 1 | -910 / -910 |  |
| t30/05 | desvanecido neutro (t3/02) | PASS | 0 | -1600 / -1600 |  |
| t30/06 | dash dragon + S (t3/09) | PASS | 0 | -280 / -280 |  |
| t30/07 | andar de lado cerca (t8/03) | PARTIAL | 6 | 0 / 0 |  |
| t30/08 | pasos (t8/09) | PASS | 0 | 0 / 0 |  |
| t30/09 | dash hasta el rival (t9/09) | PASS | 0 | 0 / 0 |  |
| t31/02 | cargado neutro + X (t2/02) | PASS | 0 | -1440 / -1440 |  |
| t31/03 | rush x6 (t2/07) | PASS | 0 | -1920 / -1920 |  |
| t31/04 | agarre X X (t2/08) | PASS | 1 | -2010 / -2010 |  |
| t31/05 | desvanecido neutro (t3/02) | PASS | 1 | -3340 / -3340 |  |
| t31/06 | dash dragon + S (t3/09) | PASS | 0 | -300 / -300 |  |
| t31/07 | andar de lado cerca (t8/03) | PASS | 1 | 0 / 0 |  |
| t31/08 | pasos (t8/09) | PASS | 0 | 0 / 0 |  |
| t31/09 | dash hasta el rival (t9/09) | PASS | 0 | 0 / 0 |  |
| t32/02 | cargado neutro + X (t2/02) | PASS | 0 | -1920 / -1920 |  |
| t32/03 | rush x6 (t2/07) | PASS | 0 | -2140 / -2140 |  |
| t32/04 | agarre X X (t2/08) | PASS | 1 | -1890 / -1890 |  |
| t32/05 | desvanecido neutro (t3/02) | PASS | 0 | -1920 / -1920 |  |
| t32/06 | dash dragon + S (t3/09) | PASS | 0 | -340 / -340 |  |
| t32/07 | andar de lado cerca (t8/03) | PARTIAL | 0 | 0 / 0 | opponent missing 9@51 |
| t32/08 | pasos (t8/09) | PASS | 0 | 0 / 0 |  |
| t32/09 | dash hasta el rival (t9/09) | PASS | 0 | 0 / 0 |  |
| t33/02 | Gohan nino MP cargado nivel 2 co | PASS | 0 | -2420 / -2420 |  |
| t33/03 | Gohan nino MP cargado mas largo | PASS | 0 | -2420 / -2420 |  |
| t33/04 | Goku MP cargado nivel 2 contra l | PASS | 0 | -2490 / -2490 |  |
| t33/05 | Super Vegeta MP cargado contra l | PASS | 0 | -2800 / -2800 |  |
| t33/06 | Frieza 2.a MP cargado contra la | PASS | 0 | -2520 / -2520 |  |
| t33/07 | agarre fuerte de Recoome a Janem | PASS | 0 | 0 / 0 |  |
| t33/08 | agarre fuerte a Janemba y machac | PASS | 1 | -2940 / -2940 |  |
| t33/09 | agarre normal X X a Janemba (gig | PASS | 1 | 0 / 0 |  |
| t34/02 | cargado neutro + X (t2/02) | PASS | 0 | -1810 / -1810 |  |
| t34/03 | rush x6 (t2/07) | PASS | 0 | -1780 / -1780 |  |
| t34/04 | agarre X X (t2/08) | PASS | 1 | -1100 / -1100 |  |
| t34/05 | desvanecido neutro (t3/02) | PASS | 0 | -2850 / -2850 |  |
| t34/06 | dash dragon + S (t3/09) | PASS | 0 | -280 / -280 |  |
| t34/07 | andar de lado cerca (t8/03) | PARTIAL | 6 | 0 / 0 |  |
| t34/08 | pasos (t8/09) | PASS | 0 | 0 / 0 |  |
| t34/09 | dash hasta el rival (t9/09) | PASS | 0 | 0 / 0 |  |
| t35/02 | combo del rival, O desde el 2.o | PASS | 0 | -1780 / -1780 |  |
| t35/03 | combo del rival, O+arriba desde | PASS | 0 | -1780 / -1780 |  |
| t35/04 | combo del rival, O+abajo desde e | PASS | 0 | -1780 / -1780 |  |
| t35/05 | golpe y ki blast a 18, O y lados | PASS | 0 | -720 / -720 |  |
| t35/06 | golpe y ki blast a 24, O y lados | PASS | 0 | -320 / -320 |  |
| t35/07 | Power Guard: Super Vegeta MP y c | PASS | 0 | -1920 / -1920 |  |
| t35/08 | Power Guard: Super Vegeta MP y c | PASS | 0 | -1440 / -1440 |  |
| t35/09 | sin Power Guard: Goku MP y combo | PASS | 0 | -1780 / -1780 |  |
| t36/02 | sin Power Guard: Goku MP y carga | PASS | 0 | -1600 / -1600 |  |
| t36/03 | Power Guard: Frieza 2.a MP y com | PASS | 0 | -1780 / -1780 |  |
| t36/04 | guardia contra cargados hasta ro | PASS | 0 | 0 / 0 |  |
| t36/05 | guardia de Super Vegeta contra c | PASS | 0 | 0 / 0 |  |
| t36/06 | agarre fuerte a Gohan nino a 5 | PASS | 0 | 0 / 0 |  |
| t36/07 | agarre fuerte a 5 y el rival mac | PASS | 0 | -2580 / -2580 |  |
| t36/08 | agarre fuerte a Frieza 2.a (gran | PASS | 0 | 0 / 0 |  |
| t36/09 | agarre fuerte de Frieza 2.a a 5 | PASS | 0 | 0 / 0 |  |
| t37/02 | 0x35 Janemba MP arriba + O | PASS | 0 | 0 / 0 |  |
| t37/03 | 0x35 Janemba MP izquierda + O | PASS | 0 | 0 / 0 |  |
| t37/04 | 0x35 Janemba MP abajo + O | PASS | 0 | 0 / 0 |  |
| t37/05 | 0x35 Janemba MP derecha + O cerc | PARTIAL | 0 | 0 / 0 | opponent missing 9@7 |
| t37/06 | Power Guard: Janemba MP y combo | PASS | 0 | -1670 / -1670 |  |
| t37/07 | Power Guard: Janemba MP y cargad | PASS | 0 | -1670 / -1670 |  |
| t37/08 | Power Guard: Recoome MP y combo | PASS | 0 | -2140 / -2140 |  |
| t37/09 | Janemba sin MP: arriba + O | PASS | 0 | 0 / 0 |  |
| t38/02 | andar hacia Janemba y agarre fue | PASS | 0 | 0 / 0 |  |
| t38/03 | dash hacia Janemba y agarre fuer | PASS | 0 | 0 / 0 |  |
| t38/04 | dash corto y agarre fuerte al ac | PASS | 0 | 0 / 0 |  |
| t38/05 | agarre fuerte a 30 | PASS | 0 | 0 / 0 |  |
| t38/06 | subir, acercarse y agarre fuerte | PASS | 0 | 0 / 0 |  |
| t39/02 | rayo del rival con el jugador an | PASS | 0 | -820 / -820 |  |
| t39/03 | rayo cargable del jugador | PASS | 1 | -6800 / -6800 |  |
| t39/04 | rush del jugador | PASS | 1 | -5160 / -5160 |  |
| t39/05 | choque de rayos ganando | PASS | 0 | -10360 / -10360 |  |
| t39/06 | choque de rayos perdiendo | PASS | 0 | -10230 / -10230 |  |
| t39/07 | dash dragon contra dash dragon | PASS | 1 | -2760 / -2760 |  |
| t39/08 | smash a tope | PARTIAL | 16 | -2580 / -2580 |  |
| t39/09 | rayo cargable a tope | PASS | 1 | -6800 / -6800 |  |
| t40/02 | agarre roto con X | PASS | 1 | -1890 / -1890 |  |
| t40/03 | remate del combo 1 + T | PASS | 0 | -840 / -840 |  |
| t40/04 | remate del combo 2 + T | PASS | 0 | -810 / -810 |  |
| t40/05 | remate del combo 4 + T | PASS | 0 | -1640 / -1640 |  |
| t40/06 | remate del combo 5 + T | PASS | 0 | -1670 / -1670 |  |
| t40/07 | habilidad 1 | PASS | 0 | 0 / 0 |  |
| t40/09 | ultimate | PASS | 1 | 0 / 0 |  |
| t41/02 | Frieza 2.a: 0x198 (clase 4, vari | PASS | 0 | -6180 / -6180 |  |
| t41/03 | Janemba: 0x18D (clase 4, variant | PASS | 1 | -3280 / -3280 |  |
| t41/04 | Piccolo: 0x26D (clase 4, variant | PARTIAL | 1 | -5760 / -5760 | opponent missing hp-640@149; opponent extra hp-640@150 |
| t41/05 | Krillin: 0x157 (clase 5, seis di | PARTIAL | 1 | -10920 / -10920 | opponent missing 17e@265; opponent missing 0@276 |
| t41/06 | Guldo: 0x282 (clase 8, atrapa y | PASS | 1 | -12730 / -12730 |  |
| t41/07 | Hercule: 0x162 (clase 8, en la m | PASS | 1 | -4550 / -4550 |  |
| t41/08 | Cooler: 0x1A0 (clase 3, el rayo | PARTIAL | 9 | -6360 / -6360 |  |
| t41/09 | Tapion: 0x18C (clase 5, cinco ta | PASS | 1 | -6850 / -6850 |  |
| t42/02 | absorbe un ki blast | PASS | 0 | 0 / 0 |  |
| t42/03 | absorbe un rayo | PASS | 0 | 0 / 0 |  |
| t42/04 | ki blast y luego rayo | PASS | 0 | 0 / 0 |  |
| t42/05 | guardia sin lado contra el ki bl | PASS | 0 | -40 / -40 |  |
| t42/06 | guardia sin lado contra el rayo | PASS | 1 | -2160 / -2160 |  |
| t42/07 | absorbe un ki blast (lado derech | PASS | 0 | 0 / 0 |  |
| t43/02 | Super Saiyan desde neutro, cerca | PASS | 1 | 0 / 0 |  |
| t43/03 | Super Saiyan desde neutro, lejos | PASS | 1 | 0 / 0 |  |
| t43/04 | directo a Super Vegeta (arriba m | PASS | 1 | 0 / 0 |  |
| t43/05 | transformarse cuando el rival at | PASS | 1 | -300 / -300 |  |
| t43/06 | transformarse a mitad del combo | PASS | 0 | -1890 / -1890 |  |
| t43/07 | Super Saiyan y vuelta a la base | PASS | 1 | 0 / 0 |  |
| t43/08 | Super Saiyan y luego Super Veget | PASS | 1 | 0 / 0 |  |
| t44/02 | cargado neutro + X | PASS | 1 | -1680 / -1680 |  |
| t44/03 | cargado arriba + X | PASS | 0 | -1180 / -1180 |  |
| t44/04 | cargado abajo | PASS | 0 | -1680 / -1680 |  |
| t44/05 | cargado izquierda | PASS | 1 | -1680 / -1680 |  |
| t44/06 | cargado derecha | PASS | 1 | -1180 / -1180 |  |
| t44/07 | rush x6 | PASS | 0 | -1760 / -1760 |  |
| t44/08 | agarre (X X) | PASS | 1 | -1150 / -1150 |  |
| t44/09 | cargado neutro + T | PARTIAL | 1 | -1810 / -1680 | opponent missing hp-130@107; opponent missing b9@108 |
| t45/02 | cargado neutro + X | PASS | 0 | -2220 / -2220 |  |
| t45/03 | cargado arriba + X | PASS | 0 | -1720 / -1720 |  |
| t45/04 | cargado abajo | PASS | 0 | -2220 / -2220 |  |
| t45/05 | cargado izquierda | PASS | 0 | -2220 / -2220 |  |
| t45/06 | cargado derecha | PARTIAL | 0 | -1720 / -1720 | player missing 9@7; player missing 8@8 |
| t45/07 | rush x6 | PASS | 0 | -2460 / -2460 |  |
| t45/08 | agarre (X X) | PASS | 1 | -2950 / -2950 |  |
| t45/09 | cargado neutro + T | PARTIAL | 2 | -2320 / -2220 | opponent missing hp-100@102; opponent missing b9@103; opponent extra ca@103 |
| t46/02 | ki blasts seguidos | PARTIAL | 6 | -900 / -540 | opponent missing hp-180@13; opponent missing hp-180@26 |
| t46/03 | ki blast cargado | PASS | 1 | -1050 / -1050 |  |
| t46/04 | ki blast en el dash | PASS | 0 | 0 / 0 |  |
| t46/05 | ki blast en el salto | PARTIAL | 5 | -760 / -570 | opponent missing hp-190@35 |
| t46/07 | Blast 2: L2 + T | FAIL | 6 | -5400 / -5400 | opponent missing bb@69; opponent missing ca@81; opponent missing d2@93 |
| t46/08 | Blast 2: L2 + T + arriba | PARTIAL | 3 | -5460 / -5460 | opponent extra d2@87 |
| t46/09 | Ultimate: L2 + T + abajo en Max | PASS | 0 | -2240 / -2240 |  |
