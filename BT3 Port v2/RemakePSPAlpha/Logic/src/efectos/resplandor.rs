//! Resplandor del movimiento rápido (EftGlow, battle/eft_p_b.c y eft_q.c): la estela que envuelve al luchador en el dash
//! dragón, el dash circular, la subida y la bajada rápidas y las embestidas (`Batalla::resplandor`). Mientras está, sustituye
//! al aura. No tiene que ver con Max Power: en PCSX2, con la barra llena y quieto, no aparece.
//!
//! Hasta 14 cuadros nuevos por paso, 65 vivos, en diez nodos del cuerpo; cada uno sale por un perfil alrededor del eje del
//! luchador, con la orientación de hasta 4 pasos antes. Se simula en coordenadas del juego, 30 pasos por segundo. Datos:
//! assets/resplandor.bin (export_psp_resplandor.py).
//!
//! Diferencias: generador aleatorio propio; 70 cuadros por luchador (en el juego, entre los dos); los que nacen mientras
//! se apaga (flag 2) no se crean, porque el juego no los dibuja. El dibujo está en efectos/dibujo/resplandor.rs.

use crate::batalla::atan2;
use crate::ptcl::{Azar, Blk, IDENT, M3, V3, aplicar, asin, cruz, esc, norm, punto, res, rot_x, rot_y, rot_z, sum};

const PI: f32 = core::f32::consts::PI;
pub const CUADROS: usize = 70;
const MAX_VIVOS: usize = 0x41;
const NODOS: usize = 10;

/// Lo que se lee del luchador en cada paso, en coordenadas del juego.
pub struct Ctx<'a> {
    /// BtlCharApi_GetNodePos.
    pub nodo: &'a dyn Fn(i32) -> Option<V3>,
    /// Movimiento del paso anterior y hacia dónde mira.
    pub vel: V3,
    pub frente: V3,
    /// BtlCharApi_GetHeight y tipo de aura.
    pub altura: f32,
    pub tipo: i32,
}

/// Configuración (EftPGlowCfg y EftPGlowCfg2, la misma entrada).
#[derive(Clone, Copy)]
pub struct Cfg(pub Blk);

impl Cfg {
    fn f(&self, o: usize) -> f32 {
        self.0.f(o)
    }
    fn v4(&self, o: usize) -> [f32; 4] {
        [self.f(o), self.f(o + 4), self.f(o + 8), self.f(o + 12)]
    }
    fn v3(&self, o: usize) -> V3 {
        [self.f(o), self.f(o + 4), self.f(o + 8)]
    }
    /// Fracción de la vida en que empieza la segunda etapa del tamaño, y pasos por fotograma.
    fn etapa(&self) -> f32 {
        self.f(0)
    }
    fn anim(&self) -> f32 {
        self.f(4)
    }
    fn entra(&self) -> f32 {
        self.f(0x1A8)
    }
    fn sale(&self) -> f32 {
        self.f(0x1AC)
    }
    fn nodo(&self, n: usize) -> i32 {
        self.0.u32(0x490 + n * 0x18) as i32
    }
    fn forma(&self, n: usize) -> usize {
        self.0.u32(0x494 + n * 0x18) as usize
    }
    /// Factor del nodo: 0 largo, 1 ancho, 2 largo de la pareja, 3 su ancho; con la tabla de subir y bajar si `vertical`.
    fn factor(&self, n: usize, k: usize, vertical: bool) -> f32 {
        self.f(if vertical { 0x580 + n * 0x10 } else { 0x498 + n * 0x18 } + k * 4)
    }
    /// Valor base y su variación al azar del grupo `k` de la fila `fila` (EftPGlowKind).
    fn azar(&self, fila: usize, k: usize, az: &mut Azar) -> f32 {
        let o = 0xB4 + fila * 0x3C + k * 8;
        self.f(o) + self.f(o + 4) * az.f()
    }
    fn hueco(&self, fila: usize) -> V3 {
        self.v3(0xB4 + fila * 0x3C + 0x30)
    }
    pub fn esquina(&self, pareja: bool, i: usize) -> V3 {
        self.v3(0x290 + (pareja as usize * 4 + i) * 16)
    }
    /// uv de la esquina `i`: la pareja solo se voltea; las llamas además tienen dos fotogramas (uvA0, uvA1, uvA2, uvA3).
    pub fn uv(&self, pareja: bool, volteo: usize, fotograma: usize, i: usize) -> [f32; 2] {
        let o = if pareja { 0x410 + volteo * 0x40 } else { [0x310, 0x390, 0x350, 0x3D0][fotograma * 2 + volteo] };
        [self.f(o + i * 16), self.f(o + i * 16 + 4)]
    }
    /// Color `k` (0 base, 1..4 capas) del tipo de aura, 0..1; los tipos 8..10 usan la primera fila de la otra tabla.
    fn color(&self, tipo: i32, k: usize) -> [f32; 4] {
        let o = if tipo >= 8 { 0x8F0 } else { 0x620 + tipo.max(0) as usize * 0x50 };
        self.v4(o + k * 16).map(|x| x / 255.0)
    }
}

