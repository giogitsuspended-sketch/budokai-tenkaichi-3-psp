//! El corredor de acciones de la IA: BtlAi_RunSeq (src/battle/btl_ai_seq.c:1511) con las fases, las 16 funciones de
//! elección y los 24 manejadores de paso de las acciones guionizadas (btl_ai_seq.c), la acción de moverse 7
//! (btl_ai_mgr.c:331..), las de ataque 0x19 / 0x1A / 0x36 y el mando virtual (btl_ai_act.c:130..821).

use super::sentido::detras;
use super::{camino, largo, normal, punto, resta, Ia, Paso};

/// Filas de carga (sAiActChargeRows, 0x2EE270 del ejecutable; btl_ai_act.c:54): base con el bit 0 de los
/// parámetros a 0, base con él a 1, rango al azar.
const FILAS_CARGA: [[i8; 3]; 8] =
    [[0, 0, 12], [10, 3, 12], [10, 3, 12], [0, 0, 0], [10, 3, 12], [0, 0, 12], [10, 3, 12], [0, 0, 0]];

// Bits de los botones de la IA (BtlAiPad_Set).
const B_GUARDIA: i32 = 1;
const B_DASH: i32 = 2;
const B_BLAST: i32 = 4;
const B_RUSH: i32 = 8;
const B_ARRIBA: i32 = 0x10;
const B_ABAJO: i32 = 0x20;
const B_IZQ: i32 = 0x40;
const B_DER: i32 = 0x80;
const B_CARGA: i32 = 0x200;
const B_SUBIR: i32 = 0x800;
const B_BAJAR: i32 = 0x1000;
const B_R3: i32 = 0x2000;

impl Ia {
    fn anim_yo(&self) -> usize {
        self.m.yo.anim
    }
    fn clase_yo(&self) -> i32 {
        self.clase(self.m.yo.anim)
    }

    // =============================================================================================== mando virtual

    /// BtlAiPad_Clear (btl_ai_act.c:141): botones, stick y acumulador de este cuadro; con `mantener` = false también
    /// las marcas, la alternancia y el temporizador.
    pub(crate) fn mando_limpiar(&mut self, mantener: bool) {
        if !mantener {
            self.marca = [0; 14];
            self.vuelta = 0;
            self.mtimer = 0;
        }
        self.botones = 0;
        self.stick = [0.0; 2];
        self.acum = [0.0; 2];
    }

    /// BtlAiPad_AddButtons (btl_ai_act.c:159): bits de la IA -> bits de botón del juego (0x100 -> LOCKON 0x4000).
    fn mando_botones(&mut self, b: i32) {
        let mut o = (b & 0xFF) as u32;
        if b & 0x100 != 0 {
            o |= 0x4000;
        }
        o |= (b & (B_CARGA | B_SUBIR | B_BAJAR | B_R3)) as u32;
        self.botones |= o;
    }

    /// BtlAiPad_Set (btl_ai_act.c:226): "mantener" cada llamada, "pulsar" en cuadros alternos, "una" una sola vez;
    /// especiales 1..3; el stick se promedia con el acumulador (que se vacía cada cuadro: sale la mitad).
    pub(crate) fn mando(&mut self, mant: i32, puls: i32, una: i32, especial: i16, x: f32, y: f32) {
        for i in 0..14 {
            if self.marca[i] & 2 == 0 {
                let b = una & (1 << i);
                if b != 0 {
                    self.mando_botones(b);
                    self.marca[i] |= 2;
                }
            }
            if self.marca[i] & 1 == 0 {
                self.mando_botones(puls & (1 << i));
            }
            self.mando_botones(mant & (1 << i));
        }
        if mant & 0x600 == 0x600 && puls & B_R3 != 0 {
            self.botones = 0x8000;
        }
        match especial {
            1 => self.botones = if self.vuelta & 1 == 0 { 0x1_0000 } else { 0x4_0000 },
            2 => self.botones = if self.vuelta & 1 == 0 { 0x2_0000 } else { 0x4_0000 },
            3 => {
                if self.marca[3] & 4 == 0 {
                    self.mtimer = 2;
                    self.marca[3] |= 4;
                    self.botones &= !8;
                }
            }
            _ => {}
        }
        self.stick = [(self.acum[0] + x) * 0.5, (self.acum[1] + y) * 0.5];
        self.acum = self.stick;
        self.seguir_quieto();
    }

    /// BtlAiPad_TrackStill (btl_ai_act.c:203).
    fn seguir_quieto(&mut self) {
        if self.botones & 0x1802 != 0 {
            let p = self.m.yo.pos;
            if largo(resta(p, self.pos_ult)) < self.m.yo.radio {
                self.quieto += 1;
                if self.quieto > 30 {
                    self.mflags |= 1;
                }
            }
            self.pos_ult = p;
        } else {
            self.quieto = 0;
            self.mflags &= !1;
        }
    }

    /// BtlAiPad_EndFrame (btl_ai_act.c:278).
    fn mando_fin(&mut self) {
        if self.mtimer > 0 {
            self.mtimer -= 1;
        }
        for m in self.marca.iter_mut() {
            *m ^= 1;
        }
        self.vuelta ^= 1;
    }

    // ================================================================================================= rodeo

    /// Red de seguridad, no es del juego: quien se cae de un escenario que flota vuelve con la acción 7, y sus puntos de paso
    /// están encima de la isla. BtlAiMove_Check los da por alcanzados sin mirar la altura, así que se quedaba debajo, dando
    /// contra ella, hasta 40 s. A los cinco segundos seguidos por debajo del rival, en el aire y con el escenario en medio, busca
    /// el sitio más cercano desde el que se puede subir en vertical, va hasta él y sube. Devuelve si lleva el mando.
    pub(crate) fn rodear(&mut self) -> bool {
        const ESPERA: i32 = 150;
        let yo = self.m.yo;
        let (p, o) = (yo.pos, self.m.rival.pos);
        let cls = self.clase_yo();
        if p[1] - o[1] < 100.0 || self.m.vista & 1 == 0 || yo.en_suelo {
            self.debajo_t = 0;
            self.sin_paso_n = 0;
            return false;
        }
        self.debajo_t += 1;
        if self.debajo_t < ESPERA || (1..8).contains(&cls) || yo.tecnica.is_some() || self.nivel < 0 {
            return false;
        }
        // 20 actualizaciones sin subir ni avanzar: por ahí no se pasa (el cuerpo es más ancho que las rectas)
        self.sube.1 += 1;
        if self.debajo_t == ESPERA || p[1] < self.sube.0 - 5.0 {
            self.sube = (p[1], 0);
        }
        let mut d = resta(self.rodeo, p);
        d[1] = 0.0;
        let atasco = self.sube.1 > if largo(d) > 40.0 { 60 } else { 20 };
        if atasco {
            self.sin_paso[self.sin_paso_n % 6] = [p[0], p[2]];
            self.sin_paso_n += 1;
            self.sube = (p[1], 0);
        }
        if (atasco || (self.debajo_t - ESPERA) % 45 == 0) && !self.buscar_rodeo() {
            self.debajo_t = 0;
            return false;
        }
        self.prof = 0;
        self.fase = 0;
        let mut d = resta(self.rodeo, p);
        d[1] = 0.0;
        let l = largo(d);
        self.mando_limpiar(true);
        if l > 40.0 {
            let (x, y) = stick_hacia(self.m.cam_yaw, normal(d));
            let (mant, puls) = if yo.cerca { (0, B_DASH) } else { (B_DASH, 0) };
            self.mando(mant, puls, 0, 0, x.clamp(-1.0, 1.0), y.clamp(-1.0, 1.0));
        } else {
            self.mando(B_SUBIR, 0, 0, 0, 0.0, 0.0);
        }
        self.mando_fin();
        true
    }

