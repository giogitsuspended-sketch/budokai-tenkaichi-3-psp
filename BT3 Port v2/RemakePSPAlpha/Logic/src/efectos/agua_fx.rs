//! Los efectos del agua (EftWater, src/battle/eft_e.c): la salpicadura al hundirse y al salir, la estela de quien va deprisa por la
//! superficie y la salpicadura de un ki blast. Lógica pura en coordenadas del juego, G = (10x, -10y, -10z), a 30 pasos por segundo; la
//! dibuja efectos/dibujo/agua_fx.rs. Los mandan los flags 0x11 y 0x12 (BtlFx_UpdateWaterFx, btl_char_fx.c:1012).
//!
//! Partículas: gotas (EftWaterDrop, un cartel hacia la cámara), anillos (EftWaterRing, tumbados en el agua) y rociones (EftWaterSpray,
//! una tira a lo largo de su dirección que se deshace subiendo la prueba de alfa). Texturas: la entrada 0x12 del paquete del escenario.
//! Las técnicas salpican al cruzar el agua y dejan un rastro cuando van a ras de ella (EftWater_UpdateBlast y EftWaterTrail). Las
//! burbujas (EftBubble) están en efectos/aire.rs. Claude para mofazz.

use crate::ptcl::{esc, norm, sum, Azar, V3};

const ESPERA: u16 = 1;
pub const VIVA: u16 = 2;
const ENTRA: u16 = 4;
const SALE: u16 = 8;
const ACABA: u16 = 0x40;
const MUERTA: u16 = 0x80;
/// La gota o el rocío se deshace: su alfa (o su avance) sube y es la referencia de la prueba de alfa.
pub const SUBE: u16 = 0x100;

/// EFT_WATER_* de los fondos comunes: 60 gotas, 30 anillos, 30 rociones.
const GOTAS: usize = 60;
const ANILLOS: usize = 30;
const ROCIONES: usize = 30;
const DT: f32 = 1.0 / 30.0;
const G: f32 = 9.80665;

/// Gota o rocío: tiro parabólico, con el tamaño creciendo cada vez menos.
#[derive(Clone, Copy)]
pub struct Tiro {
    pub flags: u16,
    pub tex: u8,
    pub gris: u8,
    base: V3,
    vel: V3,
    gravedad: f32,
    t: f32,
    pub pos: V3,
    pub tam: f32,
    crece: f32,
    espera: f32,
    /// Giro en su plano, en radianes.
    pub giro: f32,
    /// Alfa de la gota (0..128) o avance del rocío (0..96), y lo que cambia por paso.
    pub alfa: f32,
    paso: f32,
    /// Rocío: hacia dónde va en el plano, cuánto se levanta y lo que cambia, dónde empieza y su ancho, en veces su tamaño.
    pub dir: V3,
    pub levanta: f32,
    levanta_paso: f32,
    pub cerca: f32,
    pub ancho: f32,
    /// Su rastro (EftWaterTrail), o 0.
    grupo: u16,
}

#[derive(Clone, Copy)]
pub struct Anillo {
    pub flags: u16,
    pub tex: u8,
    pub gris: u8,
    pub pos: V3,
    pub tam: f32,
    crece: f32,
    /// 1 / sizeDamp.
    freno: f32,
    espera: f32,
    pub alfa: f32,
    alfa_max: f32,
    paso: f32,
    funde: f32,
    grupo: u16,
}

const TIRO: Tiro = Tiro { flags: 0, tex: 0, gris: 0, base: [0.0; 3], vel: [0.0; 3], gravedad: 0.0, t: 0.0, pos: [0.0; 3], tam: 0.0, crece: 0.0,
    espera: 0.0, giro: 0.0, alfa: 0.0, paso: 0.0, dir: [0.0; 3], levanta: 0.0, levanta_paso: 0.0, cerca: 0.0, ancho: 0.0, grupo: 0 };
const ANILLO: Anillo = Anillo { flags: 0, tex: 0, gris: 0, pos: [0.0; 3], tam: 0.0, crece: 0.0, freno: 0.0, espera: 0.0, alfa: 0.0,
    alfa_max: 0.0, paso: 0.0, funde: 0.0, grupo: 0 };

