//! Choques entre los dos luchadores del modo agresivo (el jugador y el oponente con IA, `cpu::Cpu`).
//!
//! Lo que el juego hace fuera de cada luchador (src/battle/btl_char_hit.c y btl_char_flag_clash.c):
//! - BtlHit_CheckClash (btl_char_hit.c:824): en la prueba de golpes, antes de todo lo demás, los dos con el flag 0x47
//!   (o 0x47 / 0x48 mezclados) y uno topando con el otro (BtlMove_IsBlockedByOpponent): flags 0x61 (iguales) / 0x62
//!   (mezcla) -> BtlAct_CheckForced las convierte en las acciones 0xFA / 0xFB (btl_char_action.c:752), y la prueba de
//!   golpes de ese cuadro acaba ahí.
//! - BtlClash_Update (btl_char_flag_clash.c:567), una vez por cuadro tras los luchadores: arranca y lleva la secuencia
//!   A (los dos en 0x130..0x132, el choque de rayos: BtlClash_UpdateA; quien lo empieza es `lucha::Lucha::pasada`), la
//!   B (los dos en 0xFA, BtlClash_UpdateB) o la C (los dos en 0xFB / 0xFC, BtlClash_UpdateC).
//!
//! Lo de cada luchador (las acciones 0xFA..0xFC) está en `batalla.rs` (`Batalla::choque`). Aquí, además, lo que en el
//! juego hace el luchador sobre el otro o sobre su vida y que en el port lleva otra pieza: el daño del perdedor
//! (BtlMember_Damage sobre `rival::Rival`, la vida del jugador está en `cpu.jug`), su salida volando 0xD5 (máquina de
//! reacciones) y la colocación en el camino del escenario del choque C (BtlChar_PlaceOnPath).
//!
//! Las cámaras: en el A, `lucha.rs`; en el B, el corte común 6 en el jugador 1 hasta que se decide; en el C, la fija del camino
//! del escenario (`caminos.rs`).
//!
//! Sin portar (de otros equipos o sin datos): las voces (0x18, 0x19, 0x1A), los sonidos (0x4F / 0x4B),
//! la vibración, el hit-stop del choque (stopLen 6 / 2: el port no tiene
//! hit-stop por golpe), BtlChar_RaiseFirstClash (estadística del primer choque) y los flags 0x44..0x46. Del choque de
//! rayos tampoco: las músicas 0x8D30 / 0x8D31 y las voces 0x14..0x16 (sus cámaras y su chispa sí, `lucha.rs`).

use crate::batalla::{Batalla, Params, CH_FIN, CH_GANA_A, CH_GANA_B, CH_GANA_C, CH_OTRA, CH_PIERDE_A, CH_PIERDE_B,
    CH_PIERDE_C};
use crate::caminos::caminos;
use crate::cpu::Cpu;
use crate::lucha::{self, Vista, Visto};
use crate::rival::Rival;

/// c->level de los choques C: 1, o la dificultad en la historia (combate/guia.rs).
pub static mut NIVEL: u8 = 1;

/// Aviso de botón que el juego dibuja en el HUD del jugador (hud_a.c:459, BtlCtrl_GetChangePrompt,
/// btl_tech_a.c:529): para que el equipo del HUD dibuje el icono de verdad (hoy main.rs lo da como texto).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Aviso {
    /// Flag 0xE6 en 0xFA (0x173) y en 0x130..0x132: el icono 12, girar el stick (machacar direcciones, condición 51).
    GirarStick,
    /// Flags 0xE9..0xEC (0xE9 + pick) en 0xFC: el botón pedido, 0 ○, 1 ✕, 2 △, 3 □ (BTLB_CIRCLE..BTLB_SQUARE,
    /// iconos 0x1B..0x1E).
    Boton(u8),
}

impl Aviso {
    /// Texto del aviso en pantalla de main.rs.
    pub fn texto(self) -> &'static str {
        match self {
            Aviso::GirarStick => "Choque: gira el stick!",
            Aviso::Boton(0) => "Choque: pulsa O",
            Aviso::Boton(1) => "Choque: pulsa X",
            Aviso::Boton(2) => "Choque: pulsa triangulo",
            Aviso::Boton(_) => "Choque: pulsa cuadrado",
        }
    }
}

