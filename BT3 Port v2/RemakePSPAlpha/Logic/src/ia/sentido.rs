//! BtlAiSense_* (src/battle/btl_ai_act.c:823..1725): la palabra de situación de 64 bits del lado con IA, rehecha en
//! cada cuadro antes de las reglas. Sin azar. Los números de bit son los grupos de situación de las reglas.

use super::{largo, normal, punto, resta, Ia, Luchador};

/// BtlAiSense_IsBehindOpponent con `a` como el lado de la función: el rival de `a` (`b`) mira hacia donde está, de
/// `a` hacia `b`, es decir, `a` está a la espalda de `b` (btl_ai_act.c:947).
pub(crate) fn detras(a: &Luchador, b: &Luchador) -> bool {
    let cara = normal([crate::batalla::sin(b.yaw), 0.0, crate::batalla::cos(b.yaw)]);
    let mut v = resta(b.pos, a.pos);
    v[1] = 0.0;
    punto(cara, normal(v)) > 0.0
}

impl Ia {
    /// BtlAiSense_GetRange (btl_ai_act.c:824): 0 cerca, 1 media, 2 lejos, −1 sin sentir.
    pub(crate) fn rango_distancia(&self) -> i32 {
        let f = self.situacion;
        if f & 0x10 != 0 {
            0
        } else if f & 0x20 != 0 {
            1
        } else if f & 0x40 != 0 {
            2
        } else {
            -1
        }
    }

    /// BtlAiSense_CheckBit56 (src/battle/btl_ai_act.c:842): transformarse se puede y se quiere. Fuera de
    /// BtlCharApi_GetUnk1290 (solo en el modo historia: 0 aquí): no durante las 600 actualizaciones siguientes a un
    /// cambio de forma (BtlCharApi_IsChangingForm: acciones 0xEC..0xF2, `Luchador::cambia_forma`) y solo con la vida
    /// en o por debajo del porcentaje del nivel (bytes 0xF / 0x107 de los parámetros de IA); después,
    /// BtlCharApi_CanTransform, un coste distinto de 0 (BtlCharApi_GetTransformCost) y las barras para pagarlo
    /// (BtlSide_GetBlast).
    pub(crate) fn bit56(&mut self) -> bool {
        let yo = self.m.yo;
        let coste = self.coste_transformacion();
        let barras = yo.blast;
        let ratio = yo.vida as f32 / (yo.vida_max.max(1)) as f32;
        let limite = self.esc(self.ps8(0xF), self.ps8(0x107));
        if yo.cambia_forma {
            self.t18 = 600;
            return false;
        }
        self.t18 -= 1;
        if self.t18 > 0 {
            return false;
        }
        self.t18 = -1;
        if (limite as f32) < ratio * 100.0 {
            return false;
        }
        if !self.puede_transformarse() {
            return false;
        }
        if coste == 0 {
            return false;
        }
        barras >= coste
    }

    /// BtlCharApi_CanTransform (src/battle/btl_capi_b.c:491): la ranura por defecto (BtlParam_GetUnkAC; < 0 no) pasa
    /// BtlAct_CanTransform(chr, ranura, needBlast 1, needAllowed 1) (src/battle/btl_act_j.c:194): ranura < 4, destino
    /// posible (`Formas::posible`) y BtlMember_HasBlast(coste).
    pub(crate) fn puede_transformarse(&self) -> bool {
        let f = self.m.yo.formas;
        if f.defecto < 0 || f.defecto >= 4 {
            return false;
        }
        let r = f.defecto as usize;
        f.posible[r] && self.m.yo.blast >= f.coste[r]
    }

    /// BtlCharApi_GetTransformCost (src/battle/btl_capi_b.c:562): el coste de la ranura por defecto si tiene alguna
    /// ranura (BtlParam_CountSlots != 0) y la ranura por defecto no es −1; si no, 0.
    pub(crate) fn coste_transformacion(&self) -> i32 {
        let f = self.m.yo.formas;
        if f.n == 0 || f.defecto == -1 {
            return 0;
        }
        f.coste.get(f.defecto as usize).copied().unwrap_or(0)
    }