/// Un luchador en este paso.
#[derive(Clone, Copy, Default)]
pub struct Luchador {
    pub pos: V3,
    /// Altura × 0.05.
    pub h: f32,
    pub hundido: bool,
    pub superficie: bool,
    /// Recolocado en este paso (flag 0x24): ni salpica ni cuenta como movimiento.
    pub recolocado: bool,
}

/// Un registro de golpe de una técnica en este paso (EftHitRec, tipo 1).
#[derive(Clone, Copy)]
pub struct RegTec {
    pub lado: u8,
    pub pos: V3,
    pub prev: V3,
    pub radio: f32,
    /// Dónde le dio a un luchador en este paso, si con ese golpe se acaba.
    pub golpe: Option<V3>,
    /// EftRec_GetDefClass: registros que se callan tras cada salpicadura (los rayos que barren y los anillos de disparos), o 0.
    pub calla: u8,
}

pub struct AguaFx {
    pub gotas: [Tiro; GOTAS],
    pub rociones: [Tiro; ROCIONES],
    pub anillos: [Anillo; ANILLOS],
    antes: [Option<Luchador>; 2],
    /// Dónde estaba cada ki blast.
    kis: [[Option<V3>; 4]; 2],
    /// EftWaterWake: cuadros que lleva la estela de cada uno.
    estela: [Option<u32>; 2],
    /// EftWater.blastWait, el número del último rastro y el de lo que se está creando.
    calla: [u8; 2],
    rastro: u16,
    grupo: u16,
    azar: Azar,
}

fn plano(yaw: f32) -> V3 {
    use crate::batalla::{cos, sin};
    let a = yaw.to_radians();
    [sin(a), 0.0, cos(a)]
}

/// La velocidad de un tiro hacia `yaw`, levantado `pitch` grados.
fn tiro(yaw: f32, pitch: f32, v: f32) -> V3 {
    use crate::batalla::{cos, sin};
    let (d, p) = (plano(yaw), pitch.to_radians());
    [d[0] * v * cos(p), -v * sin(p), d[2] * v * cos(p)]
}

impl Tiro {
    /// Mueve (lo común de EftWaterDrop_Update y EftWaterSpray_Update). false si aún espera.
    fn mover(&mut self) -> bool {
        if self.flags & ESPERA != 0 {
            self.espera -= 1.0;
            if self.espera <= 0.0 {
                self.flags = self.flags & !ESPERA | VIVA;
            }
        }
        if self.flags & VIVA == 0 {
            return false;
        }
        let t = self.t;
        self.pos = sum(self.base, esc(self.vel, t));
        self.pos[1] += self.gravedad * t * t;
        self.tam += self.crece;
        self.crece += self.crece * (1.0 / -5.0);
        self.levanta += self.levanta_paso;
        self.t += DT;
        true
    }
}

impl AguaFx {
    pub const fn nuevo() -> Self {
        AguaFx { gotas: [TIRO; GOTAS], rociones: [TIRO; ROCIONES], anillos: [ANILLO; ANILLOS], antes: [None; 2], kis: [[None; 4]; 2],
            estela: [None; 2], calla: [0; 2], rastro: 0, grupo: 0, azar: Azar(0x2F6E_2B1) }
    }

    pub fn vaciar(&mut self) {
        *self = AguaFx { azar: Azar(self.azar.0), ..Self::nuevo() };
    }

    pub fn hay(&self) -> bool {
        self.gotas.iter().chain(&self.rociones).any(|t| t.flags & VIVA != 0) || self.anillos.iter().any(|a| a.flags & VIVA != 0)
    }

    /// EftWaterDrop_Spawn.
    #[allow(clippy::too_many_arguments)]
    fn gota(&mut self, pos: V3, yaw: f32, pitch: f32, v: f32, tam: f32, crece: f32, gravedad: f32, vida: f32, tex: u8, flags: u16) {
        let giro = self.azar.f() * core::f32::consts::TAU;
        if let Some(g) = self.gotas.iter_mut().find(|g| g.flags == 0) {
            *g = Tiro { flags, tex, gris: 0x80, base: pos, vel: tiro(yaw, pitch, v), gravedad: gravedad * G, pos, tam, crece, giro,
                alfa: if flags & SUBE != 0 { 0.0 } else { 128.0 }, paso: 128.0 / (vida * 30.0), grupo: self.grupo, ..TIRO };
        }
    }