/// Las dos tablas del perfil (EftGlow_BuildTables): 20 puntos de la curva y 20 direcciones.
pub struct Perfil {
    punto: [V3; 20],
    dir: [V3; 20],
}

impl Perfil {
    pub fn nuevo(c: &Cfg) -> Perfil {
        let mut p = Perfil { punto: [[0.0; 3]; 20], dir: [[0.0; 3]; 20] };
        let k = c.f(0x1A4);
        let pt = |i: usize| esc(c.v3(0x1C0 + i * 16), k);
        for i in 0..20 {
            // EftGlow_Spline3: la parábola por tres puntos seguidos, en 0 y 0.5
            let t = (i % 2) as f32 * 0.5;
            let w = [t * t - 3.0 * t + 2.0, 4.0 * t - 2.0 * t * t, t * t - t];
            let q = i / 2;
            p.punto[i] = esc(sum(sum(esc(pt(q), w[0]), esc(pt(q + 1), w[1])), esc(pt(q + 2), w[2])), 0.5);
            let u = if i < 6 { i as f32 * 0.5 / 6.0 } else { (i - 6) as f32 * 0.5 / 14.0 + 0.5 };
            let a = (20.0 + u * 95.0) * PI / 180.0;
            let (s, co) = unsafe { (psp::math::sinf(a), psp::math::cosf(a)) };
            p.dir[i] = norm([0.0, -co, s]);
        }
        p
    }
}

/// EftPGlowPart.
#[derive(Clone, Copy)]
pub struct Cuadro {
    pub vivo: bool,
    pub pareja: bool,
    impar: bool,
    vertical: bool,
    dos_tex: bool,
    apaga: bool,
    etapa2: bool,
    nodo: u8,
    pub tex: u8,
    marco: u8,
    pub volteo: u8,
    pub fotograma: u8,
    reloj: u8,
    forma: u8,
    vida: f32,
    vida_max: f32,
    pub tam: f32,
    pub ancho: f32,
    pub largo: f32,
    pub ancho_k: f32,
    pub punta: f32,
    d_ancho: f32,
    d_largo: f32,
    dist: f32,
    ang: f32,
    dir_y: f32,
    hueco: V3,
    pub color: [f32; 4],
    d_color: [f32; 4],
    pub pos: V3,
    pub dir: V3,
}

const C0: Cuadro = Cuadro { vivo: false, pareja: false, impar: false, vertical: false, dos_tex: false, apaga: false,
    etapa2: false, nodo: 0, tex: 0, marco: 0, volteo: 0, fotograma: 0, reloj: 0, forma: 0, vida: 0.0, vida_max: 0.0, tam: 0.0,
    ancho: 0.0, largo: 0.0, ancho_k: 0.0, punta: 0.0, d_ancho: 0.0, d_largo: 0.0, dist: 0.0, ang: 0.0, dir_y: 0.0,
    hueco: [0.0; 3], color: [0.0; 4], d_color: [0.0; 4], pos: [0.0; 3], dir: [0.0; 3] };

