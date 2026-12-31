//! Las reglas de la IA (src/battle/btl_ai_cond.c): las 118 funciones de condición, las tasas por nivel, el evaluador
//! (AiThink_EvalRules), el pensador (AiThink_Think) y BtlAiSeq_PushRule (eft_det_b_c.c:32).
//!
//! Una regla (0x1C bytes): +0 grupo de situación (s16), +4 hasta 8 ids de condición (0xFF acaba, 0xFE repite el
//! resultado de la misma posición de la regla anterior), +0xC un argumento por condición, +0x14 hasta 4 acciones
//! (0xFF acaba; la primera es el "tipo": 0 parar, 4 elegir la lista siguiente) y +0x18 sus argumentos + 0x7F.

use super::sentido::detras;
use super::{escala, Ia, O_COL_A, O_COL_ACT, O_COL_B, O_COL_BASICA, O_COL_C, O_COL_D, O_COL_E, O_COL_F};

impl Ia {
    /// BtlAi_NoteOpponent (btl_ai_cond.c:31): guarda la animación y la clase del rival y levanta bits de reacción.
    pub(crate) fn anotar(&mut self, r: i32) {
        let a = self.m.rival.anim;
        self.accion_rival = a;
        self.clase_rival = self.clase(a);
        self.reacc |= r;
    }

    /// Tasa propia del personaje `n` (RATE: bytes +8 a nivel 0 y +0x100 a nivel 29, con signo).
    fn tasa_propia(&self, n: usize) -> i32 {
        self.esc(self.ps8(8 + n), self.ps8(0x100 + n))
    }

    /// BtlAi_ScaleByGauge (btl_ai_cond.c:416): baja el par lo / hi cuando el Max Power (+0x1C, de 30000) pasa de un
    /// porcentaje del perfil (+0x2AC / +0x56C).
    fn por_max_power(&self, lo: &mut i32, hi: &mut i32) {
        let limite = self.esc(self.pu8(0x2AC), self.pu8(0x56C)) as f32;
        let pct = self.m.yo.max_power as f32 / 30000.0 * 100.0;
        if limite < pct {
            let k = 1.0 - (pct - limite) / (100.0 - limite);
            *lo = (*lo as f32 * k) as i32;
            *hi = (*hi as f32 * k) as i32;
        }
    }

    /// BtlAi_GetLowGaugeFactor (btl_ai_cond.c:433): factor con el ki por debajo del 20 % / 40 %.
    pub(crate) fn factor_poco_ki(&self) -> f32 {
        let pct = self.m.yo.ki as f32 / 100000.0 * 100.0;
        let (lo, hi) = if pct < 20.0 {
            (self.pu8(0x2B7), self.pu8(0x577))
        } else if pct < 40.0 {
            (self.pu8(0x2B6), self.pu8(0x576))
        } else {
            return 1.0;
        };
        self.esc(lo, hi) as f32 * 0.1
    }

    /// BtlAi_GetPairRate (btl_ai_cond.c:468): filas de 8 (columna `off` de la fila `clase`), bytes con signo del
    /// perfil desde `lo` (nivel 0) y `hi` (nivel 29).
    pub(crate) fn tasa_par(&self, clase: i32, off: i32, lo: usize, hi: usize, por_gauge: bool) -> i32 {
        if !(0..14).contains(&clase) {
            return 0;
        }
        let i = (clase * 8 + off) as usize;
        let (mut a, mut b) = (self.ps8p(lo + i), self.ps8p(hi + i));
        if por_gauge {
            self.por_max_power(&mut a, &mut b);
        }
        if self.dd().funcion(self.cond as u8) == 0x26 {
            let k = self.factor_poco_ki();
            a = (a as f32 * k) as i32;
            b = (b as f32 * k) as i32;
        }
        self.esc(a, b)
    }

    /// BtlAi_GetQuadRate (btl_ai_cond.c:582): filas de 4, sin el factor de poco ki.
    fn tasa_cuad(&self, clase: i32, off: i32, lo: usize, hi: usize, por_gauge: bool) -> i32 {
        if !(0..14).contains(&clase) {
            return 0;
        }
        let i = (clase * 4 + off) as usize;
        let (mut a, mut b) = (self.ps8p(lo + i), self.ps8p(hi + i));
        if por_gauge {
            self.por_max_power(&mut a, &mut b);
        }
        self.esc(a, b)
    }

    /// AiThink_GetSubRate / GetSubRate4 (btl_ai_cond.c:776 / 887): filas de 8 por `sub` (20 / 4 filas).
    fn tasa_sub(&self, col: i32, lo: usize, hi: usize, filas: i32) -> i32 {
        if !(0..filas).contains(&self.sub) {
            return 0;
        }
        let i = (self.sub * 8 + col) as usize;
        self.esc(self.ps8p(lo + i), self.ps8p(hi + i))
    }