/// Lo que pasó en este paso (para el aviso de main.rs y las pruebas).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Suceso {
    /// BtlHit_CheckClash: empieza un choque (false: B, 0xFA; true: C, 0xFB).
    Empieza(bool),
    /// Choque C: un intercambio contado; true si el punto es del jugador.
    Punto(bool),
    /// Decidido (true: gana el jugador), con las cuentas (jugador, oponente).
    Decidido(bool, i32, i32),
    /// Daño al perdedor (true: el jugador pierde) ya aplicado.
    Dano(bool, i32),
    /// Choque de rayos decidido (true: gana el jugador), con el daño ya aplicado (0 si la técnica ganadora agarra); los
    /// efectos de los dos lados (o solo los del perdedor si agarra) se acaban aquí (EftStruggle_End).
    Rayos { gana_jugador: bool, dano: i32, agarra: bool },
}

/// Lo que la secuencia de rayos necesita del dibujo: los nodos de los dos en el mundo y el poder de sus rayos
/// (`lucha::Lucha::poder`), para las cámaras.
pub struct Escena<'a> {
    pub nodo: [&'a dyn Fn(i32) -> Option<[f32; 3]>; 2],
    pub poder: [f32; 2],
}

/// Sin los caminos del escenario (falta escenarios_caminos.bin o es un mapa propio): ancho del "camino" aproximado del choque
/// C (unidades del port, 1 = 10 del juego).
const LARGO_CAMINO: f32 = 20.0;
const DESVIO_CAMINO: f32 = 15.0;
/// BtlChar_PlaceOnPath: separación del punto, radio + 30 del juego a cada lado.
const MARGEN_LADO: f32 = 3.0;

/// Secuencia de choque de la pareja (gBtlChars->clashState, clashB y clashC).
pub struct Choque {
    /// 0 nada; 1..5 choque de rayos (A); 6..8 choque B; 9..11 choque C (los estados del juego).
    pub estado: u8,
    /// clashA.lead y clashA.bias (BtlClash_CalcBias: > 0 va ganando el jugador).
    pub ventaja: i32,
    pub reparto: f32,
    /// El corte de cámara directo de este cuadro del juego (ChrCam_SetCut de un cuadro y, con el oponente en 0x104, su
    /// corte 0x22); None: la cámara del luchador.
    pub vista: Option<Vista>,
    /// Rumbo del oponente al empezar su corte 0x22.
    corte_yaw: Option<f32>,
    /// clashB.timer.
    t: i32,
    /// clashB / clashC.winner: 0 jugador, 1 oponente.
    pub ganador: u8,
    /// clashC: intercambios contados, intercambios que quedan en este camino (hold), elección y la anterior, nivel.
    pub cuenta: i32,
    mantener: i32,
    pub eleccion: i8,
    eleccion_ant: i8,
    nivel: u8,
    /// El camino aproximado (origen y dirección en el plano) y el punto del intercambio en él.
    centro: [f32; 3],
    origen: [f32; 2],
    dir: [f32; 2],
    punto: f32,
    /// c->path y c->point (caminos.rs).
    camino: usize,
    sitio: u32,
    azar: u32,
}

impl Default for Choque {
    fn default() -> Self {
        Self::nuevo()
    }
}

impl Choque {
    pub const fn nuevo() -> Self {
        Choque { estado: 0, ventaja: 0, reparto: 0.0, vista: None, corte_yaw: None, t: 0, ganador: 0, cuenta: 0,
            mantener: 0, eleccion: 0, eleccion_ant: -1, nivel: 1,
            centro: [0.0; 3], origen: [0.0; 2], dir: [1.0, 0.0], punto: 0.0, camino: 0, sitio: 0,
            azar: 0x9E3779B9 }
    }

    /// BtlChar_Rand >> 2 (aquí un xorshift propio).
    fn azar(&mut self) -> u32 {
        self.azar ^= self.azar << 13;
        self.azar ^= self.azar >> 17;
        self.azar ^= self.azar << 5;
        self.azar >> 2
    }

    /// Estado de BtlClash_Update, su contador y quién va ganando (> 0 el jugador), para los sonidos.
    pub fn fase(&self) -> (u8, i32, i32) {
        (self.estado as u8, self.t as i32, self.ventaja as i32)
    }

