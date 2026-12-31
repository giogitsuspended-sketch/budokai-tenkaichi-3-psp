//! Efectos de cuerpo a cuerpo de los dos peleadores: junta lo que piden la batalla y las reacciones (peticiones de
//! BtlChar_SetFxBit) en los pasos de 60 Hz y lo reparte, en el de 30 Hz, entre el tinte del cuerpo (tinte_cuerpo.rs),
//! las líneas de velocidad (lineas_vel.rs) y las de desvanecerse (lineas_desv.rs), el polvo (polvo.rs) y las chispas de los eventos de la animación (impacto.rs).
//! Las chispas de los golpes que llegan al rival las elige combate/chispa.rs.
//!
//! Coordenadas del juego G = (10x, -10y, -10z). Lógica pura; el dibujo está en efectos/dibujo/combate_ge.rs.

use crate::impacto::Peticion;
use crate::lineas_desv::{Desv, Dueno};
use crate::lineas_vel::Lineas;
use crate::polvo::{Pie, Polvo};
use crate::ptcl::{norm, punto, res, sum, V3};
use crate::tinte_cuerpo::Cuerpo;

/// Peticiones que duran mientras dura el movimiento: estelas (0xB), deslizarse (0x30), arrastrarse (0x33), polvo de
/// los pies al retroceder (0x32).
pub const ESTELAS: u8 = 1;
pub const DESLIZA: u8 = 2;
pub const ARRASTRA: u8 = 4;
pub const PIES: u8 = 8;
/// Peticiones del primer paso de una animación: aterrizaje normal (0x32) y golpe contra el suelo (0x35).
pub const ATERRIZA: u8 = 0x10;
pub const CHOCA: u8 = 0x20;
/// The radial blur of the screen (requests 9 and 0xA, BtlFx_UpdateScreenFilter), each with its own list of moves: it is not the one of the trails. It comes
/// in little by little, or all at once.
pub const DESENFOCA: u8 = 0x40;
pub const DESENFOCA_YA: u8 = 0x80;

/// Lo que pide un peleador en un paso de 60 Hz (`Batalla::fx`, `Rival::fx`).
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Pide {
    pub bits: u8,
    /// Cuenta de animaciones: ATERRIZA y CHOCA solo valen en el paso en que cambia.
    pub n: u32,
    /// Kaioken (tinte rojo y aura roja).
    pub kaioken: bool,
}

#[derive(Clone, Copy)]
struct Lado {
    cuerpo: Cuerpo,
    bits: u8,
    kaioken: bool,
    n: Option<u32>,
    rachas: u32,
    /// Nodos con algún evento 8 en la animación en curso: los únicos que hace falta seguir.
    posibles: u32,
    /// Impactos de los eventos de la animación: (id, máscara de nodos), uno por cada tipo de evento.
    impactos: [(u8, u32); 3],
    /// Which way he moves (or faces, standing still) while he asks for the blur of the screen, and whether all at once.
    rapido: Option<(V3, bool)>,
    pos: Option<V3>,
    /// Nodos de las rachas en el paso anterior, relativos a la posición.
    nodos: [Option<V3>; 19],
}

const LADO: Lado = Lado { cuerpo: Cuerpo::nuevo(), bits: 0, kaioken: false, n: None, rachas: 0, posibles: 0,
    impactos: [(0, 0); 3], rapido: None, pos: None,
    nodos: [None; 19] };

/// Datos de un peleador en el paso de 30 Hz.
pub struct Peleador<'a> {
    pub nodo: &'a dyn Fn(i32) -> Option<V3>,
    pub pos: V3,
    /// Rumbo en el port.
    pub yaw: f32,
    pub altura: f32,
    /// Altura del suelo (y del juego) bajo él.
    pub suelo: f32,
}

pub struct CombateFx {
    l: [Lado; 2],
    pub lineas: Lineas,
    pub desv: Desv,
    pub polvo: Polvo,
}

impl CombateFx {
    pub const fn nuevo() -> CombateFx {
        CombateFx { l: [LADO; 2], lineas: Lineas::nuevas(), desv: Desv::nuevo(), polvo: Polvo::nuevo() }
    }

    pub fn vaciar(&mut self) {
        self.l = [LADO; 2];
        self.lineas.vaciar();
        self.desv.vaciar();
        self.polvo.vaciar();
    }

    pub fn cuerpo(&self, lado: usize) -> &Cuerpo {
        &self.l[lado.min(1)].cuerpo
    }

    /// Un paso de 60 Hz. `rachas`: máscara de nodos de los eventos 8 de la animación de este paso, y de todos los que
    /// tiene la animación (para seguir la velocidad solo de esos nodos).
    pub fn observar(&mut self, lado: usize, p: &Pide, rachas: [u32; 2]) {
        let l = &mut self.l[lado.min(1)];
        let nueva = l.n != Some(p.n);
        l.n = Some(p.n);
        l.bits |= if nueva { p.bits } else { p.bits & !(ATERRIZA | CHOCA) };
        l.kaioken = p.kaioken;
        l.rachas |= rachas[0];
        l.posibles = rachas[1];
    }