    /// BtlCharApi_PickTransformSlot (src/battle/btl_capi_b.c:618): una ranura que el lado puede pagar (la 3 cuenta
    /// también con coste 0, y entonces sale con el 2 %); −1 ninguna. Tira siempre Rand_Range(100) y Rand_Range(2) con
    /// dos candidatas sin la 3. No mira el destino: una ranura sin destino (+0x98 = 0xFF) con coste también sale, y
    /// la entrada que pulsa la acción 0x58 no hace nada (BtlAct_CheckTransformInput la rechaza).
    pub(crate) fn elegir_transformacion(&mut self) -> i32 {
        let f = self.m.yo.formas;
        let barras = self.m.yo.blast;
        let r = self.azar.rango(100);
        let mut lista = [0i32; 4];
        let mut n = 0;
        let mut con3 = false;
        for i in 0..4 {
            let coste = f.coste[i];
            if coste == 0 && i != 3 {
                continue;
            }
            if barras < coste {
                continue;
            }
            lista[n] = i as i32;
            if i == 3 {
                con3 = true;
            }
            n += 1;
        }
        match n {
            1 => lista[0],
            2 => {
                if con3 {
                    if r < 2 { 3 } else { lista[0] }
                } else {
                    lista[self.azar.rango(2) as usize]
                }
            }
            3 => {
                if con3 {
                    if r < 2 {
                        3
                    } else if r < 60 {
                        lista[0]
                    } else {
                        lista[1]
                    }
                } else if r < 60 {
                    lista[0]
                } else if r < 90 {
                    lista[1]
                } else {
                    lista[2]
                }
            }
            4 if con3 => {
                if r < 2 {
                    3
                } else if r < 60 {
                    lista[0]
                } else if r < 90 {
                    lista[1]
                } else {
                    lista[2]
                }
            }
            _ => -1,
        }
    }

    /// BtlAiSense_CheckBit57 (btl_ai_act.c:876): fusionarse se puede y se quiere: no durante las 600 actualizaciones siguientes a
    /// un cambio de forma (la cuenta solo baja si puede, BtlCharApi_CanFuse) y con la vida en o por debajo del porcentaje del nivel
    /// más 20.
    fn bit57(&mut self) -> bool {
        let yo = self.m.yo;
        let limite = self.esc(self.ps8(0xF), self.ps8(0x107)) + 20;
        if yo.cambia_forma {
            self.t1c = 600;
            return false;
        }
        if !(0..3).any(|i| yo.formas.fu_posible[i] && yo.blast >= yo.formas.fu_coste[i]) {
            return false;
        }
        self.t1c -= 1;
        if self.t1c > 0 {
            return false;
        }
        self.t1c = -1;
        limite as f32 >= yo.vida as f32 / yo.vida_max.max(1) as f32 * 100.0
    }

    /// BtlCharApi_PickFusionSlot (btl_capi_b.c:581): una de las que el lado puede pagar, la única, una de dos al azar o, de tres, la
    /// 0 / 1 / 2 con el 35 / 20 / 45 %; −1 ninguna. Tira siempre Rand_Range(100). Tampoco mira si hay compañero.
    pub(crate) fn elegir_fusion(&mut self) -> i32 {
        let (f, barras) = (self.m.yo.formas, self.m.yo.blast);
        let r = self.azar.rango(100);
        let mut lista = [0i32; 3];
        let mut n = 0;
        for i in (0..3).filter(|&i| f.fu_coste[i] != 0 && barras >= f.fu_coste[i]) {
            lista[n] = i as i32;
            n += 1;
        }
        match n {
            0 => -1,
            1 => lista[0],
            2 => lista[self.azar.rango(2) as usize],
            _ => if r < 35 { 0 } else if r < 55 { 1 } else { 2 },
        }
    }

    /// BtlAiSense_CheckBit58 (btl_ai_act.c:901): cambiar de miembro del equipo, si puede y le falta bastante vida (70 puntos) y ki (30)
    /// para el umbral de su tipo y su nivel.
    fn bit58(&mut self) -> bool {
        let yo = self.m.yo;
        let limite = self.esc(self.pu8(0x2AD), self.pu8(0x56D));
        if yo.potenciado || !yo.reserva.puede {
            return false;
        }
        self.t20 -= 1;
        if self.t20 > 0 {
            return false;
        }
        self.t20 = -1;
        let falta = |v: f32, max: f32, puntos: f32| ((1.0 - v / max) * puntos) as i32;
        falta(yo.vida as f32, yo.vida_max.max(1) as f32, 70.0) + falta(yo.ki as f32, 100000.0, 30.0) >= limite
    }