impl Cuadro {
    /// EftGlow_CalcLength y EftGlow_CalcWidth en la etapa `e` (0 inicio, 1 medio, 2 final): (ancho, largo).
    fn medidas(&self, c: &Cfg, e: usize) -> (f32, f32) {
        let n = self.nodo as usize;
        let (mut w, mut l) = (c.f(0x2C + e * 4), c.f(0x3C + e * 4));
        if self.pareja {
            w *= c.f(0x5C + 8) * c.factor(n, 3, self.vertical);
            l *= c.f(0x68 + 8) * c.factor(n, 2, self.vertical);
        } else {
            w *= c.f(if self.impar { 0x5C } else { 0x60 }) * c.factor(n, 1, self.vertical);
            // peculiaridad original: el lado impar no lleva factor de largo
            l *= if self.impar { 1.0 } else { c.f(0x68) } * c.factor(n, 0, self.vertical);
        }
        if self.dos_tex {
            w *= c.f(0x4C);
            l *= c.f(0x54);
        }
        (w, l)
    }
}

/// Emisor de un luchador (EftPGlow) y sus cuadros.
pub struct Resplandor {
    pub cuadros: [Cuadro; CUADROS],
    activo: bool,
    apagando: bool,
    pedido: bool,
    /// Clase de la acción al empezar: 3 subida rápida, 4 bajada rápida, 5 secuencia de rush, 1 lo demás.
    clase: u8,
    lados: u32,
    nodo: usize,
    cuenta: usize,
    hay_pareja: bool,
    vivos: usize,
    fundido: i8,
    pub alfa: f32,
    escala: f32,
    marcos: [M3; 5],
    nodos: [V3; NODOS],
    hueco: V3,
    pub tipo: i32,
}

impl Resplandor {
    pub const fn nuevo() -> Resplandor {
        Resplandor { cuadros: [C0; CUADROS], activo: false, apagando: false, pedido: false, clase: 1, lados: 0, nodo: 0,
            cuenta: 0, hay_pareja: false, vivos: 0, fundido: 0, alfa: 0.0, escala: 1.0, marcos: [IDENT; 5],
            nodos: [[0.0; 3]; NODOS], hueco: [0.0; 3], tipo: 0 }
    }
    pub fn vaciar(&mut self) {
        *self = Resplandor::nuevo();
    }
    /// EftGlow_IsActive: también mientras se apaga.
    pub fn activo(&self) -> bool {
        self.activo
    }

    /// BtlFx_UpdatePowerUpLook y EftGlowTask_Update: un paso de 30 Hz. `pide`: la clase de la acción mientras dura la
    /// petición 4; `mata`: la petición 5.
    #[inline(never)]
    pub fn paso(&mut self, cfg: &Cfg, perfil: &Perfil, c: &Ctx, pide: Option<u8>, mata: bool, az: &mut Azar) {
        if mata {
            self.vaciar();
            self.pedido = pide.is_some();
            return;
        }
        if let (Some(clase), false) = (pide, self.pedido) {
            self.empezar(cfg, c, clase, az);
        }
        if pide.is_none() && self.pedido && self.activo && !self.apagando {
            // EftGlow_FadeOut (eft_q.c:393): `fadeFrom = 1` is the brightness itself (+0x3C, `alpha` in eft_p_b.c). When the move ends the glow
            // jumps to its full brightness, however short the move was, and fades from there: the flash on arrival
            (self.apagando, self.fundido, self.alfa) = (true, 2, 1.0);
        }
        self.pedido = pide.is_some();
        if !self.activo {
            return;
        }
        self.tipo = c.tipo.clamp(0, 10).min(8);
        self.escala = c.altura / 19.35;
        self.leer_nodos(cfg, c);
        // EftGlow_UpdateFrames: al apagarse se queda con la última orientación
        if !self.apagando {
            self.marcos[0] = self.marco(c);
        }
        for i in (1..5).rev() {
            self.marcos[i] = self.marcos[i - 1];
        }
        if !self.apagando && self.vivos < MAX_VIVOS {
            for _ in 0..14.min(MAX_VIVOS - self.vivos) {
                self.siguiente(cfg, az);
            }
        }
        match self.fundido {
            1 => {
                self.alfa += 1.0 / cfg.entra();
                if self.alfa >= 1.0 {
                    (self.alfa, self.fundido) = (1.0, 0);
                }
            }
            2 => {
                self.alfa -= 1.0 / cfg.sale();
                if self.alfa <= 0.0 {
                    self.vaciar();
                    return;
                }
            }
            _ => {}
        }
        self.mover(cfg, perfil, c, az);
    }