    /// Petición 0x1D: el cuerpo de `lado` destella.
    pub fn destello(&mut self, lado: usize) {
        self.l[lado.min(1)].cuerpo.golpe();
    }

    /// Petición 0x1E: brillo blanco de la carga completa de `lado`.
    pub fn brillo(&mut self, lado: usize) {
        self.l[lado.min(1)].cuerpo.brillo();
    }

    /// Eventos de impacto de la animación de `lado` en un paso de 60 Hz (BtlFx_SpawnImpactEvents y
    /// BtlFx_SpawnPartFlashes, src/battle/btl_char_fx_c.c:92 y 226): 0x100 chispa leve, 0x80 fuerte (otras dentro de una
    /// técnica), salvo con 0x8000000; 0x1000000, un destello en cada nodo de su argumento. `arg(bit)`: el argumento del
    /// evento. Devuelve la sacudida de su cámara (fuerza, segundos). `arma`: la lleva en la mano (fuera de las secuencias):
    /// chispas 9 y 0xA.
    pub fn evento(&mut self, lado: usize, a: u32, en_tecnica: bool, arma: bool, arg: &dyn Fn(u32) -> u32) -> Option<(f32, f32)> {
        let l = &mut self.l[lado.min(1)];
        if a & 0x100_0000 != 0 {
            l.impactos[2] = (0xC, arg(0x100_0000));
        }
        let (bit, id, temblor) = if a & 0x80 != 0 {
            (0x80, if arma { 0xA } else if en_tecnica { 0x10 } else { 3 }, (10.0, 0.2))
        } else if a & 0x100 != 0 {
            (0x100, if arma { 9 } else if en_tecnica { 0xF } else { 0 }, (5.0, 0.1))
        } else {
            return None;
        };
        if a & 0x800_0000 == 0 {
            // BtlObjAnim_MaskToNode: un solo nodo, el primero de la máscara (0 = el nodo 0)
            let m = arg(bit);
            l.impactos[(bit == 0x80) as usize] = (id, if m == 0 { 0x8000 } else { m & m.wrapping_neg() });
        }
        Some(temblor)
    }

    /// La dirección en la que vuela `lado` a toda velocidad (petición 9 de BtlFx_UpdateScreenFilter, el desenfoque).
    pub fn rapido(&self, lado: usize) -> Option<(V3, bool)> {
        self.l[lado.min(1)].rapido
    }