    /// BtlAiPick_SwitchMember (btl_ai_seq.c:646): a quién llama. Los que siguen, por vida × 0,7 + ki × 0,3; el mejor de dos con el
    /// 60 %, de tres con el 50 / 35 / 15 y de cuatro con el 40 / 30 / 30. Tira siempre Rand_Range(100). Devuelve (él, ¿es el único?).
    pub(crate) fn elegir_relevo(&mut self) -> (i32, bool) {
        let r = self.azar.rango(100);
        let e = self.m.yo.reserva;
        let mut l = [(0i32, 0i32); 5];
        let mut n = 0;
        for i in (0..e.n.min(5)).filter(|&i| i != e.activo && e.m[i].0 != 0) {
            l[n] = ((e.m[i].0 as f32 * 0.7) as i32 + (e.m[i].1 as f32 * 0.3) as i32, i as i32);
            n += 1;
        }
        if n == 1 {
            return (l[0].1, true);
        }
        // (de burbuja, como el juego: los empates no se cruzan)
        for i in 0..n.saturating_sub(1) {
            for j in (i + 1..n).rev() {
                if l[j].0 > l[j - 1].0 {
                    l.swap(j, j - 1);
                }
            }
        }
        let k = match n {
            2 => (r >= 60) as usize,
            3 => (r >= 50) as usize + (r >= 85) as usize,
            4 => (r >= 40) as usize + (r >= 70) as usize,
            _ => return (0, false),
        };
        (l[k].1, false)
    }

    /// BtlAiSense_CheckBit32 (btl_ai_act.c:975): la técnica del rival se puede responder ya.
    fn bit32(&self) -> bool {
        let r = self.m.rival;
        let (tipo, progreso) = match r.tecnica {
            Some(t) => (t.tipo, t.progreso),
            None => (-1, -1.0),
        };
        let atributo = 0u32; // BtlCharApi_GetAttackAttr del rival: el port no lleva atributos de ataque en técnicas
        if (1..=2).contains(&tipo) || tipo == 5 {
            if self.m.yo.radio + r.rapidez < self.dist {
                return false;
            }
        } else if (3..=4).contains(&tipo) || tipo == 6 {
            if self.disparo_llega(2) == -1 {
                return false;
            }
        } else if r.habilidad_tipo == 0 {
            // GetOppMoveKind == 0
            if self.disparo_llega(3) == -1 {
                return false;
            }
        } else {
            if atributo & 1 == 0 {
                return false;
            }
            if !(1.0..3.0).contains(&progreso) {
                return false;
            }
        }
        let listo = self.m.yo.t106c < -29;
        listo && self.reacc & 0x40 == 0
    }

    /// BtlCharApi_FindIncomingBlast (btl_capi_b.c:228) para este lado: el primer disparo del rival que le llega y no
    /// se marcó como visto; modo 1 devuelve la clase (0 tipos 0 / 4 / 8, si no 1: el bit 0 de los flags del golpe del
    /// ki blast no se lleva en el port).
    pub(crate) fn disparo_llega(&self, modo: i32) -> i32 {
        for (i, q) in self.m.disparos.iter().enumerate() {
            if !q.vivo || self.vistos & (1 << i) != 0 {
                continue;
            }
            if (modo < 2) == q.tecnica {
                continue;
            }
            let llega = if modo < 2 { q.llega5 } else { q.llega19 };
            if !llega {
                continue;
            }
            if modo != 1 {
                return i as i32;
            }
            return if q.normal { 0 } else { 1 };
        }
        -1
    }

    /// BtlAiSense_CheckAct10 (btl_ai_act.c:1025).
    fn act10(&self) -> i32 {
        if self.prof == 0 || self.pila[0].id != 10 {
            return 0;
        }
        if self.d24 * 0.5 > self.dist && self.dist > self.mdist[1] {
            return 2;
        }
        1
    }