    /// El punto más cercano, a la altura del luchador, con la vertical libre hasta por encima del rival.
    fn buscar_rodeo(&mut self) -> bool {
        let p = self.m.yo.pos;
        let arriba = self.m.rival.pos[1] - 40.0;
        let pc = [p[0], p[1] - self.m.yo.altura * 0.5, p[2]];
        let limite = self.m.radio_esc - 100.0;
        for paso in 0..9 {
            let r = paso as f32 * 90.0;
            for k in 0..if paso == 0 { 1 } else { 12 } {
                let a = k as f32 * (core::f32::consts::PI / 6.0);
                let q = [pc[0] + crate::batalla::sin(a) * r, pc[1], pc[2] + crate::batalla::cos(a) * r];
                // (con sitio a los lados: la esfera del cuerpo no cabe pegada al borde)
                // en los dos sentidos: las caras solo cuentan de frente, y hay repisas sin cara de abajo
                let libre = |dx: f32, dz: f32| {
                    let (u, v) = ([q[0] + dx, q[1], q[2] + dz], [q[0] + dx, arriba, q[2] + dz]);
                    !camino::linea_cortada(u, v) && !camino::linea_cortada(v, u)
                };
                let n = self.sin_paso_n.min(6);
                if self.sin_paso[..n].iter().any(|s| (s[0] - q[0]) * (s[0] - q[0]) + (s[1] - q[2]) * (s[1] - q[2]) < 3600.0) {
                    continue;
                }
                if q[0] * q[0] + q[2] * q[2] < limite * limite && libre(0.0, 0.0) && libre(25.0, 0.0) && libre(-25.0, 0.0)
                    && libre(0.0, 25.0) && libre(0.0, -25.0) && !camino::linea_cortada(pc, q)
                {
                    self.rodeo = q;
                    return true;
                }
            }
        }
        false
    }

    // ============================================================================================ corredor

    /// BtlAi_RunSeq (btl_ai_seq.c:1511).
    pub(crate) fn correr_seq(&mut self) {
        self.mando_limpiar(true);
        if self.prof > 0 {
            match self.tope().id {
                3 => {
                    self.instantanea();
                    self.prof -= 1;
                }
                7 => self.mover_despachar(),
                0x19 => self.combo_despachar(),
                0x1A => self.seguir_despachar(),
                0x36 => self.act36_despachar(),
                _ => match self.fase {
                    0 => self.fase_inicio(),
                    1 => self.fase_empezar(),
                    2 => self.fase_correr(),
                    _ => self.fase_fin(),
                },
            }
            self.mando_fin();
        }
    }

    /// BtlAi_RunInstant (btl_ai_seq.c:1494): la acción 3 según su argumento.
    fn instantanea(&mut self) {
        match self.tope().arg {
            0 => {
                // BtlCharApi_MarkIncomingBlast: el ki blast que llega queda visto (FindIncomingBlast lo salta)
                let i = self.disparo_llega(0);
                if i >= 0 {
                    self.vistos |= 1 << i;
                }
            }
            1 => self.sflags |= 0x80,
            2 => self.anotar(0x2_0000),
            _ => {}
        }
    }

    // ==================================================================================== acciones guionizadas

    /// BtlAiSeq_IsInterrupted (btl_ai_seq.c:86).
    pub(crate) fn interrumpida(&self, id: u32) -> bool {
        let d = self.dd();
        let fl = d.flags_accion(id);
        let cls = self.clase_yo();
        if fl & 1 != 0 && self.sflags & 0x400 == 0 && (1..8).contains(&cls) {
            return true;
        }
        if fl & 8 != 0 && (cls == 0x20 || self.m.yo.en_rayos) {
            return true;
        }
        fl & 0x10 != 0 && self.m.rival.tecnica.is_some()
    }

    /// BtlAiSeq_CheckHeight (btl_ai_seq.c:109): modo 0, cerca del techo del escenario; 1, a menos de 10 del suelo.
    fn altura(&self, modo: i32) -> bool {
        let yo = self.m.yo;
        let alt = yo.suelo_y - yo.pos[1];
        match modo {
            0 => yo.pos[1] < self.m.techo + yo.altura + 10.0,
            1 => (self.m.escenario_4_27 && !yo.pose80) || alt < 10.0,
            _ => false,
        }
    }

    /// BtlAiSeq_CheckStageAbort (btl_ai_seq.c:142).
    fn aborto_escenario(&mut self, id: u32) -> bool {
        let e = self.m.escenario_4_27;
        let yo = self.m.yo;
        match id {
            9 | 11 | 21 => e && (!yo.pose80 || -80.0 < yo.pos[1]),
            13 => e && !self.m.rival.pose80,
            15 => self.altura(self.sel),
            16 => self.altura(0),
            17 => self.altura(1),
            29 => {
                if e {
                    if !yo.pose80 {
                        return true;
                    }
                    if self.prof == 1 && self.clase_yo() == 12 && self.mtimer <= 0 {
                        self.marca[3] &= !4;
                    }
                }
                false
            }
            _ => false,
        }
    }

    /// Fase 0, BtlAiSeq_PhaseInit (btl_ai_seq.c:214).
    fn fase_inicio(&mut self) {
        let id = self.tope().id;
        let fl = self.dd().flags_accion(id);
        let cls = self.clase_yo();
        self.grupo = 0;
        self.mando_limpiar(false);
        if self.interrumpida(id) {
            self.fase = 3;
            return;
        }
        if fl & 2 != 0 && cls != 0 {
            if cls == 10 {
                self.mando_limpiar(true);
                self.mando(0, B_DASH, 0, 0, 0.0, 0.0);
            }
            return;
        }
        self.fase = 1;
        self.fase_empezar();
    }

    /// Fase 1, BtlAiSeq_PhaseStart (btl_ai_seq.c:246).
    fn fase_empezar(&mut self) {
        let d = self.dd();
        let top = self.tope();
        let primero = d.primero(top.id);
        let n_pasos = d.n_pasos(top.id);
        let elegir = d.elegir(top.id);
        self.mando_limpiar(false);
        self.temp = 0;
        self.espera = 0;
        self.sflags &= !0x1E40;
        self.estado_ini = self.anim_yo();
        self.carga_ini = self.m.yo.carga;
        self.dist_ini = self.dist;
        self.dir_x = 0.0;
        self.dir_z = 0.0;
        let n = (0..n_pasos).filter(|&i| d.paso(primero + i).grupo == self.grupo).count() as i32;
        if n == 0 {
            self.fase = 3;
            return;
        }
        let s = self.elegir_paso(elegir, n, top.arg as i32);
        if s < 0 {
            self.fase = 3;
            return;
        }
        let mut k = 0;
        for i in 0..n_pasos {
            if d.paso(primero + i).grupo == self.grupo {
                if s == k {
                    self.sel = i as i32;
                    break;
                }
                k += 1;
            }
        }
        self.fase = 2;
        if top.id == 10 {
            if self.sel == 0 {
                self.d24 = self.dist;
            }
        } else {
            self.d24 = 0.0;
        }
        self.fase_correr();
    }

    fn paso_actual(&self) -> Paso {
        let d = self.dd();
        d.paso(d.primero(self.tope().id) + self.sel.max(0) as usize)
    }

    /// Fase 2, BtlAiSeq_PhaseRun (btl_ai_seq.c:312).
    fn fase_correr(&mut self) {
        let id = self.tope().id;
        let plazo = self.dd().plazo(id);
        let estado = self.anim_yo();
        let cls = self.clase_yo();
        let paso = self.paso_actual();
        if self.sflags & 0x40 == 0 && cls == paso.clase && self.estado_ini != estado {
            self.sflags |= 0x40;
        }
        if self.manejador(paso.manejador) {
            self.fase = 1;
            self.grupo += 1;
            return;
        }
        if self.interrumpida(id) {
            self.fase = 3;
            return;
        }
        if plazo > 0 && self.sflags & 0x40 == 0 {
            if !self.m.tiempo_parado {
                self.espera += 1;
            }
            if plazo * 30 < self.espera {
                self.fase = 3;
                return;
            }
        }
        if self.aborto_escenario(id) {
            self.fase = 3;
            return;
        }
        // con el paso elegido al principio del cuadro aunque el manejador haya cambiado `sel` (el juego guarda el
        // puntero al paso antes de llamarlo)
        if self.sflags & 0x800 != 0 {
            self.mando(0, 0, 0, 0, 0.0, 0.0);
        } else {
            self.mando(paso.mantener, paso.pulsar, paso.una, paso.especial, 0.0, 0.0);
        }
    }