    /// EftWaterSpray_Spawn; `levanta`: de cuánto a cuánto en su vida. La distancia al centro (`dist`) es 0 salvo en la salpicadura.
    #[allow(clippy::too_many_arguments)]
    fn rocio(&mut self, pos: V3, dist: f32, alto: f32, yaw: f32, pitch: f32, giro: f32, levanta: [f32; 2], v: f32, tam: f32, crece: f32,
        gravedad: f32, cerca: f32, ancho: f32, vida: f32, espera: f32, flags: u16) {
        if let Some(r) = self.rociones.iter_mut().find(|r| r.flags == 0) {
            let dir = plano(yaw);
            let mut base = sum(pos, esc(dir, dist));
            base[1] += alto;
            *r = Tiro { flags, tex: 3, gris: 0x8C, base, vel: tiro(yaw, pitch, v), gravedad: gravedad * G, pos: base, tam, crece, giro,
                espera: espera * 30.0, paso: 96.0 / (vida * 1.6 * 30.0), dir, levanta: levanta[0],
                levanta_paso: (levanta[1] - levanta[0]) / (vida * 30.0), cerca, ancho, grupo: self.grupo, ..TIRO };
        }
    }

    /// EftWaterRing_Spawn.
    #[allow(clippy::too_many_arguments)]
    fn anillo(&mut self, pos: V3, tam: f32, crece: f32, freno: f32, alfa: f32, vida: f32, espera: f32, gris: u8, tex: u8, flags: u16) {
        if let Some(a) = self.anillos.iter_mut().find(|a| a.flags == 0) {
            let entra = flags & ENTRA != 0;
            *a = Anillo { flags, tex, gris, pos, tam, crece, freno: 1.0 / freno, espera: espera * 30.0,
                alfa: if entra { 0.0 } else { alfa }, alfa_max: if entra { alfa } else { 0.0 },
                paso: alfa / (vida * if entra { 0.3 } else { 1.0 } * 30.0), funde: vida * if entra { 0.7 } else { 1.0 }, grupo: self.grupo };
        }
    }

    /// EftWater_AddSplash: `ra` + `rb` rociones y `ga` + `gb` gotas repartidos en círculo, y cuatro anillos.
    fn salpicar(&mut self, pos: V3, [ra, rb, ga, gb]: [u32; 4], k: f32) {
        let f = |s: &mut Self, a: f32, b: f32| s.azar.f() * a + b;
        let alto = 7.0 * k;
        let mas = f(self, 0.2, 0.0);
        let yaw = f(self, 360.0, 0.0);
        for i in 0..ra {
            let (crece, vida, pitch) = (f(self, 2.4, 5.6), f(self, 0.4, 0.5), f(self, 12.5, 62.5));
            self.rocio(pos, 0.0, alto, yaw + 360.0 / ra as f32 * i as f32, pitch, 0.0, [0.8, 0.65], 40.0 * k, 0.0, crece * k, 6.4 * k,
                mas + 1.0, 1.2, vida, 0.0, SUBE | VIVA);
        }
        let yaw = f(self, 360.0, 0.0);
        for i in 0..rb {
            let (crece, vida, pitch) = (f(self, 4.0, 6.0), f(self, 0.4, 0.8), f(self, 12.5, 72.5));
            self.rocio(pos, 2.0, alto, yaw + 360.0 / rb as f32 * i as f32, pitch, 0.0, [0.9, 0.75], 40.0 * k, 0.0, crece * k, 6.4 * k,
                mas + 1.2, 0.7, vida, 0.1, SUBE | ESPERA);
        }
        let yaw = f(self, 360.0, 0.0);
        for i in 0..ga {
            let (v, crece) = (f(self, 40.0, 110.0), f(self, 4.0, 8.0));
            let (vida, pitch) = (f(self, 0.5, 0.9), f(self, 10.0, 72.0));
            self.gota(pos, yaw + 360.0 / ga as f32 * i as f32, pitch, v * k, 2.0 * k, crece * k, 11.0 * k, vida, 4, SUBE | ENTRA | VIVA);
        }
        let yaw = f(self, 360.0, 0.0);
        for i in 0..gb {
            let (crece, vida, pitch) = (f(self, 4.0, 8.0), f(self, 0.6, 1.4), f(self, 10.0, 75.0));
            self.gota(pos, yaw + 360.0 / gb as f32 * i as f32, pitch, 55.0 * k, 2.0 * k, crece * k, 3.5 * k, vida, 1, SALE | VIVA);
        }
        self.anillo(pos, 5.0 * k, 12.0 * k, -4.0, 96.0, 1.4, 0.0, 0x80, 0, SALE | ENTRA | VIVA);
        self.anillo(pos, 8.0 * k, 6.0 * k, -24.0, 112.0, 1.5, 0.0, 0xFF, 2, SALE | ENTRA | VIVA);
        self.anillo(pos, 10.0 * k, 4.0 * k, -24.0, 96.0, 1.2, 0.9, 0xFF, 2, SALE | ENTRA | ESPERA);
        self.anillo(pos, 10.0 * k, 4.0 * k, -24.0, 88.0, 1.2, 0.5, 0xFF, 2, SALE | ENTRA | ESPERA);
    }

