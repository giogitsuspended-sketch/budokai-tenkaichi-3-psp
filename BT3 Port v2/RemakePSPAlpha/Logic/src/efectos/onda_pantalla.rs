//! Ondas de choque de la pantalla (ScrWarp, src/battle/stg_b.c:1192-1575): anillos que crecen y vuelven a pintar el
//! cuadro con las coordenadas de textura desplazadas. Aquí, la lógica (Alloc, IsOnScreen, Step, UpdateAll, Spawn); el
//! dibujo está en graficos/onda_ge.rs. Las lanza la transformación al volver el luchador (efectos/transformacion.rs).
//!
//! Todo va en píxeles del cuadro del juego (512 x 448, que la tele enseña en 4:3); `a_psp` los pasa a los 480 x 272 de la
//! PSP con la misma altura de imagen. Diferencias: una sola vista; el port enseña más escena a los lados, así que se
//! acepta un centro en todo el ancho de la PSP; las coordenadas de textura las recorta el GE en los cuatro bordes.

pub const MAX: usize = 10;
pub const DIRS: usize = 20;
/// SCRWARP_ALPHA: 128 / 255.
const ALFA: f32 = 128.0 / 255.0;
/// Píxeles de la PSP por píxel del juego: la altura entera (272 / 448) y el ancho de una imagen 4:3 de 272 de alto.
const KX: f32 = 272.0 * 4.0 / 3.0 / 512.0;
const KY: f32 = 272.0 / 448.0;

pub fn a_psp(p: [f32; 2]) -> [f32; 2] {
    [(p[0] - 256.0) * KX + 240.0, p[1] * KY]
}

pub fn de_psp(p: [f32; 2]) -> [f32; 2] {
    [(p[0] - 240.0) / KX + 256.0, p[1] / KY]
}

/// ScrWarpObj.
#[derive(Clone, Copy)]
struct Onda {
    viva: bool,
    situada: bool,
    vida: f32,
    radio: f32,
    vel: f32,
    vel_paso: f32,
    ancho: f32,
    ancho_paso: f32,
    alfa: f32,
    pos: [f32; 3],
    centro: [f32; 2],
    azar: [f32; DIRS],
}
const ONDA0: Onda = Onda { viva: false, situada: false, vida: 0.0, radio: 0.0, vel: 0.0, vel_paso: 0.0, ancho: 0.0,
    ancho_paso: 0.0, alfa: 0.0, pos: [0.0; 3], centro: [0.0; 2], azar: [0.0; DIRS] };

/// Una onda lista para dibujar: por dirección, los vértices (dentro, medio, fuera) en el cuadro y de dónde sale su
/// textura, y el alfa (0x80 = 1) de cada fila.
pub struct Malla {
    pub xy: [[[f32; 2]; 3]; DIRS],
    pub uv: [[[f32; 2]; 3]; DIRS],
    pub alfa: [u32; 3],
}

pub struct Ondas {
    o: [Onda; MAX],
    semilla: u32,
}

impl Ondas {
    pub const fn nuevo() -> Ondas {
        Ondas { o: [ONDA0; MAX], semilla: 0x1357_9BDF }
    }

    /// ScrWarp_Reset.
    pub fn vaciar(&mut self) {
        self.o = [ONDA0; MAX];
    }

    pub fn activas(&self) -> bool {
        self.o.iter().any(|o| o.viva)
    }

    /// Rand_Float01.
    fn azar(&mut self) -> f32 {
        self.semilla = self.semilla.wrapping_mul(1103515245).wrapping_add(12345);
        ((self.semilla >> 8) & 0xFFFF) as f32 / 65535.0
    }

    /// ScrWarp_Spawn en un punto del mundo. false si las diez están en uso.
    pub fn lanzar(&mut self, pos: [f32; 3], segundos: f32, radio: f32, ancho: f32, vel: f32, temblor: f32) -> bool {
        let Some(i) = self.o.iter().position(|o| !o.viva) else { return false };
        let vida = segundos * 30.0;
        let mut azar = [0.0; DIRS];
        for a in azar.iter_mut() {
            *a = 0.5 - temblor * 0.5 + self.azar() * temblor;
        }
        self.o[i] = Onda { viva: true, situada: false, vida, radio, vel, vel_paso: -(vel * 0.3 / vida), ancho,
            ancho_paso: ancho * 3.2 / vida, alfa: ALFA, pos, centro: [0.0; 2], azar };
        true
    }

    /// ScrWarp_UpdateAll + ScrWarp_Step: una actualización de 30 Hz. `proyecta`: un punto del mundo en píxeles de la PSP,
    /// None detrás de la cámara; el centro se fija en el primer paso de la onda.
    pub fn paso(&mut self, proyecta: &dyn Fn([f32; 3]) -> Option<[f32; 2]>) {
        for o in self.o.iter_mut().filter(|o| o.viva) {
            if !o.situada {
                match proyecta(o.pos).filter(|p| p[0] > 0.0 && p[0] < 480.0 && p[1] > 0.0 && p[1] < 272.0) {
                    Some(p) => (o.centro, o.situada) = (de_psp(p), true),
                    None => {
                        o.viva = false;
                        continue;
                    }
                }
            }
            o.vida -= 1.0;
            if o.vida <= 0.0 || o.radio > 600.0 {
                o.viva = false;
                continue;
            }
            // el juego calcula aquí los vértices, con el ancho y la velocidad de antes de sumar: `malla` los deshace
            o.radio += o.vel;
            o.vel += o.vel_paso;
            o.ancho += o.ancho_paso;
            if o.vida <= 6.0 {
                o.alfa = (o.alfa - ALFA / 6.0).max(0.0);
            }
        }
    }

    /// Los vértices de la onda `i` (ScrWarp_Step y ScrWarp_Draw) en píxeles de la PSP; None si no se dibuja.
    pub fn malla(&self, i: usize) -> Option<Malla> {
        let o = self.o.get(i).filter(|o| o.viva && o.situada)?;
        let ancho = o.ancho - o.ancho_paso;
        let a = (o.alfa * 255.0 + 0.001) as u32;
        let mut m = Malla { xy: [[[0.0; 2]; 3]; DIRS], uv: [[[0.0; 2]; 3]; DIRS], alfa: [a / 8, a, a / 8] };
        for k in 0..DIRS {
            // gScrWarp->dir: seno y coseno de -pi + k·pi/10
            let ang = -core::f32::consts::PI + k as f32 * core::f32::consts::PI / 10.0;
            let (s, c) = (crate::batalla::sin(ang), crate::batalla::cos(ang));
            let en = |r: f32| a_psp([o.centro[0] + s * r, o.centro[1] + c * r]);
            m.uv[k] = [en(o.radio), en(o.radio + ancho * 0.5), en(o.radio + ancho)];
            m.xy[k] = [m.uv[k][0], en(o.radio + ancho * o.azar[k]), m.uv[k][2]];
        }
        Some(m)
    }
}