    /// BtlAiSeq_RollPowerUpChain (btl_ai_seq.c:363).
    fn cadena_potenciado(&mut self) -> bool {
        if !self.m.yo.potenciado {
            return false;
        }
        match self.pila[0].id {
            0x2D | 0x2E => {
                // BtlCharApi_GetUnkD74Diff != 0: el port no lleva +0xD70 / +0xD74 de la IA; −1 (sin +0xD74)
                return false;
            }
            0x22 | 0x24 | 0x26 | 0x29 | 0x2A | 0x2B | 0x32 | 0x35 => {}
            _ => return false,
        }
        self.tirar_tasa_accion(0x4C)
    }

    /// Fase 3, BtlAiSeq_PhaseEnd (btl_ai_seq.c:395).
    fn fase_fin(&mut self) {
        let cls = self.clase_yo();
        if cls == 10 && self.tope().id != 14 {
            self.mando_limpiar(true);
            self.mando(0, B_DASH, 0, 0, 0.0, 0.0);
            return;
        }
        self.prof -= 1;
        if self.prof <= 0 {
            if self.cadena_potenciado() {
                self.fase = 0;
                self.id_prev = self.pila[0].id;
                self.pila[0].id = 0x43;
                self.pila[0].arg = 0;
                self.prof = 1;
                return;
            }
            self.sflags &= !0x80;
        }
        self.fase = 0;
    }

    // ---------------------------------------------------------------------------------- funciones de elección

    /// gBtlAiPickFuncs (0x2C46C8): elige la alternativa (0..n−1) del grupo, o < 0 para acabar.
    fn elegir_paso(&mut self, f: usize, n: i32, arg: i32) -> i32 {
        match f {
            0 => self.azar.rango(n),
            1 => {
                if arg < n { arg } else { -1 }
            }
            2 => {
                // BtlAiPick_ArgSeconds: arg = segundos * 10 + alternativa; 9 = al azar
                let mut s = if arg < 0 { -arg % 10 } else { arg % 10 };
                if s == 9 {
                    s = self.azar.rango(n);
                }
                if s >= n {
                    return -1;
                }
                self.temp = arg / 10 * 30;
                s
            }
            3 => self.elegir_cuadros(n, arg),
            4 => {
                // BtlAiPick_KiTarget (btl_ai_seq.c:500): 2 / 3, el coste mayor / menor de las dos primeras técnicas en
                // milésimas (AiThink_ReadKit: work + 0x14 / + 0x10)
                match arg {
                    0 => self.temp = 100,
                    1 => self.temp = 101,
                    2 => self.temp = self.coste_max,
                    3 => self.temp = self.coste_min,
                    _ => {}
                }
                0
            }
            5 => {
                let t = self.azar.rango(100);
                if self.ranura == -1 || self.ranura == 2 {
                    return -1;
                }
                self.temp = if t < 30 {
                    100
                } else if t < 60 {
                    0
                } else {
                    self.azar.rango(100)
                };
                self.ranura
            }
            6 => {
                // BtlAiPick_LevelDelay
                const T: [f32; 5] = [45.0, 33.75, 22.5, 11.25, 0.0];
                let r = self.azar.rango(100) as f32 * 0.01;
                let base = T[self.nivel6()] * 0.5;
                match arg {
                    1 => self.temp = (base + base * r) as i32,
                    2 => {
                        self.temp = if self.nivel < 0 {
                            0
                        } else {
                            ((29 - self.nivel) as f32 * (20.0 / 29.0) + 10.0) as i32
                        }
                    }
                    _ => {}
                }
                0
            }
            7 => self.elegir_rama_combo(n),
            // BtlAiPick_FusionSlot (btl_ai_seq.c:622)
            8 => self.elegir_fusion().max(0),
            // BtlAiPick_TransformSlot (btl_ai_seq.c:632): la ranura de BtlCharApi_PickTransformSlot, ninguna = 0. La
            // usa la acción 0x58 (la de la regla del grupo de situación 56, condición 33 con argumento 0): sus cuatro
            // pasos mantienen ← / ↑ / → / ↓ y pulsan R3 (0x2000) hasta que el estado llega a la clase 33 (las
            // animaciones 0x177..0x179 / 0x18F..0x191 de la transformación), es decir, la entrada de la ranura 0..3 de
            // BtlAct_CheckTransformInput (btl_act_j.c:236)
            9 => {
                let r = self.elegir_transformacion();
                if r == -1 { 0 } else { r }
            }
            10 => {
                // BtlAiPick_SwitchMember
                let (quien, unico) = self.elegir_relevo();
                self.temp = quien;
                if unico { 0 } else { self.azar.rango(n) }
            }
            11 => {
                if self.nivel < -1 { -self.nivel - 2 } else { 0 }
            }
            // BtlAiPick_PromptButton: ↑, ↓, ←, → o BLAST; sin aviso, la acción se acaba
            12 => match self.m.yo.aviso {
                a if a & 0xF0 != 0 => (a >> 4).trailing_zeros() as i32,
                a if a & 4 != 0 => 4,
                _ => -1,
            },
            13 => match arg {
                1 => {
                    self.temp = 0;
                    0
                }
                2 => {
                    self.temp = 15;
                    0
                }
                3 => {
                    self.temp = -1;
                    0
                }
                _ => -1,
            },
            14 => self.elegir_direccion(n, arg),
            _ => {
                self.temp = arg;
                0
            }
        }
    }

    /// Elección 3, BtlAiPick_ArgFrames (btl_ai_seq.c:461).
    fn elegir_cuadros(&mut self, n: i32, arg: i32) -> i32 {
        let mut s = if arg < 0 { -arg % 10 } else { arg % 10 };
        let t = if arg < 0 { self.azar.rango(-arg / 10) + 1 } else { arg / 10 };
        let tirada = self.azar.rango(100);
        self.temp = t;
        if n != 5 {
            return 0;
        }
        if s == 8 {
            self.temp = if tirada < 30 {
                -1
            } else if tirada < 60 {
                10
            } else {
                self.azar.rango(10)
            };
        }
        if (8..10).contains(&s) || s == 5 {
            s = self.azar.rango(n);
        }
        s
    }

    /// Elección 7, BtlAiPick_ComboBranch (btl_ai_seq.c:578).
    fn elegir_rama_combo(&mut self, n: i32) -> i32 {
        let kind = self.paso_combo();
        let tirada = self.azar.rango(100);
        if n == 1 {
            self.sflags &= !0x100;
            return 0;
        }
        let mut suma = 0;
        let mut col = (kind * 3 + 0x10) as usize;
        for i in 0..3 {
            suma += self.esc(self.pu8(0x15C + col), self.pu8(0x41C + col));
            col += 1;
            if kind == 1 && self.sflags & 0x100 != 0 && i == 1 {
                return 0;
            }
            if tirada < suma {
                if kind == 0 && i == 1 {
                    self.sflags |= 0x100;
                }
                if i == 2 && self.situacion & (1 << 61) != 0 {
                    return 0;
                }
                return i;
            }
        }
        0
    }