    /// AiThink_FindBasicColumn (btl_ai_cond.c:918): columna de la tabla básica con el código `code` (id − 35) para la
    /// clase; −1 ninguna, −2 sin clase.
    pub(crate) fn columna_basica(&self, cls: i32, code: i32) -> i32 {
        if cls == 14 {
            return -2;
        }
        if code < 0 {
            return -1;
        }
        let d = self.dd();
        for i in 0..8 {
            if code == d.u8(O_COL_BASICA + (cls as usize) * 8 + i) as i32 {
                return i as i32;
            }
        }
        -1
    }

    /// AiThink_TestBasic (btl_ai_cond.c:938).
    fn prueba_basica(&mut self) -> bool {
        let col = self.columna_basica(self.cls, self.cond - 35);
        if col < 0 {
            return false;
        }
        let k = self.cond_n;
        self.tiradas[k].1 += self.tasa_par(self.cls, col, 4, 0x2C4, false);
        let (t, s) = self.tiradas[k];
        if t < s {
            self.a9 = t as u8;
            return true;
        }
        false
    }

    /// AiThink_FindWeightColumn (btl_ai_cond.c:975): columna de la tabla de pesos de la lista (`sig`) con el código
    /// (id − 40).
    fn columna_peso(&self) -> i32 {
        const N: [usize; 6] = [8, 8, 4, 8, 4, 8];
        let code = self.cond - 40;
        if code < 0 || !(0..6).contains(&self.sig) {
            return -1;
        }
        let d = self.dd();
        let cls = self.cls.clamp(0, 19) as usize;
        let sub = self.sub.clamp(0, 19) as usize;
        for i in 0..N[self.sig as usize] {
            let v = match self.sig {
                0 => d.u8(O_COL_A + i + cls * 8),
                1 => d.u8(O_COL_B + i + cls * 8),
                2 => d.u8(O_COL_C + i + cls * 4),
                3 => d.u8(O_COL_D + i + sub * 8),
                4 => d.u8(O_COL_E + i + cls * 4),
                _ => d.u8(O_COL_F + i + sub * 8),
            } as i32;
            if code == v {
                return i as i32;
            }
        }
        -1
    }

    /// AiThink_TestWeighted (btl_ai_cond.c:1017): suma la tasa de la columna a la tirada de su posición.
    fn prueba_pesos(&mut self, por_gauge: bool) -> bool {
        let f = self.dd().funcion(self.cond as u8);
        let vida = self.m.yo.vida;
        let cerca = self.esc(self.pu8(0x2AE), self.pu8(0x56E));
        let col = self.columna_peso();
        if col == -1 {
            return false;
        }
        let mut tasa = match self.sig {
            0 => self.tasa_par(self.cls, col, 0x74, 0x334, por_gauge),
            1 => self.tasa_par(self.cls, col, 0xE4, 0x3A4, por_gauge),
            2 => self.tasa_cuad(self.cls, col, 0x178, 0x438, por_gauge),
            3 => self.tasa_sub(col, 0x1B0, 0x470, 20),
            4 => self.tasa_cuad(self.cls, col, 0x250, 0x510, por_gauge),
            5 => self.tasa_sub(col, 0x288, 0x548, 4),
            _ => return false,
        };
        if self.situacion & 0x3000_0000_0000_0000 != 0 {
            if f == 0x31 || f == 0x51 {
                tasa = (tasa as f32 * 0.5) as i32;
            }
            if self.situacion & (1 << 61) != 0 {
                if f == 0x33 || f == 0x5E {
                    tasa = 0;
                }
                if (0x5F..0x61).contains(&f) {
                    if self.ranura == -1 {
                        return false;
                    }
                    // la técnica elegida sin skills->flags[slot] & 0x8000000 va a la mitad
                    let fl = self.m.yo.kit.tec.get(self.ranura as usize).map_or(0, |t| t.flags);
                    if fl & 0x800_0000 == 0 {
                        tasa = (tasa as f32 * 0.5) as i32;
                    }
                }
            }
        }
        if vida < 10000 && cerca != 0 && f == 0x5D {
            tasa = cerca;
        }
        let k = self.cond_n;
        self.tiradas[k].1 += tasa;
        let (t, s) = self.tiradas[k];
        t < s
    }