    /// BtlAiSense_Basic (btl_ai_act.c:1042).
    fn basico(&mut self) {
        let yo = self.m.yo;
        let ratio = yo.ki as f32 / 100000.0;
        let cls = self.clase(yo.anim);
        let mut f = self.situacion;
        if self.m.estado == 3 {
            f |= 2;
        } else if self.m.estado == 2 {
            f |= 4;
        }
        if !yo.fijado {
            f |= 8;
        }
        if self.mdist[1] + yo.radio * 2.0 > self.dist {
            f |= 0x10;
        } else if self.mdist[2] + yo.radio * 2.0 > self.dist {
            f |= 0x20;
        } else {
            f |= 0x40;
        }
        self.reacc |= 1;
        self.situacion = f;
        if detras(&self.m.yo, &self.m.rival) && self.situacion & 0x10 != 0 {
            self.reacc &= !1;
        }
        let mut f = self.situacion;
        if ratio * 100.0 < 20.0 {
            f |= 1 << 55;
        } else if ratio * 100.0 < 60.0 {
            f |= 1 << 54;
        } else if ratio * 100.0 < 100.0 {
            f |= 1 << 53;
        } else {
            f |= 1 << 52;
        }
        self.situacion = f;
        if self.bit56() {
            self.situacion |= 1 << 56;
        }
        if self.bit57() {
            self.situacion |= 1 << 57;
        }
        if self.bit58() {
            self.situacion |= 1 << 58;
        }
        // bit 60: BtlCharApi_GetArmorBreakLevel >= 4 (ningún ataque 0..4 rompe la armadura del rival). Sin las
        // habilidades de armadura del port, el nivel es el de los flags 4 / 8 de los parámetros, que ningún
        // personaje del combate espejo cambia: 0 -> el primer ataque basta.
        // bit 61: el byte +2 de los parámetros del rival vale 4
        if self.m.rival.param2 == 4 {
            self.situacion |= 1 << 61;
        }
        if cls == 0x20 {
            self.situacion |= 0x20_0000;
        }
        // BtlCharApi_IsInClashA (acciones 0x130..0x132, el choque de rayos)
        if self.m.yo.en_rayos {
            self.situacion |= 0x40_0000;
        }
        if self.sflags & 0x80 != 0 {
            self.situacion |= 1 << 59;
        }
        if self.bit32() {
            self.situacion |= 1 << 32;
        }
        // BtlAiSense_CheckSwitch, bit 27: el aviso de su técnica, si no ha tirado ya por él
        if self.m.yo.aviso != 0 && self.reacc & 0x1_0000 == 0 {
            self.situacion |= 1 << 27;
        }
        let r = self.act10();
        if r > 0 {
            if r == 2 {
                self.situacion |= 1 << 63;
            }
            self.reacc |= 8;
        }
    }

    /// BtlAiSense_IsBusy (btl_ai_act.c:1139).
    fn ocupado(&mut self) -> bool {
        let yo = self.m.yo;
        let d = self.dd();
        if d.flags_estado(yo.anim) & 1 != 0 {
            return true;
        }
        let cls = d.clase(yo.anim) - 15;
        if (0..3).contains(&cls) {
            // CheckUnkCAC propio == 1
            if yo.ataque_vivo {
                self.abajo_t = 4;
                return true;
            }
            self.abajo_t -= 1;
            if self.abajo_t > 0 {
                return true;
            }
            self.abajo_t = 0;
        }
        false
    }