    /// EftWater_UpdateBlast con los ki blasts de los dos (posición y radio), a la vez que `paso`: los que cruzan el agua salpican. Devuelve
    /// si alguno ha entrado y si alguno ha salido (los sonidos 0x3C y 0x3D).
    pub fn ki_blasts(&mut self, nivel: f32, k: [[Option<(V3, f32)>; 4]; 2]) -> [bool; 2] {
        let mut suena = [false; 2];
        for (l, lado) in k.into_iter().enumerate() {
            for (i, q) in lado.into_iter().enumerate() {
                let antes = core::mem::replace(&mut self.kis[l][i], q.map(|q| q.0));
                let (Some((p, radio)), Some(a)) = (q, antes) else { continue };
                let entra = p[1] >= nivel && a[1] <= nivel;
                if !entra && !(p[1] <= nivel && nivel <= a[1]) || p[1] == a[1] {
                    continue;
                }
                // uno nuevo en el mismo sitio de la lista no ha cruzado nada
                let d: V3 = core::array::from_fn(|j| p[j] - a[j]);
                if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] > 200.0 * 200.0 {
                    continue;
                }
                let f = (nivel - a[1]) / d[1];
                self.ki_blast([a[0] + d[0] * f, nivel - 1.0, a[2] + d[2] * f], d[1], radio);
                suena[!entra as usize] = true;
            }
        }
        suena
    }

    /// EftWater_AddSplashFor de un ki blast (EFT_WATER_SPLASH_BLAST) que cruza el agua: `dy`, lo que baja o sube en el paso.
    fn ki_blast(&mut self, pos: V3, dy: f32, radio: f32) {
        let v = (dy.abs().min(20.0) * 0.8 + self.azar.f() * 3.0 - 1.5) * radio / 5.0;
        self.salpicar(pos, [4, 3, 2, 2], crate::sqrt(v.abs()) * 0.33 * 0.8);
    }

    /// EftWater_UpdateBlast con un registro de una técnica: `h`, la altura de su dueño × 0.05; `sitio`, el escenario.
    pub fn tecnica(&mut self, nivel: f32, sitio: u32, h: f32, r: &RegTec) {
        let marca = nivel + if sitio == 12 { 5.0 } else { 0.0 };
        let (mut p, mut a) = (r.pos, r.prev);
        if let Some(q) = r.golpe {
            a = sum(q, esc(norm(crate::ptcl::res(a, p)), r.radio));
            p = q;
        }
        if p[1] >= marca && a[1] <= marca || p[1] <= marca && marca <= a[1] {
            let calla = &mut self.calla[r.lado as usize & 1];
            if *calla > 0 {
                *calla -= 1;
                return;
            }
            *calla = r.calla;
            let d = crate::ptcl::res(p, a);
            let f = if d[1] != 0.0 { ((nivel - a[1]) / d[1]).clamp(0.0, 1.0) } else { 1.0 };
            self.salpicar([a[0] + d[0] * f, nivel - 1.0, a[2] + d[2] * f], [7, 4, 3, 2], h * crate::sqrt(d[1].abs().min(20.0)) * 0.33 * 1.2);
        } else if p[1] < marca + 12.0 && p[1] > marca - if sitio == 10 { 0.0 } else { 6.0 } {
            // EftWaterTrail_Spawn: lo mismo que un cuadro par de la estela de un luchador, todo de un mismo rastro
            self.rastro = self.rastro.checked_add(1).unwrap_or(1);
            self.grupo = self.rastro;
            self.estelar([p[0], nivel - 1.0, p[2]], crate::ptcl::res(p, a), h, 0);
            self.grupo = 0;
        }
    }

    /// EftWater_Update: quien no está en una técnica deja de callar.
    pub fn en_tecnica(&mut self, l: [bool; 2]) {
        for (c, l) in self.calla.iter_mut().zip(l) {
            if !l {
                *c = 0;
            }
        }
    }

    /// EftWaterTrail_UpdateList: solo los cinco rastros más nuevos siguen enteros; los demás se van en 0.1 s.
    fn limitar_rastros(&mut self) {
        let ultimo = self.rastro;
        let hace = |g: u16| ultimo.wrapping_sub(g).min(63) as u32;
        let (mut hay, mut desde) = (0u64, 64);
        for g in self.gotas.iter().chain(&self.rociones).filter(|t| t.flags != 0).map(|t| t.grupo)
            .chain(self.anillos.iter().filter(|a| a.flags != 0).map(|a| a.grupo)).filter(|&g| g != 0) {
            hay |= 1 << hace(g);
        }
        let mut n = 0;
        for k in 0..64 {
            n += hay >> k & 1;
            if n > 5 {
                desde = k as u32;
                break;
            }
        }
        for t in self.gotas.iter_mut().filter(|t| t.flags != 0 && t.flags & ACABA == 0 && t.grupo != 0 && hace(t.grupo) >= desde) {
            t.paso = if t.flags & SUBE != 0 { 128.0 - t.alfa } else { t.alfa } / 3.0;
            t.flags |= ACABA;
        }
        for t in self.rociones.iter_mut().filter(|t| t.flags != 0 && t.flags & ACABA == 0 && t.grupo != 0 && hace(t.grupo) >= desde) {
            t.paso = (96.0 - t.alfa) / 3.0;
            t.flags |= ACABA;
        }
        for a in self.anillos.iter_mut().filter(|a| a.flags != 0 && a.flags & ACABA == 0 && a.grupo != 0 && hace(a.grupo) >= desde) {
            a.paso = a.alfa / 3.0;
            a.flags |= ACABA;
        }
    }

    /// EftWater_UpdateWakes de un luchador: `vel`, lo que se ha movido en el paso; `n`, los cuadros que lleva.
    fn estelar(&mut self, pos: V3, vel: V3, h: f32, n: u32) {
        let f = |s: &mut Self, a: f32, b: f32| s.azar.f() * a + b;
        let mut k = crate::sqrt(crate::sqrt(vel[0] * vel[0] + vel[2] * vel[2])) * 0.26;
        if k < 0.9 {
            k *= 0.65;
        }
        let (k, yaw) = (k * h, crate::batalla::atan2(vel[0], vel[2]).to_degrees());
        let par = n & 1 == 0;
        for i in 0..1 + par as u32 {
            let (tam, crece) = (f(self, 3.0, 1.0), f(self, 3.0, 5.0));
            let (vida, pitch, giro) = (f(self, 0.2, 0.3), f(self, 10.0, 50.0), f(self, core::f32::consts::TAU, 0.0));
            let lado = if par { i } else { self.azar.u() & 1 };
            self.rocio(pos, 0.0, 7.0 * k, yaw - 60.0 + lado as f32 * 120.0, pitch, giro, [0.8, if par { 0.6 } else { 0.5 }], 40.0 * k, tam,
                crece * k, 6.4 * k, 1.0, 1.5, vida, 0.0, SUBE | VIVA);
        }
        if par {
            let (crece, vida, pitch) = (f(self, 3.5, 6.5), f(self, 0.2, 0.4), f(self, 10.0, 60.0));
            let lado = (self.azar.u() & 1) as f32 * 60.0;
            self.gota(pos, yaw - 30.0 + lado, pitch, 90.0 * k, 2.0 * k, crece * k, 9.0 * k, vida, 4, SUBE | ENTRA | VIVA);
            let (crece, vida, pitch) = (f(self, 3.5, 6.5), f(self, 0.3, 0.6), f(self, 10.0, 70.0));
            self.gota(pos, yaw, pitch, 55.0 * k, 2.0 * k, crece * k, 3.5 * k, vida, 1, SALE | VIVA);
        }
        if n % 3 == 0 {
            self.anillo(pos, 0.0, 10.0 * k, -24.0, 112.0, 0.6, 0.1, 0xFF, 2, SALE | ENTRA | ESPERA);
        }
    }

    /// Un paso de 30 Hz con el agua a `nivel` (la y del juego).
    pub fn paso(&mut self, nivel: f32, l: [Luchador; 2]) {
        for (i, x) in l.into_iter().enumerate() {
            let p = self.antes[i].replace(x);
            let Some(p) = p.filter(|_| !x.recolocado) else {
                self.estela[i] = None;
                continue;
            };
            let vel: V3 = core::array::from_fn(|k| x.pos[k] - p.pos[k]);
            let en = [x.pos[0], nivel - 1.0, x.pos[2]];
            if x.hundido != p.hundido {
                self.salpicar(en, [7, 4, 3, 2], x.h * crate::sqrt(vel[1].abs()) * 0.33);
            }
            // petición 0x19: en la superficie y a más de 70 km/h
            let v2 = vel[0] * vel[0] + vel[1] * vel[1] + vel[2] * vel[2];
            self.estela[i] = if x.superficie && v2 > 6.481_480_6 * 6.481_480_6 { Some(self.estela[i].map_or(0, |n| n + 1)) } else { None };
            if let Some(n) = self.estela[i] {
                self.estelar(en, vel, x.h, n);
            }
        }
        for g in self.gotas.iter_mut().filter(|g| g.flags != 0) {
            let sube = g.flags & SUBE != 0;
            let cambia = |g: &mut Tiro| {
                g.alfa = if sube { (g.alfa + g.paso).min(128.0) } else { (g.alfa - g.paso).max(0.0) };
                g.alfa == if sube { 128.0 } else { 0.0 }
            };
            // al llegar al final se marca, y en el mismo paso se acaba
            if g.mover() && cambia(g) {
                g.flags = 0;
            }
        }
        for r in self.rociones.iter_mut().filter(|r| r.flags != 0) {
            if r.mover() {
                r.alfa += r.paso;
                if r.alfa >= 96.0 {
                    r.flags = 0;
                }
            }
        }
        for a in self.anillos.iter_mut().filter(|a| a.flags != 0) {
            a.mover(nivel);
        }
        self.limitar_rastros();
    }
}