    /// El aviso de botón del jugador en este momento (lo que el HUD dibujaría), o None.
    pub fn aviso(&self, jug: &Batalla) -> Option<Aviso> {
        match jug.accion_choque() {
            0x130..=0x132 => Some(Aviso::GirarStick),
            0xFA if jug.anim == 0x173 => Some(Aviso::GirarStick),
            0xFC if matches!(jug.anim, 0x3B | 0x40 | 0x4C | 0x4F) && jug.choque.t > 0 => {
                Some(Aviso::Boton(jug.choque.eleccion.clamp(0, 3) as u8))
            }
            _ => None,
        }
    }

    /// BtlHit_CheckClash (btl_char_hit.c:824) tras el paso de los dos luchadores (con el oponente movido por su
    /// batalla, `cpu.controla`) y antes de los golpes: si salta, los dos quedan forzados (0xFA / 0xFB en su paso
    /// siguiente) y el bucle principal tira los golpes cuerpo a cuerpo de este paso (la prueba de golpes acaba ahí).
    /// `pj` / `pc`: los parámetros del jugador y los del oponente (cada uno marca con los suyos).
    pub fn probar(&mut self, jug: &mut Batalla, cpu: &mut Cpu, pj: &Params, pc: &Params) -> Option<Suceso> {
        // flag 3 (combate en marcha) y el oponente en su batalla
        if !cpu.controla || cpu.reaccionando || !jug.pelea {
            return None;
        }
        // BtlColl_Update: una vez por actualización, al acabarla, y no mientras haya alguien quieto
        if jug.tick() || jug.hay_congelado {
            return None;
        }
        let (a, b) = (jug.marca_choque(pj), cpu.b.marca_choque(pc));
        let igual = a == 0x47 && b == 0x47;
        let mixto = (a == 0x48 && b == 0x48) || (a == 0x47 && b == 0x48) || (a == 0x48 && b == 0x47);
        if (igual || mixto) && (jug.topa_rival() || cpu.b.topa_rival()) {
            // (stopLen 6 / 2: `parada::de_choque`, lo pone el bucle principal. Sonidos 0x4F / 0x4B y el efecto 0x2C de
            // la mezcla: también, `destello_de_choque`)
            let mixto = !igual;
            jug.forzar_choque(mixto);
            cpu.b.forzar_choque(mixto);
            // la pareja actualiza a la vez en el juego: el oponente pasa a la fase de 30 Hz del jugador
            cpu.b.igualar_tick(jug.tick());
            return Some(Suceso::Empieza(mixto));
        }
        None
    }