    /// BtlAiSense_Reactions (btl_ai_act.c:1488).
    fn reacciones(&mut self) {
        let yo = self.m.yo;
        let riv = self.m.rival;
        let c0 = self.clase(yo.anim);
        let c1 = self.clase(riv.anim);
        let w = yo.marcas;
        let base = self.pila[0].id;
        // bit 51: flag 0xBE; bit 50: aturdido (+0xFE0)
        if yo.fbe {
            if base != 0x52 {
                self.situacion |= 1 << 51;
            }
            return;
        }
        if yo.aturdido != 0 {
            if base != 0x51 {
                self.situacion |= 1 << 50;
            }
            return;
        }
        if c0 == 2 && !(self.prof > 0 && base == 0x55) {
            self.situacion |= 1 << 42;
        }
        if c0 == 4 && self.reacc & 0x20000 == 0 {
            self.situacion |= 1 << 48;
        }
        // bit 49 (BtlAiSense_CheckBit49): clase 6 y la acción de abajo no es 0x50
        if c0 == 6 && (self.prof == 0 || base != 0x50) {
            self.situacion |= 1 << 49;
        }
        // bit 43 (CheckBit43): marca 0x25 sin 0x26 / 0x28 / 0xD7 y el bit de reacción 0x80000
        if w & 0x200_0000_0000 != 0 && w & 0x1C00_0000_0000 == 0 && self.reacc & 0x80000 != 0 {
            self.situacion |= 1 << 43;
        }
        if (1..8).contains(&c0) {
            self.sflags &= !0x80;
        }
        if self.bit40() {
            self.situacion |= 1 << 40;
        }
        // bit 41 (CheckBit41): el rival a la espalda, dentro de dist[1], abajo ninguna de 6 / 0x5C / 0x50
        if detras(&riv, &yo) && !(self.mdist[1] < self.dist)
            && !(self.prof > 0 && (base == 6 || base == 0x5C || base == 0x50))
        {
            self.situacion |= 1 << 41;
        }
        // bit 28 (CheckBit28): cerca, clase propia fuera de 13..23, el rival en 13..17 sin darle la espalda,
        // IsUnkCACPaired propio, reacción 0x20 sin poner
        if self.situacion & 0x10 != 0 && !(13..24).contains(&(c0 as u8 as i32)) && !detras(&riv, &yo)
            && (13..18).contains(&(c1 as u8 as i32)) && yo.ataque_hecho && self.reacc & 0x20 == 0
        {
            self.situacion |= 1 << 28;
            self.reacc |= 2;
        }
        // bit 29 (CheckBit29): cerca, el rival en 15..17, reacción 0x200 sin poner
        if self.reacc & 0x200 == 0 && (15..18).contains(&c1) && self.situacion & 0x10 != 0 {
            self.situacion |= 1 << 29;
            self.reacc |= 0x200;
            self.clase_rival = c1;
        }
        if self.disparo_llega(0) != -1 {
            self.situacion |= 1 << 30;
        }
        // bit 35 (CheckBit35): técnica del rival con tipo, progreso conocido y <= 1, +0x1070 == −30
        if let Some(t) = riv.tecnica {
            if t.tipo != 0 && self.reacc & 0x400 == 0 && t.progreso != -1.0 && yo.t1070 == -30 && !(1.0 < t.progreso) {
                self.situacion |= 1 << 35;
            }
        }
        // bit 31 (CheckBit31)
        if self.bit31() {
            self.situacion |= 1 << 31;
        }
        if self.reacc & 0x8000 == 0 {
            if w & 0x400_0000_0000 != 0 {
                self.situacion |= 1 << 46;
            }
            if w & 0x800_0000_0000 != 0 {
                self.situacion |= 1 << 47;
            }
        }
        if w & 0x1000_0000_0000 != 0 && self.reacc & 0x4000 == 0 {
            let id = if self.prof > 0 { self.tope().id } else { 0 };
            if !(0x53..0x55).contains(&id) {
                self.situacion |= 1 << 45;
            }
        }
        // bit 33 (CheckBit33): marca 0x24
        if w & 0x2000_0000_0000 != 0 && self.reacc & 0x100 == 0 {
            self.situacion |= 1 << 33;
        }
        // bit 34 (CheckBit34): clase propia 0x1A, el rival en un paso del combo, sin la acción 0x47: flag 0x66
        let paso = if riv.anim < 0x3C { riv.anim as i32 - 0x37 } else { riv.anim as i32 - 0x3C };
        if c0 == 0x1A && (0..4).contains(&paso) && !(self.prof != 0 && self.tope().id == 0x47) && yo.f66 {
            self.situacion |= 1 << 34;
        }
        if (1..7).contains(&(c0 as u8 as i32)) {
            self.situacion |= 1 << 44;
        }
        if let Some(t) = riv.tecnica {
            // bits 36 / 37 / 38: tipo 1-2 / 3 / 0
            if (1..=2).contains(&t.tipo) && self.reacc & 0x800 == 0 {
                self.situacion |= 1 << 36;
            }
            if t.tipo == 3 && self.reacc & 0x1000 == 0 {
                if self.reacc & 8 != 0 {
                    self.situacion |= 1 << 62;
                }
                self.situacion |= 1 << 37;
            }
            if t.tipo == 0 && self.reacc & 0x2000 == 0 {
                self.situacion |= 1 << 38;
            }
            // bit 39: IsOppSkillFlag4 y el bit 1 de los flags propios (+0x10)
            if (t.flags >> 2) & 1 != 0 && yo.param_flags & 2 != 0 {
                self.situacion |= 1 << 39;
            }
        }
    }

    /// BtlAiSense_CheckBit40 (btl_ai_act.c:1221).
    fn bit40(&mut self) -> bool {
        let riv = self.m.rival;
        let yo = self.m.yo;
        let cls = self.clase(riv.anim);
        if !riv.potenciado || !detras(&riv, &yo) || !(13..15).contains(&cls) {
            self.reacc &= !0x10;
            return false;
        }
        if yo.marcas & 0x4000_0000_0000 == 0 || self.reacc & 0x10 != 0 {
            return false;
        }
        if self.reacc & 0x10_0000 != 0 {
            if self.accion_rival == riv.anim {
                return false;
            }
            self.reacc &= !0x10_0000;
        }
        !(self.prof > 0 && self.pila[0].id == 0x5C)
    }