impl Anillo {
    /// EftWaterRing_Update.
    fn mover(&mut self, nivel: f32) {
        if self.flags & ESPERA != 0 {
            self.espera -= 1.0;
            if self.espera <= 0.0 {
                self.flags = self.flags & !ESPERA | VIVA;
            }
        }
        if self.flags & VIVA != 0 {
            self.pos[1] = nivel - 4.0;
            self.tam += self.crece;
            self.crece += self.crece * self.freno;
            if self.flags & ACABA == 0 {
                if self.flags & ENTRA != 0 {
                    self.alfa += self.paso;
                    if self.alfa >= self.alfa_max {
                        self.alfa = self.alfa_max;
                        self.flags &= !ENTRA;
                        if self.flags & SALE != 0 {
                            self.alfa_max = 0.0;
                            self.paso = self.alfa / (self.funde * 30.0);
                        }
                    }
                } else if self.flags & SALE != 0 {
                    self.alfa -= self.paso;
                    if self.alfa <= self.alfa_max {
                        self.alfa = self.alfa_max;
                        self.flags = self.flags & !SALE | ACABA;
                    }
                }
            }
        }
        if self.flags & ACABA != 0 {
            self.alfa -= self.paso;
            if self.alfa <= 0.0 {
                self.flags |= MUERTA;
            }
        }
        if self.flags & MUERTA != 0 {
            self.flags = 0;
        }
    }
}