    /// Elección 14, BtlAiPick_Direction (btl_ai_seq.c:778): con 4 u 8 alternativas, al azar con peso 10 cada una; lejos
    /// del centro (más de medio radio interior) la que más se aleja pesa 3 (y sus vecinas con 8). Las sondas de 15
    /// salen del frente y giran 45° hacia la derecha de la pantalla, el orden de las alternativas de los datos
    /// (arriba, arriba-derecha, derecha...).
    fn elegir_direccion(&mut self, n: i32, arg: i32) -> i32 {
        let mut s = if arg < 0 { -arg % 10 } else { arg % 10 };
        if n == 1 {
            return 0;
        }
        if n == 8 || n == 4 {
            let mut mejor = -2;
            let radio = self.m.radio_esc - 100.0;
            let mut rango = n * 10;
            let p = self.m.yo.pos;
            let mut lejos = 0.0;
            if radio * 0.5 < largo([p[0], p[1], p[2]]) || self.m.escenario_4_27 {
                let mut yaw = self.m.yo.yaw;
                for i in 0..n {
                    let q = [p[0] + crate::batalla::sin(yaw) * 15.0, p[1], p[2] + crate::batalla::cos(yaw) * 15.0];
                    let l = largo(q);
                    if lejos < l {
                        lejos = l;
                        mejor = i;
                    }
                    yaw -= core::f32::consts::FRAC_PI_4;
                }
                rango = if n == 8 { 0x3B } else { 0x21 };
            }
            let tirada = self.azar.rango(rango);
            let mut suma = 0;
            for i in 0..n {
                let pesa3 = if n == 8 {
                    mejor != -2 && (mejor == i || (mejor + 1) % n == i || (mejor + 7) % n == i)
                } else {
                    mejor == i
                };
                suma += if pesa3 { 3 } else { 10 };
                if tirada < suma {
                    s = i;
                    break;
                }
            }
        }
        if s >= n {
            return -1;
        }
        self.temp = arg / 10 * 30;
        s
    }

    // ------------------------------------------------------------------------------------ manejadores de paso

    /// gBtlAiStepFuncs (0x2C4708): ¿acabó el paso?
    fn manejador(&mut self, h: i32) -> bool {
        match h {
            0 => self.p_clase(),
            1 => self.p_cargar_ki(),
            2 => self.p_bloqueado(),
            3 => {
                if self.m.tiempo_parado {
                    return false;
                }
                self.temp -= 1;
                self.temp < 1
            }
            4 => {
                let a = self.p_bloqueado();
                let b = self.p_cargado();
                a || b
            }
            5 => {
                let a = self.p_bloqueado();
                let b = self.p_cargado();
                a && b
            }
            6 => !(1..8).contains(&self.clase_yo()),
            7 => self.p_cargado(),
            8 => self.p_guardia(),
            9 => self.p_guardia_cuenta(),
            10 => self.p_clase() && self.m.yo.kb_serie == 0,
            11 => {
                if self.temp == -1 {
                    return true;
                }
                self.temp = -1;
                false
            }
            12 => self.p_mirar(),
            13 => self.temp == self.m.yo.reserva.destino, // BtlAiStep_SwitchQueued
            14 => self.p_14(),
            15 => self.p_15(),
            16 => {
                self.temp += 1;
                if self.temp > 60 {
                    return true;
                }
                !(self.mdist[1] + self.mdist[1] < self.dist)
            }
            17 => self.p_17(),
            18 | 19 | 21 => self.p_cuenta_vida(h),
            20 => !matches!(self.m.rival.tecnica, Some(t) if (t.flags >> 2) & 1 != 0),
            22 => {
                self.temp += 1;
                if self.temp > 60 {
                    return true;
                }
                if self.mdist[1] * 3.0 < self.dist {
                    return false;
                }
                self.p_clase()
            }
            23 => self.p_23(),
            _ => true,
        }
    }

    /// Paso 0, BtlAiStep_ReachClass (btl_ai_seq.c:863).
    fn p_clase(&self) -> bool {
        let d = self.dd();
        let top = self.tope();
        let primero = d.primero(top.id);
        let estado = self.anim_yo();
        let cls = d.clase(estado);
        if d.paso(primero).clase == -1 {
            return true;
        }
        if self.estado_ini == estado && cls != 0 {
            return false;
        }
        if top.id == 0x2E && self.sflags & 0x40 != 0 {
            return true;
        }
        if d.flags_estado(estado) & 2 != 0 {
            return false;
        }
        cls == d.paso(primero + self.sel.max(0) as usize).clase
    }

    /// Paso 1, BtlAiStep_ChargeKi (btl_ai_seq.c:892).
    fn p_cargar_ki(&self) -> bool {
        let quiere = (self.temp as f32 / 100.0 * 100000.0) as i32;
        if detras(&self.m.rival, &self.m.yo) {
            return true;
        }
        if self.temp == 101 {
            return self.m.yo.potenciado;
        }
        self.m.yo.ki >= quiere
    }

    /// Paso 2, BtlAiStep_UntilBlocked (btl_ai_seq.c:912).
    fn p_bloqueado(&mut self) -> bool {
        if self.clase_yo() == 0 {
            return true;
        }
        self.dist_ini = self.dist;
        if self.m.yo.marcas & 0x2000_0000 != 0 {
            return true;
        }
        self.m.yo.bloqueado
    }

    /// Paso 7, BtlAiStep_Charged (btl_ai_seq.c:974).
    fn p_cargado(&mut self) -> bool {
        let r = self.m.yo.carga;
        if self.sflags & 0x40 != 0 && r == 0.0 {
            return true;
        }
        if r < self.carga_ini {
            return true;
        }
        self.carga_ini = r;
        if self.temp == -1 {
            if r == 1.0 {
                if self.sflags & 0x200 == 0 {
                    self.sflags |= 0x200;
                } else {
                    return true;
                }
            }
            return false;
        }
        self.temp as f32 <= r * 10.0
    }

    /// Paso 8, BtlAiStep_GuardUntilSafe (btl_ai_seq.c:1022).
    fn p_guardia(&mut self) -> bool {
        let riv = self.m.rival;
        let cls = self.clase(riv.anim);
        let ataca = riv.ataque_vivo;
        let pasa = self.m.disparos.iter().any(|q| q.vivo && q.pasa);
        let fl = self.dd().flags_estado(riv.anim);
        let tipo = riv.tecnica.map(|t| t.tipo).unwrap_or(-1);
        let ret = !(1..=2).contains(&tipo);
        if self.tope().id == 0x45 {
            self.sel = if cls == 0x10 {
                1
            } else if cls == 0x11 {
                2
            } else {
                0
            };
        }
        if self.temp == -1 {
            return ret;
        }
        if self.temp != 0 {
            return !pasa;
        }
        if fl & 2 != 0 {
            return false;
        }
        !ataca
    }

    /// Paso 9, BtlAiStep_GuardCountdown (btl_ai_seq.c:1064).
    fn p_guardia_cuenta(&mut self) -> bool {
        let riv = self.m.rival;
        if self.dd().flags_estado(riv.anim) & 2 != 0 {
            return false;
        }
        if riv.ataque_vivo {
            self.temp = 30;
        }
        if self.m.tiempo_parado {
            return false;
        }
        self.temp -= 1;
        self.temp < 0
    }

    /// Paso 12, BtlAiStep_FacingOpponent (btl_ai_seq.c:1107).
    fn p_mirar(&mut self) -> bool {
        let yo = self.m.yo;
        let cara = normal([crate::batalla::sin(yo.yaw), 0.0, crate::batalla::cos(yo.yaw)]);
        if self.dir_x == cara[0] && self.dir_z == cara[2] {
            self.mando_limpiar(false);
        }
        self.dir_z = cara[2];
        self.dir_x = cara[0];
        let mut v = resta(self.m.rival.pos, yo.pos);
        v[1] = 0.0;
        punto(cara, normal(v)) > 0.0
    }

    /// Paso 14, BtlAiStep_Unk14 (btl_ai_seq.c:1162): en el choque B (temp 1) compara su clashCountB con el del rival
    /// y, con la tasa del tipo de IA que toca (la primera si va ganando), gira el paso (la dirección que machaca); en
    /// el choque de rayos (temp 2), sus clashCountA.
    fn p_14(&mut self) -> bool {
        let cls = self.clase_yo();
        let tirada = self.azar.rango(100);
        let (mut a, b, v0, v1) = match self.temp {
            1 => (self.esc(self.pu8(0x2B0), self.pu8(0x570)), self.esc(self.pu8(0x2AF), self.pu8(0x56F)),
                self.m.yo.choques_b, self.m.rival.choques_b),
            2 => (self.esc(self.pu8(0x2B2), self.pu8(0x572)), self.esc(self.pu8(0x2B1), self.pu8(0x571)),
                self.m.yo.choques_a, self.m.rival.choques_a),
            _ => return true,
        };
        if v0 <= v1 {
            a = b;
        }
        if tirada < a {
            self.sel = (self.sel + 1) % 4;
        }
        match self.temp {
            1 => cls != 0x20,
            _ => !self.m.yo.en_rayos, // BtlCharApi_IsInClashA
        }
    }