    /// AiThink_TestMove (btl_ai_cond.c:1086), condiciones 92..100: busca las habilidades (Blast 1, ranuras 0 / 1) del
    /// tipo id − 92 que se pueden usar; la prueba con pesos decide si se usa y, con las dos, una al azar. Deja la
    /// ranura en `ranura` (plan.slot) para BtlAiPick_SkillCharge (acción 0x3D).
    fn prueba_habilidad(&mut self) -> bool {
        let kind = self.cond - 0x5C;
        let yo = self.m.yo;
        let barras = yo.blast / 100000;
        let vida = yo.vida;
        let aturdido_rival = self.m.rival.aturdido; // BtlCharApi_GetStunTimer(rival)
        if !(0..9).contains(&kind) {
            return false;
        }
        self.ranura = -1;
        let mut lista = [0i32; 2];
        let mut n = 0;
        for i in 0..2 {
            let h = yo.kit.hab[i];
            if kind != h.tipo as i32 || self.enfriar > 0 {
                continue;
            }
            let bloqueada = match kind {
                // tipo 0: Wild Sense (id 1) con el rival con el objetivo fijado (BtlCharApi_TestFlag05); las otras
                // con el rival aturdido menos de 0x1F cuadros
                0 => {
                    if h.id == 1 { !self.m.rival.fijado } else { aturdido_rival >= 0x1F }
                }
                // tipo 5: sin el flag 0x100, no mientras su efecto siga activo (BtlCharApi_IsMoveSlotActive)
                5 => h.flags & 0x100 == 0 && yo.hab_activa[i],
                // tipo 6: no en Max Power
                6 => yo.potenciado,
                _ => false,
            };
            if bloqueada {
                continue;
            }
            if h.id == 0x17 && vida < 10000 {
                continue;
            }
            if barras < h.barras as i32 {
                continue;
            }
            lista[n] = i as i32;
            n += 1;
            self.ranura = i as i32;
        }
        if n == 0 {
            return false;
        }
        // (con la prueba fallida plan.slot se queda en la última utilizable, como en el juego)
        if !self.prueba_pesos(false) {
            return false;
        }
        self.ranura = if n == 1 { lista[0] } else { lista[self.azar.rango(n as i32) as usize] };
        true
    }

    /// AiThink_TestSkill (btl_ai_cond.c:1173), condiciones 101..107 (tipo id − 101), 113 (función 106: vencer a la
    /// técnica del rival) y 114 (107: una de tipo 1 / 2): busca las técnicas utilizables de la última a la primera (la
    /// Ultimate, ranura 2, solo en Max Power), elige una y hace la prueba con pesos (con la escala de Max Power si
    /// está potenciado). Las de rush / agarre no son utilizables en el port (`KitTec::usable`).
    fn prueba_tecnica(&mut self, f: usize) -> bool {
        let yo = self.m.yo;
        let ki = yo.ki;
        let kind = self.cond - 0x65;
        let vida = yo.vida;
        let riv = self.m.rival;
        // BtlCharApi_GetOppSkillClass: la ranura (0..2) de la técnica que hace el rival, −1 ninguna
        let ranura_rival = riv.tecnica.map_or(-1, |t| t.clase);
        let opp = riv.kit.tec.get(ranura_rival.max(0) as usize).copied().unwrap_or_default();
        let (mut cualquiera, mut vencer, mut estricta) = (false, false, true);
        if yo.e40 != 0 {
            return false;
        }
        if f == 0x6B {
            cualquiera = true;
        } else if f == 0x6A {
            vencer = true;
            if ranura_rival != -1 {
                estricta = opp.estado & 0x100 == 0;
            }
        }
        if !(0..7).contains(&kind) && !cualquiera && !vencer {
            return false;
        }
        self.ranura = -1;
        if f == 0x5E && self.mdist[0] * 1.5 < self.dist {
            return false;
        }
        let n = if yo.potenciado { 3 } else { 2 };
        let mut lista = [0i32; 4];
        let mut cuenta = 0usize;
        for i in (0..n).rev() {
            // restricción del port: las ranuras de rush / agarre son como vacías
            let t = match yo.kit.tecnica(i) {
                Some(t) => *t,
                None => continue,
            };
            if cualquiera {
                if t.clase != 1 && t.clase != 2 {
                    continue;
                }
            } else if vencer {
                if estricta {
                    if t.estado & 0x100 != 0 {
                        continue;
                    }
                    if ranura_rival != -1 {
                        if opp.potencia > t.potencia {
                            continue;
                        }
                        if opp.potencia == t.potencia && t.rango < opp.rango {
                            continue;
                        }
                    }
                } else if ranura_rival != -1 {
                    if opp.potencia > t.potencia {
                        continue;
                    }
                } else if t.clase != 3 {
                    continue; // (código muerto en el juego: sin estricta siempre hay técnica del rival)
                }
            } else if kind != t.clase as i32 {
                continue;
            }
            if t.clase == 5 && self.m.escenario_4_27 && (!yo.pose80 || !riv.pose80) {
                continue;
            }
            if (t.flags & 0x2000 != 0 || t.id == 0x280) && vida > 10000 {
                continue;
            }
            if ki < t.coste {
                continue;
            }
            lista[cuenta] = i as i32;
            cuenta += 1;
        }
        if cuenta == 0 {
            return false;
        }
        if cuenta == 1 {
            self.ranura = lista[0];
        } else if lista[0] == 2 && self.azar.rango(100) < 50 {
            self.ranura = lista[0];
        } else {
            self.ranura = lista[self.azar.rango(cuenta as i32) as usize];
        }
        if !self.prueba_pesos(yo.potenciado) {
            self.ranura = -1;
            return false;
        }
        true
    }