/// EftUtil_MakeFacingMtx de un rocío: los ejes de su ancho y de su largo. `cam`: hacia dónde mira la cámara.
pub fn ejes_rocio(r: &Tiro, cam: V3) -> (V3, V3) {
    use crate::ptcl::{cruz, punto, res};
    // Vec3_Lerp: hacia arriba (la y del juego baja) y hacia su dirección
    let d = sum([0.0, -r.levanta, 0.0], esc(r.dir, 1.0 - r.levanta));
    let p = punto(cam, d);
    let a = esc(norm(res(d, if p < 0.0 { esc(cam, -1.0) } else { cam })), p.abs() * 0.5);
    let z = norm(sum(d, a));
    (norm(cruz(cam, z)), z)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn en(y: f32, x: f32, hundido: bool, superficie: bool) -> Luchador {
        Luchador { pos: [x, y, 0.0], h: 0.9, hundido, superficie, recolocado: false }
    }

    #[test]
    fn salpica_al_hundirse_y_se_acaba() {
        let mut a = AguaFx::nuevo();
        a.paso(30.0, [en(20.0, 0.0, false, true), en(0.0, 500.0, false, false)]);
        assert!(!a.hay());
        a.paso(30.0, [en(29.0, 0.0, true, true), en(0.0, 500.0, false, false)]);
        let n = |a: &AguaFx| (a.gotas.iter().filter(|g| g.flags != 0).count(), a.rociones.iter().filter(|g| g.flags != 0).count(),
            a.anillos.iter().filter(|g| g.flags != 0).count());
        // 3 + 2 gotas, 7 + 4 rociones y 4 anillos; ir a 9 por paso deja además un rocío par, dos gotas y un anillo
        assert_eq!(n(&a), (7, 13, 5));
        for _ in 0..120 {
            a.paso(30.0, [en(60.0, 0.0, true, false), en(0.0, 500.0, false, false)]);
        }
        assert_eq!(n(&a), (0, 0, 0));
    }

    #[test]
    fn una_tecnica_a_ras_deja_rastro_y_al_cruzar_salpica() {
        let mut a = AguaFx::nuevo();
        let l = [en(-200.0, 0.0, false, false), Luchador::default()];
        let r = |y0: f32, y1: f32, x: f32| RegTec { lado: 0, pos: [x, y1, 0.0], prev: [x - 30.0, y0, 0.0], radio: 5.0, golpe: None, calla: 0 };
        a.tecnica(30.0, 0, 0.9, &r(10.0, 12.0, 0.0));
        assert!(a.gotas.iter().all(|g| g.flags == 0), "muy por encima");
        let grupos = |a: &AguaFx| {
            let mut v: Vec<u16> = a.rociones.iter().filter(|r| r.flags != 0 && r.flags & ACABA == 0).map(|r| r.grupo).collect();
            v.sort();
            v.dedup();
            v.len()
        };
        for i in 0..20 {
            a.tecnica(30.0, 0, 0.9, &r(27.0, 27.0, i as f32 * 30.0));
            a.paso(30.0, l);
            assert!(grupos(&a) <= 5);
        }
        assert_eq!(grupos(&a), 5);
        for _ in 0..60 {
            a.paso(30.0, l);
        }
        assert!(a.gotas.iter().chain(&a.rociones).all(|g| g.flags == 0) && a.anillos.iter().all(|g| g.flags == 0));
        // de arriba abajo salpica como un luchador; un rayo que barre, uno de cada cuatro registros
        a.tecnica(30.0, 0, 0.9, &r(20.0, 40.0, 0.0));
        assert_eq!(a.rociones.iter().filter(|r| r.flags != 0).count(), 11);
        for i in 0..4 {
            a.tecnica(30.0, 0, 0.9, &RegTec { lado: 1, calla: 3, ..r(20.0, 40.0, i as f32) });
        }
        assert_eq!(a.rociones.iter().filter(|r| r.flags != 0).count(), 22);
    }

    #[test]
    fn la_estela_sigue_mientras_va_deprisa() {
        let mut a = AguaFx::nuevo();
        for i in 0..30 {
            a.paso(30.0, [en(20.0, i as f32 * 18.0, false, true), Luchador::default()]);
        }
        assert!(a.hay() && a.rociones.iter().filter(|r| r.flags != 0).count() > 8);
        assert!(a.anillos.iter().all(|x| x.tam < 400.0));
        for _ in 0..60 {
            a.paso(30.0, [en(20.0, 522.0, false, true), Luchador::default()]);
        }
        assert!(!a.hay());
        // ejes perpendiculares a la cámara y levantado
        let mut r = TIRO;
        (r.dir, r.levanta) = ([1.0, 0.0, 0.0], 0.8);
        let (x, z) = ejes_rocio(&r, [0.0, 0.0, 1.0]);
        assert!(x[2].abs() < 1e-3 && z[1] < -0.8, "{x:?} {z:?}");
    }
}