    /// Paso 15, BtlAiStep_Unk15 (btl_ai_seq.c:1213), el de la acción 0x3D (habilidad: L + ○ / L + ↑ + ○): mientras
    /// no llega a la clase del paso sigue pulsando y arma la espera de 300 cuadros (plan.cooldown); el paso es la
    /// ranura (BtlAiPick_SkillCharge). Las de tipo 4 levantan el flag 0x400 de la secuencia; las 0xC / 0x33 / 0x37
    /// acaban si su efecto sigue activo.
    fn p_15(&mut self) -> bool {
        let ocupado = self.p_clase();
        let paso = self.sel;
        if !(0..2).contains(&paso) || ocupado {
            return true;
        }
        let h = self.m.yo.kit.hab[paso as usize];
        if h.tipo == 4 {
            self.sflags |= 0x400;
        }
        if matches!(h.id, 0xC | 0x33 | 0x37) && self.m.yo.hab_activa[paso as usize] {
            return true;
        }
        self.enfriar = 300;
        false
    }

    /// Paso 17, BtlAiStep_FireSkill (btl_ai_seq.c:1274), el de las acciones 0x3E (Blast 2: L + △ / L + ↑ + △) y 0x3F
    /// (Ultimate: L + ↓ + △). Sin técnica elegida (plan.slot −1) acaba. Hasta llegar a la clase del paso sigue
    /// pulsando; con el flag 0x40 (llegó a la clase con otra animación) y el ki del coste alterna el flag 0x800 (el
    /// mando suelta un cuadro: vuelve a pulsar). Ya en la técnica, la Ultimate acaba; una cargable (tipo 2) mantiene
    /// △ mientras siga en la clase 0x16 y la carga (+0xE44) no llegue al parámetro del paso, salvo según la clase del
    /// rival. En los escenarios 4 / 27 la de tipo 5 salta a los pasos 2 / 3.
    fn p_17(&mut self) -> bool {
        let ocupado = self.p_clase();
        let carga = self.m.yo.e44; // BtlCharApi_GetUnkE44B
        if self.ranura == -1 {
            return true;
        }
        let t = self.m.yo.kit.tec.get(self.ranura as usize).copied().unwrap_or_default();
        let c0 = self.clase(self.m.yo.anim);
        let c1 = self.clase(self.m.rival.anim);
        if !ocupado && self.sflags & 0x1000 == 0 {
            if self.sflags & 0x40 != 0 {
                if t.coste > self.m.yo.ki {
                    return true;
                }
                self.sflags = (self.sflags ^ 0x800) & !0x40;
            }
            return false;
        }
        self.sflags |= 0x1000;
        if self.tope().id == 0x3F {
            return true;
        }
        // (seq->unk58 = 0: sin lector en el port)
        if t.clase == 5 && self.m.escenario_4_27 {
            if c0 != 0x16 {
                return true;
            }
            self.sel = 3;
            if !self.m.yo.pose80 {
                self.sel = 2;
            }
            return false;
        }
        if t.tipo == 2 {
            if c0 != 0x16 {
                return true;
            }
            if c1 == 2 {
                return false;
            }
            if c1 != 0x1C && c1 != c0 && c1 != 0x17 {
                // (u32)(uc − 0xF) < 3 con uc el byte sin signo de la clase
                if c1 == 0x19 || c1 == 0x18 || (0xF..0x12).contains(&c1) {
                    return true;
                }
                if ((carga * 100.0) as i32) < self.temp {
                    return false;
                }
            }
        }
        true
    }

    /// Pasos 18 / 19 / 21 (btl_ai_seq.c:1353..1418): cuenta atrás recargada por nivel y vida.
    fn p_cuenta_vida(&mut self, h: i32) -> bool {
        const CERCA: [i32; 5] = [15, 7, 5, 3, 3];
        const LEJOS: [i32; 5] = [15, 10, 7, 5, 3];
        let vida = self.m.yo.vida;
        let t = self.temp;
        self.sel = 1;
        self.temp = t - 1;
        if !(2..17).contains(&t) {
            self.temp = if vida < 10000 { CERCA[self.nivel6()] } else { LEJOS[self.nivel6()] };
            self.sel = 0;
        }
        match h {
            18 => !(1..8).contains(&self.clase_yo()),
            19 => self.m.yo.aturdido < 1,
            _ => !self.m.yo.fbe,
        }
    }

    /// Paso 23, BtlAiStep_Unk23 (btl_ai_seq.c:1436), el de la acción 0x43 (la técnica de la cadena de Max Power):
    /// fuera de los escenarios 4 / 27 acaba al llegar a la clase del paso. En ellos elige el paso según seq->unk7C y la
    /// técnica de BtlCharApi_GetParamByte8F; nada escribe seq->unk7C en el juego (queda a 0 desde BtlAiSeq_Reset), así
    /// que allí sigue en el paso.
    fn p_23(&mut self) -> bool {
        let ocupado = self.p_clase();
        let cls = self.clase_yo();
        if !ocupado {
            return false;
        }
        if !self.m.escenario_4_27 {
            return true;
        }
        let unk7c = 0; // seq->unk7C
        let n = match unk7c {
            0x32 => 7,
            0x2A => 4,
            0x24 => 2,
            0x35 => 8,
            0x26 => 6,
            0x22 => 1,
            0x2B => 5,
            0x29 => 3,
            0x2D | 0x2E => 0,
            _ => return false,
        };
        let s = self.m.yo.param8f[n] as usize;
        // p->unk165[GetParamByte8F(n)]: el tipo de la técnica de esa ranura (índice de las tablas de 3)
        if self.m.yo.kit.tec.get(s).map_or(0, |t| t.clase) != 5 {
            return true;
        }
        self.sel = 0;
        if !self.m.yo.pose80 {
            self.sel = 1;
        }
        cls == 0
    }

    // =========================================================================================== acción 7: moverse

    /// BtlAiMove_Dispatch (btl_ai_act.c:130).
    fn mover_despachar(&mut self) {
        if self.prof > 0 && self.interrumpida(self.tope().id) {
            self.prof = 0;
            return;
        }
        match self.fase {
            0 => {
                self.fase = 1;
                self.mover_empezar();
            }
            1 => self.mover_empezar(),
            2 => self.mover_correr(),
            _ => self.mover_fin(),
        }
    }

    /// BtlAiMove_PickDir (btl_ai_mgr.c:269): solo gasta su tirada (la dirección que elige no la lee nadie).
    fn mover_elegir_dir(&mut self, modo: i32) {
        let p = self.m.yo.pos;
        let o = self.m.rival.pos;
        let mut n = 1;
        let techo = self.m.techo + 20.0;
        let rad = self.m.radio_esc - 100.0 - 100.0;
        if modo == 2 {
            if techo < p[1] || techo < o[1] {
                n += 1;
            }
            if p[1] < self.m.yo.suelo_y - 20.0 || o[1] < self.m.rival.suelo_y - 20.0 {
                n += 1;
            }
        }
        if rad < largo(p) {
            let mut d = resta(o, p);
            d[1] = 0.0;
            let d = normal(d);
            let fuera = normal(p);
            if 0.0 < largo(d) && 0.0 < largo(fuera) {
                if 0.0 < punto(fuera, d) {
                    n += 2;
                } else {
                    for a in [-1.0471975f32, 1.0471975] {
                        let r = normal([d[0] * crate::batalla::cos(a) + d[2] * crate::batalla::sin(a), 0.0,
                            -d[0] * crate::batalla::sin(a) + d[2] * crate::batalla::cos(a)]);
                        if 0.0 < punto(fuera, r) {
                            n += 1;
                        }
                    }
                }
            }
        } else {
            n += 2;
        }
        let _ = self.azar.rango(n);
    }

