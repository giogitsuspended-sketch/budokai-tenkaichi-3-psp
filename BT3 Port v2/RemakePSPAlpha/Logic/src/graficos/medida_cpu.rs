//! Medida de la CPU por partes del cuadro (menú "Medir CPU", clave `medir_cpu` de pruebas.txt). Cada parte acaba con un corte:
//! el tiempo desde el corte anterior es suyo, así las partes suman el cuadro entero. Solo cuentas; los cortes con el reloj
//! los pone main.rs (`marca`).
//! Escrito por Claude, petición del usuario del 22-12-2026.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Parte {
    Logica,
    Inicio,
    Cielo,
    Terreno,
    Sol,
    Preparar,
    Pose,
    SombraSuelo,
    Peleadores,
    Cel,
    Contorno,
    Brillo,
    Efectos,
    Pantalla,
    Hud,
    Texto,
    Fin,
    Espera,
    Resto,
}
pub const N: usize = 19;
pub const NOMBRES: [&str; N] = ["logica", "inicio", "cielo", "terreno", "sol", "preparar", "pose", "sombra suelo", "peleadores",
    "sombra cel", "contorno", "brillo", "efectos", "pantalla", "hud", "texto", "fin lista", "espera", "resto"];
/// Lo que se mide en cada escenario.
pub const TRAMOS: [&str; 4] = ["reposo", "GE parado", "ki detallada", "ki rapida"];
const ESPERA: u32 = 30;
/// Cargando ki, cada tramo empieza igual: sin cargar hasta que el aura se apaga y luego cargando hasta que está entera.
pub const PAUSA_KI: u32 = 120;
/// Cuadros del tramo `t` que no se miden.
pub fn espera(t: usize) -> u32 {
    if t < 2 { ESPERA } else { PAUSA_KI + 120 }
}
pub const CUADROS: u32 = 120;

/// µs de cada parte en el cuadro en curso.
pub struct Cortes {
    t: u32,
    us: [u32; N],
}

impl Cortes {
    pub const fn nuevo() -> Self {
        Cortes { t: 0, us: [0; N] }
    }
    /// Lo que va desde el corte anterior es de `p`; `ahora` en µs (da la vuelta).
    pub fn corte(&mut self, p: Parte, ahora: u32) {
        self.us[p as usize] = self.us[p as usize].wrapping_add(ahora.wrapping_sub(self.t));
        self.t = ahora;
    }
    /// Lo acumulado, y empieza otro cuadro.
    pub fn tomar(&mut self) -> [u32; N] {
        core::mem::replace(&mut self.us, [0; N])
    }
}

pub struct MedidorCpu {
    tramo: usize,
    n: u32,
    suma: [u64; N],
    suma_g: u64,
}

impl MedidorCpu {
    pub const fn nuevo() -> Self {
        MedidorCpu { tramo: 0, n: 0, suma: [0; N], suma_g: 0 }
    }
    /// Índice en TRAMOS.
    pub fn tramo(&self) -> usize {
        self.tramo
    }
    /// ¿El jugador carga ki en este cuadro?
    pub fn carga(&self) -> bool {
        self.tramo >= 2 && self.n >= PAUSA_KI
    }
    pub fn acabado(&self) -> bool {
        self.tramo >= TRAMOS.len()
    }
    /// Un cuadro (`g`: µs del GE); al acabar un tramo, cuál, la media de cada parte y la del GE.
    pub fn cuadro(&mut self, us: &[u32; N], g: u32) -> Option<(usize, [u32; N], u32)> {
        self.n += 1;
        if self.n <= espera(self.tramo) {
            return None;
        }
        self.suma_g += g as u64;
        self.suma.iter_mut().zip(us).for_each(|(s, v)| *s += *v as u64);
        if self.n < espera(self.tramo) + CUADROS {
            return None;
        }
        let r = (self.tramo, self.suma.map(|s| (s / CUADROS as u64) as u32),
                 (self.suma_g / CUADROS as u64) as u32);
        *self = MedidorCpu { tramo: self.tramo + 1, ..MedidorCpu::nuevo() };
        Some(r)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn los_cortes_suman_el_cuadro() {
        let mut c = Cortes::nuevo();
        c.corte(Parte::Resto, 1000);
        c.tomar();
        for (p, t) in [(Parte::Logica, 1100), (Parte::Pose, 1150), (Parte::Peleadores, 1400), (Parte::Pose, 1410)] {
            c.corte(p, t);
        }
        let v = c.tomar();
        assert_eq!((v[Parte::Logica as usize], v[Parte::Pose as usize], v[Parte::Peleadores as usize]), (100, 60, 250));
        assert_eq!(v.iter().sum::<u32>(), 410);
        assert_eq!(c.tomar(), [0; N]);
    }

    #[test]
    fn el_reloj_puede_dar_la_vuelta() {
        let mut c = Cortes::nuevo();
        c.corte(Parte::Resto, u32::MAX - 9);
        c.tomar();
        c.corte(Parte::Hud, 10);
        assert_eq!(c.tomar()[Parte::Hud as usize], 20);
    }

    #[test]
    fn recorre_los_tramos_y_la_espera_no_cuenta() {
        let mut m = MedidorCpu::nuevo();
        for k in 0..TRAMOS.len() {
            assert_eq!(m.tramo(), k);
            for n in 0..espera(k) + CUADROS {
                assert_eq!(m.carga(), k >= 2 && n >= PAUSA_KI);
                let us = if n < espera(k) { 99999 } else { 100 * (k as u32 + 1) + n % 2 * 10 };
                let r = m.cuadro(&[us; N], us * 2);
                assert_eq!(r.is_some(), n == espera(k) + CUADROS - 1);
                if let Some((t, v, g)) = r {
                    assert_eq!((t, v, g), (k, [100 * (k as u32 + 1) + 5; N], 200 * (k as u32 + 1) + 10));
                }
            }
        }
        assert!(m.acabado());
    }

    #[test]
    fn hay_un_nombre_por_parte() {
        assert_eq!(Parte::Resto as usize + 1, N);
        assert_eq!((NOMBRES[Parte::Cel as usize], NOMBRES[Parte::Espera as usize]), ("sombra cel", "espera"));
    }
}
