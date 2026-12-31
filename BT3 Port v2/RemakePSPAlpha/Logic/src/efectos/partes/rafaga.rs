//! Ráfagas de rayos radiales (EftRay, src/battle/eft_s.c:1918-2420): hasta 48 rayos por tarea que salen de un punto en
//! el plano de la cámara y se vuelven a sortear en cada paso. Son el tipo de parte 0 de los conjuntos de emisores
//! (EftEmit_SpawnType0, eft_h.c:1481, efectos/emisor.rs): los rayos del disparo del Kamehameha y de los golpes ki, y con
//! la variante 1 las líneas de toda la pantalla. 4 tareas como el juego (EftRayMgr_Init).
//!
//! Se simula en coordenadas del juego, 30 pasos por segundo; el dibujo está en efectos/dibujo/rafaga.rs.
//! Diferencias: generador aleatorio propio.

use crate::ptcl::{Azar, V3};

pub const TAREAS: usize = 4;
pub const RAYOS: usize = 48;

/// EftRayArg. `espacio`: 0 mundo (ejes de la cámara en `pos`), 1 pantalla de 512 x 448 centrada en la pelvis del rival.
#[derive(Clone, Copy)]
pub struct Arg {
    pub pos: V3,
    pub color: [f32; 4],
    /// Segundos; 0 = hasta que la paren.
    pub vida: f32,
    pub largo: f32,
    pub ancho: f32,
    /// Distancia del centro al arranque del rayo y su variación.
    pub dentro: f32,
    pub azar: f32,
    pub n: usize,
    pub pantalla: bool,
    pub retraso: f32,
    pub fundido: f32,
    /// Conjunto que la creó (`hoja >> 16` de las demás partes), para `vaciar_salvo`.
    pub conj: usize,
}

#[derive(Clone, Copy)]
pub struct Rayo {
    pub ang: f32,
    pub alfa: f32,
    pub largo: f32,
    pub ancho: f32,
    pub desde: f32,
}

#[derive(Clone, Copy)]
struct Tarea {
    viva: bool,
    apagando: bool,
    arg: Arg,
    /// Factor de alfa de la tarea.
    alfa: f32,
    vida: f32,
    retraso: f32,
    rayos: [Rayo; RAYOS],
}

const T0: Tarea = Tarea { viva: false, apagando: false, alfa: 0.0, vida: 0.0, retraso: 0.0,
    arg: Arg { pos: [0.0; 3], color: [0.0; 4], vida: 0.0, largo: 0.0, ancho: 0.0, dentro: 0.0, azar: 0.0, n: 0,
        pantalla: false, retraso: 0.0, fundido: 0.0, conj: 0 },
    rayos: [Rayo { ang: 0.0, alfa: 0.0, largo: 0.0, ancho: 0.0, desde: 0.0 }; RAYOS] };

const GRADO: f32 = core::f32::consts::PI / 180.0;

pub struct Modulo {
    t: [Tarea; TAREAS],
}

impl Modulo {
    pub const fn nuevo() -> Modulo {
        Modulo { t: [T0; TAREAS] }
    }
    pub fn vaciar(&mut self) {
        for t in self.t.iter_mut() {
            t.viva = false;
        }
    }
    pub fn vaciar_salvo(&mut self, conj: usize) {
        for t in self.t.iter_mut().filter(|t| t.arg.conj != conj) {
            t.viva = false;
        }
    }

    /// EftRay_Create + EftRay_Setup. None si no queda tarea libre.
    pub fn crear(&mut self, a: &Arg, az: &mut Azar) -> Option<usize> {
        let h = self.t.iter().position(|t| !t.viva)?;
        let t = &mut self.t[h];
        (t.viva, t.apagando, t.arg, t.alfa, t.vida, t.retraso) = (true, false, *a, 1.0, a.vida, a.retraso);
        t.arg.n = a.n.clamp(1, RAYOS);
        let n = t.arg.n;
        for (i, r) in t.rayos[..n].iter_mut().enumerate() {
            let f = az.f() * 5.0;
            *r = Rayo { ang: (i as f32 * 360.0 / n as f32 + (az.u() % 5) as f32) * GRADO,
                alfa: (a.color[3] - (az.u() % 16) as f32).max(0.0),
                largo: a.largo + az.f() * 20.0,
                ancho: if a.pantalla { a.ancho + az.f() * 4.0 } else { (a.ancho * f).max(0.4) },
                desde: az.f() * a.azar };
        }
        Some(h)
    }