    /// BtlAiMove_CalcTarget (btl_ai_mgr.c:331), con StgCol_TraceSegment (`camino::linea_cortada`) hacia el objetivo
    /// (BTLAI_ACT_BLOCKED 0x08; el port no tiene el 0x10 de los ids) y hacia un punto delante (0x04).
    fn mover_objetivo(&mut self) {
        let p = self.m.yo.pos;
        let o = self.m.rival.pos;
        let rad = self.m.radio_esc;
        let dir = normal(resta(p, o));
        let k = self.mdist[self.mtipo.clamp(0, 4) as usize];
        if self.m.escenario_4_27 && self.mtipo >= 2 {
            self.objetivo = [0.0, p[1], 0.0];
        } else if self.mtipo == 4 {
            // BtlStage_GetStartPlace: el sitio de salida del luchador; el port usa la altura de su suelo
            let y = self.m.yo.suelo_y - 20.0;
            let x = (self.azar.rango(400) - 200) as f32;
            let z = (self.azar.rango(400) - 200) as f32;
            self.objetivo = [x, y, z];
        } else {
            self.objetivo = [o[0] + dir[0] * k, o[1] + dir[1] * k, o[2] + dir[2] * k];
        }
        let mut pc = p;
        pc[1] -= self.m.yo.altura * 0.5;
        self.sflags &= !(0x08 | 0x10);
        if rad < largo(self.objetivo) {
            let l = rad - largo(pc);
            self.objetivo = [pc[0] + dir[0] * l, pc[1] + dir[1] * l, pc[2] + dir[2] * l];
        }
        if camino::linea_cortada(pc, self.objetivo) {
            self.sflags |= 0x08;
        }
        // delante: radio + rapidez × 3 en la dirección de la velocidad, dentro del límite, a la altura del centro
        let alcance = self.m.yo.radio + self.m.yo.rapidez * 3.0;
        let v = normal(self.m.yo.vel);
        let mut delante = [pc[0] + v[0] * alcance, pc[1] + v[1] * alcance, pc[2] + v[2] * alcance];
        if rad < largo(delante) {
            let l = rad - largo(pc);
            delante = [pc[0] + v[0] * l, pc[1] + v[1] * l, pc[2] + v[2] * l];
        }
        self.sflags &= !0x04;
        delante[1] = pc[1];
        if camino::linea_cortada(pc, delante) {
            self.sflags |= 0x04;
        }
    }

    /// BtlAiMove_IsNear (btl_ai_mgr.c:399).
    fn mover_cerca(&self, q: [f32; 3], plano: bool) -> bool {
        let mut d = resta(self.m.yo.pos, q);
        if self.mtipo != 1 || plano {
            d[1] = 0.0;
        }
        let l = largo(d);
        l < 20.0 || l < self.m.yo.rapidez * 5.0
    }

    /// BtlAiMove_BuildPath (btl_ai_mgr.c:430): camino del luchador al objetivo; true si sale vacío.
    fn mover_camino(&mut self) -> bool {
        let p = self.m.yo.pos;
        let obj = self.objetivo;
        camino::buscar(p, obj, &mut self.ruta);
        self.camino_t = 60;
        if self.ruta.n > 0 {
            self.resta = largo(resta(self.ruta.pts[self.ruta.n - 1], p));
            return false;
        }
        self.resta = 0.0;
        true
    }

    /// BtlAiMove_Check (btl_ai_mgr.c:450): 0 recalcular el objetivo, 1 llegó, 2 recto al objetivo, 3 seguir el
    /// camino, 4 esperar (estados 0x1F..0x22).
    fn mover_mirar(&mut self) -> i32 {
        let estado = self.anim_yo();
        if self.camino_t > 0 {
            self.camino_t -= 1;
        }
        if self.sflags & 0x02 != 0 {
            if self.sflags & 0x08 == 0 || self.ruta.n == 0 {
                return 0;
            }
            let p = self.m.yo.pos;
            let n = self.ruta.n;
            // el siguiente punto ya se ve: salta el actual
            let saltar = n >= 2 && !camino::linea_cortada(p, self.ruta.pts[n - 2]);
            if saltar || self.mover_cerca(self.ruta.pts[n - 1], true) {
                self.ruta.n -= 1;
                self.atasco = 0;
                if self.ruta.n == 0 {
                    return 1;
                }
                if (0x1F..0x23).contains(&estado) {
                    return 4;
                }
                self.resta = largo(resta(self.ruta.pts[self.ruta.n - 1], p));
            }
            if self.camino_t == 0 {
                // el rival se alejó más de 50 del destino del camino: se rehace
                if largo(resta(self.m.rival.pos, self.ruta.pts[0])) > 50.0 && self.mover_camino() {
                    return 0;
                }
            }
            return 3;
        }
        if self.mover_cerca(self.objetivo, false) && self.m.vista & 1 == 0 {
            return 1;
        }
        if self.sflags & 0x08 == 0 {
            return 2;
        }
        if self.sflags & 0x10 != 0 && self.modo == 2 {
            return 2;
        }
        if self.mover_camino() { 0 } else { 3 }
    }

    /// BtlAiMove_Steer (btl_ai_mgr.c:525): el stick hacia el punto (respecto a la cámara de la batalla del oponente,
    /// con la convención de ejes del port), ASCEND / DESCEND por la altura, DASH mantenido o pulsado.
    fn mover_guiar(&mut self, to: [f32; 3], kind: i32) {
        let yo = self.m.yo;
        let riv = self.m.rival;
        let cls = self.clase_yo();
        let suelo = yo.en_suelo;
        let p = yo.pos;
        let o = riv.pos;
        let dy = to[1] - p[1];
        let mut d = resta(to, p);
        d[1] = 0.0;
        let mut l = largo(d);
        if l < yo.radio {
            l = yo.radio;
        }
        let d = normal(d);
        let (mut x, mut y) = stick_hacia(self.m.cam_yaw, d);
        x = x.clamp(-1.0, 1.0);
        y = y.clamp(-1.0, 1.0);
        let (mut mant, mut puls) = if yo.cerca || suelo { (0, B_DASH) } else { (B_DASH, 0) };
        if kind == 0 {
            if dy < -30.0 {
                if !suelo || !(p[1] < o[1]) {
                    mant |= B_SUBIR;
                }
            } else if 30.0 < dy {
                mant |= B_BAJAR;
            }
        }
        if self.sflags & 0x04 != 0 && mant & B_BAJAR == 0 {
            mant |= B_SUBIR;
        }
        if cls == 11 {
            puls &= !B_DASH;
        }
        if yo.en_suelo && !riv.en_suelo && p[1] > o[1] {
            mant |= B_SUBIR;
        }
        if l < self.mdist[2] && kind == 1 && (self.mtipo as u32) < 2 {
            y = 0.0;
            mant |= B_ARRIBA;
            x = y;
        }
        if yo.cerca && mant & B_SUBIR == 0 {
            if self.mtipo as u32 >= 2 {
                mant |= B_CARGA;
            }
            if x.abs() > y.abs() {
                y = 0.0;
            } else {
                x = 0.0;
            }
        }
        self.mando(mant, puls, 0, 0, x, y);
    }

    /// BtlAiMove_Hold (btl_ai_mgr.c:618).
    fn mover_mantener(&mut self) {
        let mut mant = B_DASH;
        if self.modo == 2 {
            mant = B_DASH | B_CARGA;
        }
        if self.sflags & 0x04 != 0 {
            mant |= B_SUBIR;
        }
        let y = if self.clase_yo() == 10 { -1.0 } else { 0.0 };
        self.mando(mant, 0, 0, 0, 0.0, y);
    }

    /// Fase 1, BtlAiMove_Start (btl_ai_mgr.c:650).
    fn mover_empezar(&mut self) {
        let arg = self.tope().arg as i32;
        let v = arg / 10;
        self.mando_limpiar(false);
        if v == 1 || v == 2 {
            self.modo = v;
        }
        self.mtipo = arg % 10;
        self.mover_elegir_dir(self.modo);
        self.resta = self.dist;
        self.sflags &= !0x02;
        self.atasco = 0;
        self.mover_objetivo();
        self.fase = 2;
        self.mover_correr();
    }