    /// AiThink_HasMoveKind (btl_ai_cond.c:1687): alguna de las dos habilidades (Blast 1) es de ese tipo.
    fn tiene_habilidad(&self, tipo: i32) -> bool {
        self.m.yo.kit.hab.iter().any(|h| h.tipo as i32 == tipo)
    }

    /// AiThink_HasSkillKind (btl_ai_cond.c:1702): alguna de las tres técnicas es de ese tipo. Las de rush / agarre
    /// cuentan como ranuras vacías en el port (`KitTec::usable`).
    fn tiene_tecnica(&self, tipo: i32) -> bool {
        self.m.yo.kit.tec.iter().any(|t| t.usable && t.clase as i32 == tipo)
    }

    /// AiThink_IsCodeUsable (btl_ai_cond.c:1722): ¿puede este luchador hacer lo del código (id − 40)? Los de las
    /// habilidades (0x34..0x3C) y técnicas (0x3D..0x43, 0x49, 0x4A) miran el kit.
    fn codigo_usable(&self, code: i32) -> bool {
        let yo = &self.m.yo;
        if code == 0 {
            return yo.param14 & 1 != 0;
        }
        if (0x34..0x3D).contains(&code) {
            return self.tiene_habilidad(code - 0x34);
        }
        if (0x3D..0x44).contains(&code) {
            return self.tiene_tecnica(code - 0x3D);
        }
        if code == 0x49 {
            return self.tiene_tecnica(3);
        }
        if code == 0x4A {
            return self.tiene_tecnica(1) || self.tiene_tecnica(2);
        }
        match code {
            0x52 => yo.param18 & 0x10 != 0,
            0x53 => yo.param18 & 0x200 != 0,
            0x54 => yo.param18 & 0x20 != 0,
            0x55 => yo.param18 & 8 != 0,
            _ => true,
        }
    }

    /// AiThink_SumPairRates / SumQuadRates / SumSubRates (btl_ai_cond.c:1754..1921).
    fn suma(&self, cls: usize, lo: usize, hi: usize, codigos: usize, ancho: usize) -> i32 {
        let d = self.dd();
        let mut s = 0;
        for c in 0..ancho {
            if self.codigo_usable(d.u8(codigos + cls * ancho + c) as i32) {
                let i = cls * ancho + c;
                s += escala(self.nivel, self.ps8p(lo + i), self.ps8p(hi + i));
            }
        }
        s
    }

    /// BtlAiMgr_BuildRates (btl_ai_mgr.c:139): la tasa de la condición 38 por clase.
    pub(crate) fn construir_tasas(&mut self) {
        for i in 0..14 {
            self.tasa[i] = 0;
            let r = self.columna_basica(i as i32, 3);
            if r != -1 {
                self.tasa[i] = self.tasa_par(i as i32, r, 4, 0x2C4, false) as i8;
            }
        }
    }

    /// AiThink_BuildTotals (btl_ai_cond.c:1927): plan.total (s8 en el juego: se trunca).
    pub(crate) fn construir_totales(&mut self) {
        for i in 0..14 {
            self.totales[0][i] = self.suma(i, 0x74, 0x334, O_COL_A, 8) as i8;
            self.totales[1][i] = self.suma(i, 0xE4, 0x3A4, O_COL_B, 8) as i8;
            self.totales[2][i] = self.suma(i, 0x178, 0x438, O_COL_C, 4) as i8;
        }
        for j in 0..4 {
            self.totales[3][j] = self.suma(j, 0x288, 0x548, O_COL_F, 8) as i8;
        }
    }

    /// AiThink_GetRollRange (btl_ai_cond.c:1945).
    fn rango_tiradas(&self, tbl: usize) -> i32 {
        let idx = if tbl != 3 { self.cls } else { self.sub };
        let total = if (0..14).contains(&idx) { self.totales[tbl][idx as usize] as i32 } else { 0 };
        let vida = self.m.yo.vida;
        let cerca = self.esc(self.pu8(0x2AE), self.pu8(0x56E));
        if total == 0 {
            return 100;
        }
        if cerca == 0 || tbl != 1 || !matches!(self.cls, 8 | 9 | 13) {
            return total;
        }
        if vida < 10001 { total + cerca } else { total }
    }

    /// AiThink_GetCond38Range (btl_ai_cond.c:1984).
    fn rango_cond38(&self) -> i32 {
        let k = self.factor_poco_ki();
        if k == 1.0 {
            return 100;
        }
        let r = if (0..14).contains(&self.cls) { self.tasa[self.cls as usize] as f32 } else { 0.0 };
        (r * k - r) as i32 + 100
    }