    /// BtlClash_Update (btl_char_flag_clash.c:567) en las actualizaciones de 30 Hz del jugador, y en cada paso lo que
    /// las acciones de choque piden fuera del luchador: colocar (flag 0xF8), el daño del perdedor y su 0xD5. Después
    /// de `probar` y del paso de los dos; antes de `Cpu::vigilar`. `pj` / `pc`: los parámetros del jugador y del
    /// oponente (el daño del choque de rayos es el de sus técnicas).
    #[inline(never)]
    pub fn paso(&mut self, jug: &mut Batalla, cpu: &mut Cpu, riv: &mut Rival, pj: &Params, pc: &Params, esc: &Escena)
        -> Option<Suceso> {
        let mut suceso = None;
        let a0 = jug.accion_choque();
        // la batalla del oponente solo cuenta mientras lo mueve (si no, la máquina de reacciones lo lleva)
        let a1 = if cpu.controla { cpu.b.accion_choque() } else { 0 };
        if jug.tick() {
            self.vista = None;
            let agarran = [pj.tec[jug.ranura_tec().clamp(2, 4) - 2].es_agarre(),
                pc.tec[cpu.b.ranura_tec().clamp(2, 4) - 2].es_agarre()];
            suceso = self.actualizar(jug, cpu, a0, a1, agarran, esc);
            if let Some(Suceso::Rayos { gana_jugador, agarra, .. }) = suceso {
                // BtlClash_UpdateA, estado 5: BtlSuper_GetDamage del ganador más la mitad de la del perdedor (el total
                // de todos los golpes), con BtlMember_Damage; si la técnica ganadora agarra, BtlColl_StartThrow y el
                // daño es el de su secuencia
                let rj = jug.ranura_tec();
                let rc = cpu.b.ranura_tec();
                let (tj, tc) = (&pj.tec[rj.clamp(2, 4) - 2], &pc.tec[rc.clamp(2, 4) - 2]);
                let dj = jug.dano_tecnica(tj, rj, false, true);
                let dc = cpu.b.dano_tecnica(tc, rc, false, true);
                let mut dano = 0;
                if agarra {
                    if gana_jugador { jug.agarrar_lucha() } else { cpu.b.agarrar_lucha() }
                } else if gana_jugador {
                    dano = riv.dano_rayos(dj + dc / 2);
                } else {
                    dano = cpu.jug.dano_rayos(dc + dj / 2);
                }
                suceso = Some(Suceso::Rayos { gana_jugador, dano, agarra });
            }
            // el corte 0x22 del oponente en 0x104 (tabla común; con CHRCUT_F_PRIORITY se ve en toda la pantalla)
            if a1 == 0x104 && self.vista.is_none() {
                let yaw0 = *self.corte_yaw.get_or_insert(cpu.b.rumbo_mov());
                if let Some(c) = crate::camara_juego::corte_comun(0x22) {
                    self.vista = Some(lucha::corte_de(&c, &visto(&cpu.b, esc.nodo[1]), yaw0, 0.0));
                }
            } else if a1 != 0x104 {
                self.corte_yaw = None;
            }
        }
        // c->pick / prevPick / level, que las acciones leen de la secuencia
        for c in [&mut jug.choque, &mut cpu.b.choque] {
            c.eleccion = self.eleccion;
            c.eleccion_ant = self.eleccion_ant;
            c.nivel = self.nivel;
        }
        // BtlChar_PlaceOnPath (btl_char_ctl_d.c:228) con el flag 0xF8 de la entrada de 0xFC
        if jug.choque.colocar || (a1 != 0 && cpu.b.choque.colocar) {
            let (pj, pc, yj, yc) = self.colocacion(jug, &cpu.b);
            if jug.choque.colocar {
                jug.choque.colocar = false;
                jug.colocar_choque(pj, yj);
            }
            if a1 != 0 && cpu.b.choque.colocar {
                cpu.b.choque.colocar = false;
                cpu.b.colocar_choque(pc, yc);
                cpu.volcar(riv);
            }
            jug.opp = riv.pos;
            cpu.b.opp = jug.pos;
        }
        // 0x176 pasada la mitad: BtlMember_Damage(chr, BtlOpp_GetClashCountB(chr) × 60 (0xFA) / × 600 (0xFC), 8)
        if jug.choque.golpe {
            jug.choque.golpe = false;
            let m = if a0 == 0xFA { 60 } else { 600 };
            let d = cpu.jug.dano_choque(cpu.b.choque.cuenta * m);
            suceso = Some(Suceso::Dano(true, d));
        }
        if a1 != 0 && cpu.b.choque.golpe {
            cpu.b.choque.golpe = false;
            let m = if a1 == 0xFA { 60 } else { 600 };
            let d = riv.dano_choque(jug.choque.cuenta * m);
            suceso = Some(Suceso::Dano(false, d));
        }
        // 0x176 acabada: BtlAct_Request(0xD5), con la máquina de reacciones (la IA suelta al oponente en
        // `Cpu::vigilar`, que lo ve cambiar). La 0x104 acabada pide 0xD9: cae sin control
        if jug.choque.volar {
            jug.choque.volar = false;
            cpu.b.ropa_rota[0] |= jug.ropa_rota[1];
            if a0 == 0x104 { cpu.jugador_pierde_rayos(jug) } else { cpu.jugador_pierde_choque(jug) }
        }
        if a1 != 0 && cpu.b.choque.volar {
            cpu.b.choque.volar = false;
            jug.ropa_rota[0] |= cpu.b.ropa_rota[1];
            if a1 == 0x104 { riv.caer_choque() } else { riv.salir_volando_choque(cpu.b.rumbo) }
        }
        suceso
    }

