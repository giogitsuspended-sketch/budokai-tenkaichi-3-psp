//! Ritmo del cálculo de la pose de los peleadores para el dibujo (opción del menú "Animacion PJ") y del dibujo de los
//! efectos ("Animacion efectos"). La pose (matrices de hueso de `anim::huesos`) se recalcula al ritmo de la
//! actualización de 30 Hz del juego (`paso30` de main.rs), como el original (BtlAnim_Advance en cada actualización de
//! 30 Hz, 2 fotogramas por actualización); el rival a más de 50 m de la cámara, cada 3 pasos de 60 Hz (20 FPS). Entre
//! medias se dibuja con la última pose. El fotograma sigue avanzando 1 por paso de 60 Hz (la lógica y `posar` no
//! cambian), así la velocidad real se conserva. Docs/port/POSE_30HZ_DISENO.md.
//! Escrito por Claude (equipo de escenarios), peticiones del usuario del 2026-12-09 y 2026-12-10.

/// Distancia (m) a partir de la cual el rival pasa a 20 FPS.
pub const LEJOS_M: f32 = 50.0;

/// Cada cuánto se recalcula la pose de un peleador.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ritmo {
    /// cada cuadro dibujado (opción apagada, fuera de batalla)
    Siempre,
    /// en los cuadros con paso de 30 Hz (`paso30`), como la actualización del juego
    Paso30,
    /// cada 3 pasos de 60 Hz (20 FPS a 60 FPS), con cadencia fija
    Cada3,
}

/// Ritmos (jugador, rival) de la opción "Animacion PJ" con el rival a `dist_r` m de la cámara.
pub fn ritmos_pj(activa: bool, dist_r: f32) -> (Ritmo, Ritmo) {
    if !activa {
        (Ritmo::Siempre, Ritmo::Siempre)
    } else if dist_r > LEJOS_M {
        (Ritmo::Paso30, Ritmo::Cada3)
    } else {
        (Ritmo::Paso30, Ritmo::Paso30)
    }
}

/// Estado del ritmo de la pose de un peleador.
#[derive(Default)]
pub struct Pose {
    /// pasos de 60 Hz desde el último cálculo
    pasos: u32,
    /// ya se calculó alguna vez (desde el último `olvidar`)
    listo: bool,
    /// número de carga del modelo del último cálculo
    modelo: u32,
}

impl Pose {
    /// ¿Se recalcula la pose en este cuadro? `pasos`: pasos de 60 Hz del cuadro (0 cuenta como 1); `paso30`: alguno
    /// de ellos fue de 30 Hz. Se llama una vez por cuadro. Con 2 pasos o más (30 FPS) se calcula siempre.
    /// `modelo`: número de carga del modelo (main.rs lo sube al recargar; si cambia, se calcula). `visible`: el
    /// peleador se dibuja este cuadro; oculto no se calcula y el primer cuadro visible calcula.
    pub fn decidir(&mut self, pasos: u32, paso30: bool, ritmo: Ritmo, modelo: u32, visible: bool) -> bool {
        if !visible {
            self.listo = false;
            return false;
        }
        if modelo != self.modelo {
            self.modelo = modelo;
            self.listo = false;
        }
        let pasos = pasos.max(1);
        self.pasos = self.pasos.saturating_add(pasos);
        let toca = !self.listo
            || pasos >= 2
            || match ritmo {
                Ritmo::Siempre => true,
                Ritmo::Paso30 => paso30,
                Ritmo::Cada3 => self.pasos >= 3,
            };
        if toca {
            self.pasos = 0;
            self.listo = true;
        }
        toca
    }

    /// El próximo `decidir` calcula (salir de la batalla, cambiar de modelo).
    pub fn olvidar(&mut self) {
        self.listo = false;
    }
}

/// Qué hacer con el dibujo de los efectos (aura, carga, técnicas, ki blasts, impactos) en un cuadro.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Accion {
    /// dibujar en la lista del cuadro, como antes (opción apagada)
    Directo,
    /// dibujar grabando en la lista de llamada `n` del GE (y llamarla)
    Grabar(usize),
    /// no volver a calcular: llamar otra vez a la lista `n` grabada el cuadro anterior
    Repetir(usize),
}