    /// AiThink_RollGroupGate (btl_ai_cond.c:2000): 1 = saltar el grupo este cuadro.
    fn puerta_grupo(&mut self) -> bool {
        let tirada = self.azar.rango(100);
        let mut s = 0;
        for c in 0..8 {
            match self.sub {
                0 | 1 | 3 => {
                    let i = (self.sub * 8 + c) as usize;
                    s += self.esc(self.ps8p(0x288 + i), self.ps8p(0x548 + i));
                }
                _ => return false,
            }
        }
        if tirada < s {
            return false;
        }
        match self.sub {
            0 => self.anotar(0x200),
            1 => self.anotar(0x800),
            3 => self.anotar(0x1000),
            _ => {}
        }
        true
    }

    /// AiThink_GetBlastStep (btl_ai_cond.c:2176).
    pub(crate) fn paso_combo(&self) -> i32 {
        let a = self.m.yo.anim as i32;
        if self.clase(a as usize) == 15 {
            return 1;
        }
        let k = a - 0x3C;
        if !(0..4).contains(&k) {
            return 0;
        }
        if self.sflags & 0x100 != 0 { a - 0x3A } else { a - 0x3B }
    }

    /// AiThink_RollActRate (btl_ai_cond.c:1594).
    pub(crate) fn tirar_tasa_accion(&mut self, cond: i32) -> bool {
        let code = cond - 40;
        let tirada = self.azar.rango(100);
        match self.indice_act(code) {
            Some(i) => tirada < self.reaccion(self.esc(self.pu8(0x154 + i), self.pu8(0x414 + i))),
            None => false,
        }
    }

    /// Índice del código en D_002EDDC0 (el último que coincide).
    fn indice_act(&self, code: i32) -> Option<usize> {
        if code < 0 {
            return None;
        }
        let d = self.dd();
        let mut idx = None;
        for i in 0..24 {
            if code == d.u8(O_COL_ACT + i) as i32 {
                idx = Some(i);
            }
        }
        idx
    }