    /// Un cuadro de BtlClash_Update.
    fn actualizar(&mut self, jug: &mut Batalla, cpu: &mut Cpu, a0: u16, a1: u16, agarran: [bool; 2], esc: &Escena)
        -> Option<Suceso> {
        let mut suceso = None;
        let en_a = |a: u16| (0x130..=0x132).contains(&a);
        if self.estado == 0 {
            if en_a(a0) && en_a(a1) {
                self.estado = 1;
            }
            if a0 == 0xFA && a1 == 0xFA {
                self.estado = 6;
            }
            if a0 == 0xFB && a1 == 0xFB {
                self.estado = 9;
            }
        }
        match self.estado {
            0 => {
                // BtlClash_HoldClashA / BtlClash_EndActionFA: un luchador en 0x130..0x132 o en 0xFA sin secuencia gana
                // (held flag 0xC3 / flag 0xBF)
                if en_a(a0) {
                    jug.choque.orden |= CH_GANA_A;
                }
                if en_a(a1) {
                    cpu.b.choque.orden |= CH_GANA_A;
                }
                if a0 == 0xFA {
                    jug.choque.orden |= CH_GANA_B;
                }
                if a1 == 0xFA {
                    cpu.b.choque.orden |= CH_GANA_B;
                }
            }
            1..=5 => {
                suceso = self.actualizar_a(jug, cpu, agarran, esc);
                if !(en_a(a0) && en_a(a1)) {
                    if en_a(a0) {
                        jug.choque.orden |= CH_GANA_A;
                    }
                    if en_a(a1) {
                        cpu.b.choque.orden |= CH_GANA_A;
                    }
                    self.estado = 0;
                }
            }
            6..=8 => suceso = self.actualizar_b(jug, cpu, a0, a1),
            9..=11 => suceso = self.actualizar_c(jug, cpu, a0, a1),
            _ => self.estado = 0,
        }
        suceso
    }

    /// BtlClash_UpdateA (btl_char_flag_clash.c:236): el choque de rayos. 0x6A cuadros (30 con la cámara en el jugador,
    /// 30 en el oponente y el resto, en los que la ventaja va de uno en uno hacia quien más ha pulsado), 0x10 con la
    /// cara del que va ganando y de cuatro en cuatro hasta 0x47.
    fn actualizar_a(&mut self, jug: &mut Batalla, cpu: &mut Cpu, agarran: [bool; 2], esc: &Escena) -> Option<Suceso> {
        let (c0, c1) = (jug.choque.poder, cpu.b.choque.poder);
        let mut suceso = None;
        let ver = |lado: usize, tipo: u8, j: &Batalla, c: &Batalla| {
            let (vj, vc) = (visto(j, esc.nodo[0]), visto(c, esc.nodo[1]));
            let (yo, otro) = if lado == 0 { (&vj, &vc) } else { (&vc, &vj) };
            Some(lucha::orbita(lado, tipo, yo, otro, esc.poder[lado]))
        };
        let medio = |rep: f32, j: &Batalla, c: &Batalla| {
            Some(lucha::medio(rep, &visto(j, esc.nodo[0]), &visto(c, esc.nodo[1]), esc.poder))
        };
        match self.estado {
            1 => {
                // (BtlCharSnd_PlayStream(0x8D30): sin portar)
                self.t = 0;
                self.ventaja = 0;
                self.reparto = 0.0;
                self.estado = 2;
            }
            2 => {
                // (voz 0x14 del jugador en el cuadro 0 y del oponente en el 0x1E)
                if self.t < 0x1E {
                    self.vista = ver(0, 0, jug, &cpu.b);
                } else if self.t < 0x3C {
                    self.vista = ver(1, 0, jug, &cpu.b);
                } else {
                    self.ventaja += (c1 < c0) as i32 - (c0 < c1) as i32;
                    self.vista = if self.reparto < -0.64 {
                        ver(0, 1, jug, &cpu.b)
                    } else if self.reparto > 0.64 {
                        ver(1, 1, jug, &cpu.b)
                    } else {
                        medio(self.reparto, jug, &cpu.b)
                    };
                }
                self.t += 1;
                if self.t >= 0x6A {
                    self.t = 0;
                    self.estado = 3;
                }
            }
            3 => {
                // con empate, BtlChar_FrameMod(2): impar, el jugador (y la voz 0x15 del que va ganando)
                if self.t == 0 && self.ventaja == 0 {
                    self.ventaja = if jug.cuadro() % 2 != 0 { 1 } else { -1 };
                }
                self.vista = ver((self.ventaja <= 0) as usize, 2, jug, &cpu.b);
                self.t += 1;
                if self.t >= 0x10 {
                    self.t = 0;
                    self.estado = 4;
                }
            }
            4 => {
                self.ventaja += if self.ventaja > 0 { 4 } else { -4 };
                self.vista = medio(self.reparto, jug, &cpu.b);
                if self.ventaja.abs() >= 0x47 {
                    self.t = 0;
                    self.estado = 5;
                }
            }
            _ => {
                let gana = self.ventaja > 0 || (self.ventaja == 0 && jug.cuadro() % 2 != 0);
                let (g, p) = if gana { (&mut *jug, &mut cpu.b) } else { (&mut cpu.b, &mut *jug) };
                g.choque.orden |= CH_GANA_A;
                self.ganador = !gana as u8;
                let agarra = agarran[self.ganador as usize];
                if !agarra {
                    // (si agarra, BtlColl_StartThrow: la acción de víctima de la secuencia gana a la 0x104)
                    p.choque.orden |= CH_PIERDE_A;
                }
                // (voz 0x16 y el sonido 0x8D31 del perdedor, BtlChar_RaiseFirstClash)
                suceso = Some(Suceso::Rayos { gana_jugador: gana, dano: 0, agarra });
                self.vista = ver(gana as usize, 0, jug, &cpu.b);
                self.ventaja = 0;
                self.estado = 0;
            }
        }
        // BtlClash_CalcBias
        let x = self.ventaja as f32 * 0.05;
        self.reparto = (x / (x.abs() + 1.0)).clamp(-0.8, 0.8);
        suceso
    }