    /// BtlAiSense_CheckBit31 (btl_ai_act.c:1361).
    fn bit31(&self) -> bool {
        let riv = self.m.rival;
        let (tipo, progreso) = match riv.tecnica {
            Some(t) => (t.tipo, t.progreso),
            None => (-1, -1.0),
        };
        // GetOppSkillKind == 0 (sin técnica devuelve −1, que también entra aquí: !kind es falso solo con 0)
        if tipo == 0 {
            if progreso < 0.0 || 1.0 < progreso {
                return false;
            }
        } else {
            if self.clase(riv.anim) != 0x18 || !(1.0..3.0).contains(&progreso) {
                return false;
            }
        }
        self.reacc & 0x80 == 0
    }

    /// BtlAiSense_IsSteep (btl_ai_act.c:1602).
    fn empinado(&self) -> bool {
        let a = self.m.yo.pos;
        let b = self.m.rival.pos;
        let d = largo(resta(b, a));
        if d < 30.0 {
            return false;
        }
        let ang = -crate::batalla::atan2(b[1] - a[1], d);
        if ang < 0.0 { !(-0.7 < ang) } else { !(ang < 0.7) }
    }

    /// BtlAiSense_Derived (btl_ai_act.c:1626).
    fn derivados(&mut self) {
        let yo = self.m.yo;
        let riv = self.m.rival;
        let c0 = self.clase(yo.anim);
        let c1 = self.clase(riv.anim);
        let mut f = self.situacion;
        if self.reacc & 1 != 0 {
            f |= 0x2000;
        } else {
            f |= 0x4000;
        }
        if yo.potenciado {
            f |= 0x8000;
        }
        if f & 0x10 != 0 {
            f |= 0x80;
            if f & 0x8000 != 0 {
                f |= 0x400;
            }
        } else if f & 0x20 != 0 {
            f |= 0x100;
            if f & 0x8000 != 0 {
                f |= 0x800;
            }
        } else if f & 0x40 != 0 {
            f |= 0x200;
            if f & 0x8000 != 0 {
                f |= 0x1000;
            }
        }
        self.situacion = f;
        if self.empinado() {
            self.situacion |= 0x80_0000;
        }
        if self.m.vista & 1 != 0 {
            self.situacion |= 0x100_0000;
        }
        if yo.marcas & 0x3F_B008_09FF != 0 {
            self.situacion |= 0x200_0000;
        }
        if c1 == 6 || riv.aturdido > 0 {
            self.situacion |= 0x1_0000;
        }
        if (3..8).contains(&(c1 as u8 as i32)) && c1 != 6 {
            if self.reacc & 4 != 0 {
                self.situacion |= 0x4_0000;
            } else {
                self.situacion |= 0x2_0000;
            }
        } else {
            self.reacc &= !4;
        }
        if self.situacion & 0x40 != 0 && (c1 == 7 || c1 == 2) {
            self.situacion |= 0x8_0000;
        }
        if self.situacion & 0x30 != 0 && (c1 == 2 || c1 == 5) {
            self.situacion |= 0x10_0000;
        }
        if c0 == 11 {
            self.situacion |= 0x400_0000;
        }
    }

    /// BtlAiSense_Update (btl_ai_act.c:1700): reacciones 0, 1 y 3 a cero; las 5..20 también si la clase del rival
    /// no es la guardada; los pasos tercero y cuarto se saltan mientras BtlAiSense_IsBusy.
    pub(crate) fn sentir(&mut self) {
        let cls = self.clase(self.m.rival.anim);
        let mut r = self.reacc & !0xB;
        self.situacion = 0;
        self.reacc = r;
        if cls != self.clase_rival {
            for i in 5..21 {
                r &= !(1 << i);
            }
            self.reacc = r;
        }
        self.basico();
        // BtlAiSense_NoteOppState: reacción 4 con el rival en 0x97 o 0x189
        let a = self.m.rival.anim;
        if a == 0x97 || a == 0x189 {
            self.reacc |= 4;
        }
        if self.ocupado() {
            return;
        }
        self.reacciones();
        self.derivados();
    }
}