    /// Las funciones de condición (D_002C4768, en el orden del ejecutable); `f` = D_002EDA70[id].
    fn condicion(&mut self, f: usize, arg: u8) -> bool {
        let yo = self.m.yo;
        let riv = self.m.rival;
        let n6 = self.nivel6();
        match f {
            0 => false,
            1 => true,
            2 => self.azar.rango(100) < arg as i32,
            3 => self.prof == 0,
            4 => self.nivel >= arg as i32,
            5 => self.nivel < arg as i32,
            6 => ((self.situacion >> 4) & 1) as u8 == arg,
            7 => yo.ki as f32 / 100000.0 * 100.0 >= arg as f32,
            8 => yo.blast / 100000 >= arg as i32,
            9 => yo.potenciado as u8 == arg,
            10 => ((self.situacion >> 6) & 1) as u8 == arg,
            11 => {
                let r = self.m.escenario_4_27 && !yo.pose80;
                r as u8 == arg
            }
            12 => {
                // BtlCharApi_TestOppSkillFlags
                let r = match riv.tecnica {
                    Some(t) => t.flags & 1 != 0 || (t.flags & 2 != 0 && 0.9 < yo.e44) || t.tipo_13e == 1,
                    None => false,
                };
                r as u8 == arg
            }
            13 => (self.ranura == 2) as u8 == arg,
            // 14..16, BtlAiCond_WorkBit0..2 (btl_ai_cond.c:141): bits del kit (AiThink_ReadKit): habilidad de tipo 6,
            // de tipo 7 (no con las dos) y el bit 0x80 de los parámetros
            14 => (self.kit_bits & 1) as u8 == arg,
            15 => ((self.kit_bits >> 1) & 1) as u8 == arg,
            16 => ((self.kit_bits >> 2) & 1) as u8 == arg,
            17 => {
                self.sub = arg as i32;
                true
            }
            18 => {
                if self.prof == 0 {
                    false
                } else {
                    ((self.dd().flags_accion(self.tope().id) >> 2) & 1) as u8 == arg
                }
            }
            19 => (self.nivel < -1) as u8 == arg,
            20 => self.cond_reaccion(arg, n6),
            21 => (self.m.estado == 2) as u8 == arg,
            22 => self.m.escenario_4_27 as u8 == arg,
            23 => {
                const T: [i32; 5] = [40, 55, 70, 85, 95];
                let c = if self.nivel < 0 { 0 } else { T[n6] };
                let tirada = self.azar.rango(100);
                if self.reacc & 0x4_0000 != 0 {
                    return false;
                }
                self.anotar(0x4_0000);
                tirada < c
            }
            24 => ((yo.param_kb80() > 0) as u8) == arg,
            25 => {
                let tirada = self.azar.rango(100);
                let c = self.tasa_propia(0);
                if self.reacc & 2 != 0 {
                    self.anotar(0x20);
                }
                tirada < c
            }
            26 => {
                let tirada = self.azar.rango(100);
                let c = self.tasa_propia(5);
                if yo.param14 & 0x20 == 0 && yo.param_flags & 2 == 0 {
                    return false;
                }
                tirada < c
            }
            27 => self.disparo_llega(1) == 2 && arg == 1,
            28 => {
                let tirada = self.azar.rango(100);
                let c = self.tasa_propia(6);
                self.anotar(0x80);
                tirada < c
            }
            29 => {
                let tirada = self.azar.rango(100);
                let c = self.tasa_propia(1);
                if riv.tecnica.is_none() {
                    self.anotar(0x40);
                }
                tirada < c
            }
            30 => {
                let tirada = self.azar.rango(100);
                let c = self.tasa_propia(4);
                self.anotar(0x100);
                tirada < c
            }
            31 => {
                let a = riv.anim as i32;
                let idx = if a < 0x3C { a - 0x37 } else { a - 0x3C };
                let tirada = self.azar.rango(100);
                if !(0..4).contains(&idx) {
                    return false;
                }
                let c = self.reaccion(self.esc(self.ps8p(0x2A8 + idx as usize), self.ps8p(0x568 + idx as usize)));
                tirada < c
            }
            32 => {
                let tirada = self.azar.rango(100);
                let c = self.reaccion(self.tasa_propia(2));
                self.reacc |= 0x400;
                tirada < c
            }
            33 => {
                let tirada = self.azar.rango(100);
                let mut c = self.tasa_propia(8);
                if arg == 0 {
                    self.t18 = 90;
                } else if arg == 1 {
                    self.t1c = 90;
                    c += 20;
                }
                tirada < c // || BtlCharApi_GetUnk1290 (solo en el modo historia)
            }
            34 => {
                let tirada = self.azar.rango(100);
                self.t20 = 90;
                !yo.potenciado && tirada < 10
            }
            35 | 36 | 37 | 39 => self.prueba_basica(),
            38 => !yo.potenciado && !yo.f98 && self.prueba_basica(),
            40 => yo.param14 & 1 != 0 && self.prueba_pesos(false),
            41..=53 | 81 | 82 | 101..=105 | 110..=113 | 116 => self.prueba_pesos(false),
            54 | 55 | 83 | 84 => self.cond_altura(f),
            56..=76 => self.cond_marcas(f),
            77 => {
                let tirada = self.azar.rango(100);
                let c = match arg {
                    0 => self.reaccion(self.esc(self.pu8(0x2B8), self.pu8(0x578))),
                    1 => self.reaccion(self.esc(self.pu8(0x2BB), self.pu8(0x57B))),
                    _ => 0,
                };
                if self.m.escenario_4_27 && !riv.pose80 {
                    return false;
                }
                tirada < c
            }
            78 | 79 | 80 => {
                let o = match f {
                    78 => 0x2B9,
                    79 => 0x2BA,
                    _ => 0x2BC,
                };
                let c = self.reaccion(self.esc(self.pu8(o), self.pu8(o + 0x2C0)));
                self.azar.rango(100) < c
            }
            // 85..93, AiThCond_Move (btl_ai_cond.c:1641) y 94..100, 106, 107, AiThCond_Skill (btl_ai_cond.c:1646)
            85..=93 => self.prueba_habilidad(),
            94..=100 | 106 | 107 => self.prueba_tecnica(f),
            108 | 109 => {
                let o = if f == 108 { 0x2B4 } else { 0x2B5 };
                let c = self.reaccion(self.esc(self.pu8(o), self.pu8(o + 0x2C0)));
                let tirada = self.azar.rango(100);
                self.anotar(if f == 108 { 0x4000 } else { 0x8000 });
                tirada < c
            }
            114 | 115 | 117 => {
                if !yo.potenciado {
                    return false;
                }
                let ab = yo.param18;
                let ok = match f {
                    0x73 => ab & 0x200 != 0,
                    0x72 => ab & 0x10 != 0,
                    _ => ab & 8 != 0,
                };
                ok && self.prueba_pesos(false)
            }
            _ => false,
        }
    }

    /// BtlAiCond_GuardRoll (btl_ai_cond.c:177): con el aviso de una técnica de disparos repetidos abierto.
    fn tirada_guardia(&mut self) -> bool {
        let cls = self.clase(self.m.rival.anim);
        let tirada = self.azar.rango(100);
        if !((1..8).contains(&cls) || cls == 0x16 || cls == 0x17) || self.situacion & 0x100_0000 != 0 || tirada < 25 {
            return false;
        }
        self.reacc &= !0x1_0000;
        true
    }