    /// BtlClash_UpdateB (btl_char_flag_clash.c:387).
    fn actualizar_b(&mut self, jug: &mut Batalla, cpu: &mut Cpu, a0: u16, a1: u16) -> Option<Suceso> {
        let ambos = a0 == 0xFA && a1 == 0xFA;
        let mut suceso = None;
        match self.estado {
            6 => {
                self.t = 0;
                self.estado = 7;
            }
            7 => {
                // ChrCam_RequestCut(chr0, 1, 6) en el estado 6: ChrCam_StartCut lo empieza en la actualización siguiente, ya
                // con el rumbo girado (medido en la PS2, t64c/02: el primer cuadro del corte es t36, con -176.8)
                if self.t == 0 {
                    if let Some(c) = crate::camara_juego::corte_comun(6) {
                        jug.cam.corte(c, 0.0, None);
                    }
                }
                // (voces 0x18 en el cuadro 0 y en el 0xF)
                self.t += 1;
                if self.t >= 0x4C {
                    self.t = 0;
                    self.estado = 8;
                }
                if !ambos {
                    self.estado = 0;
                    if a0 == 0xFA {
                        jug.choque.orden |= CH_GANA_B;
                    }
                    if a1 == 0xFA {
                        cpu.b.choque.orden |= CH_GANA_B;
                    }
                }
            }
            _ => {
                if self.t == 0 {
                    // gana la cuenta mayor; con empate, BtlChar_FrameMod(2) == 0 -> el jugador 1
                    let (c0, c1) = (jug.choque.cuenta, cpu.b.choque.cuenta);
                    let gana = if c1 < c0 {
                        0
                    } else if c0 < c1 {
                        1
                    } else {
                        (jug.cuadro() % 2 == 0) as u8
                    };
                    if gana == 0 {
                        jug.choque.orden |= CH_GANA_B;
                        cpu.b.choque.orden |= CH_PIERDE_B;
                    } else {
                        cpu.b.choque.orden |= CH_GANA_B;
                        jug.choque.orden |= CH_PIERDE_B;
                    }
                    jug.cam.terminar_corte(); // ChrCam_EndCut(chr0)
                    // (voz 0x19, BtlChar_RaiseFirstClash: sin portar)
                    self.ganador = gana;
                    suceso = Some(Suceso::Decidido(gana == 0, c0, c1));
                }
                self.t += 1;
                if !ambos {
                    self.estado = 0;
                }
            }
        }
        suceso
    }