    /// Fase 2, BtlAiMove_Run (btl_ai_mgr.c:677).
    fn mover_correr(&mut self) {
        match self.mover_mirar() {
            0 => {
                self.mover_objetivo();
                self.fase = 1;
            }
            1 => self.fase = 3,
            2 => {
                self.sflags &= !0x02;
                self.mando_limpiar(true);
                if self.mtipo == 0 {
                    self.mover_mantener();
                } else {
                    let t = self.objetivo;
                    self.mover_guiar(t, 1);
                }
            }
            3 => {
                self.sflags |= 0x02;
                let t = self.ruta.pts[self.ruta.n - 1];
                self.mover_guiar(t, 0);
            }
            _ => self.mando(0, 0, B_SUBIR, 0, 0.0, 0.0),
        }
        if self.mflags & 1 != 0 {
            self.fase = 3;
            self.mflags &= !1;
        }
        self.atasco += 1;
        if self.atasco > 60 {
            self.fase = 3;
        }
        if self.mtipo == 4 && self.dist < self.mdist[1] {
            self.fase = 3;
        }
        // Red de seguridad, no es del juego: sus dos detectores no ven a quien sigue un camino con el rival en medio (el camino se rehace
        // cada 60 actualizaciones y pone `atasco` a 0, y `seguir_quieto` solo cuenta con DASH pulsado). Se quedaba delante del rival dando
        // pasos adelante hasta que este se movía. Dos segundos sin salir de su radio: la acción acaba y vuelve a pensar
        let p = self.m.yo.pos;
        if self.sflags & 0x02 != 0 && largo(resta(p, self.plantado.0)) < self.m.yo.radio {
            self.plantado.1 += 1;
            if self.plantado.1 > 60 {
                self.plantado.1 = 0;
                self.fase = 3;
            }
        } else {
            self.plantado = (p, 0);
        }
    }

    /// Fase 3, BtlAiMove_End (btl_ai_mgr.c:718).
    fn mover_fin(&mut self) {
        let estado = self.anim_yo();
        let cls = self.clase_yo();
        self.mando_limpiar(true);
        if cls == 10 {
            self.mando(0, B_DASH, 0, 0, 0.0, 0.0);
        }
        if (0x1F..0x23).contains(&estado) {
            self.mando(B_SUBIR, 0, 0, 0, 0.0, 0.0);
        }
        if cls == 0 {
            self.prof -= 1;
        }
    }

    // ===================================================================================== acciones de ataque

    /// BtlAiAtk_Reset (btl_ai_act.c:291).
    fn atk_reiniciar(&mut self) {
        self.a_mant = 0;
        self.a_puls = 0;
        self.a_carga = 0.0;
        self.a_estado = self.anim_yo();
        self.a_flags &= !7;
        self.a_espera = 15;
        self.a_ocioso = 15;
    }

    /// BtlAiAtk_RollCharge (btl_ai_act.c:304). El rival es el jugador (sin IA): su atk.oppKind es 0.
    fn atk_tirar_carga(&mut self, base: i8, rango: i8) -> f32 {
        const P: [i32; 5] = [10, 20, 30, 40, 50];
        let tirada = self.azar.rango(100);
        let thr = P[self.nivel6()];
        if tirada < thr {
            base as f32 * 0.1
        } else if rango != 0 {
            self.azar.rango(rango as i32) as f32 * 0.1
        } else {
            0.0
        }
    }

    /// BtlAiAtk_SetInput (btl_ai_act.c:339): una de las nueve entradas de ataque, solo en un paso del combo
    /// (0x37..0x3A, 0x3C..0x3F) o en 0x1B.
    fn atk_entrada(&mut self, kind: u32) {
        let accion = self.m.yo.accion;
        let estado = self.anim_yo() as i32;
        let bit = (self.param[0] & 1) as usize;
        let mut fila = 0usize;
        if (0x37..0x3B).contains(&estado) || (0x3C..0x40).contains(&estado) {
            let n = if estado < 0x3C { estado - 0x37 } else { estado - 0x3C } as usize;
            fila = self.m.yo.param84[n.min(4)] as usize;
        } else if estado == 0x1B {
            if kind == 0 {
                fila = if accion == 0x1F { self.m.yo.param8a[3] / 2 } else { self.m.yo.param8a[0] / 2 } as usize;
            }
        } else {
            return;
        }
        let f = |i: usize| FILAS_CARGA[i & 7];
        match kind {
            0 => {
                let r = f(fila);
                self.a_carga = self.atk_tirar_carga(r[bit], r[2]);
                if self.a_carga != 0.0 {
                    self.a_mant |= B_BLAST;
                } else {
                    self.a_puls |= B_BLAST;
                }
            }
            1 | 2 => {
                let r = f(0);
                let t = self.atk_tirar_carga(r[bit], r[2]);
                self.a_carga = t;
                self.a_mant |= if kind == 1 { B_ARRIBA } else { B_ABAJO };
                if t == 0.0 {
                    self.a_puls |= B_BLAST;
                } else {
                    self.a_mant |= B_BLAST;
                }
            }
            3 => {
                let r = f(6);
                self.a_carga = self.atk_tirar_carga(r[bit], r[2]);
                if self.a_carga == 0.0 {
                    self.a_carga = 0.1;
                }
                self.a_mant |= B_RUSH;
                let d = self.azar.rango(4);
                self.a_mant |= 1 << (d + 4);
            }
            4 => self.a_mant |= B_GUARDIA,
            5 => {
                self.a_puls |= B_GUARDIA;
                self.a_mant |= if self.azar.rango(2) == 0 { B_IZQ } else { B_DER };
            }
            6 => self.a_puls |= B_DASH,
            7 => {
                self.a_flags |= 1;
                self.a_mant |= B_ARRIBA;
                self.a_puls |= B_DASH;
            }
            8 => {
                self.a_puls |= B_DASH;
                self.a_mant |= if self.azar.rango(2) == 0 { B_IZQ } else { B_DER };
            }
            _ => {}
        }
    }

    /// BtlAiAtk_PickOption (btl_ai_act.c:416): una tirada contra las 11 tasas por nivel de la fila del paso del combo.
    fn atk_elegir(&mut self, lo: usize, hi: usize) -> bool {
        let estado = self.anim_yo() as i32;
        let paso = if estado < 0x3C { estado - 0x37 } else { estado - 0x3C };
        let tirada = self.azar.rango(100) + 1;
        let o = (paso.max(0) * 12) as usize;
        let mut suma = 0;
        for i in 0..11 {
            suma += self.esc(self.ps8(lo + o + i), self.ps8(hi + o + i));
            if suma >= tirada {
                match i {
                    0 => self.atk_entrada(0),
                    1 => self.atk_entrada(1),
                    2 => self.atk_entrada(2),
                    3 => {}
                    4 => self.atk_entrada(3),
                    5 => {}
                    6 => self.atk_entrada(5),
                    7 => {
                        if self.situacion & (1 << 61) != 0 {
                            self.atk_entrada(3);
                        } else {
                            self.atk_entrada(6);
                        }
                    }
                    8 => self.atk_entrada(7),
                    9 => self.atk_entrada(8),
                    _ => self.a_flags |= 2,
                }
                return true;
            }
        }
        false
    }

    /// BtlAiAtk_PickLastStep (btl_ai_act.c:501): quinto golpe del combo, remate (acción 0x21) o DASH.
    fn atk_ultimo(&mut self, lo: usize, hi: usize) {
        let tirada = self.azar.rango(100) + 1;
        let mut suma = self.esc(self.ps8(lo), self.ps8(hi));
        if suma >= tirada {
            self.fase = 0;
            self.pila[0] = super::Entrada { id: 0x21, arg: 0 };
            self.prof = 1;
            return;
        }
        suma += self.esc(self.ps8(lo + 1), self.ps8(hi + 1));
        if suma >= tirada {
            self.a_puls |= B_DASH;
        }
    }