    /// Condición 20, BtlAiCond_React (btl_ai_cond.c:196): tiradas de reacción con más probabilidad cuanto más nivel.
    fn cond_reaccion(&mut self, arg: u8, n6: usize) -> bool {
        const GUARDIA: [i32; 5] = [20, 40, 60, 80, 95];
        const ESQUIVA: [i32; 5] = [10, 20, 30, 40, 50];
        const BA: [i32; 5] = [0, 4, 8, 12, 15];
        const BB: [i32; 5] = [0, 3, 5, 8, 10];
        const BC: [i32; 5] = [0, 2, 3, 4, 5];
        let neg = self.nivel < 0;
        let paso = |t: &[i32; 5]| if neg { 0 } else { t[n6] };
        let tirada = self.azar.rango(100);
        let a = self.m.rival.anim;
        let c = match arg {
            0 | 1 => {
                if arg == 0 {
                    self.anotar(0x1_0000);
                    if self.m.yo.aviso & 4 != 0 {
                        return self.tirada_guardia();
                    }
                }
                paso(&GUARDIA)
            }
            2 => {
                self.anotar(0x8_0000);
                paso(&ESQUIVA)
            }
            3 => {
                self.anotar(0x10_0000);
                if a == 0x37 || a == 0x3C {
                    paso(&BA)
                } else if a == 0x38 || a == 0x3D {
                    paso(&BB)
                } else if a == 0x39 || a == 0x3E {
                    paso(&BC)
                } else {
                    self.anotar(0x10);
                    return false;
                }
            }
            _ => return false,
        };
        tirada < self.reaccion(c)
    }

    /// AiThCond_WeightedByHeight (btl_ai_cond.c:1405).
    fn cond_altura(&mut self, f: usize) -> bool {
        let yo = self.m.yo;
        let riv = self.m.rival;
        let h = yo.altura;
        let dy = riv.pos[1] - yo.pos[1];
        match f {
            0x36 | 0x53 => {
                if riv.pos[1] < yo.pos[1] - h || self.situacion & 0x30 == 0 {
                    return false;
                }
            }
            0x54 => {
                if riv.pos[1] < yo.pos[1] - h || self.situacion & 0x20 == 0 {
                    return false;
                }
            }
            0x37 => {
                // IsAnimFlag2800 del rival: 0x2000 o 0x800 y no 0x8000
                let fl = riv.flags_anim;
                if fl & 0x2800 == 0 || fl & 0x8000 != 0 {
                    return false;
                }
                if self.dist > self.radios + yo.radio {
                    return false;
                }
                if dy.abs() > h {
                    return false;
                }
                if detras(&yo, &riv) {
                    return false;
                }
            }
            _ => {}
        }
        self.prueba_pesos(false)
    }

    /// AiThCond_ActRateByFlags (btl_ai_cond.c:1454): tasa del perfil y luego un bit de fighter + 0x1288.
    fn cond_marcas(&mut self, f: usize) -> bool {
        let tirada = self.azar.rango(100);
        let code = self.cond - 40;
        let w = self.m.yo.marcas;
        let idx = match self.indice_act(code) {
            Some(i) => i,
            None => return false,
        };
        let c = self.reaccion(self.esc(self.pu8(0x154 + idx), self.pu8(0x414 + idx)));
        if c < tirada {
            return false;
        }
        let c0 = self.clase(self.m.yo.anim);
        let c1 = self.clase(self.m.rival.anim);
        let bit = |b: u64| w & b != 0;
        match f {
            0x38 => bit(0x80),
            0x39 => bit(0x100),
            0x3A => bit(0x1000_0000),
            0x3B => bit(4),
            0x3C => bit(0x10),
            0x3D => bit(0x2000_0000),
            0x3F => bit(0x8000_0000),
            0x49 => bit(0x1_0000_0000),
            0x40 | 0x41 => bit(8),
            0x42 => bit(0x2_0000_0000),
            0x43 => bit(0x4_0000_0000),
            0x44 => bit(2),
            0x45 => bit(1),
            0x46 => bit(0x20),
            0x47 => bit(0x8_0000) && c0 == 0x10,
            0x48 => bit(0x40),
            0x4A => bit(0x10_0000_0000),
            0x4B => bit(0x8_0000_0000),
            0x3E => bit(0x80) && c1 == 3,
            _ => false,
        }
    }

    /// AiThink_GetGroupClass (btl_ai_cond.c:1651).
    fn clase_grupo(g: i32) -> i32 {
        match g {
            7 => 0,
            8 => 1,
            9 => 2,
            10 => 3,
            11 => 4,
            12 => 5,
            14 => 6,
            16 => 7,
            17 => 8,
            18 => 9,
            19 => 10,
            20 => 11,
            23 => 12,
            24 => 13,
            _ => 14,
        }
    }