    /// BtlClash_UpdateC (btl_char_flag_clash.c:450).
    fn actualizar_c(&mut self, jug: &mut Batalla, cpu: &mut Cpu, a0: u16, a1: u16) -> Option<Suceso> {
        let mut suceso = None;
        match self.estado {
            9 => {
                self.azar ^= jug.cuadro().wrapping_mul(0x9E37_79B9) | 1;
                self.cuenta = 0;
                self.centro = [(jug.pos[0] + cpu.b.pos[0]) * 0.5, (jug.pos[1] + cpu.b.pos[1]) * 0.5,
                    (jug.pos[2] + cpu.b.pos[2]) * 0.5];
                self.camino = 0;
                self.nuevo_camino();
                self.mantener = if self.azar() % 10 < 7 { 2 } else { 1 };
                self.nuevo_punto(true);
                self.eleccion_ant = -1;
                self.eleccion = (self.azar() & 3) as i8;
                // Battle_GetMode() == 1 (historia): la dificultad de la partida; fuera, nivel 1
                self.nivel = unsafe { *(&raw const NIVEL) };
                self.estado = 10;
            }
            10 => {
                // con los dos en 0xFC, BtlClash_SetPathCut
                if a0 == 0xFC && a1 == 0xFC {
                    self.vista = caminos().camara(self.camino).map(|(ojo, mira)| (ojo, mira, mira));
                }
                if a0 == 0xFC && a1 == 0xFC && jug.choque.c4 && cpu.b.choque.c4 {
                    // los dos acabaron el golpe: el punto es del jugador 0 si pulsó el botón pedido (+0xE58 >= 0); si
                    // no (equivocado o sin pulsar), del otro. La respuesta del oponente no se mira
                    jug.choque.c4 = false;
                    cpu.b.choque.c4 = false;
                    let del_jugador = jug.choque.e58 >= 0;
                    if del_jugador {
                        jug.choque.cuenta += 1;
                    } else {
                        cpu.b.choque.cuenta += 1;
                    }
                    suceso = Some(Suceso::Punto(del_jugador));
                    self.cuenta += 1;
                    let (c0, c1) = (jug.choque.cuenta, cpu.b.choque.cuenta);
                    if self.cuenta >= 7 && c0 != c1 {
                        if c1 < c0 {
                            jug.choque.orden |= CH_GANA_C;
                            cpu.b.choque.orden |= CH_PIERDE_C;
                            self.ganador = 0;
                        } else {
                            cpu.b.choque.orden |= CH_GANA_C;
                            jug.choque.orden |= CH_PIERDE_C;
                            self.ganador = 1;
                        }
                        suceso = Some(Suceso::Decidido(c1 < c0, c0, c1));
                        self.estado = 11;
                    } else {
                        self.mantener -= 1;
                        let otro = self.mantener <= 0;
                        if otro {
                            self.nuevo_camino();
                            self.mantener = if self.azar() % 10 < 7 { 2 } else { 1 };
                        }
                        self.nuevo_punto(otro);
                        self.eleccion_ant = self.eleccion;
                        self.eleccion = (self.azar() & 3) as i8;
                        jug.choque.orden |= CH_OTRA;
                        cpu.b.choque.orden |= CH_OTRA;
                    }
                }
                if !(a0 == 0xFB && a1 == 0xFB) && !(a0 == 0xFC && a1 == 0xFC) {
                    // BtlClash_EndActionFC: 0xC6 a quien siga en 0xFC
                    self.estado = 0;
                    if a0 == 0xFC {
                        jug.choque.orden |= CH_FIN;
                    }
                    if a1 == 0xFC {
                        cpu.b.choque.orden |= CH_FIN;
                    }
                }
            }
            _ => {
                if !(a0 == 0xFC && a1 == 0xFC) {
                    self.estado = 0;
                }
            }
        }
        suceso
    }

    /// Los dos en el choque de rayos (BtlClash_BothInClashA), para EftStruggle_Step.
    pub fn en_rayos(&self, jug: &Batalla, cpu: &Cpu) -> bool {
        let en_a = |a: u16| (0x130..=0x132).contains(&a);
        en_a(jug.accion_choque()) && cpu.controla && en_a(cpu.b.accion_choque())
    }