    /// Un paso de 30 Hz. `lanzar`: las chispas (Impactos::lanzar).
    pub fn paso(&mut self, p: [&Peleador; 2], lanzar: &mut dyn FnMut(&Peticion)) {
        let mut mov = [[0.0f32; 3]; 2];
        let mut pies = [Pie { pos: [0.0; 3], mov: [0.0; 3], frente: [0.0, 0.0, -1.0], desliza: false, arrastra: false, escala: 1.0 }; 2];
        for (k, q) in p.iter().enumerate() {
            let l = &mut self.l[k];
            let (s, c) = (crate::batalla::sin(q.yaw), crate::batalla::cos(q.yaw));
            let frente = [s, 0.0, -c];
            let m = l.pos.map(|a| res(q.pos, a)).unwrap_or([0.0; 3]);
            // un salto de posición (aparecer, colocarse en una secuencia) no es velocidad
            let m = if punto(m, m) > 250.0 * 250.0 { [0.0; 3] } else { m };
            l.pos = Some(q.pos);
            mov[k] = m;
            l.cuerpo.paso(l.kaioken);
            // BtlFx_SpawnFastMoveFx exige moverse a más de la mitad de la velocidad pedida: aquí, moverse de verdad
            let vuela = l.bits & ESTELAS != 0 && punto(m, m) > 100.0;
            l.rapido = (l.bits & (DESENFOCA | DESENFOCA_YA) != 0)
                .then(|| (if punto(m, m) > 1.0 { norm(m) } else { frente }, l.bits & DESENFOCA_YA != 0));
            if vuela {
                self.lineas.crear_estelas(k as u8, q.nodo, frente, q.altura);
            }
            let seguir = l.posibles | l.rachas;
            let mut espera = 0;
            for i in 0..19 {
                if seguir & (1 << i) == 0 {
                    l.nodos[i] = None;
                    continue;
                }
                let ahora = (q.nodo)(crate::anim::mascara_a_nodo(1 << i) as i32).map(|n| res(n, q.pos));
                if l.rachas & (1 << i) != 0 {
                    match (ahora, l.nodos[i]) {
                        (Some(a), Some(b)) => {
                            self.lineas.crear_rachas(k as u8, sum(a, q.pos), res(a, b), q.altura);
                        }
                        // animación recién empezada: aún sin velocidad, sale en el paso siguiente
                        (Some(_), None) => espera |= 1 << i,
                        _ => {}
                    }
                }
                l.nodos[i] = ahora;
            }
            let en_suelo = [q.pos[0], q.suelo, q.pos[2]];
            if l.bits & CHOCA != 0 {
                self.polvo.aterrizaje(en_suelo);
            }
            if l.bits & (ATERRIZA | PIES) != 0 {
                self.polvo.pies([(q.nodo)(0xF), (q.nodo)(0xB)], q.suelo, q.altura / 19.35);
            }
            pies[k] = Pie { pos: en_suelo, mov: m, frente, desliza: l.bits & DESLIZA != 0,
                arrastra: l.bits & ARRASTRA != 0, escala: q.altura / 19.35 };
            for (id, m) in core::mem::replace(&mut l.impactos, [(0, 0); 3]) {
                for i in (0..19).filter(|i| m & (1 << i) != 0) {
                    let n = crate::anim::mascara_a_nodo(1 << i) as i32;
                    let pos = (q.nodo)(n).unwrap_or(q.pos);
                    lanzar(&Peticion { grupo: 0, id: id as i32, pos, dir: frente,
                        escala: crate::impacto::escala_de(q.altura, id as i32), subida: 0.0 });
                }
            }
            (l.bits, l.rachas) = (0, espera);
        }
        self.lineas.paso(mov, [p[0].altura, p[1].altura]);
        let duenos = p.map(|q| Dueno { nodo: q.nodo, altura: q.altura });
        self.desv.paso([&duenos[0], &duenos[1]]);
        self.polvo.paso(&pies);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn destello_solo_de_su_lado_y_sin_chispa() {
        let mut f = CombateFx::nuevo();
        let nodo = |_: i32| Some([0.0, -12.0, -8.0]);
        let q = Peleador { nodo: &nodo, pos: [0.0; 3], yaw: 0.0, altura: 17.0, suelo: 0.0 };
        f.destello(1);
        let mut n = 0;
        f.paso([&q, &q], &mut |_| n += 1);
        assert!(f.cuerpo(1).tinte(None).is_some() && f.cuerpo(0).tinte(None).is_none());
        // la chispa del golpe sale una sola vez, de combate/chispa.rs
        assert_eq!(n, 0);
    }

    #[test]
    fn eventos_de_impacto_de_la_animacion() {
        let mut f = CombateFx::nuevo();
        let nodo = |n: i32| Some([n as f32, 0.0, 0.0]);
        let q = Peleador { nodo: &nodo, pos: [0.0; 3], yaw: 0.0, altura: 17.0, suelo: 0.0 };
        assert_eq!(f.evento(0, 0x80, true, false, &|_| 0x800), Some((10.0, 0.2)));
        assert_eq!(f.evento(1, 0x100, false, false, &|_| 0x100), Some((5.0, 0.1)));
        assert_eq!(f.evento(1, 1, false, false, &|_| 0), None);
        let mut v = std::vec::Vec::new();
        f.paso([&q, &q], &mut |p| v.push((p.id, p.pos[0] as i32)));
        assert_eq!(v, [(0x10, 0x23), (0, 0x15)]);
        v.clear();
        // 0x8000000: solo la sacudida; 0x1000000: uno por nodo
        assert!(f.evento(0, 0x800_0080, true, false, &|_| 8).is_some());
        assert!(f.evento(0, 0x100_0000, true, false, &|_| 0x84).is_none());
        f.paso([&q, &q], &mut |p| v.push((p.id, p.pos[0] as i32)));
        assert_eq!(v, [(0xC, 10), (0xC, 0x14)]);
    }

    #[test]
    fn rachas_de_una_animacion_recien_empezada_salen_un_paso_despues() {
        let mut f = CombateFx::nuevo();
        let z = core::cell::Cell::new(0.0f32);
        let nodo = |_: i32| Some([0.0, -12.0, z.get()]);
        let q = Peleador { nodo: &nodo, pos: [0.0; 3], yaw: 0.0, altura: 17.0, suelo: 0.0 };
        let vivas = |f: &CombateFx| f.lineas.rachas().iter().filter(|l| l.viva).count();
        f.observar(0, &Pide::default(), [4, 4]);
        f.paso([&q, &q], &mut |_| ());
        assert_eq!(vivas(&f), 0);
        z.set(-5.0);
        f.paso([&q, &q], &mut |_| ());
        assert!(vivas(&f) > 0);
    }

    #[test]
    fn choque_con_el_suelo_solo_al_empezar_la_animacion() {
        let mut f = CombateFx::nuevo();
        let nodo = |_: i32| None;
        let q = Peleador { nodo: &nodo, pos: [0.0; 3], yaw: 0.0, altura: 17.0, suelo: 0.0 };
        let ojo = [0.0, -50.0, 900.0];
        let choca = Pide { bits: CHOCA, n: 7, kaioken: false };
        f.observar(1, &choca, [0; 2]);
        f.observar(1, &choca, [0; 2]);
        f.paso([&q, &q], &mut |_| ());
        assert_eq!(f.polvo.cuadros(ojo).count(), 12);
        f.observar(1, &choca, [0; 2]);
        f.paso([&q, &q], &mut |_| ());
        assert_eq!(f.polvo.cuadros(ojo).count(), 12);
    }
}