/// Opción del menú "Animacion efectos: 30 FPS" (activa por defecto). Los efectos avanzan en los pasos de 30 Hz
/// (`paso30` de main.rs), así que a 60 FPS el cuadro sin paso30 vuelve a dibujar el mismo estado: en vez de volver a
/// generar sus vértices se repite la lista grabada en el cuadro anterior. Dos listas alternas: el GE puede estar
/// leyendo la del cuadro anterior mientras la CPU graba la siguiente.
#[derive(Default)]
pub struct Efectos {
    /// la última lista usada (grabada o repetida)
    buf: usize,
    /// cuadro en que se grabó `buf`, si todavía se puede repetir
    grabado: Option<u64>,
    /// ojo y mira del último cuadro
    camara: [[f32; 3]; 2],
}

impl Efectos {
    /// En un corte de cámara la lista grabada no vale: sus cuadros miran a la cámara anterior y alguno cruza la pantalla.
    /// Corte: el ojo salta más de 3 m o la vista gira más de unos 25 grados de un cuadro a otro.
    pub fn camara(&mut self, ojo: [f32; 3], mira: [f32; 3]) {
        let [o, m] = core::mem::replace(&mut self.camara, [ojo, mira]);
        let r = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let p = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let (salto, a, b) = (r(ojo, o), r(mira, ojo), r(m, o));
        let ab = p(a, b);
        if p(salto, salto) > 9.0 || ab < 0.0 || ab * ab < 0.82 * p(a, a) * p(b, b) {
            self.grabado = None;
        }
    }

    /// Lo que lee la lista grabada va a cambiar: no se repite.
    pub fn no_repetir(&mut self) {
        self.grabado = None;
    }

    /// The last frame was never drawn: its list goes to waste and the next one is recorded again in the same place.
    pub fn olvidar(&mut self) {
        if self.grabado.take().is_some() {
            self.buf = 1 - self.buf;
        }
    }