    /// AiThink_EvalRules (btl_ai_cond.c:2053): la primera regla con su grupo activo y todas sus condiciones ciertas
    /// se ejecuta y la evaluación acaba.
    fn evaluar(&mut self, lista: usize) {
        let d = self.dd();
        let mut res = [false; 8];
        let mut ultimo: i32 = -1;
        let mut saltar: i32 = -1;
        let n = d.n_reglas(lista);
        for k in 0..n {
            let o = d.regla(lista, k);
            let g = d.u16(o) as i16 as i32;
            if saltar == g {
                continue;
            }
            if !(0..64).contains(&g) || (self.situacion >> g) & 1 == 0 {
                continue;
            }
            self.cls = Self::clase_grupo(g);
            match g {
                0x1D => self.sub = 0,
                0x24 => self.sub = 1,
                0x26 => self.sub = 2,
                0x25 => self.sub = 3,
                _ => {}
            }
            if ultimo != g {
                if (g == 0x1D || g == 0x24 || g == 0x25) && self.puerta_grupo() {
                    saltar = g;
                    continue;
                }
                for i in 0..8 {
                    let mut rango = 100;
                    res[i] = false;
                    if (1..4).contains(&self.lista) {
                        rango = self.rango_tiradas((self.lista - 1) as usize);
                    } else if self.lista == 7 && (0..4).contains(&self.sub) {
                        rango = self.rango_tiradas(3);
                    }
                    if d.funcion(d.u8(o + 4)) == 0x26 {
                        rango = self.rango_cond38();
                    }
                    self.rango = rango;
                    self.tiradas[i] = (self.azar.rango(rango), 0);
                }
            }
            ultimo = g;
            let mut pasa = false;
            let mut fallo = false;
            for i in 0..8 {
                let c = d.u8(o + 4 + i);
                if c == 0xFE {
                    pasa = res[i];
                    if !pasa {
                        break;
                    }
                    continue;
                }
                if c == 0xFF {
                    break;
                }
                self.cond_n = i;
                self.cond = c as i32;
                pasa = self.condicion(d.funcion(c), d.u8(o + 0xC + i));
                res[i] = pasa;
                if !pasa {
                    fallo = true;
                    break;
                }
            }
            if fallo || !pasa {
                continue;
            }
            let tipo = d.u8(o + 0x14);
            if tipo == 0 {
                return;
            }
            if tipo == 4 {
                self.sig = d.u8(o + 0x18) as i32 - 0x7F;
                return;
            }
            match g {
                0x24 => self.anotar(0x800),
                0x25 => self.anotar(0x1000),
                0x26 => self.anotar(0x2000),
                _ => {}
            }
            self.regla_ult = k as i32;
            self.grupo_ult = g;
            self.lista_ult = self.lista;
            self.poner_regla(o);
            return;
        }
    }

    /// BtlAiSeq_PushRule (eft_det_b_c.c:32): la pila pasa a ser las acciones de la regla (hasta 4; la última queda
    /// arriba y corre primero). La acción 2 con el argumento 0x80 se salta mientras el contador de saltos (2, 3, 4,
    /// 5, 99999 por nivel / 6) es positivo; la 0x3D arma la espera de 90 cuadros del plan.
    fn poner_regla(&mut self, o: usize) {
        const SALTOS: [i32; 5] = [2, 3, 4, 5, 99999];
        let d = self.dd();
        self.prof = 0;
        self.fase = 0;
        self.ruta.n = 0;
        self.saltos -= 1;
        if self.saltos < 0 {
            self.saltos = SALTOS[self.nivel6()];
        }
        for i in 0..4 {
            let id = d.u8(o + 0x14 + i);
            let arg = d.u8(o + 0x18 + i);
            if id == 0xFF {
                break;
            }
            if id == 2 && self.saltos > 0 && arg == 0x80 {
                continue;
            }
            if id == 0x3D {
                self.enfriar = 90;
            }
            let p = (self.prof as usize) & 7;
            self.pila[p].id = id as u32;
            self.pila[p].arg = arg.wrapping_add(0x81) as i8;
            self.prof += 1;
        }
    }

    /// AiThink_Think (btl_ai_cond.c:2204): lista 7; si nada empezó y el nivel no es negativo, la 4, la 0 y la
    /// {1, 2, 3, 5, 6, 7}[plan.next].
    pub(crate) fn pensar(&mut self) {
        const SIG: [i32; 6] = [1, 2, 3, 5, 6, 7];
        if self.enfriar > 0 {
            self.enfriar -= 1;
        }
        self.lista = 7;
        self.sig = 5;
        self.evaluar(7);
        if self.prof != 0 || self.nivel < 0 {
            return;
        }
        self.lista = 4;
        self.evaluar(4);
        if self.prof != 0 {
            return;
        }
        self.lista = 0;
        self.evaluar(0);
        self.lista = SIG[self.sig.clamp(0, 5) as usize];
        self.evaluar(self.lista as usize);
    }
}

impl super::Luchador {
    /// BtlParam_GetCount80 (+0x80 de los parámetros): ki blasts seguidos.
    pub(crate) fn param_kb80(&self) -> i32 {
        self.kb_limite
    }
}