    /// c->path: uno al azar que no sea el 0 ni el que había. Sin caminos, una recta por un punto al azar a menos de
    /// `DESVIO_CAMINO` del centro de la pareja al empezar el choque, con un rumbo al azar.
    fn nuevo_camino(&mut self) {
        let n = caminos().cuantos();
        if n > 2 {
            // el juego: 1 + azar % (n - 1) la primera vez y, después, uno de los otros
            let antes = self.camino;
            self.camino = 1 + self.azar() as usize % (n - if antes > 0 { 2 } else { 1 });
            if antes > 0 && self.camino >= antes {
                self.camino += 1;
            }
            return;
        }
        let a = (self.azar() % 6283) as f32 * 0.001;
        let r = (self.azar() % 1000) as f32 * 0.001 * DESVIO_CAMINO;
        self.origen = [self.centro[0] + crate::batalla::sin(a) * r, self.centro[2] + crate::batalla::cos(a) * r];
        let b = (self.azar() % 6283) as f32 * 0.001;
        self.dir = [crate::batalla::sin(b), crate::batalla::cos(b)];
    }

    /// c->point: uno al azar del camino; si es el mismo camino (`otro` false), distinto del que había. Sin caminos, un punto al azar
    /// de la recta (0..`LARGO_CAMINO`).
    fn nuevo_punto(&mut self, otro: bool) {
        let (primero, fin) = caminos().rango(self.camino);
        let antes = self.sitio;
        self.sitio = self.azar() % (fin - primero - (!otro && fin - primero > 1) as u32) + primero;
        if !otro && self.sitio >= antes {
            self.sitio += 1;
        }
        self.punto = (self.azar() % 1000) as f32 * 0.001 * LARGO_CAMINO;
    }

    /// BtlChar_PlaceOnPath: el punto del camino y, a cada lado (perpendicular a la recta), radio + 30 del juego: el
    /// jugador 0 a un lado mirando al otro, el oponente al otro. A la altura media de la pareja al empezar (el juego:
    /// la del punto + la altura del centro del cuerpo). Dentro de `batalla::radio_limite()`.
    fn colocacion(&self, jug: &Batalla, otro: &Batalla) -> ([f32; 3], [f32; 3], f32, f32) {
        if let Some((p, l)) = caminos().sitio(self.camino, self.sitio) {
            // cada uno con su radio, y el centro de su cuerpo a la altura del punto
            let en = |b: &Batalla, s: f32| {
                let sep = (b.radio_cuerpo() + MARGEN_LADO) * s;
                [p[0] + l[0] * sep, p[1] - b.altura * 0.5, p[2] + l[1] * sep]
            };
            return (en(jug, -1.0), en(otro, 1.0), crate::batalla::atan2(l[0], l[1]), crate::batalla::atan2(-l[0], -l[1]));
        }
        let sep = jug.radio_cuerpo() + MARGEN_LADO;
        let mut x = self.origen[0] + self.dir[0] * self.punto;
        let mut z = self.origen[1] + self.dir[1] * self.punto;
        let lim = (crate::batalla::radio_limite(crate::colision::RADIO_CUERPO) - sep).max(0.0);
        let r = crate::sqrt(x * x + z * z);
        if r > lim && r > 0.0 {
            x *= lim / r;
            z *= lim / r;
        }
        // lado = (delta.z, -delta.x) del juego
        let lado = [self.dir[1] * sep, -self.dir[0] * sep];
        let y = self.centro[1];
        let pj = [x - lado[0], y, z - lado[1]];
        let pc = [x + lado[0], y, z + lado[1]];
        let yj = crate::batalla::atan2(lado[0], lado[1]);
        let yc = crate::batalla::atan2(-lado[0], -lado[1]);
        (pj, pc, yj, yc)
    }
}

/// Lo que las cámaras miran de un luchador.
fn visto<'a>(b: &Batalla, nodo: &'a dyn Fn(i32) -> Option<[f32; 3]>) -> Visto<'a> {
    Visto { nodo, rumbo: b.rumbo_mov(), altura: b.altura * 10.0, pos: b.pos }
}
