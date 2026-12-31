//! Medida automática del GE (Docs/port/GE_OPTIMIZACION_DISENO.md): qué variante del dibujo toca en cada cuadro y cuánto
//! gana frente al dibujo de siempre. Solo cuentas: main.rs pone las opciones, recarga el terreno y escribe el registro.
//! Orden: base, variante, base, variante... Cada base sirve a la variante de antes y a la de después, así una deriva
//! (la animación de reposo, el calor) no se confunde con una ganancia.
//! Escrito por Claude, petición del usuario del 22-12-2026.

use crate::terreno_seguido::Lectura;

/// La sombra de los peleadores en el suelo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sombra {
    No,
    /// con la malla ligera (graficos/sombra_simple.rs)
    Ligera,
    /// con todo el modelo
    Entera,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Opciones {
    pub lectura: Lectura,
    pub sombra: Sombra,
    pub brillo: bool,
    pub texto: bool,
    /// el contorno completo en lugar de la silueta
    pub contorno: bool,
    /// el desenfoque de lo lejano (graficos/lejania_ge.rs)
    pub lejania: bool,
}

/// El dibujo de referencia: terreno de 24 B y sombra entera, sin el texto de depuración.
pub const BASE: Opciones = Opciones { lectura: Lectura::Seguido, sombra: Sombra::Entera, brillo: true, texto: false, contorno: false,
    lejania: false };
pub const VARIANTES: [(&str, Opciones); 8] = [
    ("terreno 16 bits", Opciones { lectura: Lectura::Seguido16, ..BASE }),
    ("sombra ligera", Opciones { sombra: Sombra::Ligera, ..BASE }),
    ("sin sombra suelo", Opciones { sombra: Sombra::No, ..BASE }),
    ("sin brillo sol", Opciones { brillo: false, ..BASE }),
    ("con texto", Opciones { texto: true, ..BASE }),
    ("16 bits y ligera", Opciones { lectura: Lectura::Seguido16, sombra: Sombra::Ligera, ..BASE }),
    ("contorno completo", Opciones { contorno: true, ..BASE }),
    ("desenfoque lejos", Opciones { lejania: true, ..BASE }),
];
pub const ESCENARIOS: [u8; 3] = [0, 2, 20];
/// Cuadros que se dejan pasar tras cada cambio (la medida del GE es la del cuadro anterior) y los que se miden.
pub const ESPERA: u32 = 30;
pub const CUADROS: u32 = 120;
/// Diferencia entre las dos bases (µs) a partir de la cual no hay que fiarse.
pub const DUDA_US: u32 = 150;

/// Un cuadro: µs del GE y de la CPU, triángulos y µs desde el cuadro anterior.
#[derive(Clone, Copy, Default)]
pub struct Muestra {
    pub g: u32,
    pub c: u32,
    pub tris: u32,
    pub cuadro_us: u32,
}