    pub fn decidir(&mut self, activa: bool, paso30: bool, cuadro: u64) -> Accion {
        if !activa {
            self.grabado = None;
            return Accion::Directo;
        }
        if !paso30 && self.grabado.is_some() && self.grabado == cuadro.checked_sub(1) {
            // se repite una sola vez: el cuadro siguiente vuelve a grabar
            self.grabado = None;
            return Accion::Repetir(self.buf);
        }
        self.buf = 1 - self.buf;
        self.grabado = Some(cuadro);
        Accion::Grabar(self.buf)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn efectos_graban_en_paso30_y_repiten_el_cuadro_siguiente() {
        let mut e = Efectos::default();
        // 60 FPS: un paso de 30 Hz cada dos cuadros; el búfer de grabación alterna
        assert_eq!(e.decidir(true, true, 0), Accion::Grabar(1));
        assert_eq!(e.decidir(true, false, 1), Accion::Repetir(1));
        assert_eq!(e.decidir(true, true, 2), Accion::Grabar(0));
        assert_eq!(e.decidir(true, false, 3), Accion::Repetir(0));
        // 30 FPS: paso de 30 Hz en todos los cuadros, se graba cada vez en el otro búfer
        assert_eq!(e.decidir(true, true, 4), Accion::Grabar(1));
        assert_eq!(e.decidir(true, true, 5), Accion::Grabar(0));
    }

    #[test]
    fn efectos_sin_grabacion_del_cuadro_anterior_graban() {
        let mut e = Efectos::default();
        // primer cuadro sin paso30: no hay nada que repetir
        assert_eq!(e.decidir(true, false, 7), Accion::Grabar(1));
        // hueco (cuadro 9 tras el 7: no se dibujaron efectos en el 8): no se repite una lista vieja
        assert_eq!(e.decidir(true, false, 9), Accion::Grabar(0));
        // apagada: dibujo directo, y lo grabado ya no vale
        assert_eq!(e.decidir(false, false, 10), Accion::Directo);
        assert_eq!(e.decidir(true, false, 11), Accion::Grabar(1));
    }

    /// Decisiones de `n` cuadros: a 60 FPS (1 paso, paso30 alterno empezando en true) o a 30 FPS (2 pasos, paso30
    /// en todos).
    fn cuadros(ritmo: Ritmo, n: usize, a30: bool) -> Vec<bool> {
        let mut p = Pose::default();
        (0..n).map(|k| if a30 { p.decidir(2, true, ritmo, 0, true) } else { p.decidir(1, k % 2 == 0, ritmo, 0, true) }).collect()
    }

    #[test]
    fn paso30_a_60_fps_calcula_en_los_cuadros_con_paso30() {
        let c = cuadros(Ritmo::Paso30, 60, false);
        assert!(c.iter().enumerate().all(|(k, &v)| v == (k % 2 == 0)));
        assert_eq!(c.iter().filter(|&&v| v).count(), 30);
    }

    #[test]
    fn cada3_a_60_fps_cadencia_fija() {
        let c = cuadros(Ritmo::Cada3, 60, false);
        assert!(c.iter().enumerate().all(|(k, &v)| v == (k % 3 == 0)));
        assert_eq!(c.iter().filter(|&&v| v).count(), 20);
    }

    #[test]
    fn a_30_fps_calcula_siempre() {
        assert!(cuadros(Ritmo::Paso30, 30, true).iter().all(|&v| v));
        assert!(cuadros(Ritmo::Cada3, 30, true).iter().all(|&v| v));
    }

    #[test]
    fn siempre_calcula_cada_cuadro() {
        assert_eq!(cuadros(Ritmo::Siempre, 60, false).iter().filter(|&&v| v).count(), 60);
    }

    #[test]
    fn la_primera_vez_y_tras_olvidar_calcula() {
        let mut p = Pose::default();
        assert!(p.decidir(1, false, Ritmo::Paso30, 0, true));
        assert!(!p.decidir(1, false, Ritmo::Cada3, 0, true));
        p.olvidar();
        assert!(p.decidir(1, false, Ritmo::Cada3, 0, true));
    }

    #[test]
    fn cero_pasos_cuenta_como_uno() {
        let mut p = Pose::default();
        assert!(p.decidir(0, false, Ritmo::Cada3, 0, true));
        assert!(!p.decidir(0, false, Ritmo::Cada3, 0, true));
        assert!(!p.decidir(0, false, Ritmo::Cada3, 0, true));
        assert!(p.decidir(0, false, Ritmo::Cada3, 0, true));
    }

    #[test]
    fn cambio_de_modelo_calcula_aunque_no_toque() {
        // revisión final: la dirección del modelo no cambia al recargar; cuenta el número de carga de main.rs
        let mut p = Pose::default();
        assert!(p.decidir(1, true, Ritmo::Paso30, 0, true));
        assert!(!p.decidir(1, false, Ritmo::Paso30, 0, true));
        assert!(p.decidir(1, false, Ritmo::Paso30, 1, true));
    }

    #[test]
    fn oculto_no_calcula_y_al_reaparecer_calcula() {
        // revisión final: tras desvanecerse, el primer cuadro visible no dibuja la pose de antes
        let mut p = Pose::default();
        assert!(p.decidir(1, true, Ritmo::Paso30, 0, true));
        assert!(!p.decidir(1, true, Ritmo::Paso30, 0, false));
        assert!(p.decidir(1, false, Ritmo::Paso30, 0, true));
    }

    #[test]
    fn opcion_pj_jugador_paso30_rival_segun_distancia() {
        assert_eq!(ritmos_pj(true, 10.0), (Ritmo::Paso30, Ritmo::Paso30));
        assert_eq!(ritmos_pj(true, 80.0), (Ritmo::Paso30, Ritmo::Cada3));
        assert_eq!(ritmos_pj(false, 80.0), (Ritmo::Siempre, Ritmo::Siempre));
    }
}