    /// Acción 0x19 (combo), BtlAiCombo_Dispatch (btl_ai_act.c:647): fin con IsInterrupted o fuera de la distancia
    /// cercana.
    fn combo_despachar(&mut self) {
        if self.interrumpida(self.tope().id) {
            self.fase = 3;
        }
        if self.rango_distancia() != 0 {
            self.fase = 3;
        }
        match self.fase {
            0 => {
                // BtlAiCombo_Init: pulsa RUSH hasta la clase 13 / 14
                self.mando(0, B_RUSH, 0, 0, 0.0, 0.0);
                if (13..15).contains(&self.clase_yo()) {
                    self.fase = 1;
                    self.combo_empezar();
                }
            }
            1 => self.combo_empezar(),
            2 => self.atk_correr(),
            _ => self.atk_fin(),
        }
    }

    /// BtlAiCombo_Start (btl_ai_act.c:540).
    fn combo_empezar(&mut self) {
        let c0 = self.clase_yo();
        let c1 = self.clase(self.m.rival.anim);
        let estado = self.anim_yo() as i32;
        let paso = if estado < 0x3C { estado - 0x37 } else { estado - 0x3C };
        self.atk_reiniciar();
        self.a_rival = 0;
        if !(13..15).contains(&(c0 as u8 as i32)) {
            self.fase = 3;
            self.atk_fin();
            return;
        }
        if paso == 4 {
            if c0 == 13 {
                self.atk_ultimo(0x44, 0x13C);
            }
            if self.pila[0].id == 0x21 {
                return;
            }
        } else {
            let elegido = if c1 == 0x1A {
                self.a_rival = 2;
                self.atk_elegir(0x88, 0x180)
            } else if (13..15).contains(&(c1 as u8 as i32)) {
                self.a_rival = 1;
                self.atk_elegir(0xB8, 0x1B0)
            } else if c0 == 13 {
                self.atk_elegir(0x14, 0x10C)
            } else if c0 == 14 {
                self.atk_elegir(0x50, 0x148)
            } else {
                false
            };
            if !elegido {
                self.a_puls |= B_RUSH;
            }
        }
        self.fase = 2;
        self.mando_limpiar(false);
    }

    /// BtlAiAtk_Run (btl_ai_act.c:590): manda la entrada elegida hasta que cambia la animación (15 cuadros como mucho)
    /// y mantiene RUSH / BLAST hasta la carga tirada.
    fn atk_correr(&mut self) {
        let estado = self.anim_yo();
        let cargado = self.m.yo.carga;
        let id = self.tope().id;
        let cls = self.clase_yo();
        self.mando_limpiar(true);
        if self.a_flags & 2 != 0 {
            if cls != 0 {
                return;
            }
            self.a_ocioso -= 1;
            if self.a_ocioso >= 0 {
                return;
            }
            self.fase = 3;
            return;
        }
        if estado != self.a_estado {
            if self.a_mant & (B_BLAST | B_RUSH) != 0 {
                if self.a_carga <= cargado || cls == 0 {
                    self.a_mant = 0;
                }
                if cls == 8 {
                    self.fase = 3;
                }
            } else if self.a_flags & 1 != 0 {
                if cls == 11 {
                    self.fase = 3;
                }
            } else {
                self.fase = if id == 0x1A { 3 } else { 1 };
                return;
            }
        } else if self.a_espera > 0 {
            self.a_espera -= 1;
        } else {
            self.fase = 3;
        }
        let (m, p) = (self.a_mant, self.a_puls);
        self.mando(m, p, 0, 0, 0.0, 0.0);
    }

    /// BtlAiAtk_End (btl_ai_act.c:639).
    fn atk_fin(&mut self) {
        self.prof = 0;
        self.fase = 0;
    }

    /// Acción 0x1A (continuación del paso adelante), BtlAiFollow_Dispatch (btl_ai_act.c:750).
    fn seguir_despachar(&mut self) {
        if self.interrumpida(self.tope().id) {
            self.fase = 3;
        }
        match self.fase {
            0 => {
                self.fase = 1;
                self.seguir_empezar();
            }
            1 => self.seguir_empezar(),
            2 => self.atk_correr(),
            _ => {
                // BtlAiFollow_End: fuera de la clase 11, a la acción 0x19 (con la cadena) o se vacía la pila
                if self.clase_yo() != 11 {
                    if self.a_flags & 4 != 0 {
                        self.fase = 0;
                        self.pila[0] = super::Entrada { id: 0x19, arg: 0 };
                        self.prof = 1;
                    } else {
                        self.prof = 0;
                        self.fase = 0;
                    }
                }
            }
        }
    }

    /// BtlAiFollow_Start (btl_ai_act.c:668).
    fn seguir_empezar(&mut self) {
        let tirada = self.azar.rango(100) + 1;
        let accion = self.m.yo.accion;
        let dir = self.azar.rango(3);
        let (lo, hi) = if accion == 0x1F { (0x48, 0x140) } else { (0x80, 0x178) };
        self.atk_reiniciar();
        self.fase = 2;
        self.mando_limpiar(false);
        let mut suma = 0;
        for i in 0..5 {
            suma += self.esc(self.ps8(lo + i), self.ps8(hi + i));
            if suma >= tirada {
                match i {
                    0 | 4 => self.atk_entrada(0),
                    1 => self.atk_entrada(1),
                    2 => self.atk_entrada(2),
                    _ => {
                        self.a_puls |= B_RUSH;
                        if accion == 0x1F {
                            match dir {
                                0 => self.a_mant |= B_ARRIBA,
                                1 => self.a_mant |= B_ABAJO,
                                _ => {}
                            }
                            self.a_flags |= 4;
                        }
                    }
                }
                return;
            }
        }
        self.a_puls |= B_RUSH;
    }

    /// Acción 0x36 (ki blasts), BtlAiAct36_Dispatch (btl_ai_act.c:814).
    fn act36_despachar(&mut self) {
        if self.interrumpida(self.tope().id) {
            self.fase = 3;
        }
        match self.fase {
            0 => {
                // BtlAiAct36_Init: pulsa BLAST; acaba sin la marca 0xAE (bit 0x1000 de +0x1288); empieza en la
                // clase 0x12
                let cls = self.clase_yo();
                let w = self.m.yo.marcas;
                self.mando(0, B_BLAST, 0, 0, 0.0, 0.0);
                if w & 0x1000 == 0 {
                    self.fase = 3;
                } else if cls == 0x12 {
                    self.fase = 1;
                    self.act36_empezar();
                }
            }
            1 => self.act36_empezar(),
            2 => self.atk_correr(),
            _ => self.atk_fin(),
        }
    }

    /// BtlAiAct36_Start (btl_ai_act.c:779).
    fn act36_empezar(&mut self) {
        let tirada = self.azar.rango(100) + 1;
        let bit = (self.param[0] & 2 != 0) as usize;
        let fila = (self.m.yo.kb_serie.max(0) * 2) as usize;
        let (lo, hi) = (fila + 0xE6, fila + 0x1DE);
        let puede = self.m.yo.kb_sitio;
        let puede_b = self.m.yo.kb_sitio_b;
        let w = self.m.yo.marcas;
        self.atk_reiniciar();
        self.fase = 2;
        self.mando_limpiar(false);
        if self.esc(self.ps8(lo), self.ps8(hi)) < tirada || (puede == 0 && puede_b == 0) {
            self.fase = 3;
        } else if self.esc(self.ps8(lo + 1), self.ps8(hi + 1)) >= tirada && puede_b != 0 && w & 0x2000 != 0 {
            let r = FILAS_CARGA[6];
            self.a_carga = self.atk_tirar_carga(r[bit], r[2]);
            self.a_mant |= B_BLAST;
        } else if puede == 0 || w & 0x1000 == 0 {
            self.fase = 3;
        } else {
            self.a_puls |= B_BLAST;
        }
    }
}

/// El stick que lleva hacia la dirección `d` (x / z del juego = x / z del port) con la cámara `cy` de la batalla del
/// oponente: la inversa de `Batalla::paso` (dirección = adelante de la cámara × −sy + derecha × sx).
fn stick_hacia(cy: f32, d: [f32; 3]) -> (f32, f32) {
    let fw = [crate::batalla::sin(cy), crate::batalla::cos(cy)];
    let rt = [-fw[1], fw[0]];
    (d[0] * rt[0] + d[2] * rt[1], -(d[0] * fw[0] + d[2] * fw[1]))
}