    pub fn vivo(&self, h: usize) -> bool {
        self.t.get(h).is_some_and(|t| t.viva)
    }
    /// EftRay_SetPos: no mientras se apaga del todo.
    pub fn poner_pos(&mut self, h: usize, pos: V3) {
        if let Some(t) = self.t.get_mut(h).filter(|t| t.viva) {
            t.arg.pos = pos;
        }
    }
    /// EftRay_Kill: empieza el fundido y muere al acabarlo.
    pub fn parar(&mut self, h: usize) {
        if let Some(t) = self.t.get_mut(h) {
            t.apagando = true;
        }
    }

    /// EftRay_Update.
    pub fn paso(&mut self, az: &mut Azar) {
        for t in self.t.iter_mut().filter(|t| t.viva) {
            if t.retraso > 0.0 {
                t.retraso -= 1.0;
                continue;
            }
            if t.arg.vida > 0.0 {
                t.vida -= 1.0 / 30.0;
                t.apagando |= t.vida < 0.0;
            }
            if t.apagando {
                t.alfa -= if t.arg.fundido > 0.0 { 1.0 / t.arg.fundido } else { 1.0 };
                if t.alfa <= 0.0 {
                    t.viva = false;
                    continue;
                }
            }
            // EFT_RAY_MODE_CUT: las de pantalla mueren al empezar la cámara de una técnica
            if t.arg.pantalla && crate::ptcl::camara_tec() {
                t.viva = false;
                continue;
            }
            // SPIN / TECH / CUT: otro giro y otra alfa a cada rayo
            let giro = (az.u() % 360) as f32 * GRADO;
            let tope = (t.arg.color[3] as u32).max(1);
            let n = t.arg.n;
            for r in t.rayos[..n].iter_mut() {
                r.alfa = (az.u() as u32 % tope) as f32;
                r.ang += giro;
                if r.ang > core::f32::consts::TAU {
                    r.ang -= core::f32::consts::TAU;
                }
            }
        }
    }

    /// Las tareas que se ven: su parámetro, el factor de alfa y sus rayos.
    pub fn visibles(&self) -> impl Iterator<Item = (&Arg, f32, &[Rayo])> {
        self.t.iter().filter(|t| t.viva && t.retraso <= 0.0).map(|t| (&t.arg, t.alfa, &t.rayos[..t.arg.n]))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const A: Arg = Arg { pos: [1.0, 2.0, 3.0], color: [192.0, 192.0, 192.0, 112.0], vida: 0.5, largo: 60.0, ancho: 0.3,
        dentro: -1.2, azar: 0.3, n: 36, pantalla: false, retraso: 2.0, fundido: 10.0, conj: 3 };

    #[test]
    fn espera_vive_se_apaga_y_muere() {
        let (mut m, mut az) = (Modulo::nuevo(), Azar(7));
        let h = m.crear(&A, &mut az).unwrap();
        m.paso(&mut az);
        assert_eq!(m.visibles().count(), 0, "en el retraso no se ve");
        m.paso(&mut az);
        assert_eq!(m.visibles().count(), 1);
        for (a, f, r) in m.visibles() {
            assert!(f == 1.0 && r.len() == 36 && a.conj == 3);
            assert!(r.iter().all(|r| r.alfa <= 112.0 && r.ancho >= 0.4 && r.largo >= 60.0 && r.largo <= 80.0));
        }
        let mut n = 0;
        while m.vivo(h) {
            m.paso(&mut az);
            n += 1;
            assert!(n < 60);
        }
        // 0.5 s y 10 pasos de fundido
        assert!((24..=27).contains(&n), "{n}");
    }

    #[test]
    fn sin_vida_dura_hasta_pararla_y_hay_cuatro() {
        let (mut m, mut az) = (Modulo::nuevo(), Azar(7));
        let a = Arg { vida: 0.0, retraso: 0.0, fundido: 0.0, ..A };
        for _ in 0..TAREAS {
            assert!(m.crear(&a, &mut az).is_some());
        }
        assert!(m.crear(&a, &mut az).is_none());
        for _ in 0..200 {
            m.paso(&mut az);
        }
        assert!(m.vivo(0));
        m.parar(0);
        m.paso(&mut az);
        assert!(!m.vivo(0) && m.vivo(1));
        m.vaciar_salvo(3);
        assert!(m.vivo(1));
        m.vaciar_salvo(0);
        assert!(!m.vivo(1));
    }
}

#[cfg(target_os = "psp")]
#[path = "../dibujo/rafaga.rs"]
mod dibujo;