    fn leer_nodos(&mut self, cfg: &Cfg, c: &Ctx) {
        for (i, n) in self.nodos.iter_mut().enumerate() {
            *n = (c.nodo)(cfg.nodo(i)).unwrap_or(*n);
        }
    }

    /// EftGlow_Begin: también reinicia el que hay, con sus cuadros.
    fn empezar(&mut self, cfg: &Cfg, c: &Ctx, clase: u8, az: &mut Azar) {
        (self.activo, self.apagando, self.hay_pareja) = (true, false, false);
        (self.clase, self.cuenta, self.vivos) = (clase, 0, 0);
        self.sortear_hueco(cfg, az);
        self.leer_nodos(cfg, c);
        self.marcos = [self.marco(c); 5];
        (self.fundido, self.alfa) = (1, 0.0);
    }

    fn sortear_hueco(&mut self, cfg: &Cfg, az: &mut Azar) {
        let x = cfg.f(0x1B0) * (az.f() - az.f());
        let y = cfg.f(0x1B4) * (az.f() - az.f());
        self.hueco = [x, y, cfg.f(0x1B8)];
    }

    /// EftGlow_CalcFrame: la z del emisor apunta en contra del movimiento.
    fn marco(&self, c: &Ctx) -> M3 {
        if self.clase == 5 {
            let d = norm(res((c.nodo)(3).unwrap_or([0.0; 3]), (c.nodo)(0x2E).unwrap_or([0.0; 3])));
            return rot_y(&rot_x(&IDENT, asin(-d[1])), atan2(d[0], d[2]));
        }
        let mut dir = norm(c.vel);
        if punto(dir, dir) == 0.0 {
            dir = c.frente;
        }
        // BtlCharApi_GetFallSpeed: la velocidad vertical, positiva hacia abajo
        match self.clase {
            3 => dir[1] += c.vel[1] - 1.0,
            4 => dir[1] += c.vel[1] + 1.0,
            _ => {}
        }
        let dir = norm(dir);
        rot_y(&rot_x(&IDENT, asin(dir[1])), atan2(c.frente[0], c.frente[2]) + PI)
    }

    /// EftGlow_SpawnNext.
    fn siguiente(&mut self, cfg: &Cfg, az: &mut Azar) {
        let n = self.cuenta as f32;
        let (paso, base) = match self.nodo {
            3 => (-25.0, -40.0),
            4 => (25.0, 40.0),
            6 | 8 => (-35.0, -20.0),
            7 | 9 => (35.0, 20.0),
            _ => (25.0, if self.cuenta >= 2 { 105.0 } else { -25.0 }),
        };
        let ang = n * paso + base + az.f() * paso;
        let bit = 1 << self.nodo;
        let impar = self.lados & bit != 0;
        self.lados ^= bit;
        let vertical = self.clase == 3 || self.clase == 4;
        if !self.crear(cfg, ang, impar, false, vertical, az) {
            return;
        }
        if self.vivos < MAX_VIVOS {
            let pareja = if self.hay_pareja { az.u() % 5 == 0 } else { self.cuenta >= 3 || az.u() & 1 == 0 };
            if pareja && self.crear(cfg, ang, false, true, vertical, az) {
                self.hay_pareja = true;
            }
        }
        self.cuenta += 1;
        if self.cuenta >= 4 {
            (self.cuenta, self.hay_pareja) = (0, false);
            self.nodo += 1;
            if self.nodo >= NODOS {
                self.nodo = 0;
                self.sortear_hueco(cfg, az);
            }
        }
    }