/// Medias de un tramo (fps10 = FPS × 10).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Tramo {
    pub g: u32,
    pub g_max: u32,
    pub c: u32,
    pub tris: u32,
    pub fps10: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Resultado {
    pub variante: usize,
    pub t: Tramo,
    pub antes: u32,
    pub despues: u32,
    /// media de C (CPU) en las dos bases
    pub c_base: u32,
    pub ganancia: i32,
    pub dudosa: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Orden {
    Nada,
    Poner(Opciones),
    Escribir(Resultado),
    /// La variante no cabía en memoria.
    SinMemoria(usize),
    FinEscenario,
}

/// Tramos por escenario: base, v0, base, v1... v8, base (los impares son variantes).
const TRAMOS: usize = 2 * VARIANTES.len() + 1;

pub struct Medidor {
    /// tramo en curso (o el que se va a poner) y cuadros desde que se puso
    tramo: usize,
    n: u32,
    /// falta mandar `Poner` del tramo en curso
    poner: bool,
    falta_memoria: bool,
    suma: [u64; 4],
    g_max: u32,
    /// G de la última base y la variante medida que espera a la siguiente
    base: u32,
    c_base: u32,
    espera: Option<(usize, Tramo)>,
}

impl Medidor {
    pub const fn nuevo() -> Self {
        Medidor { tramo: 0, n: 0, poner: true, falta_memoria: false, suma: [0; 4], g_max: 0, base: 0, c_base: 0, espera: None }
    }

    /// Las opciones del tramo en curso.
    pub fn actual(&self) -> Opciones {
        VARIANTES.get(self.tramo / 2).filter(|_| self.tramo % 2 == 1).map_or(BASE, |v| v.1)
    }

    /// La variante recién puesta no cabe en memoria: se salta.
    pub fn sin_memoria(&mut self) {
        self.falta_memoria = self.tramo % 2 == 1 && !self.poner;
    }

    /// Un cuadro dibujado con `actual`; devuelve qué hacer antes del siguiente.
    pub fn cuadro(&mut self, m: Muestra) -> Orden {
        if self.falta_memoria {
            self.falta_memoria = false;
            let k = self.tramo / 2;
            // la base de antes sigue valiendo: directamente a la variante siguiente (o al final)
            self.tramo += 2;
            self.poner = true;
            return Orden::SinMemoria(k);
        }
        if self.tramo >= TRAMOS {
            return Orden::FinEscenario;
        }
        if self.poner {
            (self.poner, self.n, self.suma, self.g_max) = (false, 0, [0; 4], 0);
            return Orden::Poner(self.actual());
        }
        self.n += 1;
        if self.n <= ESPERA {
            return Orden::Nada;
        }
        for (s, v) in self.suma.iter_mut().zip([m.g, m.c, m.tris, m.cuadro_us]) {
            *s += v as u64;
        }
        self.g_max = self.g_max.max(m.g);
        if self.n < ESPERA + CUADROS {
            return Orden::Nada;
        }
        let [g, c, tris, us] = self.suma.map(|s| (s / CUADROS as u64) as u32);
        let t = Tramo { g, g_max: self.g_max, c, tris, fps10: 10_000_000 / us.max(1) };
        let variante = self.tramo / 2;
        let es_base = self.tramo % 2 == 0;
        self.tramo += 1;
        self.poner = true;
        if !es_base {
            self.espera = Some((variante, t));
        } else {
            let antes = core::mem::replace(&mut self.base, g);
            let c_antes = core::mem::replace(&mut self.c_base, c);
            if let Some((variante, t)) = self.espera.take() {
                return Orden::Escribir(Resultado { variante, t, antes, despues: g, c_base: (c_antes + c) / 2,
                    ganancia: ((antes + g) / 2) as i32 - t.g as i32, dudosa: antes.abs_diff(g) > DUDA_US });
            }
        }
        // el cambio, ya en este cuadro
        self.cuadro(Muestra::default())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Todas las órdenes (sin Nada) con el GE a `g(tramo, cuadro del tramo)`; `sin` = variantes que no caben.
    fn correr(g: impl Fn(usize, u32) -> u32, sin: &[usize]) -> Vec<Orden> {
        let (mut m, mut v, mut tramo, mut n) = (Medidor::nuevo(), Vec::new(), 0usize, 0u32);
        for _ in 0..10_000 {
            let o = m.cuadro(Muestra { g: g(tramo.max(1) - 1, n), c: 3000 + (tramo.max(1) as u32 - 1).pow(2) * 10, tris: 9000, cuadro_us: 20000 });
            n += 1;
            match o {
                Orden::Nada => continue,
                Orden::Poner(p) => {
                    (tramo, n) = (tramo + 1, 0);
                    assert_eq!(m.actual(), p);
                    if sin.iter().any(|&k| VARIANTES[k].1 == p) {
                        m.sin_memoria();
                    }
                }
                _ => {}
            }
            v.push(o);
            if o == Orden::FinEscenario {
                break;
            }
        }
        v
    }
    fn res(v: &[Orden]) -> Vec<Resultado> {
        v.iter().filter_map(|o| if let Orden::Escribir(r) = o { Some(*r) } else { None }).collect()
    }

    #[test]
    fn la_espera_no_cuenta() {
        let r = res(&correr(|_, n| if n < ESPERA { 99999 } else { 20000 }, &[]));
        assert_eq!((r[0].t.g, r[0].t.g_max, r[0].antes), (20000, 20000, 20000));
    }

    #[test]
    fn ganancia_contra_las_dos_bases() {
        let r = res(&correr(|t, _| [20000, 18000, 20100].get(t).copied().unwrap_or(20000), &[]));
        assert_eq!((r[0].ganancia, r[0].dudosa, r[0].antes, r[0].despues), (2050, false, 20000, 20100));
    }

    #[test]
    fn bases_distintas_es_dudosa() {
        for (g, d) in [(20151, true), (20150, false)] {
            assert_eq!(res(&correr(|t, _| if t == 2 { g } else { 20000 }, &[]))[0].dudosa, d);
        }
    }

    #[test]
    fn recorre_todas_y_acaba() {
        let v = correr(|_, _| 20000, &[]);
        assert!(res(&v).iter().map(|r| r.variante).eq(0..8));
        assert_eq!(v.iter().filter(|o| matches!(o, Orden::Poner(_))).count(), 17);
        assert_eq!(v.last(), Some(&Orden::FinEscenario));
    }

    #[test]
    fn vuelve_a_la_base_entre_variantes() {
        let p: Vec<_> = correr(|_, _| 1, &[]).into_iter().filter_map(|o| if let Orden::Poner(p) = o { Some(p) } else { None }).collect();
        assert_eq!(p.len(), 17);
        for (i, p) in p.iter().enumerate() {
            assert_eq!(*p, if i % 2 == 0 { BASE } else { VARIANTES[i / 2].1 });
        }
    }

    #[test]
    fn sin_memoria_salta_la_variante() {
        let v = correr(|_, _| 20000, &[0, 7]);
        assert_eq!(v[2], Orden::SinMemoria(0));
        assert_eq!(v[3], Orden::Poner(VARIANTES[1].1));
        assert!(res(&v).iter().map(|r| r.variante).eq(1..7));
        assert_eq!(v[v.len() - 2..], [Orden::SinMemoria(7), Orden::FinEscenario]);
    }

    #[test]
    fn sin_memoria_antes_de_poner_no_salta() {
        // tras Escribir la variante siguiente aún no está puesta: el terreno cargado todavía es el de la base
        let mut m = Medidor::nuevo();
        while !matches!(m.cuadro(Muestra::default()), Orden::Escribir(_)) {}
        m.sin_memoria();
        assert_eq!(m.cuadro(Muestra::default()), Orden::Poner(VARIANTES[1].1));
    }

    #[test]
    fn tras_la_ultima_variante_las_opciones_son_las_de_siempre() {
        let mut m = Medidor::nuevo();
        while !matches!(m.cuadro(Muestra::default()), Orden::Escribir(Resultado { variante: 7, .. })) {}
        assert_eq!(m.actual(), BASE);
    }

    #[test]
    fn medias_del_tramo() {
        let r = res(&correr(|_, n| if n % 2 == 0 { 100 } else { 300 }, &[]))[0];
        assert_eq!(r.t, Tramo { g: 200, g_max: 300, c: 3010, tris: 9000, fps10: 500 });
    }

    #[test]
    fn la_cpu_de_las_dos_bases_va_en_el_resultado() {
        // C de los tramos 0, 1 y 2: 3000, 3010 y 3040
        assert_eq!(res(&correr(|_, _| 1, &[]))[0].c_base, 3020);
    }

    #[test]
    fn cada_variante_cambia_lo_suyo() {
        for (_, o) in VARIANTES.iter().filter(|v| v.0 != "16 bits y ligera") {
            let d = [o.lectura != BASE.lectura, o.sombra != BASE.sombra, o.brillo != BASE.brillo, o.texto != BASE.texto,
                o.contorno != BASE.contorno, o.lejania != BASE.lejania];
            assert_eq!(d.iter().filter(|x| **x).count(), 1);
        }
    }
}