    /// EftGlow_SpawnPart.
    fn crear(&mut self, cfg: &Cfg, ang: f32, impar: bool, pareja: bool, vertical: bool, az: &mut Azar) -> bool {
        let Some(i) = self.cuadros.iter().position(|q| !q.vivo) else { return false };
        let dos_tex = self.tipo >= 8;
        let capa = if dos_tex { az.u() as usize % 2 } else { 0 };
        let mut p = Cuadro { vivo: true, pareja, impar, vertical, dos_tex, nodo: self.nodo as u8, ang, ..C0 };
        let fila = if pareja { 2 } else if impar { 0 } else { 1 };
        p.vida = cfg.f(0x1C) + cfg.f(0x20) * az.f();
        p.vida_max = p.vida;
        let ((w0, l0), (w1, l1)) = (p.medidas(cfg, 0), p.medidas(cfg, 1));
        (p.ancho, p.largo) = (w0, l0);
        let t = p.vida * cfg.etapa();
        (p.d_ancho, p.d_largo) = ((w1 - w0) / t, (l1 - l0) / t);
        if dos_tex {
            p.tex = (az.u() % 2) as u8;
        }
        p.dir_y = cfg.azar(fila, 0, az);
        p.dist = cfg.azar(fila, 1, az);
        p.tam = cfg.azar(fila, 2, az) * self.escala;
        p.ancho_k = cfg.azar(fila, 3, az);
        p.punta = cfg.azar(fila, 4, az);
        let (h, k) = (esc(self.hueco, self.escala), cfg.hueco(fila));
        p.hueco = [h[0] * k[0], h[1] * k[1], h[2] * k[2]];
        let base = cfg.color(self.tipo, 0);
        let forma = cfg.forma(self.nodo);
        let brazo = self.nodo == 3 || self.nodo == 4;
        let forma = if pareja {
            p.color = cfg.color(self.tipo, 1 + capa);
            p.d_color[3] = p.color[3] / cfg.entra();
            if vertical {
                p.dist *= 0.3;
            }
            p.dist = p.dist * if vertical { self.cerca(brazo) } else { 1.0 } + 0.1;
            p.tam *= 1.3;
            forma + az.u() as usize % 3
        } else {
            let k = az.f() * 0.2 + 1.0;
            for j in 0..3 {
                p.color[j] = base[j] * k;
                p.d_color[j] = (base[j] - p.color[j]) / p.vida_max;
            }
            p.d_color[3] = base[3] / cfg.entra();
            if vertical {
                p.dir_y *= 1.7;
                p.dist *= 0.9 * self.cerca(brazo);
            } else if brazo {
                p.dist *= 0.7;
            }
            p.dist *= 0.85;
            p.tam *= 1.6;
            forma + az.u() as usize % 4
        };
        if vertical && brazo {
            p.hueco[2] *= 0.65;
        }
        p.color[3] = 0.0;
        p.forma = forma.min(19) as u8;
        p.volteo = (az.u() % 2) as u8;
        p.fotograma = (az.u() % 2) as u8;
        p.reloj = (az.u() % (cfg.anim() as u32).max(1)) as u8;
        self.cuadros[i] = p;
        true
    }

    /// Al subir o bajar, los nodos del centro y de los brazos salen más pegados al cuerpo.
    fn cerca(&self, brazo: bool) -> f32 {
        match self.nodo {
            0 => 0.5,
            1 => 0.65,
            _ if brazo => 0.5,
            _ => 1.0,
        }
    }

    /// EftGlow_StepParts.
    fn mover(&mut self, cfg: &Cfg, perfil: &Perfil, c: &Ctx, az: &mut Azar) {
        // EftGlow_CalcDrift: cuánto se inclinan todos este paso
        let k = cfg.f(0xC) + cfg.f(0x10) * az.f();
        let eje = norm(res((c.nodo)(3).unwrap_or([0.0; 3]), (c.nodo)(0x30).unwrap_or([0.0; 3])));
        let deriva = sum(esc(eje, k), esc(c.vel, cfg.f(0x14)).map(|x| x.clamp(-0.5, 0.5)));
        self.vivos = 0;
        for p in self.cuadros.iter_mut().filter(|p| p.vivo) {
            if p.vida <= 0.0 {
                p.vivo = false;
                continue;
            }
            let marco = self.marcos[p.marco as usize];
            p.marco = (p.marco + 1).min(4);
            let f = p.forma as usize;
            let mut pt = esc(perfil.punto[f], self.escala * p.dist);
            pt[1] *= cfg.f(8);
            let dir = [perfil.dir[f][0], perfil.dir[f][1] * p.dir_y, perfil.dir[f][2]];
            let giro = rot_z(&IDENT, p.ang * PI / 180.0);
            p.pos = sum(self.nodos[p.nodo as usize], aplicar(&marco, sum(p.hueco, aplicar(&giro, pt))));
            p.dir = norm(sum(aplicar(&marco, aplicar(&giro, dir)), deriva));
            p.ancho = (p.ancho + p.d_ancho).max(0.0);
            p.largo = (p.largo + p.d_largo).max(0.0);
            if !p.etapa2 && cfg.etapa() < 1.0 - p.vida / p.vida_max {
                let (w, l) = p.medidas(cfg, 2);
                (p.d_ancho, p.d_largo) = ((w - p.ancho) / p.vida, (l - p.largo) / p.vida);
                p.etapa2 = true;
            }
            if p.vida_max - p.vida >= cfg.entra() {
                if p.vida > cfg.sale() {
                    p.d_color[3] = 0.0;
                } else if !p.apaga {
                    p.apaga = true;
                    p.d_color[3] = -p.color[3] / (p.vida + 1.0);
                }
            }
            for j in 0..4 {
                p.color[j] = (p.color[j] + p.d_color[j]).clamp(0.0, 1.0);
            }
            p.reloj += 1;
            if p.reloj as f32 >= cfg.anim() {
                p.reloj = 0;
                p.fotograma ^= 1;
            }
            p.vida -= 1.0;
            self.vivos += 1;
        }
    }

    /// Las cuatro esquinas de un cuadro (EftGlow_MakeFacingMtx y EftGlow_DrawParts). `vista`: eje de la cámara.
    pub fn esquinas(&self, cfg: &Cfg, p: &Cuadro, vista: V3) -> [V3; 4] {
        let d = punto(vista, p.dir);
        let (k, v) = if d < 0.0 { (-d * 0.4, esc(vista, -1.0)) } else { (d * 0.4, vista) };
        let z = norm(sum(p.dir, esc(norm(res(p.dir, v)), k)));
        let x = norm(cruz(vista, z));
        let y = norm(cruz(z, x));
        let (sx, sz) = (p.tam * p.ancho * p.ancho_k, p.tam * p.largo);
        core::array::from_fn(|i| {
            let e = cfg.esquina(p.pareja, i);
            let l = e[2] * sz * if i >= 2 { p.punta } else { 1.0 };
            sum(p.pos, sum(sum(esc(x, e[0] * sx), esc(y, e[1] * p.tam)), esc(z, l)))
        })
    }
}

#[cfg(target_os = "psp")]
#[path = "dibujo/resplandor.rs"]
mod dibujo;
