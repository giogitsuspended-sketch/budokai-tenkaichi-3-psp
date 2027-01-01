//! Simulador de la lógica de batalla en el PC (Scripts/simulador_batalla/LEEME.md): compila
//! `Logic/src/combate/batalla.rs` y `Logic/src/camara/camara_juego.rs` tal cual y ejecuta secuencias de botones
//! guionizadas, imprimiendo cada cambio de acción / animación. Las longitudes de animación y los eventos de golpe son
//! inventados (no hay animaciones aquí): sirve para comprobar transiciones, ventanas de entrada, velocidades y costes.
// el simulador compila los módulos del port tal cual: lo que solo usa la PSP (carga de archivos, cámara de técnica) no
// se llama aquí
#![allow(dead_code)]
#[path = "../../../../Logic/src/combate/batalla.rs"]
mod batalla;
#[path = "../../../../Logic/src/combate/practica.rs"]
mod practica;
#[path = "../../../../Logic/src/combate/equipo.rs"]
mod equipo;
#[path = "../../../../Logic/src/combate/cola.rs"]
mod cola;
#[path = "../../../../Logic/src/combate/repeticion.rs"]
#[allow(dead_code)]
mod repeticion;
#[path = "../../../../Logic/src/combate/choque_boton.rs"]
mod choque_boton;
#[path = "../../../../Logic/src/sonido/adx.rs"]
mod adx;
#[path = "../../../../Logic/src/sonido/vag.rs"]
mod vag;
#[path = "../../../../Logic/src/sonido/ambiente.rs"]
mod ambiente;
#[path = "../../../../Logic/src/sonido/remuestra.rs"]
mod remuestra;
#[path = "../../../../Logic/src/sonido/salida.rs"]
mod salida;
#[path = "../../../../Logic/src/sonido/cabezas.rs"]
mod cabezas;
#[path = "../../../../Logic/src/sonido/banco.rs"]
mod banco;
#[path = "../../../../Logic/src/combate/rival.rs"]
mod rival;
#[path = "../../../../Logic/src/ia/ia.rs"]
mod ia;
#[path = "../../../../Logic/src/combate/cpu.rs"]
mod cpu;
/// datos/lector.rs sin carpetas ni hilo: las lecturas de siempre.
#[allow(dead_code)]
mod lector {
    pub use psp::sys::{sceIoClose as cerrar, sceIoLseek32 as mover, sceIoOpen as abrir, sceIoOpen as abrir_disco, sceIoRead as leer};
}
#[path = "../../../../Logic/src/datos/orden.rs"]
#[allow(dead_code)]
mod orden;
#[path = "../../../../Logic/src/combate/reglas.rs"]
#[allow(dead_code)]
mod reglas;
#[path = "../../../../Logic/src/combate/historia.rs"]
#[allow(dead_code)]
mod historia;
#[path = "../../../../Logic/src/combate/charlas.rs"]
#[allow(dead_code)]
mod charlas;
#[path = "../../../../Logic/src/interfaz/letra.rs"]
#[allow(dead_code)]
mod letra;
#[path = "../../../../Logic/src/interfaz/menu_batalla.rs"]
#[allow(dead_code)]
mod menu_batalla;
#[path = "../../../../Logic/src/combate/asalto.rs"]
#[allow(dead_code)]
mod asalto;
#[path = "../../../../Logic/src/combate/caminos.rs"]
#[allow(dead_code)]
mod caminos;
#[path = "../../../../Logic/src/combate/choque.rs"]
mod choque;
#[path = "../../../../Logic/src/combate/lucha.rs"]
mod lucha;
#[path = "../../../../Logic/src/combate/parada.rs"]
mod parada;
#[path = "../../../../Logic/src/combate/agua.rs"]
mod agua;
#[path = "../../../../Logic/src/combate/torneo.rs"]
mod torneo;
#[path = "../../../../Logic/src/combate/colision_golpe.rs"]
mod colision_golpe;
#[path = "../../../../Logic/src/camara/camara_juego.rs"]
mod camara_juego;
#[path = "../../../../Logic/src/interfaz/pruebas.rs"]
mod pruebas;
#[path = "../../../../Logic/src/interfaz/indices.rs"]
mod indices;
#[path = "../../../../Logic/src/graficos/reserva_esc.rs"]
mod reserva_esc;
#[path = "../../../../Logic/src/graficos/tinte.rs"]
mod tinte;
#[path = "../../../../Logic/src/graficos/celshading.rs"]
mod celshading;
#[path = "../../../../Logic/src/graficos/pared.rs"]
#[allow(dead_code)]
mod pared;
#[path = "../../../../Logic/src/graficos/tiras.rs"]
mod tiras;
#[path = "../../../../Logic/src/graficos/vertices16.rs"]
mod vertices16;
#[path = "../../../../Logic/src/graficos/estado_ge.rs"]
mod estado_ge;
#[path = "../../../../Logic/src/graficos/terreno_seguido.rs"]
mod terreno_seguido;
#[path = "../../../../Logic/src/graficos/medida_ge.rs"]
mod medida_ge;
#[path = "../../../../Logic/src/datos/a_medida.rs"]
#[allow(dead_code)]
mod a_medida;
#[path = "../../../../Logic/src/animacion/reparto.rs"]
#[allow(dead_code)]
mod reparto;
#[path = "../../../../Logic/src/graficos/caida.rs"]
#[allow(dead_code)]
mod caida;
#[path = "../../../../Logic/src/graficos/medida_cpu.rs"]
mod medida_cpu;
#[path = "../../../../Logic/src/graficos/sombra_simple.rs"]
mod sombra_simple;
#[path = "../../../../Logic/src/graficos/huesos_ge.rs"]
mod huesos_ge;
#[path = "../../../../Logic/src/graficos/aura_corte.rs"]
mod aura_corte;
#[path = "../../../../Logic/src/graficos/ritmo_pose.rs"]
mod ritmo_pose;
#[path = "../../../../Logic/src/graficos/sombra_suelo.rs"]
#[allow(dead_code)]
mod sombra_suelo;
#[path = "../../../../Logic/src/graficos/glare.rs"]
#[allow(dead_code)]
mod glare;
#[path = "../../../../Logic/src/graficos/seam.rs"]
mod seam;
#[path = "../../../../Logic/src/combate/colision.rs"]
mod colision;
#[path = "../../../../Logic/src/combate/destructibles.rs"]
mod destructibles;
#[path = "../../../../Logic/src/graficos/profundidad.rs"]
mod profundidad;
#[path = "../../../../Logic/src/graficos/impostor.rs"]
mod impostor;
#[path = "../../../../Logic/src/sonido/posicional.rs"]
mod posicional;
#[path = "../../../../Logic/src/graficos/ptcl.rs"]
mod ptcl;
#[path = "../../../../Logic/src/efectos/onda_pantalla.rs"]
mod onda_pantalla;
#[path = "../../../../Logic/src/graficos/brillo.rs"]
mod brillo;
#[path = "../../../../Logic/src/efectos/rayos_cuerpo.rs"]
mod rayos_cuerpo;
#[path = "../../../../Logic/src/efectos/resplandor.rs"]
mod resplandor;
#[path = "../../../../Logic/src/efectos/linea_tiempo.rs"]
mod linea_tiempo;
#[path = "../../../../Logic/src/efectos/emisor.rs"]
mod emisor;
#[path = "../../../../Logic/src/efectos/arena.rs"]
mod arena_ef;
#[path = "../../../../Logic/src/efectos/partes/cinta.rs"]
mod cinta;
#[path = "../../../../Logic/src/efectos/partes/sprite.rs"]
mod sprite;
#[path = "../../../../Logic/src/efectos/partes/animado.rs"]
mod animado;
#[path = "../../../../Logic/src/efectos/partes/rayos.rs"]
mod rayos;
#[path = "../../../../Logic/src/efectos/partes/cadena.rs"]
mod cadena;
#[path = "../../../../Logic/src/efectos/partes/quads.rs"]
mod quads;
#[path = "../../../../Logic/src/efectos/partes/enlace.rs"]
mod enlace;
#[path = "../../../../Logic/src/efectos/partes/anillos.rs"]
mod anillos;
#[path = "../../../../Logic/src/efectos/partes/trazos.rs"]
mod trazos;
#[path = "../../../../Logic/src/efectos/partes/orbe.rs"]
#[allow(dead_code)]
mod orbe;
#[path = "../../../../Logic/src/efectos/partes/rafaga.rs"]
#[allow(dead_code)]
mod rafaga;
#[path = "../../../../Logic/src/efectos/rush.rs"]
#[allow(dead_code)]
mod rush;
#[path = "../../../../Logic/src/efectos/pantalla.rs"]
#[allow(dead_code)]
mod pantalla;
#[path = "../../../../Logic/src/efectos/tecnicas.rs"]
mod tecnicas;
#[path = "../../../../Logic/src/efectos/clases.rs"]
mod clases;
#[path = "../../../../Logic/src/efectos/volea.rs"]
mod volea;
#[path = "../../../../Logic/src/efectos/aire.rs"]
mod aire;
#[path = "../../../../Logic/src/efectos/humo.rs"]
mod humo;
#[path = "../../../../Logic/src/efectos/propulsor.rs"]
#[allow(dead_code)]
mod propulsor;
#[path = "../../../../Logic/src/efectos/absorber.rs"]
mod absorber;
#[path = "../../../../Logic/src/efectos/kb_sueltos.rs"]
mod kb_sueltos;
#[path = "../../../../Logic/src/efectos/kiblast.rs"]
mod kiblast;
#[path = "../../../../Logic/src/efectos/impacto.rs"]
mod impacto;
#[path = "../../../../Logic/src/efectos/tinte_cuerpo.rs"]
#[allow(dead_code)]
mod tinte_cuerpo;
#[path = "../../../../Logic/src/efectos/remate.rs"]
#[allow(dead_code)]
mod remate;
#[path = "../../../../Logic/src/efectos/agua_fx.rs"]
#[allow(dead_code)]
mod agua_fx;
#[path = "../../../../Logic/src/efectos/lineas_desv.rs"]
#[allow(dead_code)]
mod lineas_desv;
#[path = "../../../../Logic/src/efectos/lineas_vel.rs"]
#[allow(dead_code)]
mod lineas_vel;
#[path = "../../../../Logic/src/datos/rutas.rs"]
mod rutas;
/// datos/mods.rs lee carpetas de la tarjeta: aquí, sceIoOpen sin más.
mod mods {
    pub unsafe fn abrir(p: *const u8, f: psp::sys::IoOpenFlags, m: i32) -> psp::sys::SceUid {
        unsafe { psp::sys::sceIoOpen(p, f, m) }
    }
}
#[path = "../../../../Logic/src/efectos/polvo.rs"]
#[allow(dead_code)]
mod polvo;
#[path = "../../../../Logic/src/efectos/combate_fx.rs"]
#[allow(dead_code)]
mod combate_fx;
#[path = "../../../../Logic/src/combate/puestas.rs"]
mod puestas;
#[path = "../../../../Logic/src/combate/objetos.rs"]
mod objetos;
#[path = "../../../../Logic/src/combate/estadisticas.rs"]
mod estadisticas;
#[path = "../../../../Logic/src/combate/sonidos.rs"]
mod sonidos;
#[path = "../../../../Logic/src/combate/chispa.rs"]
mod chispa;
#[cfg(test)]
#[path = "../../../../Logic/src/combate/guion.rs"]
mod guion;
#[path = "../../../../Logic/src/graficos/destello.rs"]
mod destello;
#[path = "../../../../Logic/src/graficos/partes.rs"]
mod partes;
#[path = "../../../../Logic/src/efectos/transformacion.rs"]
#[allow(dead_code)]
mod transformacion;
#[path = "../../../../Logic/src/animacion/cache_anim.rs"]
mod cache_anim;
#[path = "../../../../Logic/src/animacion/retarget.rs"]
mod retarget;
#[path = "../../../../Logic/src/animacion/pista.rs"]
#[allow(dead_code)]
mod pista;
#[path = "../../../../Logic/src/animacion/nodo_cadena.rs"]
mod nodo_cadena;
#[path = "../../../../Logic/src/animacion/cara.rs"]
#[allow(dead_code)]
mod cara;
#[path = "../../../../Logic/src/animacion/vivo.rs"]
#[allow(dead_code)]
mod vivo;
#[path = "../../../../Logic/src/combate/lugar.rs"]
mod lugar;
#[path = "../../../../Logic/src/red"]
mod red {
    #[allow(dead_code)]
    pub mod protocolo;
}
#[path = "../../../../Logic/src/graficos/carga.rs"]
mod carga;
/// Como `Logic/src/graficos/texpack.rs`, sin el GE: el simulador solo necesita reconocer las hojas BT3T.
mod texpack {
    pub struct Paquete;
    pub fn desde_memoria(b: &[u8]) -> Option<Paquete> {
        if b.len() >= 16 && &b[0..4] == b"BT3T" { Some(Paquete) } else { None }
    }
    pub fn swizzlear(_b: &mut [u8]) {}
    pub fn conocido(b: &[u8]) -> Option<Paquete> { desde_memoria(b) }
    pub fn olvidar() {}
}
pub fn sqrt(x: f32) -> f32 { x.sqrt() }
mod anim {
    thread_local! {
        /// Último tiempo de mezcla pedido (-1 = ninguno desde `tomar_fundido`).
        static FUNDIDO: std::cell::Cell<f32> = const { std::cell::Cell::new(-1.0) };
    }
    pub fn pedir_fundido(s: f32) { FUNDIDO.with(|c| c.set(s)); }
    /// Como `pedir_fundido`; el simulador solo guarda el del jugador.
    pub fn pedir_fundido_lado(lado: usize, s: f32) { if lado == 0 { pedir_fundido(s); } }
    /// Último tiempo de mezcla pedido desde la llamada anterior (-1 = ninguno) y lo vacía.
    pub fn tomar_fundido() -> f32 { FUNDIDO.with(|c| c.replace(-1.0)) }
    pub fn nodo_pos(_id: u32) -> Option<[f32; 3]> { None }
    /// Como `anim::mascara_a_nodo` (BtlObjAnim_MaskToNode).
    pub fn mascara_a_nodo(m: u32) -> u32 {
        const T: [u32; 19] = [3, 4, 10, 11, 0xE, 0xF, 0x13, 0x14, 0x15, 0x21, 0x22, 0x23, 0x2E, 0x40, 0x41, 0, 0x1F, 0x2D, 0x36];
        T.get(m.trailing_zeros() as usize).copied().unwrap_or(0)
    }
    pub fn nodo_pos_rival(_id: u32) -> Option<[f32; 3]> { None }
    /// Tabla de flags de animación: se lee de `assets/comun_animflags.bin` si existe (como `anim::cargar_flags_anim`).
    static FLAGS: std::sync::OnceLock<Option<Vec<u32>>> = std::sync::OnceLock::new();
    fn tabla() -> &'static Option<Vec<u32>> {
        FLAGS.get_or_init(|| {
            std::fs::read("assets/comun_animflags.bin").ok().filter(|b| b.len() == 0x19E * 4)
                .map(|b| b.chunks(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())
        })
    }
    pub fn hay_flags_anim() -> bool { tabla().is_some() }
    pub fn flags_anim(id: usize) -> u32 { tabla().as_ref().and_then(|t| t.get(id).copied()).unwrap_or(0) }
}
mod registro {
    pub fn linea(_t: &[&[u8]]) {}
    /// Como `Logic/src/interfaz/registro.rs` (el simulador no escribe el registro: basta con no fallar).
    pub fn num(_v: i64, b: &mut [u8; 24]) -> &[u8] {
        &b[..0]
    }
}
mod modelo {
    /// Como `Logic/src/graficos/modelo.rs`: "assets/c<pers><sufijo>" terminado en 0.
    pub fn ruta_txt(r: &mut [u8; 32], chara: u32, sufijo: &[u8]) -> usize {
        let t = format!("assets/c{}", chara);
        let mut k = 0;
        for &b in t.as_bytes().iter().chain(sufijo.iter()) {
            if k < 31 {
                r[k] = b;
                k += 1;
            }
        }
        r[k] = 0;
        k
    }
}
use batalla::{Batalla, Entrada};

fn largo(id: usize) -> f32 {
    match id {
        0x37..=0x40 => 24.0,
        0xF6 => 10.0,
        0x1F => 8.0,
        0x22 => 10.0,
        0xC => 10.0,
        0xE | 0x15 => 16.0,
        0x94 => 12.0,
        0x71 | 0x72 => 14.0,
        0x18 | 0x2D => 12.0,
        0x2E | 0x31 | 0x30 | 0x33 => 10.0,
        0x34 => 10.0,
        0x1C..=0x1E | 0x28..=0x2A => 24.0,
        _ => 20.0,
    }
}
fn golpe_de(id: usize) -> Option<f32> {
    match id {
        0x37..=0x40 | 0x4C | 0x4F | 0x52 | 0x55 | 0x58 | 0x5B | 0x43 | 0x46 | 0x49 | 0x92 | 0x93 | 0x6D | 0x70 | 0x94
        | 0x5E | 0x61 | 0x64 | 0x67 | 0x6A | 0x19B | 0xF8 => Some(largo(id) * 0.4),
        _ => None,
    }
}

static CHARA: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// `ra`: posición del rival en el cuadro anterior (para `rival_vel`, como `rival_ant` en main.rs).
/// `c`: el oponente con IA del modo agresivo (cpu.rs), si lo hay (como `ModoTest::Agresivo` en main.rs).
/// `cruces`: golpes cruzados resueltos (BtlHit_ResolveTrades).
/// `usos_cpu`: las habilidades (ranuras 0 / 1) y técnicas (2..4) que empezó el oponente con IA: (cuadro, ranura, ki y
/// barras de Blast antes del paso, después).
/// `ch`: la secuencia de choques (choque.rs) y `sucesos`: lo que dio.
/// `pr`: los parámetros del rival (su forma) si no son los del jugador (como `params_riv` en main.rs).
/// `formas_cpu`: las formas (`chara`) del personaje del oponente con IA y en cuál está (`poner_formas`); con ellas, su
/// transformación cambia `pr` y la IA como el bloque de recarga del rival de main.rs. `tr_cpu`: sus transformaciones
/// (cuadro, forma nueva, barras de Blast al empezar la transformación y al cambiar de forma).
struct Sim { b: Batalla, r: rival::Rival, p: batalla::Params, t: u32, log: bool, ra: [f32; 3], c: Option<Box<cpu::Cpu>>,
    cruces: u32, usos_cpu: Vec<UsoCpu>, ch: choque::Choque, sucesos: Vec<choque::Suceso>, pr: Option<batalla::Params>,
    pa: parada::Parada,
    formas_cpu: Option<(Vec<u32>, usize)>, tr_cpu: Vec<(u32, usize, i32, i32)>, blast_tr: i32 }

/// Una habilidad o técnica del oponente con IA (`Sim::usos_cpu`).
#[derive(Clone, Copy, Debug)]
struct UsoCpu { t: u32, ranura: u8, ki: (f32, f32), blast: (i32, i32) }
impl Sim {
    fn new(cerca: bool) -> Self {
        let mut p = unsafe { batalla::cargar_params(CHARA.load(std::sync::atomic::Ordering::Relaxed)) };
        p.flags2 = 0xFFFF_FFFF; // todas las habilidades para probar
        p.remate = [0, 1, 4, 5];
        let mut b = Batalla::nuevo();
        if cerca { b.pos = [0.0, 0.0, -1.5]; } // rival en z = -3
        let mut r = rival::Rival::nuevo();
        r.pos = b.opp;
        let ra = r.pos;
        Sim { b, r, p, t: 0, log: true, ra, c: None, cruces: 0, usos_cpu: Vec::new(), ch: choque::Choque::nuevo(),
            pa: parada::Parada::nueva(), sucesos: Vec::new(), pr: None, formas_cpu: None, tr_cpu: Vec::new(),
            blast_tr: 0 }
    }
    fn frame(&mut self, e: Entrada) {
        let antes = (self.b.accion, self.b.anim);
        if self.t == 0 { self.r.pos = self.b.opp; self.ra = self.r.pos; }
        if !self.b.en_secuencia() { self.b.opp = self.r.pos; }
        // como main.rs: BtlChars_UpdateFreeze al empezar cada actualización
        let quieto_antes = self.r.congelado;
        if !self.b.en_tick() {
            let pr = self.pr.as_ref().unwrap_or(&self.p);
            let ia = self.c.as_ref().filter(|c| c.controla);
            let nivel = [self.b.nivel_parada(&self.p), ia.map_or(0, |c| c.b.nivel_parada(pr))];
            let exento = [self.b.exento_parada(&self.p), ia.is_some_and(|c| c.b.exento_parada(pr))];
            self.pa.actualizar(nivel, exento);
            (self.b.congelado, self.b.hay_congelado) = (self.pa.quieto(0), self.pa.alguno());
            self.r.congelado = self.pa.quieto(1);
            if let Some(c) = self.c.as_mut() {
                c.jug.congelado = self.pa.quieto(0);
                (c.b.congelado, c.b.hay_congelado) = (self.pa.quieto(1), self.pa.alguno());
            }
        }
        self.b.rival_golpeable = self.r.golpeable() && !self.r.congelado;
        // como main.rs: lo que la batalla sabe del rival
        self.b.rival_volando = self.r.accion == rival::RAccion::Volando;
        self.b.rival_ko = self.r.ko();
        self.b.rival_id = self.r.id_juego();
        self.b.rival_yaw = self.r.yaw;
        self.b.rival_agarrado = self.r.accion == rival::RAccion::Agarrado;
        // su velocidad por cuadro (la persecución, las previas que miran adelante)
        if !quieto_antes {
            self.b.rival_vel = [self.r.pos[0] - self.ra[0], self.r.pos[1] - self.ra[1], self.r.pos[2] - self.ra[2]];
            self.b.rival_propio = self.b.rival_vel.map(|x| x * 2.0);
        }
        self.ra = self.r.pos;
        self.b.rival_guardia = self.r.guarda_de_frente(self.b.rumbo_mov());
        if let Some(c) = self.c.as_mut() {
            c.preparar_jugador(&mut self.b, &self.r);
            // como main.rs: la IA del oponente que reacciona (su mando a las reacciones y a las ventanas de defensa)
            c.defensa_sin_control(&self.b, &mut self.r, &self.p, self.pr.as_ref().unwrap_or(&self.p));
        }
        self.b.paso(&e, &self.p);
        // como main.rs: el oponente con IA antes de aplicar los golpes (su animación inventada como las del jugador),
        // su choque con el escenario, el rival copiado y los golpes cruzados (BtlHit_ResolveTrades)
        let riv_ia = self.c.as_ref().is_some_and(|c| c.controla);
        let mut ev_cpu = None;
        if let Some(c) = self.c.as_mut().filter(|c| c.controla) {
            let antes = (c.b.accion, c.b.anim);
            let (ki0, bl0) = (c.b.ki, c.b.blast);
            let acc0 = c.b.accion;
            ev_cpu = c.paso(&self.b, &self.r, &self.p, self.pr.as_ref().unwrap_or(&self.p), &mut |_| {});
            if acc0 != batalla::Accion::Transformacion && c.b.accion == batalla::Accion::Transformacion {
                self.blast_tr = bl0;
            }
            let usada = match ev_cpu {
                Some(batalla::Evento::Tecnica(r)) => Some(r),
                Some(batalla::Evento::Habilidad(r, _)) => Some(r),
                _ => None,
            };
            if let Some(ranura) = usada {
                self.usos_cpu.push(UsoCpu { t: self.t, ranura, ki: (ki0, c.b.ki), blast: (bl0, c.b.blast) });
                if self.log {
                    println!("  t={:4}   CPU usa la ranura {} (ki {:.0} -> {:.0}, blast {} -> {})", self.t, ranura, ki0,
                        c.b.ki, bl0, c.b.blast);
                }
            }
            c.b.largo = largo(c.b.anim);
            c.b.disparo = if matches!(c.b.anim, 0x71 | 0x72 | 0x77..=0x7A | 0x7D | 0x86 | 0x89 | 0x8C | 0x8F) {
                Some((c.b.anim, 4.0, 0x11))
            } else {
                None
            };
            c.b.golpe = golpe_de(c.b.anim).map(|f| (c.b.anim, f));
            c.b.aplicar_raiz(Some((c.b.anim, None)), None);
            if !c.reaccionando {
                c.b.separar(self.b.empuje_info().0, self.b.sin_separar());
            }
            c.b.colisionar();
            c.b.camara_tras_escenario();
            c.volcar(&mut self.r);
            // como main.rs: BtlHit_CheckClash antes de los golpes (si salta, no hay golpes cuerpo a cuerpo este paso)
            if let Some(su) = self.ch.probar(&mut self.b, c, &self.p, &self.p) {
                self.sucesos.push(su);
                self.pa.golpe(0, parada::de_choque(su == choque::Suceso::Empieza(true)));
                if matches!(self.b.evento, Some(batalla::Evento::Golpe(_))) { self.b.evento = None; }
                if matches!(ev_cpu, Some(batalla::Evento::Golpe(_))) { ev_cpu = None; }
                if self.log { println!("  t={:4}   CHOQUE {:?}", self.t, su); }
            }
            if let (Some(batalla::Evento::Golpe(gj)), Some(batalla::Evento::Golpe(gc))) = (self.b.evento, ev_cpu) {
                let (vj, vc) = cpu::intercambio(&gj, &self.p, &gc, self.pr.as_ref().unwrap_or(&self.p));
                self.cruces += 1;
                if self.log {
                    println!("  t={:4}   golpes cruzados: {} {} / {} {}", self.t, gj.nombre, vj, gc.nombre, vc);
                }
                if !vj { self.b.evento = None; }
                if !vc { ev_cpu = None; }
            }
            if self.log && antes != (c.b.accion, c.b.anim) {
                println!("  t={:4}   CPU {:<22} anim {:#05x} f {:5.1} pos ({:6.2},{:5.2},{:6.2})", self.t,
                    c.b.accion.nombre(), c.b.anim, c.b.f, c.b.pos[0], c.b.pos[1], c.b.pos[2]);
            }
        }
        // como main.rs: la secuencia de choques (BtlClash_Update), su daño, el 0xD5 del perdedor y la colocación
        if let Some(c) = self.c.as_mut() {
            let nada = |_n: i32| None;
            let esc = choque::Escena { nodo: [&nada, &nada], poder: [1.0; 2] };
            let pr = self.pr.as_ref().unwrap_or(&self.p);
            if let Some(su) = self.ch.paso(&mut self.b, c, &mut self.r, &self.p, pr, &esc) {
                self.sucesos.push(su);
                if self.log { println!("  t={:4}   CHOQUE {:?}", self.t, su); }
            }
        }
        match self.b.evento {
            Some(batalla::Evento::Golpe(g)) => {
                self.r.recibir(&g, &self.p);
                if let Some(q) = self.r.pide_parada.take() { self.pa.golpe(0, q); }
                // como main.rs: golpe que conecta -> ki del registro y medidor +0xD80
                if !self.r.bloqueado {
                    if let Some(r) = self.p.registro(g.id) {
                        self.b.ganar_por_golpe(&r);
                    }
                } else if self.r.resultado_guardia == 5 {
                    self.b.medidor = (self.b.medidor + 50000).min(100000);
                }
                if self.r.repele { self.b.repelido(); }
                if self.r.bloqueado { self.b.golpe_parado(); }
            }
            Some(batalla::Evento::RushParado) => self.r.guardia_aplastada(),
            Some(batalla::Evento::Secuencia(r, d)) => {
                let t = self.p.tec[(r as usize).clamp(2, 4) - 2];
                self.r.empezar_victima(&t, d, (r as usize).clamp(2, 4));
            }
            Some(batalla::Evento::ImpactoTec(r, d, dg, yaw, veces, fuerte)) => {
                let t = self.p.tec[(r as usize).clamp(2, 4) - 2];
                self.r.impacto_tecnica(&t, d, dg, yaw, if veces == 0 { t.golpes } else { veces as i32 }, fuerte);
            }
            Some(batalla::Evento::Impacto(d, yaw, k)) => {
                let kb = self.p.kb_golpe_de(k);
                self.r.impacto_ki(&kb, d, yaw)
            }
            _ => {}
        }
        // como main.rs: los golpes del oponente con IA al jugador y la reacción del jugador
        if let Some(c) = self.c.as_mut() {
            let mut txt = String::new();
            match ev_cpu {
                Some(batalla::Evento::Golpe(g)) => {
                    let d = c.golpear_jugador(&g, &mut self.b, &self.p, self.pr.as_ref().unwrap_or(&self.p));
                    if let Some(q) = c.jug.pide_parada.take() { self.pa.golpe(1, q); }
                    txt = format!("GOLPE {} -> jugador {} -{} vida {}{}", g.nombre, c.jug.accion.nombre(), d,
                        c.jug.salud, if c.jug.bloqueado { " (guardia)" } else { "" });
                }
                Some(batalla::Evento::Secuencia(r, d)) => {
                    // como main.rs (sin animaciones: cinco golpes)
                    let t = self.pr.as_ref().unwrap_or(&self.p).tec[(r as usize).clamp(2, 4) - 2];
                    c.empezar_secuencia(&mut self.b, &t, d, (r as usize).clamp(2, 4), 5, (0.0, 0.0));
                }
                Some(batalla::Evento::RushParado) => {
                    c.rush_parado(&mut self.b);
                    txt = "RUSH PARADO por la guardia del jugador".into();
                }
                Some(batalla::Evento::Impacto(d, yaw, k)) => {
                    c.impacto_jugador(d, yaw, k, &mut self.b, self.pr.as_ref().unwrap_or(&self.p));
                    txt = format!("KI BLAST {} -> jugador {} vida {}{}", k, c.jug.accion.nombre(), c.jug.salud,
                        if c.jug.bloqueado { " (guardia)" } else { "" });
                }
                _ => {}
            }
            if self.log && !txt.is_empty() {
                println!("  t={:4}   CPU {}", self.t, txt);
            }
            c.paso_reaccion(&mut self.b, &e, &self.p);
        }
        // como main.rs: la transformación del oponente con IA (la forma nueva con la regla de la del jugador, solo si
        // su batalla tenía a dónde ir) y la recarga del rival: sus parámetros y su IA
        if let (Some(c), Some((charas, forma))) = (self.c.as_mut(), self.formas_cpu.as_mut()) {
            let nueva = match ev_cpu {
                Some(batalla::Evento::Transformar(Some(i))) => Some(i as usize),
                _ => None,
            };
            if let Some(n) = nueva.filter(|&n| n < charas.len() && n != *forma) {
                *forma = n;
                let mut pr = unsafe { batalla::cargar_params(charas[n]) };
                pr.flags2 = 0xFFFF_FFFF;
                c.poner_formas(charas, n, None);
                c.recargar_ia(charas[n], &self.b, &self.r, &self.p, &pr);
                self.pr = Some(pr);
                self.tr_cpu.push((self.t, n, self.blast_tr, c.b.blast));
                if self.log {
                    println!("  t={:4}   CPU se transforma a c{} (blast {} -> {})", self.t, charas[n], self.blast_tr,
                        c.b.blast);
                }
            }
        }
        // como main.rs: abre la animación y pone largo / eventos
        self.b.largo = largo(self.b.anim);
        // sin las animaciones no hay eventos: el disparo de los ki blasts (evento 4 / 0x400) se pone en el fotograma 4 de
        // las animaciones de disparo de los ki blasts, desde el nodo 0x11 (el que apunta el juego)
        self.b.disparo = if matches!(self.b.anim, 0x71 | 0x72 | 0x77..=0x7A | 0x7D | 0x86 | 0x89 | 0x8C | 0x8F) {
            Some((self.b.anim, 4.0, 0x11))
        } else {
            None
        };
        self.b.golpe = golpe_de(self.b.anim).map(|f| (self.b.anim, f));
        // como main.rs: movimiento de raíz de la secuencia (aquí sin animaciones: raíz en el origen) y cámara
        self.b.aplicar_raiz(Some((self.b.anim, None)), None);
        if let Some(c) = self.c.as_mut() {
            let a = self.b.anim;
            c.raiz_reaccion(&mut self.b, largo(a), Some((a, None)), batalla::radio_limite(colision::RADIO_CUERPO));
        }
        let v = self.b.victima();
        // como main.rs: un golpe del jugador de este paso saca al rival de la IA (sus reacciones, desde el siguiente)
        if let Some(c) = self.c.as_mut() {
            c.vigilar(&mut self.r);
        }
        // como main.rs: el flag 0x7F de la reacción 49 (arrastre 0xBE / 0xBF)
        if self.r.arrastre {
            self.r.arrastre = false;
            self.b.empezar_arrastre();
        }
        self.r.arrastrador_sigue = self.b.accion == batalla::Accion::Arrastre;
        let estampa = self.b.estampa();
        self.r.estampa_sigue = estampa.is_some();
        self.r.estampa_sostiene = estampa == Some(true);
        if !riv_ia {
            let ri = self.r.pos;
            self.r.poner_fase(self.b.tick());
            self.r.paso(self.b.pos, v.as_ref());
            self.r.temblor = None;
            // como main.rs: el empuje del rival
            let (ji, js) = self.b.empuje_info();
            self.r.empujar_fuera(ri, self.b.pos, ji, js);
            self.r.barras(&self.p);
        }
        // como main.rs: contacto con el escenario de los dos (sin colisiones cargadas no cambia nada); el oponente con
        // IA ya chocó con su batalla. Después, la IA retoma al rival libre
        self.b.colisionar();
        self.b.camara_tras_escenario();
        if !riv_ia {
            self.r.colisionar();
        }
        if let Some(c) = self.c.as_mut().filter(|_| !riv_ia) {
            c.recuperar(&mut self.r);
        }
        self.r.largo = largo(self.r.anim);
        self.t += 1;
        let ahora = (self.b.accion, self.b.anim);
        if self.log && (antes != ahora || self.b.evento.is_some()) {
            let ev = match self.b.evento { Some(batalla::Evento::Golpe(g)) => format!(" GOLPE {} -> rival {} {}", g.nombre, self.r.accion.nombre(), self.r.salud), Some(_) => " (evento)".into(), None => String::new() };
            println!("  t={:4} {:<26} anim {:#05x} f {:5.1} pos ({:6.2},{:5.2},{:6.2}){}", self.t, self.b.accion.nombre(), self.b.anim, self.b.f,
                self.b.pos[0], self.b.pos[1], self.b.pos[2], ev);
        }
    }
    fn n(&mut self, k: u32, e: Entrada) { for _ in 0..k { self.frame(e); } }
}
fn e() -> Entrada { Entrada::default() }

/// La Ultimate del personaje con sus datos (L + abajo + O): reacción, si agarra, y lo que hacen jugador y rival.
fn ultimate() {
    let mut s = Sim::new(false);
    s.log = false;
    s.b.fijado = true;
    s.b.ki = 100000.0;
    let t = s.p.tec[2];
    println!("== Ultimate: id {:#x} tipo {} pasos {} react {} / {} / {} / {} agarra {} aterrizaje {} ki {}", t.id, t.tipo, t.pasos,
        t.react, t.react_alt, t.react_s800, t.react_alt_s800, t.es_agarre(), t.aterrizaje, t.ki);
    s.n(20, e());
    let ki0 = s.b.ki;
    let mut antes = (s.r.accion, s.r.anim, s.b.accion, s.b.en_secuencia());
    for k in 0..1500u32 {
        s.frame(if k < 2 { Entrada { carga: true, blast: true, blast_p: k == 0, sy: 1.0, ..e() } } else { e() });
        let ahora = (s.r.accion, s.r.anim, s.b.accion, s.b.en_secuencia());
        if ahora != antes {
            println!("  t={:4} rival {:<16} anim {:#05x} vida {} | jugador {} anim {:#05x} secuencia {} ki gastado {:.0}", k,
                s.r.accion.nombre(), s.r.anim, s.r.salud, s.b.accion.nombre(), s.b.anim, s.b.en_secuencia(), ki0 - s.b.ki);
            antes = ahora;
        }
    }
}

fn main() {
    // uso: cargo run -- [carpeta que contiene assets/] [número de personaje] [salto]
    let args: Vec<String> = std::env::args().collect();
    if let Some(dir) = args.get(1) {
        if std::env::set_current_dir(dir).is_err() {
            println!("No se puede entrar en {}", dir);
        }
    }
    if let Some(c) = args.get(2).and_then(|c| c.parse().ok()) {
        CHARA.store(c, std::sync::atomic::Ordering::Relaxed);
    }
    let p = unsafe { batalla::cargar_params(CHARA.load(std::sync::atomic::Ordering::Relaxed)) };
    println!("parámetros: {} (vel[0] {:.0}, vel[4] {:.0}, ki_carga {:.0})",
        if std::path::Path::new(&format!("assets/c{}_param.bin", CHARA.load(std::sync::atomic::Ordering::Relaxed))).exists() { "del archivo" } else { "por defecto (sin archivo)" },
        p.vel[0], p.vel[4], p.ki_carga);
    if args.iter().any(|a| a == "colision") { rejilla_colision(); return; }
    if args.iter().any(|a| a == "salto") { depurar_salto(); return; }
    if args.iter().any(|a| a == "azar") { azar(); return; }
    if args.iter().any(|a| a == "reacciones") { reacciones(); return; }
    if args.iter().any(|a| a == "agresivo") { agresivo(); return; }
    if args.iter().any(|a| a == "salirse") { salirse(); return; }
    if args.iter().any(|a| a == "ultimate") { ultimate(); return; }
    println!("== 1. combo: □ en toques de 4 cuadros cada 20 cuadros, cerca del muñeco");
    let mut s = Sim::new(true);
    for _ in 0..12 { s.n(4, Entrada { rush: true, ..e() }); s.n(16, e()); }
    s.n(60, e());

    println!("== 2. golpe cargado: □ mantenido 60 cuadros");
    let mut s = Sim::new(true);
    s.n(60, Entrada { rush: true, ..e() }); s.n(80, e());

    println!("== 3. andar lejos: aceleración");
    let mut s = Sim::new(false);
    s.log = false;
    let mut vs = vec![];
    for i in 0..12 { let z0 = s.b.pos[2]; s.frame(Entrada { sy: -1.0, ..e() }); vs.push(format!("{}:{:.4}", i, (s.b.pos[2]-z0).abs())); }
    println!("  desplazamiento por cuadro: {}", vs.join(" "));
    println!("  velocidad objetivo por cuadro (tipo 0): {:.4}", 44.0 * 10.0*1000.0/3600.0/30.0*0.1*0.5);

    println!("== 4. dash lejos: X 40 cuadros + dirección, soltar X manteniendo la dirección 40, soltar todo");
    let mut s = Sim::new(false);
    s.n(40, Entrada { dash: true, sy: -1.0, ..e() });
    s.n(40, Entrada { sy: -1.0, ..e() });
    s.n(60, e());

    println!("== 5. salto: cruceta arriba pulsada 2 cuadros en el suelo");
    let mut s = Sim::new(false);
    s.log = true;
    s.n(2, Entrada { subir: true, ..e() });
    let mut hmax: f32 = 0.0;
    for _ in 0..120 { s.frame(e()); hmax = hmax.max(s.b.pos[1]); }
    println!("  altura máxima {:.3} (parámetro por defecto 40 -> 4.0 en el mundo)", hmax);

    println!("== 6. salto manteniendo arriba: pasa a subir en vuelo");
    let mut s = Sim::new(false);
    s.n(60, Entrada { subir: true, ..e() });
    println!("  altura {:.2} vuelo {}", s.b.pos[1], s.b.vuelo);

    println!("== 7. paso a la izquierda: cerca, X pulsado con el stick a la izquierda");
    let mut s = Sim::new(true);
    s.n(2, Entrada { dash: true, sx: -1.0, ..e() }); s.n(40, e());

    println!("== 8. agarre: cerca, doble toque de X");
    let mut s = Sim::new(true);
    s.n(2, Entrada { dash: true, ..e() }); s.n(4, e()); s.n(2, Entrada { dash: true, ..e() }); s.n(50, e());

    println!("== 9. desvanecimiento en el combo: □, luego O + izquierda");
    let mut s = Sim::new(true);
    s.n(4, Entrada { rush: true, ..e() }); s.n(4, e());
    s.n(2, Entrada { guardia: true, sx: -1.0, ..e() }); s.n(60, e());
    println!("  ki {:.0}", s.b.ki);

    println!("== 10. remate: □ y △ durante el golpe, △ mantenido 20 cuadros");
    let mut s = Sim::new(true);
    s.n(4, Entrada { rush: true, ..e() }); s.n(4, e());
    s.n(1, Entrada { blast: true, blast_p: true, ..e() }); s.n(30, Entrada { blast: true, ..e() }); s.n(60, e());

    println!("== 12. ki blast: toque de △ (4 cuadros) y △ mantenido 30 cuadros (no dispara)");
    let mut s = Sim::new(false);
    s.n(4, Entrada { blast: true, blast_p: true, ..e() }); s.n(40, e());
    let ki1 = s.b.ki;
    s.n(30, Entrada { blast: true, ..e() }); s.n(20, e());
    println!("  ki tras el toque {:.0}, tras mantener {:.0}", ki1, s.b.ki);
    println!("== 13. carga de ki: L 120 cuadros, soltar");
    let mut s = Sim::new(false);
    let k0 = s.b.ki;
    s.n(120, Entrada { carga: true, ..e() }); s.n(10, e());
    println!("  ki +{:.0} (ki_carga {} por segundo -> {} por actualización)", s.b.ki - k0, s.p.ki_carga, (s.p.ki_carga as i32 / 30).max(200));
    println!("== 14. salto + subir 60, soltar, bajar hasta el suelo");
    let mut s = Sim::new(false);
    s.log = false;
    s.n(70, Entrada { subir: true, ..e() });
    let h = s.b.pos[1];
    s.log = true;
    s.n(10, e());
    let mut t = 0;
    while s.b.pos[1] > 0.0 && t < 400 { s.frame(Entrada { bajar: true, ..e() }); t += 1; }
    s.n(30, e());
    println!("  altura tras subir {:.2}, {} cuadros bajando", h, t);
    println!("== 15. subida rápida: L + pulsar arriba, mantener arriba 40, soltar");
    let mut s = Sim::new(false);
    let k0 = s.b.ki;
    s.n(40, Entrada { carga: true, subir: true, ..e() });
    s.n(40, e());
    println!("  altura {:.2} ki gastado {:.0}", s.b.pos[1], k0 - s.b.ki);
    println!("== 16. dash dragón libre: L + X con adelante, luego soltar todo; sin objetivo fijado");
    let mut s = Sim::new(false);
    s.b.pos = [0.0, 0.0, 12.0];
    s.b.fijado = false;
    let k0 = s.b.ki;
    s.n(2, Entrada { carga: true, dash: true, sy: -1.0, ..e() });
    s.n(60, Entrada { sy: -1.0, ..e() });
    s.n(30, e());
    println!("  ki gastado {:.0}", k0 - s.b.ki);
    println!("== 17. dash dirigido: L + X sin dirección, rival a 12 y 3 de altura");
    let mut s = Sim::new(false);
    s.b.pos = [0.0, 0.0, 12.0];
    s.b.opp = [0.0, 3.0, -3.0];
    s.n(2, Entrada { carga: true, dash: true, ..e() });
    s.n(60, e());
    println!("  pos ({:.2},{:.2},{:.2})", s.b.pos[0], s.b.pos[1], s.b.pos[2]);
    println!("== 18. en vuelo: doble toque de ↑ = subida rápida");
    let mut s = Sim::new(false);
    s.b.pos[1] = 3.0; s.b.vuelo = true;
    s.n(2, Entrada { subir: true, ..e() }); s.n(4, e()); s.n(30, Entrada { subir: true, ..e() }); s.n(40, e());
    println!("== 19. dash dragón libre, X a los 30 cuadros (media vuelta / parada)");
    let mut s = Sim::new(false);
    s.b.pos = [0.0, 0.0, 14.0]; s.b.fijado = false;
    s.n(2, Entrada { carga: true, dash: true, sy: -1.0, ..e() }); s.n(28, Entrada { sy: -1.0, ..e() });
    s.n(2, Entrada { dash: true, ..e() }); s.n(40, e());
    println!("== 20. dash dragón libre, L + X + dirección a los 30 cuadros: enlaza otro");
    let mut s = Sim::new(false);
    s.b.pos = [0.0, 0.0, 14.0]; s.b.fijado = false;
    s.n(2, Entrada { carga: true, dash: true, sy: -1.0, ..e() }); s.n(28, Entrada { sx: 1.0, ..e() });
    s.n(20, Entrada { carga: true, dash: true, sx: 1.0, ..e() }); s.n(20, e());
    println!("== 21. dash dragón libre con L mantenido y ↑ pulsado: sube dentro del dash (no subida rápida)");
    let mut s = Sim::new(false);
    s.b.pos = [0.0, 0.0, 14.0]; s.b.fijado = false;
    s.n(2, Entrada { carga: true, dash: true, sy: -1.0, ..e() }); s.n(20, Entrada { carga: true, sy: -1.0, ..e() });
    s.n(20, Entrada { carga: true, subir: true, sy: -1.0, ..e() });
    println!("  altura {:.2} accion {}", s.b.pos[1], s.b.accion.nombre());
    println!("== 22. combo y △ tocado (no debe salir ki blast; sale el remate)");
    let mut s = Sim::new(true);
    let k0 = s.b.ki;
    s.n(4, Entrada { rush: true, ..e() }); s.n(6, e()); s.n(3, Entrada { blast: true, blast_p: true, ..e() }); s.n(80, e());
    println!("  ki gastado {:.0}", k0 - s.b.ki);
    println!("== 23. técnica de rush (tipo 4, 3 pasos): L + △ con el rival a 9");
    let mut s = Sim::new(false);
    s.b.pos = [0.0, 0.0, 6.0];
    s.b.ki = 100000.0;
    s.p.tec[0] = batalla::Tec { id: 0x2A0, tipo: 4, ki: 30000.0, dano: 2500, vel: 0.0, giro: 0.0, tiempo: 2.0, enfr: 1.0, vel_rush: 300.0, pasos: 3, flags: 0, ..Default::default() };
    s.n(1, Entrada { carga: true, blast: true, blast_p: true, ..e() }); s.n(260, e());
    println!("  ki {:.0} (100000 - 30000)", s.b.ki);
    println!("== 24. técnica de rush que falla (rival a 40, sin alcance en el tiempo del disparo)");
    let mut s = Sim::new(false);
    s.b.pos = [0.0, 0.0, 12.0]; s.b.opp = [0.0, 0.0, -14.0];
    s.b.ki = 100000.0;
    s.p.tec[0] = batalla::Tec { id: 0x2A0, tipo: 4, ki: 30000.0, dano: 2500, vel: 0.0, giro: 0.0, tiempo: 0.5, enfr: 1.0, vel_rush: 50.0, pasos: 3, flags: 0, ..Default::default() };
    s.n(1, Entrada { carga: true, blast: true, blast_p: true, ..e() }); s.n(200, e());
    println!("  ki {:.0} (solo la mitad: 85000)", s.b.ki);
    println!("== 25. golpe en picado: subir hasta 5, □ mientras sube");
    let mut s = Sim::new(false);
    s.log = false;
    s.n(50, Entrada { subir: true, ..e() });
    s.log = true;
    s.n(1, Entrada { subir: true, rush: true, ..e() }); s.n(15, Entrada { rush: true, ..e() }); s.n(80, e());
    println!("  pos final ({:.2},{:.2},{:.2})", s.b.pos[0], s.b.pos[1], s.b.pos[2]);
    println!("== 4b. dash de lado lejos: X + derecha 30, soltar X con la dirección 30, soltar todo");
    let mut s = Sim::new(false);
    s.b.pos = [0.0, 0.0, 10.0];
    s.n(30, Entrada { dash: true, sx: 1.0, ..e() });
    s.n(30, Entrada { sx: 1.0, ..e() });
    s.n(50, e());
    println!("== 4c. dash con media vuelta: X + derecha 20, luego X + izquierda 40");
    let mut s = Sim::new(false);
    s.b.pos = [0.0, 0.0, 10.0];
    s.n(20, Entrada { dash: true, sx: 1.0, ..e() });
    s.n(40, Entrada { dash: true, sx: -1.0, ..e() });
    s.n(40, e());
    println!("== 26. combo con toques tardíos: □ pulsado justo después de acabar cada golpe (en la cola de 0.3 s)");
    let mut s = Sim::new(true);
    for _ in 0..6 { s.n(4, Entrada { rush: true, ..e() }); s.n(26, e()); }
    s.n(40, e());
    println!("== 27. X solo a la distancia de inicio (6.0, cerca según BtlChar_GetSpacing): paso adelante, no dash");
    let mut s = Sim::new(false);
    s.n(1, Entrada { dash: true, ..e() }); s.n(10, Entrada { dash: true, ..e() }); s.n(40, e());
    println!("== 28. X solo lejos (11.0): dash (condición 3, como el juego)");
    let mut s = Sim::new(false);
    s.b.pos = [0.0, 0.0, 8.0];
    s.n(20, Entrada { dash: true, ..e() }); s.n(40, e());
    println!("== 29. L + O: habilidad de la ranura 0");
    let mut s = Sim::new(false);
    s.n(1, Entrada { carga: true, ..e() }); s.n(1, Entrada { carga: true, guardia: true, ..e() }); s.n(120, e());
    println!("== 30. transformación: SELECT con dos formas; el reloj se para y vuelve");
    let mut s = Sim::new(false);
    s.b.cambios = otra_forma(0);
    s.n(1, Entrada { transformar_p: true, ..e() });
    let mut parado = 0;
    for _ in 0..300 { s.frame(e()); if s.b.reloj_parado() { parado += 1; } }
    println!("  cuadros con el reloj parado: {}", parado);
    println!("== 31. técnica de la ranura 3 del archivo (L + arriba + △; Goku (Early): Meteor Smash), rival a 4");
    let mut s = Sim::new(false);
    s.b.pos = [0.0, 0.0, 1.0];
    s.b.ki = 100000.0;
    s.n(1, Entrada { carga: true, sy: -1.0, blast: true, blast_p: true, ..e() }); s.n(400, e());
    println!("  ki {:.0}, cámara: corte activo {}", s.b.ki, s.b.cam.corte_activo());
    println!("== 11. patada del dash: X + adelante lejos, luego □");
    let mut s = Sim::new(false);
    s.b.pos = [0.0, 0.0, 12.0];
    s.n(10, Entrada { dash: true, sy: -1.0, ..e() });
    s.n(1, Entrada { dash: true, sy: -1.0, rush: true, ..e() }); s.n(10, Entrada { dash: true, sy: -1.0, rush: true, ..e() }); s.n(60, e());
}
/// Una sola transformación, a la forma 1 y con la acción 0xEC, que cuesta `coste`.
fn otra_forma(coste: i32) -> batalla::Cambios {
    let c = batalla::Cambio { forma: 1, coste, accion: 0xEC, tipo: 2, ..Default::default() };
    batalla::Cambios { tr: [Some(c), None, None, None], ranuras: 1, defecto: 0, ..Default::default() }
}

#[allow(dead_code)]
pub fn depurar_salto() {
    let mut s = Sim::new(false);
    s.log = false;
    s.n(2, Entrada { subir: true, ..e() });
    for i in 0..40 { s.frame(e()); println!("  {:2} y {:.3} accion {}", i, s.b.pos[1], s.b.accion.nombre()); }
}

/// Entradas al azar durante muchos cuadros: comprueba que nada se rompe (posición finita, ki en rango, sin pánicos).
fn azar() {
    let mut s = Sim::new(false);
    s.log = false;
    s.p.flags2 = 0xFFFF_FFFF;
    s.p.tec[0] = batalla::Tec { id: 1, tipo: 4, ki: 30000.0, dano: 2500, vel: 0.0, giro: 0.0, tiempo: 2.0, enfr: 1.0, vel_rush: 300.0, pasos: 3, flags: 0, ..Default::default() };
    s.p.tec[1] = batalla::Tec { id: 2, tipo: 0, ki: 20000.0, dano: 2000, vel: 300.0, giro: 30.0, tiempo: 1.0, enfr: 1.0, vel_rush: 0.0, pasos: 1, flags: 0, ..Default::default() };
    let mut x: u32 = 12345;
    let mut r = || { x ^= x << 13; x ^= x >> 17; x ^= x << 5; x };
    let mut e = Entrada::default();
    let mut acciones = std::collections::BTreeSet::new();
    let mut rival_acc = std::collections::BTreeSet::new();
    // registros de ataque inventados con reacciones al azar (1..49) para recorrer todas las del rival
    s.p.con_atk = true;
    for i in 0..batalla::ATK_N {
        let v = r();
        s.p.atk[i] = batalla::AtkRec { react: (v % 50) as i8, react_g: ((v >> 8) % 50) as i8, react_sub: ((v >> 16) % 50) as i8,
            dano: 500, empuje: (v >> 24) as u8 % 40, flags: if v & 0x100000 != 0 { 0x800 } else { 0 }, sacudida: 3, sacudida_t: 4,
            guardia_a: ((v >> 3) % 5) as i8, guardia_b: ((v >> 6) % 5) as i8, guardia_c: ((v >> 9) % 5) as i8,
            guardia_sel: ((v >> 12) & 1) as i8, dano_guardia: 50, empuje_guardia: 10,
            ..Default::default() };
    }
    let mut blast_ant = false;
    for t in 0..200000u32 {
        if r() % 6 == 0 {
            let v = r();
            e = Entrada {
                sx: ((v % 3) as f32 - 1.0), sy: (((v >> 2) % 3) as f32 - 1.0),
                dash: v >> 4 & 7 == 0, guardia: v >> 7 & 15 == 0, carga: v >> 11 & 7 == 0,
                subir: v >> 14 & 7 == 0, bajar: v >> 17 & 7 == 0, rush: v >> 20 & 3 == 0,
                blast: v >> 22 & 3 == 0, blast_p: false, fijar_p: v >> 24 & 63 == 0, transformar_p: false, fusion_p: false, relevo_p: false, miembro: 0, camara_p: false,
            };
            e.blast_p = e.blast && !blast_ant;
        } else {
            e.fijar_p = false;
        }
        if t % 3000 == 0 { s.b.ki = 100000.0; }
        if t % 1700 == 0 { s.r.guardia = r() % 2 == 0; } // a ratos el rival en guardia (guardia, rotura, repelido)
        s.frame(e);
        blast_ant = e.blast;
        e.blast_p = false;
        acciones.insert(s.b.accion.nombre());
        rival_acc.insert(s.r.accion.nombre());
        let ok = s.b.pos.iter().all(|v| v.is_finite()) && s.b.ki >= 0.0 && s.b.ki <= 100000.0 && s.b.f.is_finite()
            && s.r.pos.iter().all(|v| v.is_finite() && v.abs() < 1000.0) && s.r.f.is_finite() && s.r.pos[1] >= 0.0
            && s.r.inclinacion.is_finite();
        if !ok {
            println!("cuadro {}: estado roto pos {:?} ki {} f {} rival {:?} {} f {}", t, s.b.pos, s.b.ki, s.b.f, s.r.pos,
                s.r.accion.nombre(), s.r.f);
            return;
        }
    }
    println!("200000 cuadros al azar sin problemas; acciones visitadas ({}):", acciones.len());
    for a in acciones { println!("  {}", a); }
    println!("acciones del rival visitadas ({}):", rival_acc.len());
    for a in rival_acc { println!("  {}", a); }
}

/// Modo agresivo (cpu.rs): el oponente con IA contra el jugador quieto, en guardia y atacando con □, y 200000 cuadros
/// con la entrada del jugador al azar (estados finitos, vidas en su rango, el control vuelve a la IA).
fn agresivo() {
    for (guion, nombre) in [(0, "jugador quieto"), (1, "jugador en guardia"), (2, "jugador con toques de □"),
        (3, "jugador en la postura 0x67 (○ + △)")]
    {
        println!("== agresivo: {}", nombre);
        let mut s = Sim::new(false);
        let mut c = Box::new(cpu::Cpu::nuevo());
        c.empezar(&mut s.r, &s.b, CHARA.load(std::sync::atomic::Ordering::Relaxed), &s.p, &s.p);
        s.c = Some(c);
        for t in 0..1500u32 {
            let mut e = e();
            match guion {
                1 => e.guardia = true,
                2 => e.rush = t % 40 < 5,
                3 => {
                    e.guardia = true;
                    e.blast = t % 90 < 3;
                    e.blast_p = t % 90 == 0;
                }
                _ => {}
            }
            s.frame(e);
            if std::env::var("TRAZA").is_ok() && t % 30 == 0 {
                let c = s.c.as_ref().unwrap();
                println!("     traza t={} cpu {:?} {} yaw {:.2} jug {:?} {}", t, c.b.pos, c.b.accion.nombre(), c.b.yaw,
                    s.b.pos, s.b.accion.nombre());
            }
        }
        let c = s.c.as_ref().unwrap();
        println!("   fin: vida jugador {} ({}), vida rival {} ({}), CPU {}", c.jug.salud, c.jug.accion.nombre(),
            s.r.salud, s.r.accion.nombre(), c.b.accion.nombre());
    }
    println!("== agresivo: 200000 cuadros al azar");
    let mut s = Sim::new(false);
    s.log = false;
    let mut c = Box::new(cpu::Cpu::nuevo());
    c.empezar(&mut s.r, &s.b, CHARA.load(std::sync::atomic::Ordering::Relaxed), &s.p, &s.p);
    s.c = Some(c);
    let mut x: u32 = 777;
    let mut r = || { x ^= x << 13; x ^= x >> 17; x ^= x << 5; x };
    let mut e = Entrada::default();
    let (mut golpes_cpu, mut reac_jug, mut retomas) = (0u32, 0u32, 0u32);
    let (mut reac_ant, mut ctl_ant) = (false, true);
    let mut acciones = std::collections::BTreeSet::new();
    let mut jug_acc = std::collections::BTreeSet::new();
    for t in 0..200000u32 {
        if r() % 8 == 0 {
            let v = r();
            e = Entrada { sx: (v % 3) as f32 - 1.0, sy: ((v >> 2) % 3) as f32 - 1.0, dash: v >> 4 & 7 == 0,
                guardia: v >> 7 & 7 == 0, rush: v >> 10 & 3 == 0, ..Entrada::default() };
        }
        if t % 3000 == 0 { s.b.ki = 100000.0; }
        let hp = s.c.as_ref().unwrap().jug.salud;
        s.frame(e);
        let c = s.c.as_ref().unwrap();
        if c.jug.salud < hp { golpes_cpu += 1; }
        if c.reaccionando && !reac_ant { reac_jug += 1; }
        if c.controla && !ctl_ant { retomas += 1; }
        reac_ant = c.reaccionando;
        ctl_ant = c.controla;
        acciones.insert(c.b.accion.nombre());
        jug_acc.insert(c.jug.accion.nombre());
        let ok = s.b.pos.iter().all(|v| v.is_finite()) && c.b.pos.iter().all(|v| v.is_finite() && v.abs() < 1000.0)
            && s.r.pos.iter().all(|v| v.is_finite()) && c.b.f.is_finite() && s.b.f.is_finite()
            && (c.jug.salud <= rival::SALUD_MAX) && (s.r.salud <= rival::SALUD_MAX)
            && (!c.controla || (s.r.pos == c.b.pos));
        if !ok {
            println!("cuadro {}: estado roto jug {:?} cpu {:?} riv {:?}", t, s.b.pos, c.b.pos, s.r.pos);
            return;
        }
    }
    let c = s.c.as_ref().unwrap();
    println!("   sin problemas: {} golpes de la CPU al jugador, {} reacciones del jugador, {} veces que la IA retoma \
        el control, {} golpes cruzados; vida jugador {}, rival {}", golpes_cpu, reac_jug, retomas, s.cruces,
        c.jug.salud, s.r.salud);
    println!("   acciones de la CPU ({}): {:?}", acciones.len(), acciones);
    println!("   reacciones del jugador ({}): {:?}", jug_acc.len(), jug_acc);
    let mut por_ranura = [0u32; 5];
    for u in &s.usos_cpu {
        por_ranura[(u.ranura as usize).min(4)] += 1;
    }
    println!("   habilidades / técnicas de la CPU (ranuras 0..4): {:?} en {} cuadros", por_ranura, s.t);
    for u in s.usos_cpu.iter().take(12) {
        println!("     {:?}", u);
    }
}

/// Los dos luchadores con la entrada al azar en cada escenario con `assets/e<NN>_col.bin`: ¿alguno se sale del mapa?
/// Cuenta los pasos en que el centro del cuerpo cruza una cara sólida por su frente y las veces que acaba debajo del
/// suelo (hay suelo encima y ninguno debajo) o fuera del cilindro del escenario, con la acción que lo hizo.
/// `CUADROS` (40000) por escenario y `ESC` (todos): variables de entorno.
fn salirse() {
    let cuadros: u32 = std::env::var("CUADROS").ok().and_then(|v| v.parse().ok()).unwrap_or(40000);
    let solo: Option<u32> = std::env::var("ESC").ok().and_then(|v| v.parse().ok());
    let mut suma = std::collections::BTreeMap::<String, (u32, String)>::new();
    for esc in 0..35u32 {
        if solo.is_some_and(|s| s != esc) {
            continue;
        }
        let Ok(d) = std::fs::read(format!("assets/e{:02}_col.bin", esc)) else { continue };
        if !colision::cargar_de(&d) {
            println!("e{:02}: archivo no válido", esc);
            continue;
        }
        let (radio, techo) = colision::limites().unwrap();
        let mut s = Sim::new(false);
        s.log = false;
        for p in [&mut s.b.pos, &mut s.b.opp] {
            p[1] = colision::suelo(p[0], p[2], 70.0).map(|q| q.0).unwrap_or(0.0);
        }
        s.r.pos = s.b.opp;
        let mut c = Box::new(cpu::Cpu::nuevo());
        c.empezar(&mut s.r, &s.b, CHARA.load(std::sync::atomic::Ordering::Relaxed), &s.p, &s.p);
        s.c = Some(c);
        let mut x: u32 = 777 + esc;
        let mut r = || { x ^= x << 13; x ^= x >> 17; x ^= x << 5; x };
        let mut e = Entrada::default();
        let mut ant = [s.b.pos, s.r.pos];
        let mut fuera_ant = [false; 2];
        let (mut n_cruza, mut n_bajo, mut n_fuera, mut dentro) = (0u32, 0u32, 0u32, 0u32);
        let (mut maximo, mut alto_max) = ((0.0f32, String::new(), 0u32), (0.0f32, String::new(), 0u32));
        for t in 0..cuadros {
            if r() % 8 == 0 {
                let v = r();
                let blast = v >> 22 & 3 == 0;
                e = Entrada { sx: (v % 3) as f32 - 1.0, sy: ((v >> 2) % 3) as f32 - 1.0, dash: v >> 4 & 3 == 0,
                    guardia: v >> 7 & 7 == 0, carga: v >> 11 & 7 == 0, subir: v >> 14 & 3 == 0, bajar: v >> 17 & 3 == 0,
                    rush: v >> 20 & 3 == 0, blast, blast_p: blast && !e.blast, fijar_p: v >> 24 & 63 == 0,
                    transformar_p: false, fusion_p: false, relevo_p: false, miembro: 0, camara_p: false};
            } else {
                e.fijar_p = false;
                e.blast_p = false;
            }
            if t % 1000 == 0 { s.b.ki = 100000.0; }
            if t % 5000 == 0 {
                s.r.salud = rival::SALUD_MAX;
                if let Some(c) = s.c.as_mut() { c.jug.salud = rival::SALUD_MAX; }
            }
            s.frame(e);
            let reacciona = s.c.as_ref().is_some_and(|c| c.reaccionando);
            for k in 0..2 {
                let (p, nombre) = if k == 0 {
                    let c = s.c.as_ref().unwrap();
                    (s.b.pos, if reacciona { c.jug.accion.nombre() } else { s.b.accion.nombre() })
                } else {
                    let c = s.c.as_ref().unwrap();
                    (s.r.pos, if c.controla { c.b.accion.nombre() } else { s.r.accion.nombre() })
                };
                let alto = |p: [f32; 3]| [p[0], p[1] + 1.2, p[2]];
                let (a, b) = (alto(ant[k]), alto(p));
                let l = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
                let cruza = colision::barrer_esfera(a, b, 0.001, false).is_some();
                let abajo = colision::suelo(p[0], p[2], p[1] + 1.2).is_none();
                let arriba = colision::suelo(p[0], p[2], 1.0e4).is_some();
                let bajo = abajo && arriba;
                let rr = (p[0] * p[0] + p[2] * p[2]).sqrt();
                let hueco = abajo && !arriba;
                let fuera = rr > radio - 9.9 || p[1] > techo + 1.0 || hueco;
                if rr > maximo.0 { maximo = (rr, nombre.to_string(), t); }
                if p[1] > alto_max.0 { alto_max = (p[1], nombre.to_string(), t); }
                let mal = bajo || fuera;
                let mut nota = |que: &str| {
                    let q = suma.entry(format!("{} | {}", que, nombre)).or_insert((0, String::new()));
                    q.0 += 1;
                    if q.1.is_empty() {
                        q.1 = format!("e{:02} t={} {} {:.2?} -> {:.2?} (paso {:.2} m, radio {:.0})", esc, t,
                            if k == 0 { "jugador" } else { "rival" }, ant[k], p, l, rr);
                    }
                };
                if cruza { n_cruza += 1; nota(if l < 5.0 { "cruza una cara" } else { "aparece detras de una cara" }); }
                if mal {
                    dentro += 1;
                    if !fuera_ant[k] {
                        if bajo {
                            n_bajo += 1;
                            nota("bajo el suelo");
                        } else {
                            n_fuera += 1;
                            nota(if hueco { "hueco del suelo" } else { "fuera" });
                        }
                    }
                }
                fuera_ant[k] = mal;
                ant[k] = p;
            }
        }
        println!("e{:02}: radio {:.0} techo {:.0} | cruza {} bajo el suelo {} fuera {} (pasos fuera {})", esc, radio,
            techo, n_cruza, n_bajo, n_fuera, dentro);
        println!("     radio máximo {:?}, altura máxima {:?}", maximo, alto_max);
    }
    for (k, (n, ej)) in suma { println!("{:5}  {:<60} {}", n, k, ej); }
}

/// Cada reacción del rival con registros de ataque inventados: un toque de □ cerca y la cadena de acciones del rival
/// hasta volver a neutral (longitudes de animación inventadas: 20 fotogramas salvo las de `largo`).
fn reacciones() {
    for &(rc, sub) in &[(3, 0), (10, 0), (11, 0), (12, 0), (13, 0), (14, 0), (15, 0), (16, 0), (17, 0), (18, 0), (19, 0),
        (38, 0), (40, 0), (20, 17), (2, 0), (1, 0)] {
        let mut s = Sim::new(true);
        s.log = false;
        s.b.pos = [0.0, 0.0, -2.2]; // al alcance sin el lanzamiento (los registros inventados no lo llevan)
        s.p.con_atk = true;
        for i in 0..batalla::ATK_N {
            s.p.atk[i] = batalla::AtkRec { react: rc, react_sub: sub, dano: 400, empuje: 10, ..Default::default() };
        }
        println!("== reacción {}{}", rc, if sub != 0 { format!(" (sigue {})", sub) } else { String::new() });
        let mut antes = (s.r.accion, s.r.anim);
        let mut alto = 0.0f32;
        let mut tocado = false;
        for t in 0..900u32 {
            s.frame(if t < 4 { Entrada { rush: true, ..e() } } else { e() });
            alto = alto.max(s.r.pos[1]);
            let ahora = (s.r.accion, s.r.anim);
            if ahora != antes {
                tocado = true;
                println!("  t={:4} rival {:<16} anim {:#05x} pos ({:6.2},{:5.2},{:6.2}) vida {}", t, s.r.accion.nombre(), s.r.anim,
                    s.r.pos[0], s.r.pos[1], s.r.pos[2], s.r.salud);
                antes = ahora;
            }
            if tocado && s.r.accion == rival::RAccion::Neutral && t > 40 { break; }
        }
        println!("  altura máxima {:.2}", alto);
    }
    // K.O.: el golpe que deja la vida a 0 (reacción leve -> 0xF por la regla de "sin vida"), tumbado sin levantarse y,
    // en el test, vuelta con la vida llena a los 5 s
    {
        let mut s = Sim::new(true);
        s.log = false;
        s.b.pos = [0.0, 0.0, -2.2];
        s.r.salud = 300;
        s.p.con_atk = true;
        for i in 0..batalla::ATK_N {
            s.p.atk[i] = batalla::AtkRec { react: 3, dano: 400, empuje: 10, ..Default::default() };
        }
        println!("== K.O. (vida 300, golpe de 400)");
        let mut antes = (s.r.accion, s.r.anim);
        for t in 0..900u32 {
            s.frame(if t < 4 { Entrada { rush: true, ..e() } } else { e() });
            let ahora = (s.r.accion, s.r.anim);
            if ahora != antes {
                println!("  t={:4} rival {:<16} anim {:#05x} vida {} ko {}", t, s.r.accion.nombre(), s.r.anim, s.r.salud, s.r.ko());
                antes = ahora;
            }
        }
    }
    // rival en guardia (muñeco de entrenamiento): sin registros y con resultados 0 / 1 / 3 y rotura (+0x2B = 1)
    for &(con, res, sel) in &[(false, 0i8, 0i8), (true, 0, 0), (true, 1, 0), (true, 3, 0), (true, 0, 1), (true, 2, 0)] {
        let mut s = Sim::new(true);
        s.log = false;
        s.b.pos = [0.0, 0.0, -2.2];
        s.r.guardia = true;
        s.p.con_atk = con;
        for i in 0..batalla::ATK_N {
            s.p.atk[i] = batalla::AtkRec { react: 3, dano: 400, dano_guardia: 40, empuje: 10, empuje_guardia: 20,
                guardia_a: res, guardia_b: res, guardia_c: res, guardia_sel: sel, ..Default::default() };
        }
        println!("== guardia: {} resultado {} rotura {}", if con { "con registros," } else { "sin registros" }, res, sel);
        s.n(10, e());
        let mut antes = (s.r.accion, s.r.anim);
        println!("  t=   0 rival {:<16} anim {:#05x}", s.r.accion.nombre(), s.r.anim);
        for t in 0..200u32 {
            s.frame(if t < 4 { Entrada { rush: true, ..e() } } else { e() });
            let ahora = (s.r.accion, s.r.anim);
            if ahora != antes {
                println!("  t={:4} rival {:<16} anim {:#05x} pos z {:6.2} vida {} {} | jugador {}", t, s.r.accion.nombre(),
                    s.r.anim, s.r.pos[2], s.r.salud, if s.r.bloqueado { "(parado)" } else { "" }, s.b.accion.nombre());
                antes = ahora;
            }
        }
    }
    // rayo de técnica: reacción de la tabla (+0x141) y guardia (+0x150 / +0x190)
    // (3, alt 15) es lo que llevan los rayos de Goku en sus datos: tambaleo por golpe, empujado con el golpe fuerte
    for &(rc, alt, guardia, gk) in &[(3i8, 15i8, false, 0i8), (19, 0, false, 0), (10, 0, false, 0), (0, 0, false, 0),
        (2, 0, false, 0), (3, 15, true, 0), (3, 15, true, 1)] {
        let mut s = Sim::new(false);
        s.log = false;
        s.r.guardia = guardia;
        s.b.fijado = true;
        s.b.ki = 100000.0;
        s.p.tec[1] = batalla::Tec { id: 2, tipo: 0, ki: 20000.0, dano: 2000, vel: 300.0, giro: 30.0, tiempo: 1.0, enfr: 1.0,
            pasos: 1, react: rc, react_alt: alt, empuje: 80.0, guardia: gk, dano_guardia: 300, ..Default::default() };
        println!("== rayo: reacción {} (fuerte {}) {}", rc, alt, if guardia { format!("contra la guardia (+0x150 = {})", gk) } else { String::new() });
        s.n(20, e());
        let mut antes = (s.r.accion, s.r.anim);
        for t in 0..600u32 {
            s.frame(if t < 2 { Entrada { carga: true, blast: true, blast_p: t == 0, sy: -1.0, ..e() } } else { e() });
            let ahora = (s.r.accion, s.r.anim);
            if ahora != antes {
                println!("  t={:4} rival {:<16} anim {:#05x} vida {} {}", t, s.r.accion.nombre(), s.r.anim, s.r.salud,
                    if s.r.bloqueado { "(parado)" } else { "" });
                antes = ahora;
            }
        }
    }
    // rayo que agarra (reacción 0x22 en las cuatro, BtlSuper_IsThrow): al alcanzar al rival la técnica pasa a la
    // secuencia (BtlAct_SuperBeamHandler fase 2 -> cls + 0x12B); contra la guardia de frente solo si no se puede parar
    for &(tipo, guardia, fl) in &[(0i8, false, 0u32), (7, false, 0), (0, true, 0), (0, true, 1)] {
        let mut s = Sim::new(false);
        s.log = false;
        s.r.guardia = guardia;
        s.b.fijado = true;
        s.b.ki = 100000.0;
        s.p.tec[1] = batalla::Tec { id: 2, tipo, ki: 20000.0, dano: 2000, vel: 300.0, giro: 30.0, tiempo: 1.0, enfr: 1.0,
            pasos: 1, react: 0x22, react_alt: 0x22, react_s800: 0x22, react_alt_s800: 0x22, flags: fl, aterrizaje: 2,
            empuje: 80.0, guardia: 1, dano_guardia: 300, ..Default::default() };
        println!("== rayo que agarra (tipo {}) {}", tipo, if guardia { format!("contra la guardia (flags bit 1 = {})", fl) } else { String::new() });
        s.n(20, e());
        let mut antes = (s.r.accion, s.r.anim, s.b.en_secuencia());
        for t in 0..900u32 {
            s.frame(if t < 2 { Entrada { carga: true, blast: true, blast_p: t == 0, sy: -1.0, ..e() } } else { e() });
            let ahora = (s.r.accion, s.r.anim, s.b.en_secuencia());
            if ahora != antes {
                println!("  t={:4} rival {:<16} anim {:#05x} vida {} {} | jugador {} anim {:#05x} secuencia {}", t, s.r.accion.nombre(),
                    s.r.anim, s.r.salud, if s.r.bloqueado { "(parado)" } else { "" }, s.b.accion.nombre(), s.b.anim, s.b.en_secuencia());
                antes = ahora;
            }
        }
    }
    // ki blast cargado (0xAF): BLAST mantenido 6 actualizaciones; la carga es el progreso de 0x7C al soltar (< 0.3 tipo 1,
    // < 0.9 tipo 2, si no 3: reacciones 4 / 7 / 15 con los valores por defecto, los de Goku (Mid)); sin soltar, 0x7C acaba
    // y sale el tipo 3. Luego: un segundo cargado con el primero vivo no sale (+0x82 = 1)
    for &(soltar, guardia) in &[(16u32, false), (40, false), (400, false), (40, true)] {
        let mut s = Sim::new(false);
        s.log = false;
        s.r.guardia = guardia;
        s.b.fijado = true;
        s.b.ki = 50000.0;
        println!("== ki blast cargado: BLAST suelto en el cuadro {} {}", soltar, if guardia { "contra la guardia" } else { "" });
        s.n(20, e());
        let ki0 = s.b.ki;
        let mut antes = (s.b.accion, s.b.anim, s.r.accion);
        for t in 0..400u32 {
            s.frame(if t < soltar { Entrada { blast: true, blast_p: t == 0, ..e() } } else { e() });
            let ahora = (s.b.accion, s.b.anim, s.r.accion);
            if ahora != antes {
                println!("  t={:4} jugador {:<24} anim {:#05x} ki gastado {:5.0} | rival {:<14} anim {:#05x} vida {} {}", t, s.b.accion.nombre(),
                    s.b.anim, ki0 - s.b.ki, s.r.accion.nombre(), s.r.anim, s.r.salud, if s.r.bloqueado { "(parado)" } else { "" });
                antes = ahora;
            }
        }
    }
    {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.ki = 50000.0;
        // disparo lento, sin objetivo fijado y desde arriba: el primero no alcanza al rival y sigue vivo cuando se pide el
        // segundo
        s.b.fijado = false;
        s.b.pos = [0.0, 8.0, -6.0];
        s.b.vuelo = true;
        for k in 0..3 {
            s.p.kb_tipos[k + 1].vel = 5.0;
        }
        println!("== dos ki blasts cargados seguidos (límite de vivos +0x82 = {})", s.p.kb_limite_b);
        s.n(20, e());
        let mut antes = (s.b.accion, s.b.anim);
        for t in 0..200u32 {
            let pulsa = t < 14 || (t >= 70 && t < 84);
            s.frame(if pulsa { Entrada { blast: true, blast_p: t == 0 || t == 70, ..e() } } else { e() });
            let ahora = (s.b.accion, s.b.anim);
            if ahora != antes {
                println!("  t={:4} jugador {:<24} anim {:#05x}", t, s.b.accion.nombre(), s.b.anim);
                antes = ahora;
            }
        }
    }
    // ki blasts del dash (0xB0 / 0xB1) y del salto (0xB2 / 0xB3), flags2 bit 0x10: toque y mantenido durante el dash
    // (X mantenido) y durante el salto (cruceta arriba pulsada); con y sin objetivo fijado
    for &(salto, mantener, fijado, lado) in &[(false, false, true, 0.0f32), (false, true, true, 0.0), (false, false, false, 0.0),
        (false, false, false, 1.0), (false, true, false, -1.0), (true, false, true, 0.0), (true, true, true, 0.0), (true, false, false, 0.0)] {
        let mut s = Sim::new(false);
        s.log = false;
        s.p.flags2 |= 0x10;
        s.b.fijado = fijado;
        s.b.ki = 50000.0;
        s.b.pos = [0.0, 0.0, if salto { -8.0 } else { -14.0 }];
        println!("== ki blast {} {} {} {}", if salto { "en el salto" } else { "en el dash" }, if mantener { "cargado" } else { "" },
            if fijado { "(objetivo fijado)" } else { "(sin objetivo)" },
            if lado > 0.0 { "hacia la derecha" } else if lado < 0.0 { "hacia la izquierda" } else { "" });
        s.n(20, e());
        let ki0 = s.b.ki;
        let mut antes = (s.b.accion, s.b.anim, s.r.accion);
        let t_blast = if salto { 14 } else if fijado { 4 } else { 20 };
        let largo = if mantener { 40 } else { 4 };
        for t in 0..300u32 {
            let mut en = e();
            if salto {
                en.subir = t < 3;
            } else {
                en.dash = t < 120;
                if t < 120 {
                    if lado != 0.0 { en.sx = lado } else { en.sy = -1.0 }
                }
            }
            if t >= t_blast && t < t_blast + largo {
                en.blast = true;
                en.blast_p = t == t_blast;
            }
            s.frame(en);
            let ahora = (s.b.accion, s.b.anim, s.r.accion);
            if ahora != antes {
                println!("  t={:4} jugador {:<34} anim {:#05x} y {:5.2} ki gastado {:5.0} | rival {:<14} vida {}", t, s.b.accion.nombre(),
                    s.b.anim, s.b.pos[1], ki0 - s.b.ki, s.r.accion.nombre(), s.r.salud);
                antes = ahora;
            }
        }
    }
    // lo que gana el atacante por golpe (BtlHit_ApplyHit): ki +0x0A y medidor +0xD80 (+0x10), que baja 400 por
    // actualización; con el rival en guardia no gana nada
    for &guardia in &[false, true] {
        let mut s = Sim::new(false);
        s.log = false;
        s.r.guardia = guardia;
        s.p.con_atk = true;
        for r in s.p.atk.iter_mut() {
            *r = batalla::AtkRec { react: 3, dano: 300, ki_gana: 1500, medidor: 20000, ..Default::default() };
        }
        s.b.ki = 10000.0;
        s.b.pos = [0.0, 0.0, -2.2];
        println!("== ki y medidor por golpe {}", if guardia { "(rival en guardia)" } else { "" });
        s.n(20, e());
        for t in 0..160u32 {
            let ev = s.b.evento;
            s.frame(Entrada { rush: t % 16 < 2, ..e() });
            if matches!(s.b.evento, Some(batalla::Evento::Golpe(_))) || (ev.is_none() && t % 40 == 39) {
                println!("  t={:4} {:<16} ki {:6.0} medidor {:6} rival {}", t, s.b.accion.nombre(), s.b.ki, s.b.medidor, s.r.accion.nombre());
            }
        }
    }
    // ki del rival: el resultado de guardia 5 (registro +0x29 = 1) le cuesta +0x08 de ki (20000 en los datos) y suma 50000
    // al medidor del atacante; sin ki (flag 0xBE), tras el tambaleo pasa a 0xEA (sin ki, 0xD4) en vez de a la guardia
    {
        let mut s = Sim::new(false);
        s.log = false;
        s.r.guardia = true;
        s.p.con_atk = true;
        for r in s.p.atk.iter_mut() {
            *r = batalla::AtkRec { react: 3, dano: 300, dano_guardia: 100, guardia_a: 1, guardia_ki: 20000, ..Default::default() };
        }
        s.b.pos = [0.0, 0.0, -2.2];
        println!("== ki del rival contra la guardia (resultado 5)");
        s.n(20, e());
        let mut antes = (s.r.accion, s.r.ki as i32, s.r.sin_ki);
        for t in 0..400u32 {
            s.frame(Entrada { rush: t % 40 < 2, ..e() });
            let ahora = (s.r.accion, s.r.ki as i32, s.r.sin_ki);
            if ahora != antes {
                println!("  t={:4} rival {:<14} anim {:#05x} ki {:6.0} sin ki {} vida {} | medidor del jugador {}", t, s.r.accion.nombre(),
                    s.r.anim, s.r.ki, s.r.sin_ki, s.r.salud, s.b.medidor);
                antes = ahora;
            }
        }
    }
    // BtlMember_Damage: escala del combo (desde el 6.º golpe seguido, −3 % por golpe, mínimo 50 %), redondeo a múltiplo de
    // 10 y la guardia, que no cuenta en el combo y no puede matar (flags 0xC)
    {
        let mut s = Sim::new(false);
        s.log = false;
        s.p.con_atk = true;
        for r in s.p.atk.iter_mut() {
            *r = batalla::AtkRec { react: 3, dano: 1003, dano_guardia: 300, guardia_a: 0, ..Default::default() };
        }
        s.b.pos = [0.0, 0.0, -2.2];
        // golpes seguidos sin que el rival vuelva a neutral (en el juego la cuenta se borra al soltar el flag 0x95 del
        // estado de daño, aquí al volver a neutral): recibir() directo, sin dejarle recuperarse
        println!("== escala del combo (registro de 1003 de daño, 12 golpes seguidos)");
        let g = batalla::Golpe { nombre: "combo", id: 1, fuerte: false, rumbo: 0.0, yaw: 0.0, partes: 1, violento: false, carga: None, evasiones: 0,
            n_golpe: 0 };
        for _ in 0..12 {
            let antes = s.r.combo;
            let d = s.r.recibir(&g, &s.p);
            println!("  golpe {:2} (llevaba {:2}) daño {:5} vida {}", s.r.combo, antes, d, s.r.salud);
        }
        let mut s = Sim::new(false);
        s.log = false;
        s.r.guardia = true;
        s.p.con_atk = true;
        for r in s.p.atk.iter_mut() {
            *r = batalla::AtkRec { react: 3, dano: 1000, dano_guardia: 300, guardia_a: 0, ..Default::default() };
        }
        s.r.salud = 150;
        s.b.pos = [0.0, 0.0, -2.2];
        println!("== la guardia no mata (vida 150, daño a la guardia 300)");
        s.n(20, e());
        let mut antes = (s.r.accion, s.r.salud);
        for t in 0..120u32 {
            s.frame(Entrada { rush: t % 30 < 2, ..e() });
            if (s.r.accion, s.r.salud) != antes {
                println!("  t={:4} rival {:<12} vida {} combo {}", t, s.r.accion.nombre(), s.r.salud, s.r.combo);
                antes = (s.r.accion, s.r.salud);
            }
        }
    }
    // dash circular 0x33: desde el dash dirigido (L + X sin dirección, objetivo fijado, lejos), otra vez L + X sin dirección
    // con ki >= 10000: rodea al rival hasta su espalda (BtlMove_CircleOpponent) y frena (0x1A); con flags2 bit 0x10000 y
    // □ cerca, el golpe 0x6B..0x6E
    for &(flags2, golpe) in &[(0u32, false), (0x10000, true)] {
        let mut s = Sim::new(false);
        s.log = false;
        s.p.flags2 = flags2;
        s.b.fijado = true;
        s.b.ki = 100000.0;
        s.b.pos = [0.0, 0.0, -14.0];
        println!("== dash circular {}", if golpe { "con golpe (flags2 0x10000, □ al llegar)" } else { "" });
        s.n(20, e());
        let mut antes = (s.b.accion, s.b.anim);
        let mut golpeado = false;
        for t in 0..300u32 {
            let mut en = e();
            if t < 2 || (t >= 24 && t < 26) {
                en.carga = true;
                en.dash = true;
            }
            if golpe && !golpeado && s.b.accion == batalla::Accion::DashCircular && s.b.anim == 0x1A {
                en.rush = true;
                golpeado = true;
            }
            s.frame(en);
            let ahora = (s.b.accion, s.b.anim);
            if ahora != antes || (s.b.accion == batalla::Accion::DashCircular && t % 10 == 0) {
                // ángulo del jugador visto desde el rival respecto a la línea del principio (180° = al otro lado: la espalda
                // que busca el dash, rumbo de base = rot.y + pi al empezar)
                let a = (s.b.pos[0] - s.r.pos[0]).atan2(s.b.pos[2] - s.r.pos[2]) - (0.0f32 - s.r.pos[0]).atan2(-14.0 - s.r.pos[2]);
                let a = (a + std::f32::consts::PI).rem_euclid(2.0 * std::f32::consts::PI) - std::f32::consts::PI;
                let d = ((s.b.pos[0] - s.r.pos[0]).powi(2) + (s.b.pos[2] - s.r.pos[2]).powi(2)).sqrt();
                println!("  t={:4} {:<38} anim {:#05x} dist {:5.2} ángulo desde la línea inicial {:6.1}° ki {:6.0} rival {}", t,
                    s.b.accion.nombre(), s.b.anim, d, a.to_degrees(), s.b.ki, s.r.accion.nombre());
                antes = ahora;
            }
        }
    }
    // habilidad 0x18 (BtlSkill_Apply): ki lleno y flag 0x98, que lo gasta en `tiempo` segundos (kiMax / (s × 30) por
    // actualización) sin regeneración; atributo 0x200: ki lleno, Max Power 30000 y modo potenciado
    for &(id, flags) in &[(0x18i16, 0u32), (0x30, 0x200)] {
        let mut s = Sim::new(false);
        s.log = false;
        s.p.con_hab = true;
        s.p.hab[0] = batalla::Hab { id, flags, tiempo: 2.0, ..Default::default() };
        s.b.ki = 20000.0;
        println!("== habilidad id {:#x} flags {:#x}", id, flags);
        s.n(20, e());
        for t in 0..240u32 {
            s.frame(if t < 2 { Entrada { carga: true, guardia: true, ..e() } } else { e() });
            if t % 30 == 0 || t == 239 {
                println!("  t={:4} {:<18} ki {:6.0} max power {:5} potenciado {}", t, s.b.accion.nombre(), s.b.ki, s.b.max_power,
                    s.b.potenciado);
            }
        }
    }
    // Max Power y técnica: el gasto de la técnica (BtlMember_SpendKi pagado) deja la barra a 0 y el modo acaba cuando la
    // técnica deja de levantar 0xBB (BtlAct_UpdateGauges corre SubMaxPower / IsMaxPowerEmpty aunque ya esté a 0)
    {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.fijado = true;
        s.b.ki = 100000.0;
        s.b.max_power = 30000;
        s.b.potenciado = true;
        s.p.tec[0] = batalla::Tec { id: 2, tipo: 0, ki: 20000.0, dano: 1000, vel: 300.0, giro: 30.0, tiempo: 1.0, enfr: 1.0,
            pasos: 1, react: 3, golpes: 1, ..Default::default() };
        println!("== técnica en Max Power");
        s.n(20, e());
        let mut antes = (s.b.accion, s.b.potenciado);
        for t in 0..400u32 {
            s.frame(if t < 2 { Entrada { carga: true, blast: true, blast_p: t == 0, ..e() } } else { e() });
            if (s.b.accion, s.b.potenciado) != antes {
                println!("  t={:4} {:<18} max power {:5} potenciado {}", t, s.b.accion.nombre(), s.b.max_power, s.b.potenciado);
                antes = (s.b.accion, s.b.potenciado);
            }
        }
    }
    // postura 0x67 (○ mantenido + △, condición 95; BtlAct_Action67to69): anim 0xF7, gasta +0x4C / 30 de ki por
    // actualización; al acabar la animación, sin ○ -> 0xB, sin ki -> 0x38; desde la guardia también (máscara 0x400)
    for &(desde_guardia, soltar) in &[(false, 200u32), (true, 200), (false, 10000)] {
        let mut s = Sim::new(false);
        s.log = false;
        s.p.ki_67 = 9000;
        s.b.ki = 30000.0;
        s.n(20, e());
        println!("== postura 0x67{}{}", if desde_guardia { " desde la guardia" } else { "" },
            if soltar > 1000 { ", ○ mantenido hasta quedarse sin ki" } else { ", ○ soltado en el cuadro 200" });
        let mut antes = s.b.accion;
        for t in 0..1400u32 {
            let pulsa = if desde_guardia { t == 30 } else { t == 0 };
            s.frame(Entrada { guardia: t < soltar, blast: pulsa, blast_p: pulsa, ..e() });
            if s.b.accion != antes {
                println!("  t={:4} {:<16} ki {:6.0}", t, s.b.accion.nombre(), s.b.ki);
                antes = s.b.accion;
            }
        }
    }
    // ataques de la tabla del roster (`assets/comun_ataques.bin`; sin el archivo no se prueban): tras el 5.º golpe, □
    // -> 0x7B (BtlAct_RushHandler, anim 0x3B), su siguiente 0x7D con la 0x2B delante; sin □ en el 5.º golpe, el registro 5
    // (flag 0x200) deja el flag 0x86 y el siguiente □ desde la cola de reposo sigue en el 6.º golpe
    {
        let s0 = Sim::new(true);
        if !s0.p.ataques.ok {
            println!("== ataques de tabla: sin assets/comun_ataques.bin, no se prueban");
        } else {
            // 1: □ en toques cortos: cinco golpes, 0x7B en el 5.º, su siguiente (0x2B + 0x7D)
            // 2: golpe cargado (registros 0x13.. con el flag 0x200 -> flag 0x86) y □ en el reposo: sigue en el 6.º golpe
            for caso in 0..2u32 {
                let mut s = Sim::new(true);
                s.log = false;
                println!("== ataques de tabla: {}", if caso == 0 { "□ cada 8 cuadros (0x7B, 0x2B, 0x7D)" }
                    else { "golpe cargado débil y □ durante su golpe (registros 0x11..0x17 con el flag 0x200 -> 0x86: 6.º golpe)" });
                let mut antes = (s.b.accion, s.b.anim);
                for t in 0..360u32 {
                    let rush = if caso == 0 { t % 8 < 3 && t < 240 } else { t < 16 || (t >= 24 && t % 8 < 3 && t < 160) };
                    s.frame(Entrada { rush, ..e() });
                    if (s.b.accion, s.b.anim) != antes {
                        println!("  t={:4} {:<36} anim {:#05x} | rival {:<12} {}", t, s.b.accion.nombre(), s.b.anim,
                            s.r.accion.nombre(), s.r.salud);
                        antes = (s.b.accion, s.b.anim);
                    }
                }
            }
            // 3: remates tras k golpes (△), y luego △ / ↓ + △ / □ seguidos: los ataques de tabla de cada remate
            //    (BtlAct_RushFinishHandler: 0x5F 0x80 / 0x70, 0x60 0x7E / 0x74, 0x61 0x73 / 0x96, 0x62 0x82, 0x64 0x99 / 0x85,
            //    0x65 0x99 / 0x84; cada uno pide su estado del rival y su entrada)
            for k in 1..=4u32 {
                let mut s = Sim::new(true);
                s.log = false;
                println!("== ataques de tabla: {} golpes, △ (remate) y luego △ / ↓△ seguidos", k);
                let mut antes = (s.b.accion, s.b.anim);
                for t in 0..300u32 {
                    let fase_combo = t < 24 * k;
                    let rush = fase_combo && t % 24 < 3;
                    let remate = t >= 24 * k && t < 24 * k + 3;
                    let despues = t >= 24 * k + 20 && t % 6 < 2;
                    let abajo = despues && (t / 6) % 2 == 0;
                    s.frame(Entrada { rush, blast: remate || despues, blast_p: (remate && t == 24 * k) || (despues && t % 6 == 0),
                        sy: if abajo { 1.0 } else { 0.0 }, ..e() });
                    if (s.b.accion, s.b.anim) != antes {
                        println!("  t={:4} {:<36} anim {:#05x} | rival {:<12} ({:#x}) {}", t, s.b.accion.nombre(), s.b.anim,
                            s.r.accion.nombre(), s.r.id_juego(), s.r.salud);
                        antes = (s.b.accion, s.b.anim);
                    }
                }
            }
            // 5: patada del dash (0x58) y, tras conectar, △ (0x77) o ↓ + △ (0x87): los dos piden al rival en 0xC6
            for &abajo in &[false, true] {
                let mut s = Sim::new(false);
                s.log = false;
                s.b.pos = [0.0, 0.0, 12.0];
                println!("== ataques de tabla: patada del dash y {} tras conectar", if abajo { "↓ + △" } else { "△" });
                let mut antes = (s.b.accion, s.b.anim);
                for t in 0..140u32 {
                    let mut en = Entrada { dash: t < 21, sy: if t < 21 { -1.0 } else { 0.0 }, rush: (10..21).contains(&t), ..e() };
                    if s.b.accion == batalla::Accion::PatadaDash && s.b.anim == 0x6D && t % 4 == 0 {
                        en.blast = true;
                        en.blast_p = true;
                        if abajo {
                            en.sy = 1.0;
                        }
                    }
                    s.frame(en);
                    if (s.b.accion, s.b.anim) != antes {
                        println!("  t={:4} {:<36} anim {:#05x} | rival {:<12} ({:#x}) {}", t, s.b.accion.nombre(), s.b.anim,
                            s.r.accion.nombre(), s.r.id_juego(), s.r.salud);
                        antes = (s.b.accion, s.b.anim);
                    }
                }
            }
            // 6: remate 0x5E (↑ + △) y, con el rival lanzado (0xCE), X: dash de persecución 0x34 y △ en él: el ataque de
            //    tabla 0x9C (BtlAct_RushDashHandler)
            for &con_tabla_9c in &[false, true] {
                let mut s = Sim::new(true);
                s.log = false;
                println!("== ataques de tabla: remate 0x5E, X (dash de persecución 0x34){}", if con_tabla_9c { " y △ en él (0x9C)" } else { "" });
                let mut antes = (s.b.accion, s.b.anim);
                for t in 0..260u32 {
                    let mut en = Entrada { rush: t < 3, ..e() };
                    if (24..27).contains(&t) {
                        en.blast = true;
                        en.blast_p = t == 24;
                        en.sy = -1.0;
                    }
                    if s.b.accion == batalla::Accion::Remate && s.b.anim == 0x43 && t % 4 == 0 {
                        en.dash = true;
                    }
                    if con_tabla_9c && s.b.accion == batalla::Accion::DashPersecucion && t % 4 == 0 {
                        en.blast = true;
                        en.blast_p = true;
                    }
                    s.frame(en);
                    if (s.b.accion, s.b.anim) != antes {
                        let d = ((s.b.pos[0] - s.r.pos[0]).powi(2) + (s.b.pos[1] - s.r.pos[1]).powi(2) + (s.b.pos[2] - s.r.pos[2]).powi(2)).sqrt();
                        println!("  t={:4} {:<36} anim {:#05x} dist {:5.2} | rival {:<12} ({:#x}) {}", t, s.b.accion.nombre(), s.b.anim, d,
                            s.r.accion.nombre(), s.r.id_juego(), s.r.salud);
                        antes = (s.b.accion, s.b.anim);
                    }
                }
            }
            // 7: combo rápido 0x46 (BtlAct_RushRapidHandler): remate 0x5E, X (dash de persecución 0x34) y □ al llegar al
            //    rival (parada 0x25); modo 0: □ en cada golpe; modo 1: △ en el 2.º golpe -> ataque de tabla 0x9D; modo 2: △
            //    en el dash (0x9C) y □ en él (flag 8 de su fila) -> 0x46; modo 3: como el 1 en Max Power (flag 6) y con la
            //    habilidad 52 (flags3 bit 20) del 0xAC -> ataque de tabla 0xAC; modo 4: ✕ otra vez en el dash (condición 93)
            //    -> agarre 0xB5
            for modo in 0..5u32 {
                let mut s = Sim::new(true);
                s.log = false;
                if modo == 3 {
                    s.b.potenciado = true;
                    s.b.max_power = 30000;
                    s.p.flags3 |= 1 << 20;
                }
                println!("== combo rapido 0x46, modo {}", modo);
                let mut antes = (s.b.accion, s.b.anim);
                let mut toque_t = 0u32;
                for t in 0..360u32 {
                    let mut en = Entrada { rush: t < 3, ..e() };
                    if (24..27).contains(&t) {
                        en.blast = true;
                        en.blast_p = t == 24;
                        en.sy = -1.0;
                    }
                    if s.b.accion == batalla::Accion::Remate && s.b.anim == 0x43 && t % 4 == 0 {
                        en.dash = true;
                    }
                    // □ en toque (condición 52: soltado antes de 7 actualizaciones): 2 cuadros pulsado cada 8
                    let rush_toque = |t: u32, t0: &mut u32| { if *t0 == 0 { *t0 = t; } (t - *t0) % 8 < 2 };
                    let en_dash = s.b.accion == batalla::Accion::DashPersecucion && (modo == 2 || s.b.anim == 0x25);
                    let en_rapido = s.b.accion == batalla::Accion::RushRapido;
                    let en_tabla = s.b.accion == batalla::Accion::AtaqueTabla;
                    match modo {
                        0 => if en_dash || en_rapido { en.rush = rush_toque(t, &mut toque_t); },
                        1 | 3 => {
                            if en_dash || (en_rapido && s.b.anim == 0x3C) { en.rush = rush_toque(t, &mut toque_t); }
                            if en_rapido && s.b.anim == 0x3D && t % 4 == 0 { en.blast = true; en.blast_p = true; }
                        }
                        2 => {
                            if en_dash && t % 4 == 0 { en.blast = true; en.blast_p = true; }
                            if en_tabla || en_rapido { en.rush = rush_toque(t, &mut toque_t); }
                        }
                        _ => if s.b.accion == batalla::Accion::DashPersecucion && s.b.anim == 0x24 && t % 4 == 0 { en.dash = true; },
                    }
                    s.frame(en);
                    if (s.b.accion, s.b.anim) != antes {
                        let d = ((s.b.pos[0] - s.r.pos[0]).powi(2) + (s.b.pos[1] - s.r.pos[1]).powi(2) + (s.b.pos[2] - s.r.pos[2]).powi(2)).sqrt();
                        println!("  t={:4} {:<36} anim {:#05x} dist {:5.2} | rival {:<12} ({:#x}) {}", t, s.b.accion.nombre(), s.b.anim, d,
                            s.r.accion.nombre(), s.r.id_juego(), s.r.salud);
                        antes = (s.b.accion, s.b.anim);
                    }
                }
            }
            // 8: pasos adelante (BtlAct_StepInHandler). Modos 0..3: cinco golpes del combo y ✕ en el 5.º (flags2 & 2,
            //    condición 42) -> 0x1F; luego □ (0x8F), ↑ + □ (0x8D), ↓ + □ (0x8E) o △ (remate de BtlParam_GetUnk8A(3)).
            //    Modos 4 / 5: ✕ cerca -> 0x1E y △ (lista de Unk8A(0)) o ↑ + △ (Unk8A(1)). Con los datos de c0, Unk8A =
            //    [1, 1, 1, 1, 0]: los remates van detrás de la acción 0x40
            for modo in 0..6u32 {
                let mut s = Sim::new(true);
                s.log = false;
                println!("== pasos adelante, modo {} (Unk8A {:?})", modo, s.p.remate_8a);
                let mut antes = (s.b.accion, s.b.anim);
                let mut pulsado = false;
                let mut t_paso = 0u32;
                for t in 0..300u32 {
                    let mut en = e();
                    let paso = s.b.accion == batalla::Accion::PasoAdelante;
                    if modo < 4 {
                        // □ en toque cada 20 cuadros hasta el 5.º golpe; ✕ en él
                        if !paso && !pulsado && s.b.anim != 0x3B { en.rush = t % 20 < 2; }
                        if s.b.anim == 0x3B && s.b.accion == batalla::Accion::Rush && t % 4 == 0 && !pulsado { en.dash = true; }
                    } else if t == 2 {
                        en.dash = true;
                    }
                    if paso {
                        if t_paso == 0 { t_paso = t; }
                        if t == t_paso + 2 && !pulsado {
                            pulsado = true;
                            match modo {
                                0 => { en.rush = true; }
                                1 => { en.rush = true; en.sy = -1.0; }
                                2 => { en.rush = true; en.sy = 1.0; }
                                5 => { en.blast = true; en.blast_p = true; en.sy = -1.0; }
                                _ => { en.blast = true; en.blast_p = true; }
                            }
                        }
                    }
                    s.frame(en);
                    if (s.b.accion, s.b.anim) != antes {
                        println!("  t={:4} {:<36} anim {:#05x} | rival {:<12} {}", t, s.b.accion.nombre(), s.b.anim, s.r.accion.nombre(), s.r.salud);
                        antes = (s.b.accion, s.b.anim);
                    }
                }
            }
            // 10: previas con plazo: tres golpes y △ (remate 0x63: 0x199..0x19C) y luego □ mantenido: 0x93 / 0xA3 tras
            //     la carrera 0x31 (previa 6); dos golpes y △ mantenido hasta llenar la carga (remate 0x61) y luego □:
            //     0x96 tras 0x2B y 0x2E (previa 3, aparecer en el camino del rival). Sin animaciones el plazo es 0
            for (k, carga_t) in [(3u32, 0u32), (2, 60)] {
                let mut s = Sim::new(true);
                s.log = false;
                println!("== previas con plazo: {} golpes, △ ({} cuadros) y luego □", k, carga_t);
                let mut antes = (s.b.accion, s.b.anim);
                for t in 0..360u32 {
                    let fase_combo = t < 24 * k;
                    let rush_c = fase_combo && t % 24 < 3;
                    let ini = 24 * k;
                    let remate = t >= ini && t < ini + 3 + carga_t;
                    // □ mantenido desde el final del remate (un toque al soltar pediría el combo de BtlDecide_Attack(3)
                    // por encima del ataque en cola); con la carga, el golpe sale solo al llenarse
                    let despues = (ini + if carga_t > 0 { 47 } else { 50 }..ini + if carga_t > 0 { 59 } else { 62 })
                        .contains(&t);
                    s.frame(Entrada { rush: rush_c || despues, blast: remate, blast_p: t == ini, ..e() });
                    if (s.b.accion, s.b.anim) != antes {
                        let d = ((s.b.pos[0] - s.r.pos[0]).powi(2) + (s.b.pos[2] - s.r.pos[2]).powi(2)).sqrt();
                        println!("  t={:4} {:<36} anim {:#05x} dist {:5.2} y {:5.2} | rival {:<12} ({:#x}) {}", t,
                            s.b.accion.nombre(), s.b.anim, d, s.b.pos[1], s.r.accion.nombre(), s.r.id_juego(),
                            s.r.salud);
                        antes = (s.b.accion, s.b.anim);
                    }
                }
            }
            // 11: filas con manejador propio: cuatro golpes, △ (remate 0x64 / 0x65) y luego ↓ + △ seguidos: 0x99 tras
            //     el salto atrás 0x32 (previa 7) con su dash 0x2D -> 0x19 -> golpe 0x1A
            //     (BtlAct_AttackVolleyDashHandler)
            {
                let mut s = Sim::new(true);
                s.log = false;
                println!("== manejadores propios: 4 golpes, △ (remate) y luego ↓ + △ (0x99)");
                let mut antes = (s.b.accion, s.b.anim);
                for t in 0..300u32 {
                    let rush = t < 96 && t % 24 < 3;
                    let remate = (96..99).contains(&t);
                    let despues = t >= 104 && t % 6 < 2;
                    s.frame(Entrada { rush, blast: remate || despues, blast_p: t == 96 || (despues && t % 6 == 0),
                        sy: if despues { 1.0 } else { 0.0 }, ..e() });
                    if (s.b.accion, s.b.anim) != antes {
                        let d = ((s.b.pos[0] - s.r.pos[0]).powi(2) + (s.b.pos[2] - s.r.pos[2]).powi(2)).sqrt();
                        println!("  t={:4} {:<36} anim {:#05x} dist {:5.2} | rival {:<12} ({:#x}) {}", t,
                            s.b.accion.nombre(), s.b.anim, d, s.r.accion.nombre(), s.r.id_juego(), s.r.salud);
                        antes = (s.b.accion, s.b.anim);
                    }
                }
            }
            // 9: acciones previas de los ataques de tabla (BtlDecide_QueueAttack): un golpe, △ (remate 0x60) y luego ↑ + △
            //    seguidos: el 0x7E (previa 2: 0x2B y 0x2D, aparecer detrás del rival) con el rival aturdido (0xCB)
            {
                let mut s = Sim::new(true);
                s.log = false;
                println!("== previas: 1 golpe, △ (remate 0x60) y luego ↑ + △ (0x7E tras 0x2B y 0x2D)");
                let mut antes = (s.b.accion, s.b.anim);
                for t in 0..300u32 {
                    let rush = t < 3;
                    let remate = (24..27).contains(&t);
                    let despues = t >= 44 && t % 6 < 2;
                    s.frame(Entrada { rush, blast: remate || despues, blast_p: t == 24 || (despues && t % 6 == 0),
                        sy: if despues { -1.0 } else { 0.0 }, ..e() });
                    if (s.b.accion, s.b.anim) != antes {
                        let d = ((s.b.pos[0] - s.r.pos[0]).powi(2) + (s.b.pos[2] - s.r.pos[2]).powi(2)).sqrt();
                        let detras = ((s.b.pos[0] - s.r.pos[0]) * s.r.yaw.sin() + (s.b.pos[2] - s.r.pos[2]) * s.r.yaw.cos()) < 0.0;
                        println!("  t={:4} {:<36} anim {:#05x} dist {:4.2} {} | rival {:<12} ({:#x}) {}", t, s.b.accion.nombre(),
                            s.b.anim, d, if detras { "detras" } else { "delante" }, s.r.accion.nombre(), s.r.id_juego(), s.r.salud);
                        antes = (s.b.accion, s.b.anim);
                    }
                }
            }
            // 4: dash circular hasta la espalda y △ al llegar (0x1A): el ataque de tabla 0x90 y su siguiente 0x91 sin entrada
            {
                let mut s = Sim::new(false);
                s.log = false;
                s.b.fijado = true;
                s.b.ki = 100000.0;
                s.b.pos = [0.0, 0.0, -14.0];
                println!("== ataques de tabla: dash circular y △ al llegar (0x90 -> 0x91)");
                s.n(20, e());
                let mut antes = (s.b.accion, s.b.anim);
                let mut hecho = false;
                for t in 0..300u32 {
                    let mut en = e();
                    if t < 2 || (t >= 14 && t < 16) {
                        en.carga = true;
                        en.dash = true;
                    }
                    if !hecho && s.b.accion == batalla::Accion::DashCircular && s.b.anim == 0x1A {
                        en.blast = true;
                        en.blast_p = true;
                        hecho = true;
                    }
                    s.frame(en);
                    if (s.b.accion, s.b.anim) != antes {
                        println!("  t={:4} {:<36} anim {:#05x} | rival {:<12} {}", t, s.b.accion.nombre(), s.b.anim,
                            s.r.accion.nombre(), s.r.salud);
                        antes = (s.b.accion, s.b.anim);
                    }
                }
            }
            // 12: lo mismo y luego □ seguidos tras el 0x91: 0x92 / 0xAB (previa 5: 0x2B y el deslizamiento 0x2F, y el
            //     dash 0x197 de BtlAct_AttackDashHandler -> golpe 0x198)
            {
                let mut s = Sim::new(false);
                s.log = false;
                s.b.fijado = true;
                s.b.ki = 100000.0;
                s.b.pos = [0.0, 0.0, -14.0];
                println!("== manejadores propios: dash circular, △ al llegar (0x90 -> 0x91) y luego □ (0x92 / 0xAB)");
                s.n(20, e());
                let mut antes = (s.b.accion, s.b.anim);
                let mut hecho: Option<u32> = None;
                for t in 0..400u32 {
                    let mut en = e();
                    if t < 2 || (t >= 14 && t < 16) {
                        en.carga = true;
                        en.dash = true;
                    }
                    if hecho.is_none() && s.b.accion == batalla::Accion::DashCircular && s.b.anim == 0x1A {
                        en.blast = true;
                        en.blast_p = true;
                        hecho = Some(t);
                    }
                    if hecho.is_some_and(|h| t >= h + 8 && t % 6 < 2) {
                        en.rush = true;
                    }
                    s.frame(en);
                    if (s.b.accion, s.b.anim) != antes {
                        let d = ((s.b.pos[0] - s.r.pos[0]).powi(2) + (s.b.pos[2] - s.r.pos[2]).powi(2)).sqrt();
                        println!("  t={:4} {:<36} anim {:#05x} dist {:5.2} y {:5.2} | rival {:<12} ({:#x}) {}", t,
                            s.b.accion.nombre(), s.b.anim, d, s.b.pos[1], s.r.accion.nombre(), s.r.id_juego(),
                            s.r.salud);
                        antes = (s.b.accion, s.b.anim);
                    }
                }
            }
        }
    }
    // burla 0x43 (BtlAct_NeutralHandler): más de 90 actualizaciones en neutral -> 0x43, una vez por miembro (+0xA0)
    {
        let mut s = Sim::new(false);
        s.log = false;
        println!("== burla 0x43 tras 3 s en neutral (una vez)");
        let mut antes = s.b.accion;
        for t in 0..900u32 {
            s.frame(e());
            if s.b.accion != antes {
                println!("  t={:4} {}", t, s.b.accion.nombre());
                antes = s.b.accion;
            }
        }
    }
    // técnica cargable (tipo 2, BtlAct_SuperChargeHandler): △ mantenido carga (llena a la mitad del límite de 2 s);
    // soltarlo dispara en la actualización siguiente (con la carga llena, flag 0x9C: +1/10); al límite dispara sola.
    // Daño: el de un golpe × (1 + carga × (1.5 − 1)), truncado
    for &mantener in &[1u32, 40, 80, 400] {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.fijado = true;
        s.b.ki = 100000.0;
        s.p.tec[0] = batalla::Tec { id: 0x12C, tipo: 2, ki: 20000.0, dano: 6000, dano_guardia: 600, vel: 300.0, giro: 30.0,
            tiempo: 1.0, enfr: 1.0, pasos: 1, react: 3, golpes: 6, carga_limite: 2.0, carga_escala: 1.5, ..Default::default() };
        s.n(20, e());
        let vida = s.r.salud;
        let mut disparo = None;
        for t in 0..500u32 {
            s.frame(Entrada { carga: t == 0, blast: t < mantener, blast_p: t == 0, ..e() });
            if disparo.is_none() && s.b.anim == 0x107 {
                disparo = Some(t);
                println!("== técnica cargable, △ mantenido {} cuadros: dispara en el cuadro {}, carga {:.3}, flag 0x9C {}, \
                    daño por golpe {}", mantener, t, s.b.tec_carga, s.b.tec_9c, s.b.dano_tecnica(&s.p.tec[0], 2, false, false));
            }
        }
        println!("   vida del rival {} -> {}", vida, s.r.salud);
    }
    // técnica de varios golpes (BtlSuper_GetHitCount / BtlSuper_GetDamage): el daño del registro entre los golpes,
    // redondeado a 10, y cada golpe por BtlMember_Damage (escala del combo a partir del 5º); contra la guardia igual
    // con el daño a la guardia
    for &(golpes, guardia, potenciado) in &[(1i32, false, false), (6, false, false), (6, true, false), (6, false, true)] {
        let mut s = Sim::new(false);
        s.log = false;
        s.r.guardia = guardia;
        s.b.potenciado = potenciado;
        s.b.max_power = if potenciado { 30000 } else { 0 };
        let t = batalla::Tec { id: 2, tipo: 0, ki: 20000.0, dano: 3000, dano_guardia: 450, react: 3, empuje: 20.0, golpes,
            ..Default::default() };
        s.n(20, e());
        let (d, dg) = (s.b.dano_tecnica(&t, 2, false, false), s.b.dano_tecnica(&t, 2, true, false));
        let yaw = batalla::atan2(s.r.pos[0] - s.b.pos[0], s.r.pos[2] - s.b.pos[2]);
        let vida = s.r.salud;
        let aplicado = s.r.impacto_tecnica(&t, d, dg, yaw, t.golpes, true);
        println!("== técnica de {} golpes{}{}: por golpe {} (guardia {}), aplicado {}, vida {} -> {}, combo {} {}", golpes,
            if guardia { " contra la guardia" } else { "" }, if potenciado { " en Max Power" } else { "" }, d, dg, aplicado,
            vida, s.r.salud, s.r.combo, s.r.accion.nombre());
    }
    for &at in &[2i8, 4, 0] {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.fijado = true;
        s.b.ki = 100000.0;
        s.p.tec[0] = batalla::Tec { id: 0x2A0, tipo: 4, ki: 30000.0, dano: 2500, vel: 0.0, giro: 0.0, tiempo: 2.0, enfr: 1.0,
            vel_rush: 300.0, pasos: 3, aterrizaje: at, ..Default::default() };
        println!("== fin de la secuencia (aterrizaje {})", at);
        s.n(10, e());
        let mut antes = s.r.accion;
        for t in 0..900u32 {
            s.frame(if t < 2 { Entrada { carga: true, blast: true, blast_p: t == 0, ..e() } } else { e() });
            if s.r.accion != antes {
                println!("  t={:4} rival {:<16} anim {:#05x} vida {}", t, s.r.accion.nombre(), s.r.anim, s.r.salud);
                antes = s.r.accion;
            }
        }
    }
    // ki blast normal con los valores del registro de los Goku (reacción 3, empuje 20; guardia: retroceso, daño 40). El
    // simulador no tiene los eventos de las animaciones (el disparo sale en el evento 4), así que el golpe se llama aquí
    for &guardia in &[false, true] {
        let mut s = Sim::new(false);
        s.log = false;
        s.r.guardia = guardia;
        println!("== ki blast (golpe directo) {}", if guardia { "contra la guardia" } else { "" });
        s.n(20, e());
        let mut antes = (s.r.accion, s.r.anim);
        let kb = s.p.kb_golpe;
        // el disparo va del jugador al rival: el yaw del golpe es el del jugador hacia el rival
        let yaw = batalla::atan2(s.r.pos[0] - s.b.pos[0], s.r.pos[2] - s.b.pos[2]);
        s.r.impacto_ki(&kb, 220, yaw);
        for t in 0..200u32 {
            if t == 0 || (s.r.accion, s.r.anim) != antes {
                println!("  t={:4} rival {:<16} anim {:#05x} vida {} z {:.3} {}", t, s.r.accion.nombre(), s.r.anim, s.r.salud,
                    s.r.pos[2], if s.r.bloqueado { "(parado)" } else { "" });
                antes = (s.r.accion, s.r.anim);
            }
            s.frame(e());
        }
    }
    // rush de técnica contra la guardia (BtlHit_CheckRush)
    for &fl in &[0u32, 1] {
        let mut s = Sim::new(false);
        s.log = true;
        s.r.guardia = true;
        s.b.fijado = true;
        s.b.ki = 100000.0;
        s.p.tec[0] = batalla::Tec { id: 0x2A0, tipo: 4, ki: 30000.0, dano: 2500, vel: 0.0, giro: 0.0, tiempo: 2.0, enfr: 1.0,
            vel_rush: 300.0, pasos: 3, flags: fl, ..Default::default() };
        println!("== rush de técnica contra la guardia (flags bit 1 = {})", fl);
        s.n(10, e());
        s.frame(Entrada { carga: true, blast: true, blast_p: true, ..e() });
        for _ in 0..400 {
            let a = s.r.accion;
            s.frame(Entrada { carga: false, ..e() });
            if a != s.r.accion { println!("     rival -> {}", s.r.accion.nombre()); }
        }
    }
}

/// `colision`: carga assets/e00_col.bin y escribe el suelo de una rejilla de 41 x 41 puntos (paso 5 m desde -100 m,
/// y_desde 50), con el mismo formato que `colision_ref.py <archivo> rejilla` (test_colision_cruce.py los compara).
fn rejilla_colision() {
    let d = std::fs::read("assets/e00_col.bin").unwrap_or_default();
    if !colision::cargar_de(&d) {
        println!("sin assets/e00_col.bin válido");
        return;
    }
    for j in 0..41 {
        for i in 0..41 {
            let (x, z) = (-100.0 + 5.0 * i as f32, -100.0 + 5.0 * j as f32);
            match colision::suelo(x, z, 50.0) {
                Some((y, _)) => println!("{:.1} {:.1} {:.4}", x, z, y),
                None => println!("{:.1} {:.1} -", x, z),
            }
        }
    }
}

/// Pruebas de la tarea 3 de Docs/escenarios/COLISIONES_PLAN.md: los luchadores contra el e00_col.bin real (Yermo).
/// Se saltan (pasan sin probar nada) si falta BT3Assets/psp/assets/e00_col.bin.
#[cfg(test)]
mod pruebas_suelo {
    use super::*;
    use colision::Cuerpo;

    /// Mapa cargado mientras dure (y el cerrojo de los datos globales de colision.rs); al soltarlo se quita.
    struct Mapa(#[allow(dead_code)] std::sync::MutexGuard<'static, ()>);
    impl Drop for Mapa {
        fn drop(&mut self) {
            colision::quitar();
            unsafe { *(&raw mut colision::USAR) = true };
        }
    }
    fn mapa() -> Option<Mapa> {
        let g = colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        let ruta = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../BT3Assets/psp/assets/e00_col.bin");
        let d = std::fs::read(ruta).ok()?;
        unsafe { *(&raw mut colision::USAR) = true };
        assert!(colision::cargar_de(&d));
        Some(Mapa(g))
    }
    fn suelo_en(x: f32, z: f32) -> f32 {
        colision::suelo(x, z, 100.0).expect("sin suelo").0
    }
    /// Anda (stick adelante) hacia `meta` desde `desde` (sobre el suelo) `n` pasos, con el rival fijo en `meta`.
    fn andar(desde: [f32; 2], meta: [f32; 2], n: u32, mut cada: impl FnMut(&Sim, u32)) -> Sim {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.pos = [desde[0], suelo_en(desde[0], desde[1]), desde[1]];
        s.b.yaw = batalla::atan2(meta[0] - desde[0], meta[1] - desde[1]);
        let m = [meta[0], suelo_en(meta[0], meta[1]), meta[1]];
        for i in 0..n {
            s.r.pos = m;
            s.frame(Entrada { sy: -1.0, ..e() });
            cada(&s, i);
        }
        s
    }
    // ladera: tri 1339 de `colision_ref.py e00_col.bin buscar` (la más grande de 15-30 grados): centro
    // (-33.33, 3.65, 18.33), normal (0.20, 0.96, -0.19); cuesta arriba en (x, z) = -(nx, nz) normalizado
    const LADERA: [f32; 2] = [-33.33, 18.33];
    const ARRIBA: [f32; 2] = [-0.725, 0.689];

    #[test]
    fn subir_ladera() {
        let Some(_m) = mapa() else { return };
        let desde = [LADERA[0] - ARRIBA[0] * 6.0, LADERA[1] - ARRIBA[1] * 6.0];
        let meta = [LADERA[0] + ARRIBA[0] * 40.0, LADERA[1] + ARRIBA[1] * 40.0];
        let y0 = suelo_en(desde[0], desde[1]);
        let s = andar(desde, meta, 180, |s, i| {
            if i >= 2 {
                assert!((s.b.pos[1] - s.b.cuerpo.suelo).abs() <= 0.01, "{} {:?} {}", i, s.b.pos, s.b.cuerpo.suelo);
                assert!(s.b.cuerpo.en_suelo, "{} {:?}", i, s.b.pos);
            }
        });
        assert!(s.b.pos[1] > y0 + 0.5, "no subió: {} -> {:?}", y0, s.b.pos);
    }

    #[test]
    fn bajar_ladera_pegado() {
        let Some(_m) = mapa() else { return };
        let desde = [LADERA[0] + ARRIBA[0] * 6.0, LADERA[1] + ARRIBA[1] * 6.0];
        let meta = [LADERA[0] - ARRIBA[0] * 40.0, LADERA[1] - ARRIBA[1] * 40.0];
        let y0 = suelo_en(desde[0], desde[1]);
        let s = andar(desde, meta, 180, |s, i| {
            if i >= 2 {
                assert!(s.b.cuerpo.en_suelo, "despegó en {} {:?} suelo {}", i, s.b.pos, s.b.cuerpo.suelo);
            }
        });
        assert!(s.b.pos[1] < y0 - 0.5, "no bajó: {} -> {:?}", y0, s.b.pos);
    }

    #[test]
    fn reinicio_bajo_ladera() {
        // revisión final: tras cambiar de mapa (o activar las colisiones) el luchador puede quedar más de 1,2 m bajo
        // el suelo nuevo; la sonda desde el centro de la esfera no lo ve y quedaba enterrado con suelo 0
        let Some(_m) = mapa() else { return };
        let y = suelo_en(LADERA[0], LADERA[1]);
        assert!(y > 2.0, "{}", y);
        let mut s = Sim::new(false);
        s.log = false;
        s.b.pos = [LADERA[0], 0.0, LADERA[1]];
        s.b.cuerpo.reiniciar();
        s.frame(e());
        assert!((s.b.pos[1] - y).abs() <= 0.01, "{:?} suelo {} cuerpo {}", s.b.pos, y, s.b.cuerpo.suelo);
        assert!((s.b.cuerpo.suelo - y).abs() <= 0.01, "{}", s.b.cuerpo.suelo);
    }

    #[test]
    fn colocacion_sin_margen() {
        // revisión final: una colocación de más de 5 m no cuenta como avance para el margen de pegado
        let Some(_m) = mapa() else { return };
        let (mut vy, mut c) = (0.0f32, Cuerpo::nuevo());
        let mut pos = [0.0, suelo_en(0.0, 0.0), 0.0];
        c.paso(&mut pos, &mut vy, colision::RADIO_CUERPO, 1.2, false);
        assert!(c.en_suelo);
        let y = suelo_en(6.0, 0.0) + 3.0;
        pos = [6.0, y, 0.0];
        c.paso(&mut pos, &mut vy, colision::RADIO_CUERPO, 1.2, false);
        assert!((pos[1] - y).abs() < 1e-4, "pegado al suelo: {:?} (esperado {})", pos, y);
        assert!(!c.en_suelo);
    }

    #[test]
    fn andar_contra_roca() {
        // en el suelo jugable del Yermo no hay paredes verticales (las caras de más de 60 grados de `buscar` son
        // acantilados a 6-25 m de altura): se prueba la esfera del cuerpo volando contra el saliente del tri 1009,
        // centro (-63.85, 21.70, 66.43), normal (0.87, -0.48, 0.05), desde 3 m delante hacia -x a 6 m/s durante 3 s
        let Some(_m) = mapa() else { return };
        let (cen, n) = ([-63.85f32, 21.70, 66.43], [0.87f32, -0.48, 0.05]);
        let alto = 1.2;
        let mut pos = [cen[0] + 3.0, cen[1] - alto, cen[2]];
        let (mut vy, mut c, mut toco, mut d_min) = (0.0f32, Cuerpo::nuevo(), false, f32::MAX);
        c.en_suelo = false;
        for i in 0..180 {
            pos[0] -= 0.1;
            c.paso(&mut pos, &mut vy, colision::RADIO_CUERPO, alto, true);
            toco |= c.contra_pared;
            let d = colision::distancia_malla([pos[0], pos[1] + alto, pos[2]]);
            d_min = d_min.min(d);
            // empujándola 10 cm por paso contra un rincón cóncavo, el empuje de un triángulo tras otro (una pasada, como
            // StgCol_PushSphere) deja hasta 4 cm dentro; nunca la atraviesa
            assert!(d >= colision::RADIO_CUERPO - 0.05, "{} {:?} d {}", i, pos, d);
        }
        println!("andar_contra_roca: distancia mínima a la malla {} (radio {})", d_min, colision::RADIO_CUERPO);
        assert!(toco);
    }

    #[test]
    fn sin_suelo_conserva() {
        let mut c = Cuerpo::nuevo();
        c.suelo = 2.0;
        c.en_suelo = false;
        let (mut pos, mut vy) = ([0.0, 5.0, 0.0], -0.1);
        c.actualizar_suelo(&mut pos, &mut vy, None, 0.0, false, false);
        assert_eq!((c.suelo, pos[1], c.en_suelo), (2.0, 5.0, false));
        c.actualizar_suelo(&mut pos, &mut vy, Some(5.05), 0.0, false, false); // por debajo del suelo nuevo: aterriza
        assert_eq!((c.suelo, pos[1], vy, c.en_suelo), (5.05, 5.05, 0.0, true));
    }

    #[test]
    fn limite_radio() {
        // andar hacia atrás (lejos del rival en el centro) 20 s
        let Some(_m) = mapa() else { return };
        let (radio, _) = colision::limites().unwrap();
        let lim = radio - 10.0 - colision::RADIO_CUERPO;
        let mut s = Sim::new(false);
        s.log = false;
        let mut r_max = 0.0f32;
        for _ in 0..1200 {
            s.r.pos = [0.0, suelo_en(0.0, 0.0), 0.0];
            s.frame(Entrada { sy: 1.0, ..e() });
            let r = (s.b.pos[0] * s.b.pos[0] + s.b.pos[2] * s.b.pos[2]).sqrt();
            assert!(r <= lim + 0.01, "{} > {}", r, lim);
            r_max = r_max.max(r);
        }
        assert!(r_max > lim - 1.0, "no llegó al borde: {} de {}", r_max, lim);
    }

    /// Salto y combo: mismas posiciones sin mapa que con el mapa cargado y «Colisiones: No».
    #[test]
    fn sin_colisiones_igual_que_antes() {
        let correr = || {
            let mut s = Sim::new(true);
            s.log = false;
            let mut v = vec![];
            s.n(2, Entrada { subir: true, ..e() });
            for _ in 0..90 { s.frame(e()); v.push(s.b.pos); }
            for _ in 0..6 { s.n(4, Entrada { rush: true, ..e() }); s.n(16, e()); v.push(s.b.pos); }
            v
        };
        let _g = colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        colision::quitar();
        let sin = correr();
        drop(_g);
        let Some(_m) = mapa() else { return };
        unsafe { *(&raw mut colision::USAR) = false };
        assert_eq!(sin, correr());
    }

    // ---- tarea 4: reacciones a la altura sobre el suelo (tabla en Docs/escenarios/COLISIONES.md)

    // meseta del Yermo (barrido de `suelo` cada 0.5 m, saltos de más de 1 m): arriba ~27 m hasta x ≈ -62, abajo ~13 m
    // desde x ≈ -61.5, para z de 60 a 62
    const MESETA: [f32; 2] = [-63.0, 61.0];

    #[test]
    fn andar_por_un_desnivel() {
        // andar desde lo alto hacia +x: deja de estar en el suelo en el borde, cae y aterriza abajo
        let Some(_m) = mapa() else { return };
        let arriba = suelo_en(MESETA[0], MESETA[1]);
        let (mut en_aire, mut min_y) = (false, f32::MAX);
        let s = andar(MESETA, [MESETA[0] + 40.0, MESETA[1]], 300, |s, _| {
            en_aire |= !s.b.cuerpo.en_suelo;
            min_y = min_y.min(s.b.pos[1]);
        });
        assert!(arriba > 25.0, "{}", arriba);
        assert!(en_aire, "nunca dejó el suelo");
        assert!(s.b.pos[1] < arriba - 10.0, "no bajó: {:?}", s.b.pos);
        assert!((s.b.pos[1] - s.b.cuerpo.suelo).abs() < 0.01 && s.b.cuerpo.en_suelo, "no aterrizó: {:?} {}", s.b.pos, s.b.cuerpo.suelo);
        assert!(min_y >= s.b.cuerpo.suelo - 0.01, "atravesó el suelo de abajo");
    }

    #[test]
    fn aterrizar_en_roca() {
        // soltado (sin vuelo) 6 m por encima de la meseta: aterriza arriba, no a 0 ni abajo
        let Some(_m) = mapa() else { return };
        let arriba = suelo_en(MESETA[0], MESETA[1]);
        let mut s = Sim::new(false);
        s.log = false;
        s.b.pos = [MESETA[0], arriba + 6.0, MESETA[1]];
        s.b.vuelo = false;
        s.b.cuerpo.en_suelo = false;
        for _ in 0..240 {
            s.r.pos = [MESETA[0], arriba, MESETA[1] + 5.0];
            s.frame(e());
        }
        assert!((s.b.pos[1] - arriba).abs() < 0.05, "{:?} arriba {}", s.b.pos, arriba);
        assert!(s.b.cuerpo.en_suelo);
    }

    #[test]
    fn neutral_deja_vuelo_umbral() {
        // btl_act_d.c:388: a menos de BTL_KMH(50) (0.0463 m) sobre el suelo, neutral deja el vuelo; por encima, no
        let _g = colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        colision::quitar();
        for (h, vuela) in [(0.04f32, false), (0.06, true)] {
            let mut s = Sim::new(false);
            s.log = false;
            s.b.pos[1] = h;
            s.b.vuelo = true;
            s.b.cuerpo.en_suelo = false;
            s.frame(e());
            assert_eq!(s.b.vuelo, vuela, "altura {}", h);
        }
    }

    fn rival_en(a: rival::RAccion, anim: usize, h: f32, vy: f32, prog: f32) -> rival::Rival {
        let mut r = rival::Rival::nuevo();
        r.pos = [0.0, h, -3.0];
        r.cuerpo.en_suelo = false;
        r.cuerpo.en_suelo_antes = false;
        r.probar_estado(a, anim, vy, prog);
        r.paso([0.0, 0.0, 3.0], None);
        r
    }

    #[test]
    fn retroceso_cae_umbral() {
        // btl_act_a.c:3115: en 0xBF, más de una altura del muñeco (1.8 m) sobre el suelo y pasado el 60 %: cae (0xD9)
        let _g = colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        colision::quitar();
        use rival::RAccion::*;
        assert_eq!(rival_en(Retroceso, 0xBF, 1.9, 0.0, 0.7).accion, Cayendo);
        assert_eq!(rival_en(Retroceso, 0xBF, 1.7, 0.0, 0.7).accion, Retroceso);
        assert_eq!(rival_en(Retroceso, 0xBF, 1.9, 0.0, 0.5).accion, Retroceso);
    }

    #[test]
    fn tumbado_cae_umbral() {
        // btl_act_a.c:3454: sin suelo (ahora ni antes), sin pared y a más de 0.3 × 1.8 = 0.54 m: cae
        let _g = colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        colision::quitar();
        use rival::RAccion::*;
        assert_eq!(rival_en(Tumbado, 0xD5, 0.6, 0.0, 0.0).accion, Cayendo);
        assert_eq!(rival_en(Tumbado, 0xD5, 0.5, 0.0, 0.0).accion, Tumbado);
    }

    #[test]
    fn empujado_frena_umbral() {
        // btl_act_a.c:2980: a más de 1 m frena la vertical (hacia 0), si no cae (más deprisa)
        let _g = colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        colision::quitar();
        use rival::RAccion::*;
        let vy = -0.02;
        assert!(rival_en(Empujado, 0xCF, 1.1, vy, 0.0).probar_vy() > vy);
        assert!(rival_en(Empujado, 0xCF, 0.9, vy, 0.0).probar_vy() < vy);
    }

    #[test]
    fn machacar_acorta_el_aturdimiento() {
        // BtlActB_UpdateMashRate: con botones pulsados el aturdido 0xCB acaba antes, y mientras pide ○ (flag 0xE7)
        let _g = colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        colision::quitar();
        let dura = |machaca: bool| {
            let mut r = rival::Rival::nuevo();
            r.probar_reaccion(12);
            r.largo = 120.0;
            let mut n = 0;
            while r.accion == rival::RAccion::Aturdido && n < 1000 {
                assert!(r.pide_machacar());
                r.mando.cara_p = machaca && n % 8 < 2;
                r.paso([0.0, 0.0, 3.0], None);
                n += 1;
            }
            assert!(!r.pide_machacar());
            n
        };
        let (solo, con) = (dura(false), dura(true));
        assert!(con * 4 < solo * 3, "sin machacar {solo}, machacando {con}");
    }

    #[test]
    fn cayendo_aterriza_en_pared() {
        // btl_act_a.c:3531: la caída acaba también contra una pared (flag 0x1F), aunque esté alto
        let _g = colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        colision::quitar();
        use rival::RAccion::*;
        let mut r = rival::Rival::nuevo();
        r.pos = [0.0, 5.0, -3.0];
        r.probar_estado(Cayendo, 0xC6, 0.0, 0.0);
        r.cuerpo.en_suelo = false;
        r.paso([0.0, 0.0, 3.0], None);
        assert_eq!(r.accion, Cayendo);
        r.cuerpo.contra_pared = true;
        for _ in 0..2 {
            r.paso([0.0, 0.0, 3.0], None); // lo mira al empezar una actualización del juego
        }
        assert_ne!(r.accion, Cayendo);
    }

    // ---- tarea 5: cámara contra el escenario

    #[test]
    fn camara_contra_ladera() {
        // cara empinada del tri 2343 de `buscar`: centro (0.00, 8.05, 82.80), normal (0.78, 0.47, -0.40). El luchador
        // a 1.5 m delante de ella mirando hacia fuera (el rival lejos en esa dirección): la cámara, detrás, quedaría
        // dentro de la roca; el ojo tiene que quedar fuera (delante del plano) y a 0.2 m o más de la malla
        let Some(_m) = mapa() else { return };
        let (cen, n) = ([0.0f32, 8.05, 82.80], [0.78f32, 0.47, -0.40]);
        let h = (n[0] * n[0] + n[2] * n[2]).sqrt();
        let fuera = [n[0] / h, n[2] / h];
        let p = [cen[0] + fuera[0] * 1.5, cen[2] + fuera[1] * 1.5];
        let mut s = Sim::new(false);
        s.log = false;
        s.b.pos = [p[0], suelo_en(p[0], p[1]), p[1]];
        let r = [p[0] + fuera[0] * 8.0, p[1] + fuera[1] * 8.0];
        let r = [r[0], suelo_en(r[0], r[1]), r[1]];
        let mut fuera_min = f32::MAX;
        for i in 0..120 {
            s.r.pos = r;
            s.frame(e());
            if i >= 60 {
                let o = s.b.cam.ojo;
                let lado = (o[0] - cen[0]) * n[0] + (o[1] - cen[1]) * n[1] + (o[2] - cen[2]) * n[2];
                fuera_min = fuera_min.min(lado);
                let d = colision::distancia_malla(o);
                assert!(lado > 0.0 && d >= 0.19, "{} ojo {:?} lado {} distancia {}", i, o, lado, d);
            }
        }
        println!("camara_contra_ladera: lado mínimo {}", fuera_min);
    }

    // ---- tarea 6: ki blasts y rayos contra el escenario

    #[test]
    fn blast_contra_suelo() {
        // hacia abajo desde 2 m sobre el suelo a 0.3 m por paso, radio 0.12: el barrido toca el suelo en el paso k en
        // que 2 - 0.3 k <= 0.12, k = 7; vivo tras 6 pasos, desaparecido tras 7
        let Some(_m) = mapa() else { return };
        let g = suelo_en(0.0, 0.0);
        let mut b = Batalla::nuevo();
        b.probar_disparo([0.0, g + 2.0, 0.0], [0.0, -1.0, 0.0], 0.3, false);
        for _ in 0..6 {
            b.probar_mover_disparos();
        }
        let p = b.proyectiles[0].expect("desapareció antes de tocar");
        assert!(p.cabeza[1] > g + 0.12, "{:?}", p.cabeza);
        b.probar_mover_disparos();
        assert!(b.proyectiles[0].is_none(), "sigue tras tocar: {:?}", b.proyectiles[0].map(|p| p.cabeza));
    }

    #[test]
    fn rayo_cortado_en_roca() {
        // rayo hacia la cara del tri 2343 (centro (0, 8.05, 82.8), normal (0.78, 0.47, -0.40)) desde 4 m delante: la
        // cabeza se queda en el contacto (a un radio, 0.22: `probar_disparo` no lo escala, de la malla ± 0.01) y no avanza más
        let Some(_m) = mapa() else { return };
        let (cen, n) = ([0.0f32, 8.05, 82.80], [0.78f32, 0.47, -0.40]);
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        let n = [n[0] / l, n[1] / l, n[2] / l];
        let desde = [cen[0] + n[0] * 4.0, cen[1] + n[1] * 4.0, cen[2] + n[2] * 4.0];
        let mut b = Batalla::nuevo();
        b.probar_disparo(desde, [-n[0], -n[1], -n[2]], 0.5, true);
        for _ in 0..20 {
            b.probar_mover_disparos();
        }
        let c = b.proyectiles[0].expect("el rayo desapareció").cabeza;
        let d = colision::distancia_malla(c);
        assert!((d - 0.22).abs() <= 0.01, "cabeza {:?} a {} de la malla", c, d);
        b.probar_mover_disparos();
        assert_eq!(b.proyectiles[0].unwrap().cabeza, c);
    }

    /// EftBlast_AddHit (0x1556A4): el primer registro va de la cola, que al salir es el pecho, a la boca: un rival pegado, por detrás de la mano,
    /// recibe el rayo en vez de quedarse mirando cómo da en el suelo.
    #[test]
    fn el_rayo_da_al_rival_pegado() {
        let Some(_m) = mapa() else { return };
        let y = suelo_en(0.0, 0.0);
        let mut b = Batalla::nuevo();
        // la mano, a 1.6 m del pecho; el rival, a 0.5
        b.probar_rayo_tec([0.0, y + 1.2, -1.6], 0, 0);
        b.opp = [0.0, y, -0.5];
        b.efe.rayo = Some(([0.0, y + 1.2, -1.6], [0.0, y + 1.2, 0.0], 0.1));
        b.golpes_de_efectos();
        assert!(matches!(b.efe.resultado, Some((true, _))), "{:?}", b.efe.resultado);
    }

    /// EftDet_TestStage con cápsulas (0x1B0F78): el escenario solo se prueba en lo que avanza la cabeza, no otra vez desde la boca; y si la
    /// cabeza toca, gana lo que esté más cerca de la boca (EftDet_FighterPass, 0x1B011C).
    #[test]
    fn el_rayo_largo_no_se_corta_en_lo_que_ya_paso() {
        let Some(_m) = mapa() else { return };
        // la cara de `rayo_cortado_en_roca`
        let (cen, n) = ([0.0f32, 8.05, 82.80], [0.78f32, 0.47, -0.40]);
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        let q = |k: f32| [cen[0] + n[0] / l * k, cen[1] + n[1] / l * k, cen[2] + n[2] / l * k];
        let rayo = |cola: f32, cab: f32, rival: f32| {
            let mut b = Batalla::nuevo();
            b.probar_rayo_tec(q(cola), 0, 0);
            b.opp = q(rival);
            b.opp[1] -= 0.9;
            (b.efe.boca, b.efe.rayo) = (Some(q(6.0)), Some((q(cab), q(cola), 0.1)));
            b.golpes_de_efectos();
            b.efe.resultado.map(|r| r.0)
        };
        assert_eq!(rayo(-0.5, -1.5, -1.5), Some(true), "la cabeza ya había pasado la cara");
        assert_eq!(rayo(1.0, -1.5, 3.0), Some(true), "el rival, delante de la cara");
        assert_eq!(rayo(1.0, -3.0, -3.0), Some(false), "el rival, detrás de la cara");
        assert_eq!(rayo(-0.5, -1.5, 30.0), None, "nadie");
    }

    #[test]
    fn blast_limite_del_mapa() {
        // a 100 m del centro (más que 1.5 × 55 del escenario de prueba, menos que 1.5 × 120 del Yermo) sigue vivo
        let Some(_m) = mapa() else { return };
        let mut b = Batalla::nuevo();
        b.probar_disparo([100.0, 60.0, 0.0], [1.0, 0.0, 0.0], 0.3, false);
        b.probar_mover_disparos();
        assert!(b.proyectiles[0].is_some());
    }
}

/// Pruebas de los efectos (Docs/habilidades/EFECTOS_PLAN.md). Usan los archivos de `BT3Assets/psp/assets` y se
/// saltan (pasan sin probar nada) si no están.
#[cfg(test)]
mod pruebas_efectos {
    use super::*;

    pub const ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../BT3Assets/psp/assets/");

    /// Ruta terminada en 0 de un archivo de assets.
    pub fn ruta(nombre: &str) -> Vec<u8> {
        let mut r = format!("{}{}", ASSETS, nombre).into_bytes();
        r.push(0);
        r
    }

    /// Búfer de 'static para un archivo (se pierde: solo pruebas).
    pub fn buf(n: usize) -> &'static mut [u8] {
        Box::leak(vec![0u8; n].into_boxed_slice())
    }

    /// Los paquetes de efectos de cada forma del plantel (la carga, las ranuras 0..4 y los ki blasts, como
    /// main.rs `cargar_carga_lado` y `cargar_tecnicas_lado`) caben enteros en la arena de su lado, y sus conjuntos se leen.
    #[test]
    fn los_efectos_de_todas_las_formas_caben_en_la_arena() {
        let a: *mut arena_ef::Arena =
            Box::leak(Box::new(arena_ef::Arena::nueva()));
        let (mut formas, mut mayor) = (0, (0, 0));
        for c in 0..256 {
            if !std::path::Path::new(&format!("{}c{}_param.bin", ASSETS, c)).exists() {
                continue;
            }
            formas += 1;
            unsafe { arena_ef::soltar_tecnicas(a) }; // sin carga puesta: la arena vacía
            let mut suma = 0;
            for (suf, cab) in [("carga", 1), ("r0", 4), ("r1", 4), ("r2", 4), ("r3", 4), ("r4", 4), ("kb", 0)] {
                let n = format!("c{}_{}.bin", c, suf);
                let Ok(m) = std::fs::metadata(format!("{}{}", ASSETS, n)) else { continue };
                let tope = if suf.starts_with('r') { 226 * 1024 } else { 80 * 1024 };
                let arch = unsafe { arena_ef::leer(a, &ruta(&n), tope) }.expect(&n);
                assert_eq!(arch.largo(), m.len() as usize, "{}", n);
                suma += arch.largo().next_multiple_of(64);
                if cab > 0 {
                    assert!(emisor::Conjunto::leer(arch, cab, 1).is_some(), "{}", n);
                } else {
                    assert!((1..=2).all(|l| arch.anidado(l).and_then(|s| emisor::Conjunto::leer(s, 1, 1)).is_some()), "{}", n);
                }
            }
            mayor = mayor.max((suma, c));
            // los especiales con las tablas aparte: las mismas entradas, y las hojas solo de la que está puesta
            unsafe { arena_ef::soltar_tecnicas(a) };
            let h: *mut [u8] = unsafe { arena_ef::apartar(a, 226 * 1024) }.unwrap();
            for r in [4u8, 3, 2] {
                let n = format!("c{}_r{}.bin", c, r);
                let Some(todo) = (unsafe { emisor::cargar_ruta(&ruta(&n), buf(226 * 1024)) }) else { continue };
                let s = unsafe { arena_ef::leer_especial(a, h, &ruta(&n), 0, r) }.expect(&n);
                let ver = |s: &emisor::Archivo, con: bool| (1..todo.entradas()).all(|i| match todo.entrada(i) {
                    Some((_, 1)) if !con => s.entrada(i).is_none(),
                    x => x == s.entrada(i),
                });
                assert!(ver(&s, true), "{}", n);
                emisor::poner_residente(0, emisor::NADIE);
                assert!(ver(&s, false) && emisor::Conjunto::leer(s, 4, 1).is_some(), "{}", n);
            }
        }
        println!("arena de efectos: {} formas, la mayor c{} con {} de {} bytes", formas, mayor.1, mayor.0,
            arena_ef::ARENA_EFECTOS);
    }

    /// Referencia de la carga de Goku (Mid) con el generador en 1 y los nodos en una vertical, 300 pasos: tomada el
    /// 22-12-2026, al activar todos los tipos del aura (los cuadros del tipo 9 usan el mismo generador que las
    /// partículas; antes, solo con el tipo 5: 54 / 55 / 56 partículas).
    #[test]
    fn carga_igual_que_antes() {
        let Some(arch) = (unsafe { emisor::cargar_ruta(&ruta("c1_carga.bin"), buf(80 * 1024)) }) else { return };
        let mut c = Box::new(carga::Carga::nuevo());
        let mut p = Box::new(emisor::Partes::nuevo());
        c.poner_conjunto(carga::leer(arch, 0));
        (p.ptcl.azar, p.azar_tiro) = (ptcl::Azar(1), ptcl::Azar(1));
        let nodo = |n: i32| Some([0.0, -10.0 * n as f32, 0.0]);
        let mut vistos = Vec::new();
        for paso in 1..=300 {
            c.paso(&mut p, true, &nodo, 19.35);
            p.paso();
            if [50, 150, 300].contains(&paso) {
                vistos.push(p.ptcl.resumen());
            }
        }
        let esperado: [(u32, f32, f32); 3] =
            [(56, -1666.1296, 887.58624), (53, -1450.7031, 824.5095), (56, -1482.2467, 889.3001)];
        for (v, e) in vistos.iter().zip(esperado.iter()) {
            assert_eq!(v.0, e.0, "{:?}", vistos);
            assert!((v.1 - e.1).abs() <= 1e-3 * e.1.abs().max(1.0) && (v.2 - e.2).abs() <= 1e-3 * e.2.abs().max(1.0),
                "{:?}", vistos);
        }
    }

    /// Max Power lleno (EftCharge_Burst): una sola onda, los emisores de fase 1 y el final de la tarea.
    #[test]
    fn carga_estalla_con_max_power() {
        let Some(arch) = (unsafe { emisor::cargar_ruta(&ruta("c3_carga.bin"), buf(80 * 1024)) }) else { return };
        let nodo = |n: i32| Some([0.0, -10.0 * n as f32, 0.0]);
        let correr = |estalla: bool| {
            let mut c = Box::new(carga::Carga::nuevo());
            let mut p = Box::new(emisor::Partes::nuevo());
            c.poner_conjunto(carga::leer(arch, 0));
            let (mut ondas, mut partes) = (0, 0);
            for paso in 0..160 {
                if estalla && paso == 40 {
                    c.rafaga();
                }
                c.paso(&mut p, paso <= 40, &nodo, 19.35);
                ondas += c.tomar_onda().is_some() as u32;
                p.paso();
                if paso > 40 {
                    partes += p.ptcl.emisores_vivos() + p.sprite.vivos() + p.animado.vivos() + p.rayos.vivos()
                        + p.quads.vivos();
                }
            }
            (ondas, partes, c.activa())
        };
        let (sin, con) = (correr(false), correr(true));
        assert_eq!((sin.0, con.0), (0, 1));
        assert!(con.1 > sin.1, "{:?} {:?}", sin, con);
        assert!(!sin.2 && !con.2);
    }

    /// La cabecera de la técnica está en la entrada 4 (EftEmit_LoadSet(src, set, 0, pack, 0, 4)): el Kamehameha de
    /// Goku (Mid) tiene 28 emisores en 7 grupos (tipos 0, 2, 5, 14, 16, 17, 18; sonda de la tarea 1).
    #[test]
    fn conjunto_tecnica_c1_r2() {
        let Some(arch) = (unsafe { emisor::cargar_ruta(&ruta("c1_r2.bin"), buf(256 * 1024)) }) else { return };
        let c = emisor::Conjunto::leer(arch, 4, 1).expect("conjunto");
        assert_eq!(c.emisores(), 28);
        for (t, n) in [(0, 1), (2, 1), (5, 17), (14, 2), (16, 4), (17, 1), (18, 2)] {
            assert_eq!(c.emisores_de(t), n, "tipo {}", t);
        }
        assert_eq!(c.emisores_de(9), 0);
    }

    /// 1 000 emisores de partículas pedidos seguidos: la reserva descarta los que no caben (como el juego) sin caerse.
    #[test]
    fn reserva_llena_no_rompe() {
        let Some(arch) = (unsafe { emisor::cargar_ruta(&ruta("c1_r2.bin"), buf(256 * 1024)) }) else { return };
        let c = emisor::Conjunto::leer(arch, 4, 1).expect("conjunto");
        let mut p = Box::new(emisor::Partes::nuevo());
        let nodo = |n: i32| Some([0.0, -10.0 * n as f32, 0.0]);
        let ctx = emisor::Ctx { nodo: &nodo, nodo_rival: &nodo, escala: 1.0, cuerpo: [1.0; 2], rival_sin_ki: false, dir: [0.0, 0.0, 1.0], pos: [0.0; 3] };
        for _ in 0..1000 {
            let mut i = emisor::Instancia::nuevo();
            i.iniciar(&c);
            i.mask = 1;
            i.fijar_nodo(0, 3);
            i.refrescar_nodos(&ctx);
            i.crear_partes(&c, &mut p, &ctx, false, false, u32::MAX);
            p.paso();
        }
        assert!(p.ptcl.emisores_vivos() <= ptcl::MAX_EMISORES);
        assert!(p.ptcl.resumen().0 as usize <= ptcl::MAX_PTCL);
    }

    /// Un emisor sin tiempo de escala ni paso (SCALE_TIME 0, SCALE_STEP 0) no da NaN ni infinito.
    #[test]
    fn escala_tiempo_cero() {
        let mut def = [0u8; 0x40];
        def[0x08] = 0; // fase 0: empieza con el START
        def[0x18..0x1C].copy_from_slice(&1.0f32.to_le_bytes()); // RATE
        def[0x1C..0x20].copy_from_slice(&2.0f32.to_le_bytes()); // SCALE0
        let s = emisor::escala_paso(&ptcl::Blk(Box::leak(Box::new(def))), 2.0, 0.0);
        assert!(s.0.is_finite() && s.1.is_finite());
    }

    /// Al cambiar de forma (cargar_carga / cargar_tecnicas de main.rs) solo se borran las partes de los conjuntos que
    /// se recargan: las de la transformación (tr_eft.bin, búfer fijo) siguen vivas, como en el juego, donde nada las
    /// mata al cambiar el modelo durante el blanco.
    #[test]
    fn vaciar_salvo_conserva_las_partes_del_conjunto() {
        static DEF: [u8; 0x400] = [0; 0x400];
        let mut p = Box::new(emisor::Partes::nuevo());
        let arg = |conj: usize| ptcl::Arg { pos: [0.0; 3], dir: [0.0, 0.0, 1.0], tex_idx: 0, life: 0.0, size: 1.0,
            hoja: conj << 16, def: ptcl::Blk(&DEF), def2: ptcl::Blk(&DEF) };
        let tr = p.ptcl.crear(&arg(21)).expect("emisor tr");
        let otro = p.ptcl.crear(&arg(1)).expect("emisor tec");
        p.vaciar_salvo(21);
        assert!(p.ptcl.vivo(tr));
        assert!(!p.ptcl.vivo(otro));
    }

    #[test]
    fn alfa_aditiva_reparte_el_sobrebrillo_del_gs_en_dos_pasadas() {
        // GS: As = alfa de la textura x alfa del vértice / 128, sin recorte a 1 en la mezcla aditiva
        assert_eq!(ptcl::alfa_aditiva(64.0), (128, 0));
        assert_eq!(ptcl::alfa_aditiva(128.0), (255, 0));
        assert_eq!(ptcl::alfa_aditiva(200.0), (255, 144));
        assert_eq!(ptcl::alfa_aditiva(255.0), (255, 254));
        assert_eq!(ptcl::alfa_aditiva(-3.0), (0, 0));
    }

    #[test]
    fn alfas_del_tramo_de_cadena_reparten_el_sobrebrillo_solo_si_es_aditiva() {
        // EftChain_DrawStrand: Vec4_ToInt del color del nodo; capa impar = aditiva (sobrebrillo del GS)
        use crate::cadena::alfas_tramo;
        assert_eq!(alfas_tramo(true, 255.0), (255, 254));
        assert_eq!(alfas_tramo(true, 64.0), (128, 0));
        assert_eq!(alfas_tramo(false, 255.0), (255, 0));
        assert_eq!(alfas_tramo(false, 64.0), (128, 0));
    }

    #[test]
    fn la_burla_por_espera_no_cuenta_antes_del_fight() {
        // BtlAct_NeutralHandler (btl_act_d.c): el contador de 90 actualizaciones solo avanza con el held flag 3 (estado 3,
        // el combate tras el Fight, BtlChar_UpdateSeqFlags)
        let mut s = Sim::new(false);
        s.log = false;
        s.b.pelea = false;
        for _ in 0..400 { s.frame(Entrada::default()); assert_ne!(s.b.accion, batalla::Accion::Burla); }
        s.b.pelea = true;
        for _ in 0..170 { s.frame(Entrada::default()); assert_ne!(s.b.accion, batalla::Accion::Burla); }
        let mut burla = false;
        for _ in 0..40 { s.frame(Entrada::default()); burla |= s.b.accion == batalla::Accion::Burla; }
        assert!(burla, "sin burla tras 3 s de combate en neutral");
    }

    /// El relevo pedido (0xF3..0xF5): sube, desaparece, espera los archivos al menos 46 actualizaciones y el nuevo acaba
    /// donde estaba el que se fue. Mientras dura, el tiempo de los demás está parado.
    #[test]
    fn el_relevo_acaba_donde_empezo() {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.relevo.centro = ([5.0, 0.0, 5.0], 1.0);
        s.n(20, e());
        let antes = (s.b.pos, s.b.yaw);
        s.b.puede_relevo = true;
        s.n(2, Entrada { relevo_p: true, carga: true, ..e() });
        assert!(s.b.en_relevo() && s.b.tiempo_parado(), "{}", s.b.accion.nombre());
        s.b.puede_relevo = false;
        let (mut pide, mut cambio, mut alto, mut fin) = (None, None, 0f32, None);
        for t in 0..2000 {
            s.frame(e());
            if s.b.relevo_pide() && pide.is_none() {
                pide = Some(t);
            }
            alto = alto.max(s.b.pos[1]);
            if t == 400 {
                s.b.relevo.listo = true; // los archivos tardan
            }
            if matches!(s.b.evento, Some(batalla::Evento::Relevo)) {
                cambio = Some(t);
            }
            if cambio.is_some() && !s.b.en_relevo() {
                fin = Some(t);
                break;
            }
        }
        assert!(pide.unwrap() < 4 && (400..404).contains(&cambio.unwrap()) && fin.unwrap() > 420, "{pide:?} {cambio:?} {fin:?}");
        assert!(alto > 8.0, "{alto}"); // 14 actualizaciones a 1000 km/h
        assert_eq!((s.b.pos, s.b.yaw), antes);
        assert!(!s.b.oculto);
    }

    /// Al caer uno (0xF6..0xF8): el siguiente entra volando desde arriba, cae en su sitio y pide que todos vuelvan al suyo.
    #[test]
    fn el_siguiente_entra_volando() {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.empezar_relevo_ko([1.0, 0.0, 1.0], 0.5, false);
        s.b.relevo.listo = true;
        let mut dir = Vec::new();
        for _ in 0..600 {
            s.frame(e());
            dir.push((s.b.relevo.fase, s.b.pos));
            if s.b.relevo.reinicia {
                break;
            }
        }
        assert!(s.b.relevo.reinicia, "{:?}", dir.last());
        let vuela: Vec<_> = dir.iter().filter(|x| x.0 == batalla::FaseRelevo::KoVuela).collect();
        assert!(vuela[0].1[1] > 3.0, "{:?}", vuela[0]);
        let f = s.b.pos;
        assert!((f[0].abs() + (f[2] - 3.0).abs()) < 3.0 && f[1].abs() < 0.1, "{f:?}");
        s.b.volver_al_principio();
        s.n(4, e());
        assert!(s.b.accion == Accion::Neutral && (s.b.pos[2] - 3.0).abs() < 0.2, "{:?}", s.b.pos);
    }

    /// El aviso de botones de las técnicas («BOOST!», BtlInput_TestSwitch y la orden 0x6F): con la dirección de la fila y
    /// RUSH mientras está abierto, flag 0x9C (+1/10 de daño); con otra dirección, nada. En las de disparos repetidos es
    /// BLAST, y la forma rápida no lo tiene.
    #[test]
    fn el_aviso_de_la_tecnica_suma_un_decimo() {
        use batalla::AvisoTec;
        let prueba = |tipo: i8, fila: u8, m: Entrada| {
            let mut s = Sim::new(false);
            s.log = false;
            s.b.fijado = true;
            s.b.ki = 100000.0;
            s.p.tec[0] = batalla::Tec { id: 0x12C, tipo, ki: 20000.0, dano: 6000, dano_guardia: 600, vel: 300.0,
                giro: 30.0, tiempo: 1.0, enfr: 1.0, pasos: 1, react: 3, golpes: 1, disparos: 3, aviso: fila,
                flags: 0x200,
                ..Default::default() };
            s.n(20, e());
            for t in 0..2 {
                s.frame(Entrada { carga: true, blast: true, blast_p: t == 0, ..e() });
            }
            s.n(5, e());
            assert_eq!(s.b.accion, Accion::Tecnica, "tipo {tipo} anim {:#x}", s.b.anim);
            let visto = s.b.aviso_tecnica(&s.p);
            s.n(3, m);
            s.n(3, e());
            let otra = s.b.dano_tecnica(&s.p.tec[0], 2, false, true);
            (visto, s.b.tec_9c, otra, s.b.aviso_tecnica(&s.p), s.b.acepta_aviso)
        };
        let d = |sx: f32, sy: f32| Entrada { sx, sy, rush: true, ..e() };
        for tipo in [0i8, 1, 7, 9, 4, 6, 10, 8] {
            let r = prueba(tipo, 1, d(0.0, -1.0));
            assert_eq!(r, (Some(AvisoTec::Direccion(0)), true, 6600, None, true), "tipo {tipo}");
        }
        assert_eq!(prueba(0, 2, d(0.0, 1.0)).1, true);
        assert_eq!(prueba(0, 12, d(-1.0, 0.0)).1, true);
        assert_eq!(prueba(0, 11, d(1.0, 0.0)).1, true);
        let mal = prueba(0, 11, d(-1.0, 0.0));
        assert_eq!(mal, (Some(AvisoTec::Direccion(3)), false, 6000, Some(AvisoTec::Direccion(3)), false));
        // la dirección sola o RUSH solo no valen
        assert!(!prueba(0, 1, Entrada { sy: -1.0, ..e() }).1 && !prueba(0, 1, d(0.0, 0.0)).1);
        let r = prueba(3, 14, Entrada { blast: true, blast_p: true, ..e() });
        assert_eq!((r.0, r.1, r.2), (Some(AvisoTec::Blast), true, 6600));
        assert_eq!(prueba(2, 14, e()).0, Some(AvisoTec::Soltar));
    }

    #[test]
    fn con_una_sola_transformacion_cualquier_direccion_la_usa() {
        // BtlAct_CheckTransformInput (btl_act_j.c): con una sola ranura (BtlParam_CountSlots == 1) se usa la de siempre
        for (sx, sy) in [(1.0, 0.0), (0.0, -1.0), (-1.0, 0.0), (0.0, 0.0)] {
            let mut s = Sim::new(false);
            s.log = false;
            s.b.cambios = otra_forma(0);
            s.n(1, Entrada { transformar_p: true, sx, sy, ..Entrada::default() });
            assert_eq!(s.b.accion, batalla::Accion::Transformacion, "stick ({}, {})", sx, sy);
        }
    }

    #[test]
    fn la_transformacion_corta_el_giro_en_curso() {
        // BtlAct_TransformA fase 0: BtlMove_SetHeading(chr, pose->rot.y, 0): el rumbo pasa a ser el del modelo
        let mut s = Sim::new(false);
        s.log = false;
        s.b.cambios = otra_forma(0);
        s.b.yaw = 0.3;
        s.b.rumbo = 2.0;
        s.n(1, Entrada { transformar_p: true, ..Entrada::default() });
        assert_eq!(s.b.accion, batalla::Accion::Transformacion);
        assert!((s.b.rumbo - s.b.yaw).abs() < 1e-6, "rumbo {} yaw {}", s.b.rumbo, s.b.yaw);
    }

    /// La transformación solo gasta Blast (BtlMember_SubBlast): ni el ki ni la barra de Max Power, que además se para (flag 0xBB).
    #[test]
    fn la_transformacion_no_gasta_ki_ni_max_power() {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.cambios = otra_forma(100000);
        (s.b.ki, s.b.blast, s.b.max_power, s.b.potenciado) = (batalla::KI_MAX, 300000, 20000, true);
        s.n(1, Entrada { transformar_p: true, ..Entrada::default() });
        assert_eq!(s.b.accion, batalla::Accion::Transformacion);
        let barra = s.b.max_power;
        let mut pasos = 0;
        while s.b.accion == batalla::Accion::Transformacion && pasos < 600 {
            assert_eq!((s.b.ki, s.b.potenciado), (batalla::KI_MAX, true));
            assert!(barra - s.b.max_power <= 100, "{} de {barra}", s.b.max_power);
            s.frame(Entrada::default());
            pasos += 1;
        }
        assert!(pasos > 10 && pasos < 600 && s.b.blast < 300000, "{pasos} {}", s.b.blast);
    }

    #[test]
    fn el_final_de_la_transformacion_funde_hacia_neutral() {
        // BtlAct_NeutralHandler entra con BtlAnim_Play(chr, idle, 0.15f): no se pide el fundido 0 de la transformación
        let mut s = Sim::new(false);
        s.log = false;
        s.b.cambios = otra_forma(0);
        s.n(1, Entrada { transformar_p: true, ..Entrada::default() });
        assert_eq!(s.b.accion, batalla::Accion::Transformacion);
        let mut visto = false;
        for _ in 0..600 {
            crate::anim::tomar_fundido();
            let antes = s.b.accion;
            s.frame(Entrada::default());
            if antes == batalla::Accion::Transformacion && s.b.accion == batalla::Accion::Neutral {
                assert_ne!(crate::anim::tomar_fundido(), 0.0);
                visto = true;
                break;
            }
        }
        assert!(visto, "la transformación no volvió a neutral");
    }

    #[test]
    fn la_transformacion_sigue_los_tiempos_y_las_voces_del_juego() {
        // medido en el juego original (Goku (Mid) a Super Saiyan): el cierre empieza 71 actualizaciones después: 39 de arranque (aquí,
        // 11) y las demás esperando al disco. Así van las grabaciones del laboratorio (`tr_esperas`)
        let mut s = Sim::new(false);
        s.log = false;
        s.b.tr_esperas = [61, 0];
        s.b.cambios = otra_forma(0);
        s.n(1, Entrada { transformar_p: true, ..Entrada::default() });
        assert!(s.b.aura_apagada());
        let (mut n, mut grito, mut frase, mut suelta) = (0, None, None, None);
        while s.b.accion == batalla::Accion::Transformacion && n < 600 {
            if s.b.tr_voz & 1 != 0 { assert!(grito.replace(n).is_none()); }
            if s.b.tr_voz & 2 != 0 { assert!(frase.replace(n).is_none()); }
            if !s.b.tr_empuja() && suelta.is_none() { suelta = Some(n); }
            n += 1;
            s.frame(Entrada::default());
        }
        assert!(grito.unwrap() <= 2, "{:?}", grito);
        assert!((142..=146).contains(&frase.unwrap()), "{:?}", frase);
        assert!((142..=146).contains(&suelta.unwrap()), "{:?}", suelta);
        assert!(!s.b.aura_apagada() && s.b.tr_voz == 0);
    }

    #[test]
    fn la_transformacion_es_corta_y_espera_a_la_forma() {
        // petición del usuario (29-12-2026): sin la espera del disco y a 1,5 veces. (cuándo empieza el cierre, cuándo acaba)
        let dura = |leida: usize| {
            let mut s = Sim::new(false);
            s.log = false;
            s.b.cambios = otra_forma(0);
            s.b.tr_listo = false;
            s.n(1, Entrada { transformar_p: true, ..Entrada::default() });
            let (mut n, mut frase) = (0, None);
            while s.b.accion == batalla::Accion::Transformacion && n < 600 {
                s.b.tr_listo = n >= leida;
                if s.b.tr_voz & 2 != 0 { assert!(frase.replace(n).is_none()); }
                n += 1;
                s.frame(Entrada::default());
            }
            (frase.unwrap(), n)
        };
        let (corta, larga) = (dura(0), dura(120));
        println!("{corta:?} {larga:?}");
        assert!(corta.0 < 71 && corta.1 < 160, "{corta:?}");
        assert!((120..=126).contains(&larga.0) && larga.1 - larga.0 <= corta.1 - corta.0 + 2, "{larga:?}");
    }

    #[test]
    fn un_corte_empieza_con_los_nodos_de_la_animacion_nueva() {
        // ChrCam_StartCut va después de muestrear la animación: el bucle principal da los nodos antes de la cámara
        let ojo = |nodos: Option<[Option<[f32; 3]>; 4]>| {
            let mut s = Sim::new(false);
            s.log = false;
            s.n(20, Entrada::default());
            let def = crate::camara_juego::CorteDef { yaw: 180.0, dist: 0.4, segundos: 0.6, fcorte: 1,
                ..crate::camara_juego::CorteDef::VACIO };
            s.b.cam.corte(def, 0.0, None);
            assert!(s.b.cam.nodos_corte().is_some());
            if let Some(n) = nodos { s.b.cam.dar_nodos(n); }
            s.frame(Entrada::default());
            assert!(s.b.cam.nodos_corte().is_none(), "el corte no ha empezado");
            s.b.cam.ojo
        };
        let (sin, con) = (ojo(None), ojo(Some([Some([0.0, -20.0, 0.0]); 4])));
        let abajo = ojo(Some([Some([0.0, -14.0, 0.0]); 4]));
        assert_ne!(sin, con);
        // 6 unidades del juego más arriba = 0.6 en el mundo del port
        assert!((con[1] - abajo[1] - 0.6).abs() < 1e-3, "{:?} {:?}", con, abajo);
    }

    #[test]
    fn recolocar_hace_saltar_la_camara_a_un_corte_sin_snap() {
        // el corte 6 de Super Saiyan tiene RATE y no SNAP; el salto lo pide BtlChar_Place
        let mut s = Sim::new(false);
        s.log = false;
        s.n(20, Entrada::default());
        let corte = crate::camara_juego::CorteDef { yaw: 97.0, pitch: -30.0, dist: 1.4, segundos: 0.7, fcorte: 0xDC,
            fdef: 0x15, ..crate::camara_juego::CorteDef::VACIO };
        s.b.cam.recolocar(s.b.yaw);
        s.b.cam.corte(corte, 0.0, None);
        s.frame(Entrada::default());
        let ojo = s.b.cam.ojo;
        s.frame(Entrada::default());
        let d: f32 = (0..3).map(|i| (s.b.cam.ojo[i] - ojo[i]).powi(2)).sum::<f32>().sqrt();
        assert!(d < 0.05, "la cámara seguía en camino: {}", d);
    }

    #[test]
    fn la_capa_3_multiplica_el_fondo_como_el_gs() {
        // Cd × (1 + As) contra lo que hace el GE: Cd × (1 + Cs) por pasada, Cs = el gris de la paleta
        for a in [0.0, 16.0, 64.0, 100.0, 128.0, 200.0, 255.0] {
            for max in [74, 128, 154, 224] {
                let n = ptcl::pasadas_multiplica(a, max);
                for tex in (0..=max).step_by(7) {
                    let ge = (1.0 + ptcl::gris_multiplica(a, tex, n) as f32 / 255.0).powi(n as i32);
                    let gs = 1.0 + (a * tex as f32 / 128.0).min(255.0) / 128.0;
                    assert!((ge - gs).abs() < 0.02, "{} {}/{}: {} {}", a, tex, max, ge, gs);
                }
            }
        }
        assert_eq!([0.0, 64.0, 255.0].map(|a| ptcl::pasadas_multiplica(a, 224)), [0, 1, 2]);
    }

    #[test]
    fn la_capa_3_de_particulas_y_sprites_es_la_del_gs() {
        // paleta BT3T (alfa doblado) y alfa en el vértice contra Cd × (1 + At × Af / 128 / 128), hasta As = 1
        for af in (0..=255u32).step_by(15) {
            for at in (0..=128u32).step_by(8) {
                let v = ptcl::color_capa(3, 0, af as f32)[0] & 0xff;
                let ge = (ptcl::gris_capa3((at * 2).min(255)) as f32 / 255.0 * v as f32 / 255.0 * 2.0).min(1.0);
                let gs = (at as f32 * af as f32 / 16384.0).min(1.0);
                assert!((ge - gs).abs() < 0.02, "{} {}: {} {}", af, at, ge, gs);
            }
        }
    }

    #[test]
    fn un_cuadro_que_atraviesa_la_camara_se_recorta_como_drawaxispolys() {
        // cámara del port en el origen mirando a -z, 90 grados, cerca 0.1 y lejos 100 (columnas)
        let (n, f) = (0.1f32, 100.0f32);
        let pv = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, -(f + n) / (f - n), -1.0],
            [0.0, 0.0, -2.0 * f * n / (f - n), 0.0]];
        let uv = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
        let tris = [[0, 1, 2], [1, 2, 3]];
        let mut out = [([0.0f32; 3], [0.0f32; 2]); 36];
        // coordenadas del juego: delante = +z. A la vista: intacto
        let dentro = [[-5.0, 5.0, 50.0], [5.0, 5.0, 50.0], [-5.0, -5.0, 50.0], [5.0, -5.0, 50.0]];
        assert!(dentro.iter().all(|v| ptcl::proyectable(&pv, v)));
        assert_eq!(ptcl::recortar_cuadro(&pv, &dentro, &uv, tris, &mut out), 6);
        assert_eq!(out[5].0, dentro[3]);
        // detrás: nada
        let detras = dentro.map(|v| [v[0], v[1], -50.0]);
        assert_eq!(ptcl::recortar_cuadro(&pv, &detras, &uv, tris, &mut out), 0);
        // un rayo que pasa de delante a detrás: queda lo que se ve, con la uv de su sitio
        let rayo = [[-5.0, -8.0, 50.0], [5.0, -8.0, 50.0], [-5.0, -8.0, -50.0], [5.0, -8.0, -50.0]];
        assert!(!rayo.iter().all(|v| ptcl::proyectable(&pv, v)));
        let k = ptcl::recortar_cuadro(&pv, &rayo, &uv, tris, &mut out);
        assert!(k >= 6 && k % 3 == 0 && k <= 36, "{}", k);
        for (p, t) in &out[..k] {
            let m = ptcl::MARGEN_RECORTE * p[2] + 0.01;
            assert!(p[2] > 0.9 && p[0].abs() <= m && p[1].abs() <= m, "{:?}", p);
            assert!((t[0] - (p[0] + 5.0) / 10.0).abs() < 1e-3 && (t[1] - (50.0 - p[2]) / 100.0).abs() < 1e-3);
        }
        assert!(out[..k].iter().any(|(p, _)| p[2] < 8.1));
    }

    #[test]
    fn el_codigo_de_la_textura_dice_casilla_y_peso() {
        use brillo::*;
        // el Super Saiyan de Goku (c4): casillas y pesos del disco
        let (mut cas, mut pes) = ([255u8; TEX], [0u8; TEX]);
        for (i, (c, p)) in [(1, 60), (2, 60), (6, 60), (3, 60), (5, 30), (4, 30), (8, 30), (7, 30), (0, 30), (10, 60), (12, 0),
            (11, 100), (13, 60), (9, 60), (9, 60)].into_iter().enumerate() {
            (cas[i], pes[i]) = (c, p);
        }
        let t = Texturas::nuevas(&cas, &pes, 15);
        let mut n = Niveles::nuevo();
        assert!(!n.hay());
        n.reservar(&t, None);
        assert!(n.hay());
        let cod: Vec<u8> = (0..15).map(|i| n.codigo(&t, i, pes[i], false)).collect();
        for (i, j) in (0..15).flat_map(|i| (0..15).map(move |j| (i, j))) {
            // misma casilla, mismo código; distinta, distinto
            assert_eq!(cod[i] == cod[j], cas[i] == cas[j], "{} {}", i, j);
        }
        for lado in 0..2 {
            let o = celshading::alfa_objeto(lado) as i32;
            for i in 0..15 {
                let a = alfa(lado, cod[i]) as i32;
                // la silueta lo reconoce, y deja de reconocerlo con la marca de la línea; el orden con los demás no cambia
                assert_eq!((a & MASCARA_SIN_NIVEL, a & MASCARA_OBJETO, a & 1), (o, o, 0));
                assert_ne!((a + 1) & MASCARA_SIN_NIVEL, o);
                for b in cod.iter().map(|&c| alfa(lado, c) as i32) {
                    assert_eq!(b + 1 < a, b < a);
                }
                // la prueba de cada peso coge sus píxeles, marcados o no, y solo los suyos
                for (l, (c, m, p)) in (0..2).flat_map(|l| n.usados().map(move |u| (l, u))) {
                    for a in [a, a + 1] {
                        assert_eq!(a & m == alfa(l, c) as i32 & m, l == lado && p == pes[i]);
                    }
                }
            }
        }
        assert_eq!(n.usados().map(|u| u.2).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>(), [30, 60, 100]);
        // el partner no quita códigos: usa los del mismo peso, los que quedan o los del más parecido
        n.reservar(&t, None);
        assert_eq!(n.codigo(&t, 0, 60, false), cod[0]);
        for p in 1..30 {
            assert!(n.codigo(&t, 3, p, false) < 32);
        }
        assert_eq!(cod, (0..15).map(|i| n.codigo(&t, i, pes[i], false)).collect::<Vec<_>>());
        // todo con un peso: sigue habiendo un código por casilla
        let mut n = Niveles::nuevo();
        n.reservar(&t, Some(RESPLANDOR));
        let uno: std::collections::BTreeSet<u8> = (0..15).map(|i| n.codigo(&t, i, RESPLANDOR, true)).collect();
        assert_eq!((uno.len(), n.usados().count()), (14, 1));
    }

    #[test]
    fn la_caja_de_pantalla_cubre_sus_vertices() {
        use celshading::*;
        // proyección de 60 grados y un hueso girado, a varias distancias y lados
        let p = [[0.98, 0.0, 0.0, 0.0], [0.0, 1.73, 0.0, 0.0], [0.0, 0.0, -1.0, -1.0], [0.0, 0.0, -1.0, 0.0]];
        let (c, h) = ([0.3f32, -0.2, 0.5], [1.0f32, 0.4, 0.7]);
        for (x, z, g) in [(0.0f32, -9.0f32, 0.3f32), (4.0, -6.0, 1.1), (-5.0, -7.0, 2.5), (0.0, -30.0, 4.0)] {
            let (s, k) = g.sin_cos();
            let hueso = [[k, 0.0, -s, 0.0], [0.0, 1.0, 0.0, 0.0], [s, 0.0, k, 0.0], [x, 0.5, z, 1.0]];
            let f = filas(&p, &hueso);
            let r = caja_pantalla(&f, c, h).unwrap();
            let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
            for e in 0..8 {
                let v: [f32; 3] = std::array::from_fn(|i| c[i] + if e >> i & 1 == 0 { h[i] } else { -h[i] });
                let q: Vec<f32> = f.iter().map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2] + r[3]).collect();
                let xy = [240.0 + 240.0 * q[0] / q[2], 136.0 - 136.0 * q[1] / q[2]];
                assert!(xy[0] >= r[0] - 0.01 && xy[0] <= r[2] + 0.01 && xy[1] >= r[1] - 0.01 && xy[1] <= r[3] + 0.01, "{:?} {:?}", xy, r);
                for i in 0..2 {
                    (lo[i], hi[i]) = (lo[i].min(xy[i]), hi[i].max(xy[i]));
                }
            }
            // y no se pasa mucho
            assert!((r[2] - r[0]) < (hi[0] - lo[0]) * 1.35 && (r[3] - r[1]) < (hi[1] - lo[1]) * 1.35, "{:?} {:?} {:?}", r, lo, hi);
        }
        let cerca = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, -0.8, 1.0]];
        assert_eq!(caja_pantalla(&filas(&p, &cerca), c, h), None);
        assert_eq!(caja_a_rect([10.6, -40.0, 90.2, 500.0], [0, 0, 80, 272]), Some([8, 0, 80, 272]));
        assert_eq!(caja_a_rect([90.0, 0.0, 95.0, 10.0], [0, 0, 80, 272]), None);
    }

    #[test]
    fn el_gris_y_la_zona_del_brillo() {
        use brillo::*;
        // cuatro muestras del gris dan peso / 0x80
        for peso in [10u8, 30, 60, 100, 127] {
            let k = (gris(peso, 4) & 0xff) as f32 * 4.0 / 255.0;
            assert!((k - peso as f32 / 128.0).abs() < 0.01, "{} {}", peso, k);
        }
        assert_eq!(zona([[100, 50, 200, 250], [10, 60, 40, 90]].into_iter(), 32), Some([0, 18, 232, 272]));
        assert_eq!(zona(core::iter::empty(), 32), None);
    }

    #[test]
    fn los_rayos_del_cuerpo_salen_y_se_apagan_como_eftbolt() {
        use rayos_cuerpo::*;
        assert!(con_rayos(0x0802_0004) && con_rayos(0x0902_0008) && !con_rayos(0x0802_0002));
        // ocho pares inventados: nodo A, nodo B, largo, avance, variación
        let mut t = Vec::new();
        for i in 0..8i32 {
            t.extend(i.to_le_bytes());
            t.extend((i + 1).to_le_bytes());
            for f in [4.0f32, 0.5, 0.4] {
                t.extend(f.to_le_bytes());
            }
        }
        let pares = ptcl::Blk(Box::leak(t.into_boxed_slice()));
        let nodo = |n: i32| Some([n as f32 * 0.5, -(n as f32), 0.3 * n as f32]);
        let mut az = ptcl::Azar(7);
        let mut c = Cuerpo::nuevo();
        let mut ctx = Ctx { nodo: &nodo, activo: true, altura: 19.35, aura: false, rafaga: false, resplandor: false, mas: false };
        let (mut vistos, mut tres) = (0, false);
        for k in 0..600 {
            c.paso(pares, &ctx, &mut az);
            let vivos = c.rayos.iter().filter(|r| r.vivo()).count();
            // sin ninguno vivo salen tres en el mismo paso, con su destello
            if k == 0 {
                assert_eq!((vivos, c.destellos.iter().filter(|d| d.vivo()).count()), (3, 3));
            }
            tres |= vivos > 3;
            for r in c.rayos.iter().filter(|r| r.vivo()) {
                assert!((3..=NUDOS).contains(&r.n));
                for n in &r.nudos[..r.n] {
                    vistos += n.visible() as u32;
                    assert!(n.alfa >= 0.0 && n.alfa <= 0.59 && n.ancho[0] >= 0.0 && n.ancho[0] < 3.0);
                    // cerca del cuerpo
                    assert!(n.pos.iter().all(|x| x.abs() < 60.0), "{:?}", n.pos);
                }
            }
        }
        assert!(vistos > 1000 && tres);
        // al perder la forma no salen más y los que hay se apagan (30 pasos como mucho, y uno para soltarlos)
        ctx.activo = false;
        for _ in 0..32 {
            c.paso(pares, &ctx, &mut az);
        }
        assert!(!c.hay());
    }

    #[test]
    fn el_resplandor_entra_se_llena_y_se_apaga_como_eftglow() {
        use resplandor::*;
        // configuración inventada: 10 pasos para entrar y salir, cuadros de 5 a 10 pasos de vida
        let mut b = vec![0u8; 0xA30];
        let mut f = |o: usize, x: f32| b[o..o + 4].copy_from_slice(&x.to_le_bytes());
        for (o, x) in [(0, 0.3), (4, 1.0), (8, 0.7), (0x1C, 5.0), (0x20, 5.0), (0x1A4, 1.0), (0x1A8, 10.0), (0x1AC, 10.0)] {
            f(o, x);
        }
        for o in (0x2C..0xB4).step_by(4) {
            f(o, 1.0);
        }
        for k in 0..4 {
            for (j, x) in [1.0, 0.0, 1.0, 0.5, 2.0, 0.5, 1.0, 0.0, 1.0, 0.2, 0.0, 0.0, 1.0, 1.0, 1.0].into_iter().enumerate() {
                f(0xB4 + k * 0x3C + j * 4, x);
            }
        }
        for i in 0..13 {
            f(0x1C0 + i * 16 + 4, -(i as f32));
            f(0x1C4 + i * 16 + 4, i as f32 * 0.5);
        }
        for i in 0..8 {
            f(0x290 + i * 16, if i % 2 == 0 { -1.0 } else { 1.0 });
            f(0x298 + i * 16, if i % 4 < 2 { 0.0 } else { 3.0 });
        }
        for n in 0..10 {
            for k in 0..4 {
                f(0x498 + n * 0x18 + k * 4, 1.0);
                f(0x580 + n * 0x10 + k * 4, 1.0);
            }
        }
        for o in (0x620..0xA30).step_by(4) {
            f(o, 100.0);
        }
        let c = Cfg(ptcl::Blk(Box::leak(b.into_boxed_slice())));
        let pf = Perfil::nuevo(&c);
        let nodo = |_: i32| Some([0.0, -10.0, 0.0]);
        let ctx = Ctx { nodo: &nodo, vel: [0.0, 0.0, 8.0], frente: [0.0, 0.0, 1.0], altura: 19.35, tipo: 5 };
        let (mut r, mut az) = (Resplandor::nuevo(), ptcl::Azar(3));
        let vivos = |r: &Resplandor| r.cuadros.iter().filter(|q| q.vivo).count();
        r.paso(&c, &pf, &ctx, None, false, &mut az);
        assert!(!r.activo());
        // al pedirlo salen 14 (y sus parejas) y entra en 10 pasos, sin pasar de los 70 cuadros
        for k in 1..=30 {
            r.paso(&c, &pf, &ctx, Some(1), false, &mut az);
            assert!(r.activo());
            assert!((r.alfa - (k as f32 * 0.1).min(1.0)).abs() < 1e-4);
            assert!((14..=70).contains(&vivos(&r)), "{}", vivos(&r));
        }
        assert!(vivos(&r) >= 40 && r.cuadros.iter().any(|q| q.vivo && q.pareja));
        for q in r.cuadros.iter().filter(|q| q.vivo) {
            assert!((ptcl::punto(q.dir, q.dir) - 1.0).abs() < 1e-3);
            assert!(r.esquinas(&c, q, [0.6, 0.0, 0.8]).iter().flatten().all(|x| x.is_finite() && x.abs() < 100.0));
        }
        // la estela va en contra del movimiento (+z)
        let z: f32 = r.cuadros.iter().filter(|q| q.vivo).map(|q| q.dir[2]).sum();
        assert!(z < 0.0, "{}", z);
        // al soltarlo no salen más y se apaga en 10 pasos
        for _ in 0..9 {
            r.paso(&c, &pf, &ctx, None, false, &mut az);
            assert!(r.activo());
        }
        for _ in 0..2 {
            r.paso(&c, &pf, &ctx, None, false, &mut az);
        }
        assert!(!r.activo() && vivos(&r) == 0);
        // la petición 5 lo quita en el acto
        r.paso(&c, &pf, &ctx, Some(3), false, &mut az);
        assert!(r.activo());
        r.paso(&c, &pf, &ctx, None, true, &mut az);
        assert!(!r.activo());
    }

    #[test]
    fn la_onda_de_pantalla_crece_y_se_apaga_como_scrwarp() {
        // ScrWarp_Spawn(pos, 0.6, 10, 50, 10, 0.4): 18 actualizaciones, la última la libera
        let mut o = onda_pantalla::Ondas::nuevo();
        assert!(!o.activas() && o.lanzar([0.0; 3], 0.6, 10.0, 50.0, 10.0, 0.4));
        assert!(o.malla(0).is_none());
        let centro = |_: [f32; 3]| Some([240.0, 136.0]);
        o.paso(&centro);
        let m = o.malla(0).unwrap();
        // el primer paso: radio 10 + 10, ancho 50; dirección 0 = -pi: hacia arriba (seno 0, coseno -1)
        let y = |r: f32| 136.0 - r * 272.0 / 448.0;
        assert!((m.uv[0][0][1] - y(20.0)).abs() < 0.01 && (m.uv[0][2][1] - y(70.0)).abs() < 0.01, "{:?}", m.uv[0]);
        assert_eq!(m.alfa, [16, 128, 16]);
        // los bordes no se desplazan; el medio, entre 0,3 y 0,7 del ancho
        for k in 0..onda_pantalla::DIRS {
            assert_eq!((m.xy[k][0], m.xy[k][2]), (m.uv[k][0], m.uv[k][2]));
        }
        assert!(m.xy[0][1][1] <= y(35.0) + 0.01 && m.xy[0][1][1] >= y(55.0) - 0.01, "{:?}", m.xy[0]);
        let mut n = 1;
        let mut ant = 20.0;
        loop {
            o.paso(&centro);
            let Some(m) = o.malla(0) else { break };
            n += 1;
            let r = (136.0 - m.uv[0][0][1]) * 448.0 / 272.0;
            assert!(r > ant);
            ant = r;
            if n == 17 { assert!(m.alfa[1] < 25, "{:?}", m.alfa); }
        }
        assert_eq!(n, 17);
        assert!(!o.activas());
        // fuera de la pantalla o detrás de la cámara no sale; solo caben diez
        assert!(o.lanzar([0.0; 3], 0.6, 10.0, 50.0, 10.0, 0.4));
        o.paso(&|_| None);
        assert!(!o.activas());
        assert_eq!((0..12).filter(|_| o.lanzar([0.0; 3], 0.6, 10.0, 50.0, 10.0, 0.4)).count(), 10);
    }

    #[test]
    fn la_cache_de_movimientos_distingue_el_archivo_del_jugador_y_el_del_rival() {
        // mismo id de movimiento en los dos archivos (jugador SSJ, rival forma base): claves distintas
        assert_ne!(cache_anim::clave(0, 0x2A), cache_anim::clave(1, 0x2A));
        assert_eq!(cache_anim::clave(1, 0x2A) & 0xFFFF, 0x2A);
        // cargar otro archivo en la ranura 0 vacía solo sus movimientos
        let mut ids = [cache_anim::clave(0, 3), cache_anim::clave(1, 3), cache_anim::clave(1, 7), usize::MAX];
        cache_anim::vaciar_archivo(&mut ids, 0);
        assert_eq!(ids, [usize::MAX, cache_anim::clave(1, 3), cache_anim::clave(1, 7), usize::MAX]);
    }

    // ---- línea de tiempo (efectos/linea_tiempo.rs: EftTechEvt, eft_k.c; EftShot_Start / GetLeadTime, eft_h.c)
    use linea_tiempo::{LineaTiempo, Def, START, FIRE, END, ABORT};

    fn tecnica(id: i16, kind: u8, sub: i8, vida: f32) -> Def {
        Def { id, kind, sub, vida, frames: [-1; 6] }
    }
    /// Pasos con atributos sintéticos: (paso, atributos); devuelve los eventos de cada paso y si había A7 tras él.
    fn correr(lt: &mut LineaTiempo, n: u32, attrs: &[(u32, u32)]) -> Vec<(u32, bool)> {
        (0..n).map(|k| {
            let a = attrs.iter().filter(|(p, _)| *p == k).map(|(_, a)| *a).fold(0, |x, y| x | y);
            let ev = lt.paso(a, false, true, false);
            (ev, lt.a7())
        }).collect()
    }

    #[test]
    fn adelantos_de_getleadtime() {
        assert_eq!(linea_tiempo::adelanto(&tecnica(0x1CE, 1, 0, 90.0)), 25); // 0.85 s
        assert_eq!(linea_tiempo::adelanto(&tecnica(0x1CE, 1, 5, 90.0)), 24); // 0.8 s
        assert_eq!(linea_tiempo::adelanto(&tecnica(0x2C5, 2, 0, 90.0)), 38); // Ultimate: 1.3 s, truncado (t13/09)
        assert_eq!(linea_tiempo::adelanto(&tecnica(0x2C5, 2, 5, 90.0)), 24);
        assert_eq!(linea_tiempo::adelanto(&tecnica(0x268, 2, 0, 90.0)), 20); // 0.7 s, truncado
        assert_eq!(linea_tiempo::adelanto(&tecnica(0x290, 2, 0, 90.0)), 0);
        assert_eq!(linea_tiempo::adelanto(&tecnica(0x41, 0, 0, 60.0)), 25); // skill
    }

    #[test]
    fn a7_tras_adelanto() {
        let mut lt = LineaTiempo::nuevo();
        lt.empezar(&tecnica(0x1CE, 1, 0, 90.0));
        let r = correr(&mut lt, 40, &[(10, 0x200)]);
        assert_eq!(r[10].0 & START, START);
        // START en el paso 10: el temporizador (25) baja en el dibujo de ese mismo paso; llega a 0 en el paso 34
        assert!(!r[33].1, "{:?}", r);
        assert!(r[34].1, "{:?}", r);
    }

    #[test]
    fn fin_tras_vida() {
        let mut lt = LineaTiempo::nuevo();
        lt.empezar(&tecnica(0x1CE, 1, 0, 90.0));
        let r = correr(&mut lt, 120, &[(5, 0x200), (20, 0x400)]);
        assert_eq!(r[20].0 & FIRE, FIRE);
        // fin = vida - 1 = 89, baja desde el dibujo del paso 20: 0 tras el dibujo del 108, END en el 109 y siguientes
        assert_eq!(r[108].0 & END, 0, "{:?}", &r[100..112]);
        assert_eq!(r[109].0 & END, END);
        assert_eq!(r[115].0 & END, END);
    }

    #[test]
    fn abortar() {
        let mut lt = LineaTiempo::nuevo();
        lt.empezar(&tecnica(0x1CE, 1, 0, 90.0));
        assert_eq!(lt.paso(0x200, false, true, false), START);
        assert_eq!(lt.paso(0, true, true, false), ABORT);
        assert!(!lt.activa());
        assert_eq!(lt.paso(0x400, false, true, false), 0);
        // salir de la técnica también aborta (técnica, no skill)
        lt.empezar(&tecnica(0x1CE, 1, 0, 90.0));
        assert_eq!(lt.paso(0, false, false, false), ABORT);
    }

    #[test]
    fn eventos_se_borran() {
        let mut lt = LineaTiempo::nuevo();
        lt.empezar(&tecnica(0x1CE, 1, 0, 90.0));
        assert_eq!(lt.paso(0x200 | 0x1000, false, true, false), START | 0x10);
        assert_eq!(lt.paso(0, false, true, false), 0);
        // END de la animación: evento y la línea de tiempo acaba
        assert_eq!(lt.paso(0x800, false, true, false), END);
        assert!(!lt.activa());
    }

    #[test]
    fn parado_no_avanza() {
        let mut lt = LineaTiempo::nuevo();
        lt.empezar(&tecnica(0x1CE, 1, 0, 90.0));
        lt.paso(0x200, false, true, false);
        for _ in 0..100 {
            assert_eq!(lt.paso(0x400, false, true, true), 0);
        }
        assert!(!lt.a7());
    }

    #[test]
    fn fotogramas_de_definicion() {
        // skill (kind 0) con tabla de fotogramas: START en el fotograma 3, FIRE en el 5 (los atributos 0x200 / 0x400
        // de la animación no cuentan)
        let mut lt = LineaTiempo::nuevo();
        lt.empezar(&Def { id: 0x41, kind: 0, sub: 0, vida: 60.0, frames: [3, 5, -1, -1, -1, -1] });
        let r = correr(&mut lt, 8, &[(0, 0x200), (1, 0x400)]);
        let ev: Vec<u32> = r.iter().map(|x| x.0).collect();
        assert_eq!(ev, vec![0, 0, 0, START, 0, FIRE, 0, 0]);
    }

    #[test]
    fn skill_acaba_al_salir() {
        // skill disparada: al salir de la skill, END (sin disparar sería ABORT)
        let mut lt = LineaTiempo::nuevo();
        lt.empezar(&tecnica(0x41, 0, 0, 60.0));
        lt.paso(0x400, false, true, false);
        assert_eq!(lt.paso(0, false, false, false), END);
        lt.empezar(&tecnica(0x41, 0, 0, 60.0));
        assert_eq!(lt.paso(0, false, false, false), ABORT);
    }

    #[test]
    fn parar_quita_el_end() {
        let mut lt = LineaTiempo::nuevo();
        lt.empezar(&tecnica(0x1CE, 1, 0, 2.0));
        lt.paso(0x200 | 0x400, false, true, false);
        let e = lt.paso(0, false, true, false);
        assert_eq!(e & END, END);
        lt.parar();
        assert_eq!(lt.eventos() & END, 0);
    }

    #[test]
    fn atributos_cruzados() {
        // eventos de la animación con fotograma en (anterior, actual] (BtlObjAnim_UpdateEvents)
        let ev = [(0x400u32, 15u16), (0x200, 3)];
        assert_eq!(linea_tiempo::atributos_entre(ev.iter().copied(), 14.0, 15.0), 0x400);
        assert_eq!(linea_tiempo::atributos_entre(ev.iter().copied(), 15.0, 16.0), 0);
        assert_eq!(linea_tiempo::atributos_entre(ev.iter().copied(), 1.0, 16.0), 0x600);
        // sin avanzar de fotograma: (actual - 1, actual]
        assert_eq!(linea_tiempo::atributos_entre(ev.iter().copied(), 15.2, 15.5), 0x400);
    }

    // ---- cinta (tipo 17: EftRibbon, eft_ab_c.c; EftEmit_SpawnType17, eft_h.c) con la del Kamehameha de Goku (Mid):
    // emisor 25 de c1_r2.bin, fase 1 (FIRE), fin 3 (al terminar), nodo 1 (hueco 1), OFFSET 7, unk14 0, rate 0
    // (sin vida propia), unk7 8 (final de 8 pasos); definición: tipo 0 (tira entre dos puntos), anchura [7, 7, 10].

    /// El Kamehameha de Goku (Mid) con la boca (hueco 1) en el nodo 7 = (0, -70, 0), dirección +z y escala 1.
    fn kame() -> Option<(emisor::Conjunto, emisor::Instancia, Box<emisor::Partes>)> {
        let arch = unsafe { emisor::cargar_ruta(&ruta("c1_r2.bin"), buf(256 * 1024)) }?;
        let c = emisor::Conjunto::leer(arch, 4, 1)?;
        let mut i = emisor::Instancia::nuevo();
        i.iniciar(&c);
        i.fijar_nodo(1, 7);
        Some((c, i, Box::new(emisor::Partes::nuevo())))
    }
    const BOCA: [f32; 3] = [0.0, -70.0, 0.0];
    fn nodo_kame(n: i32) -> Option<[f32; 3]> {
        Some([0.0, -10.0 * n as f32, 0.0])
    }
    /// Un paso del conjunto con la cabeza del rayo en `cabeza` y las fases de `mask` (bit 1 = FIRE).
    fn paso_kame(c: &emisor::Conjunto, i: &mut emisor::Instancia, p: &mut emisor::Partes, cabeza: [f32; 3], mask: u32,
        ending: bool) {
        let nada = |_n: i32| None;
        let ctx = emisor::Ctx { nodo: &nodo_kame, nodo_rival: &nada, escala: 1.0, cuerpo: [1.0; 2], rival_sin_ki: false, dir: [0.0, 0.0, 1.0], pos: cabeza };
        i.refrescar_nodos(&ctx);
        i.mask = mask;
        i.crear_partes(c, p, &ctx, ending, false, u32::MAX);
        p.paso();
    }
    fn puntos_cinta(p: &emisor::Partes) -> Vec<[f32; 3]> {
        let mut v = Vec::new();
        if let Some(h) = p.cinta.primera_viva() {
            p.cinta.puntos(h, &mut |q| v.push(q));
        }
        v
    }

    /// Con el FIRE la cinta nace en la boca + OFFSET × dir (EftEmit_SpawnType17: p = nodo + unk10 · escala · dir) y
    /// su otro extremo es el punto del emisor (la cabeza).
    #[test]
    fn cinta_nace_en_su_nodo() {
        let Some((c, mut i, mut p)) = kame() else { return };
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 2, false);
        let v = puntos_cinta(&p);
        assert_eq!(v.len(), 4, "{:?}", v); // distancia 0 / 60 + 4
        assert!(v.iter().all(|q| *q == [0.0, -70.0, 7.0]), "{:?}", v);
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, false);
        let v = puntos_cinta(&p);
        assert_eq!(v[0], [BOCA[0], BOCA[1], 7.0]);
        assert_eq!(*v.last().unwrap(), [0.0, -70.0, 300.0]);
    }

    /// Final de la cinta: SetFadeTime(unk7 = 8) deja fadeOutFrame = fadeOutTime = 8; tras el STOP cada
    /// actualización hace t = frame / 8 y frame -= 1, y la 8.ª (frame 1 -> 0) pone FADED_OUT y anchura 0; con
    /// fadeDelay (unk6) 0 la misma actualización la mata. El STOP llega con `ending` (fase de fin 3) en el paso del
    /// conjunto, antes de `Partes::paso`: viva tras 7 pasos contando ese, muerta tras el 8.º.
    #[test]
    fn cinta_dura_lo_del_juego() {
        let Some((c, mut i, mut p)) = kame() else { return };
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 100.0], 2, false);
        for _ in 0..20 {
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 100.0], 0, false);
        }
        assert_eq!(p.cinta.vivas(), 1);
        for k in 1..=8 {
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 100.0], 0, true);
            assert_eq!(p.cinta.vivas(), if k < 8 { 1 } else { 0 }, "paso {}", k);
        }
    }

    /// Con la cabeza avanzando en línea recta, la tira (tipo 0, EftRibbon_PlaceStrip) queda en esa recta: el primer
    /// punto en la boca, el último en la cabeza, en orden, y tantos puntos como distancia / 60 + 4 (hasta 32).
    #[test]
    fn cinta_sigue_la_cabeza() {
        let Some((c, mut i, mut p)) = kame() else { return };
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 7.0], 2, false);
        let mut maximo = 4usize;
        for k in 1..=40 {
            let z = 7.0 + 50.0 * k as f32;
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, z], 0, false);
            let v = puntos_cinta(&p);
            maximo = maximo.max(((z - 7.0) / 60.0 + 4.0) as usize).min(32);
            assert_eq!(v.len(), maximo, "paso {}", k);
            assert_eq!(v[0], [0.0, -70.0, 7.0]);
            assert_eq!(*v.last().unwrap(), [0.0, -70.0, z]);
            for w in v.windows(2) {
                assert!(w[0][0] == 0.0 && w[0][1] == -70.0 && w[0][2] <= w[1][2] + 1e-3, "paso {}: {:?}", k, v);
            }
        }
    }

    // ---- sprites de cara a la cámara (tipo 16: EftBill / EftLine, eft_z.c; EftEmit_SpawnType16, eft_h.c) con los del
    // Kamehameha de Goku (Mid): emisor 21 (fase 0 = START, fin 2 = FIRE, nodo 0, OFFSET 0, flag 0x20 delante;
    // definición: fundido de entrada 0,333 s y de salida 0,133 s, 150 × 150, pulso de tamaño) y emisor 22 (fase 1 =
    // FIRE, nodo 1, OFFSET 11,8).

    /// Con el FIRE el sprite del emisor 22 nace en la boca + OFFSET × dir (EftEmit_SpawnType16: p = nodo + unk10 ·
    /// escala · dir).
    #[test]
    fn billboard_nace_en_su_nodo() {
        let Some((c, mut i, mut p)) = kame() else { return };
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 1, false);
        assert!(i.handle(22).is_none());
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 2, false);
        let h = i.handle(22).expect("sprite del emisor 22");
        let q = p.sprite.pos(h);
        assert!((q[0] - 0.0).abs() < 1e-4 && (q[1] + 70.0).abs() < 1e-4 && (q[2] - 11.8).abs() < 1e-4, "{:?}", q);
    }

    /// Final del sprite del emisor 21: fadeOutLen = 0,133 × 30 = 3,99 pasos; tras el STOP (FIRE, fase de fin 2) cada
    /// actualización hace alfa *= fadeOut / 3,99 y fadeOut -= 1: 3,99 -> 2,99 -> 1,99 -> 0,99 -> -0,01; en la 4.ª
    /// fadeOut <= 0 pone alfa 0 y, con endDelay (unk6) 0, la misma actualización la mata (EftBill_Update).
    #[test]
    fn billboard_dura_lo_del_juego() {
        let Some((c, mut i, mut p)) = kame() else { return };
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 100.0], 1, false);
        for _ in 0..20 {
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 100.0], 0, false);
        }
        let h = i.handle(21).expect("sprite del emisor 21");
        assert!(p.sprite.vivo(h));
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 100.0], 2, false);
        for k in 2..=4 {
            assert!(p.sprite.vivo(h), "paso {}", k - 1);
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 100.0], 0, false);
        }
        assert!(!p.sprite.vivo(h));
    }

    /// Las cuatro esquinas del sprite (forma 0, EftGfx_DrawSprite / EftPrim_DrawQuadDepth: semilado = tamaño / 16
    /// en el mundo, en el plano de la vista, girado `angle`) equidistan del centro y su normal apunta al ojo.
    #[test]
    fn billboard_mira_al_ojo() {
        let Some((c, mut i, mut p)) = kame() else { return };
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 1, false);
        for _ in 0..15 {
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, false);
        }
        let h = i.handle(21).expect("sprite del emisor 21");
        let centro = p.sprite.pos(h);
        for ojo in [[200.0, -150.0, -400.0], [0.0, -70.0, -500.0], [-300.0, 50.0, 80.0]] {
            let (q, _) = p.sprite.esquinas(h, ojo, None).expect("esquinas");
            let d: Vec<f32> = q.iter().map(|v| ptcl::punto(ptcl::res(*v, centro), ptcl::res(*v, centro)).sqrt()).collect();
            assert!(d.iter().all(|x| (x - d[0]).abs() < 1e-3 * d[0] && *x > 0.0), "{:?}", d);
            let n = ptcl::norm(ptcl::cruz(ptcl::res(q[1], q[0]), ptcl::res(q[2], q[0])));
            let a = ptcl::norm(ptcl::res(ojo, centro));
            assert!(ptcl::punto(n, a).abs() > 0.999, "normal {:?} ojo {:?}", n, a);
        }
    }

    /// ptcl::ejes_pantalla: con la cámara del port mirando a -z (perspectiva de main.rs) la derecha de la pantalla es +x
    /// del juego y abajo +y; el sprite queda paralelo a la pantalla aunque su centro esté a un lado.
    #[test]
    fn sprite_paralelo_a_la_pantalla() {
        let f = 1.0 / (27.5f32.to_radians()).tan();
        let pv = [[f * 9.0 / 16.0, 0.0, 0.0, 0.0], [0.0, f, 0.0, 0.0], [0.0, 0.0, -1.0, -1.0], [0.0, 0.0, -0.4, 0.0]];
        let ejes = ptcl::ejes_pantalla(&pv);
        assert_eq!(ejes.map(|e| e.map(|x| (x * 1000.0).round())), [[1000.0, 0.0, 0.0], [0.0, 1000.0, 0.0]]);
        let Some((c, mut i, mut p)) = kame() else { return };
        for k in 0..16 {
            paso_kame(&c, &mut i, &mut p, [80.0, -70.0, 100.0], (k == 0) as u32, false);
        }
        let h = i.handle(21).expect("sprite del emisor 21");
        let (q, _) = p.sprite.esquinas(h, [0.0; 3], Some(ejes)).expect("esquinas");
        assert!(q.iter().all(|v| (v[2] - q[0][2]).abs() < 1e-3), "{:?}", q);
    }

    /// Emisor 19 (bola de carga del Kamehameha, paquete V000 de la entrada 47): retraso 3 (unk5) y después
    /// EftSprAnim_Step suma 2 · speed al fotograma antes del primer dibujo, así que tras k actualizaciones la capa 0
    /// está en el fotograma 2 · (k − 3). Sin EFT_SPR_LAYER_LOOP (flags 4: su loopCount -1 no cuenta) se queda en
    /// lastFrame = length − 1 = 119 y funde 2 pasos (fade 2); las cuatro capas acaban en la actualización 64 y la
    /// parte deja de dibujarse (EftSprAnim_IsPlaying 0, paquete sin bucle). A 30 está en la clave 1 (escala 1,5625).
    /// La capa 1 (rejilla 4x2, gridStep 1) muestra la celda (time >> 1) % 8 con time sin rebobinar.
    #[test]
    fn v000_fotograma_en_su_paso() {
        let Some((c, mut i, mut p)) = kame() else { return };
        let ojo = [0.0, -70.0, -500.0];
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 1, false);
        let h = i.handle(19).expect("parte animada del emisor 19");
        for _ in 2..=3 {
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, false);
        }
        assert!(!p.animado.visible(h), "visible durante el retraso");
        for k in 4..=63 {
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, false);
            assert!(p.animado.visible(h), "paso {}", k);
            let t = 2 * (k - 3);
            let q = p.animado.cuadro(h, 0, ojo).expect("capa 0");
            assert_eq!(q.frame, t.min(119), "paso {}", k);
            if t == 30 {
                assert!((q.escala[0] - 1.5625).abs() < 1e-5 && (q.escala[1] - 1.5625).abs() < 1e-5, "{:?}", q.escala);
            }
            let q1 = p.animado.cuadro(h, 1, ojo).expect("capa 1");
            assert_eq!(q1.celda as i32, (t >> 1) % 8, "paso {}", k);
        }
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, false);
        assert!(!p.animado.visible(h), "paso 64");
    }

    /// La parte animada nace en su nodo (EftEmit_SpawnType14: p = nodo + unk10 · escala · dir, unk10 = 0) y su capa
    /// de cara a la cámara (EFT_SPR_LAYER_BILLBOARD) tiene el centro en esa posición, las cuatro esquinas a la misma
    /// distancia y la normal hacia el ojo.
    #[test]
    fn animparte_nace_en_su_nodo() {
        let Some((c, mut i, mut p)) = kame() else { return };
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 1, false);
        let h = i.handle(19).expect("parte animada del emisor 19");
        assert_eq!(p.animado.pos(h), i.pos_hueco(0));
        for _ in 0..10 {
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, false);
        }
        let centro = p.animado.pos(h);
        for ojo in [[200.0, -150.0, -400.0], [0.0, -70.0, -500.0], [-300.0, 50.0, 80.0]] {
            let q = p.animado.cuadro(h, 0, ojo).expect("capa 0").esq;
            let m = ptcl::esc(ptcl::sum(ptcl::sum(q[0], q[1]), ptcl::sum(q[2], q[3])), 0.25);
            assert!(ptcl::punto(ptcl::res(m, centro), ptcl::res(m, centro)) < 1e-6, "{:?} {:?}", m, centro);
            let d: Vec<f32> = q.iter().map(|v| ptcl::punto(ptcl::res(*v, centro), ptcl::res(*v, centro)).sqrt()).collect();
            assert!(d.iter().all(|x| (x - d[0]).abs() < 1e-3 * d[0] && *x > 0.0), "{:?}", d);
            let n = ptcl::norm(ptcl::cruz(ptcl::res(q[1], q[0]), ptcl::res(q[2], q[0])));
            let a = ptcl::norm(ptcl::res(ojo, centro));
            assert!(ptcl::punto(n, a).abs() > 0.999, "normal {:?} ojo {:?}", n, a);
        }
    }

    /// Emisor 20 (destello del inicio, V000 de la entrada 48): sus capas no tienen bucle; la 0 (largo 30) termina
    /// en la actualización 15 (fotograma 30 >= 29, fade 0), así que EftSprAnim_IsPlaying da 0, se deja de dibujar y
    /// empieza el final: hold 0, fundido de 10 (unk7) y muerte cuando fade llega a 0, en la actualización 24.
    #[test]
    fn animparte_dura_lo_del_juego() {
        let Some((c, mut i, mut p)) = kame() else { return };
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 1, false);
        let h = i.handle(20).expect("parte animada del emisor 20");
        for k in 2..=14 {
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, false);
            assert!(p.animado.visible(h), "paso {}", k);
        }
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, false);
        assert!(!p.animado.visible(h) && p.animado.vivo(h), "paso 15");
        for k in 16..=23 {
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, false);
            assert!(p.animado.vivo(h), "paso {}", k);
        }
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, false);
        assert!(!p.animado.vivo(h), "paso 24");
    }

    /// El emisor 1 (tipo 2, rayos de la carga: unk10 0, nodo 0) pone la parte en el punto del emisor y el primer
    /// rayo (retraso 0) aparece en la primera actualización con su base en ese punto (esquinas 2 / 3 en y 0,01).
    #[test]
    fn rayos_nacen_en_su_nodo() {
        let Some((c, mut i, mut p)) = kame() else { return };
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 1, false);
        let h = i.handle(1).expect("rayos del emisor 1");
        assert_eq!(p.rayos.pos(h), i.pos_hueco(0));
        for _ in 0..10 {
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, false);
        }
        let q = p.rayos.cuadro(h, 0, [0.0, -70.0, -500.0]).expect("rayo 0");
        let base = ptcl::esc(ptcl::sum(q.esq[2], q.esq[3]), 0.5);
        let pos = p.rayos.pos(h);
        assert!(ptcl::punto(ptcl::res(base, pos), ptcl::res(base, pos)).sqrt() < 0.5, "{:?} {:?}", base, pos);
    }

    /// Final de los rayos del emisor 1: fase de fin 6, así que `ending` pide el STOP; espera unk6 = 3 y fundido unk7
    /// = 0 (EftRays_Update): la espera baja 3 -> 2 -> 1 -> 0 en las tres actualizaciones del STOP y la cuarta, con
    /// fadeTime 0, deja alfa 0 y fade <= 0: muerta.
    #[test]
    fn rayos_duran_lo_del_juego() {
        let Some((c, mut i, mut p)) = kame() else { return };
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 1, false);
        let h = i.handle(1).expect("rayos del emisor 1");
        for _ in 2..=10 {
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, false);
        }
        for k in 11..=13 {
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, true);
            assert!(p.rayos.vivo(h), "paso {}", k);
        }
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, true);
        assert!(!p.rayos.vivo(h), "paso 14");
    }

    /// Parpadeo de longitud (EftRaysDef.flags 2, EftRays_Step) con un rayo sintético: flickTime 0,25 s = 7,5 pasos,
    /// largos 1 y 2 sin parte aleatoria. flickT sube 1 por paso: tras 4 pasos len = 1 + 4 / 7,5; en el 8.º llega
    /// a 7,5 (len 2) y da la vuelta; baja 6,5 … 0,5 y en el 16.º llega a 0 (len 1).
    #[test]
    fn rayos_parpadean_en_su_periodo() {
        let mut d = vec![0u8; 0x4C0];
        let pf = |d: &mut Vec<u8>, o: usize, x: f32| d[o..o + 4].copy_from_slice(&x.to_le_bytes());
        for k in 0..3 {
            pf(&mut d, k * 16, 10.0);
            pf(&mut d, k * 16 + 4, 2.0);
            d[k * 16 + 12..k * 16 + 16].copy_from_slice(&[128, 128, 128, 128]);
        }
        for (o, x) in [(0x30, 1.0), (0x34, 0.0), (0x38, 2.0), (0x3C, 0.0), (0x40, 0.25), (0x44, 1.0), (0x48, 1.0),
            (0x4C, 1.0)] {
            pf(&mut d, o, x);
        }
        d[0x4B0..0x4B4].copy_from_slice(&1i32.to_le_bytes());
        d[0x4B4..0x4B8].copy_from_slice(&2i32.to_le_bytes());
        let def = ptcl::Blk(Box::leak(d.into_boxed_slice()));
        let mut p = Box::new(emisor::Partes::nuevo());
        let h = p.rayos.crear(&rayos::Arg { pos: [0.0; 3], tex: 0, life: 0.0, size: 1.0, def, hoja: 0 })
            .expect("rayos");
        for k in 1..=16 {
            p.paso();
            let l = p.rayos.largo(h, 0);
            match k {
                4 => assert!((l - (1.0 + 4.0 / 7.5)).abs() < 1e-5, "paso 4: {}", l),
                8 => assert!((l - 2.0).abs() < 1e-6, "paso 8: {}", l),
                16 => assert!((l - 1.0).abs() < 1e-6, "paso 16: {}", l),
                _ => assert!(l > 1.0 - 1e-6 && l < 2.0 + 1e-6, "paso {}: {}", k, l),
            }
        }
    }

    /// El emisor 27 (tipo 18, cadena del rayo: nodo 1 = la boca, unk10 = 10) nace en la boca + 10 × dir.
    #[test]
    fn cadena_nace_en_su_nodo() {
        let Some((c, mut i, mut p)) = kame() else { return };
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 2, false);
        let h = i.handle(27).expect("cadena del emisor 27");
        let q = p.cadena.pos(h);
        assert!((q[0] - BOCA[0]).abs() < 1e-4 && (q[1] - BOCA[1]).abs() < 1e-4 && (q[2] - 10.0).abs() < 1e-4, "{:?}", q);
    }

    /// Cada tira se dibuja como cuadros que comparten su borde con el siguiente (EftChain_DrawStrand: prevEnd) y
    /// cada nodo queda en el borde de su cuadro, entre sus dos esquinas (world ± side · anchura).
    #[test]
    fn cadena_une_sus_extremos() {
        let Some((c, mut i, mut p)) = kame() else { return };
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 2, false);
        let h = i.handle(27).expect("cadena del emisor 27");
        let ojo = [150.0, -120.0, -400.0];
        let mut vistos = 0;
        for _ in 0..12 {
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, false);
            for ch in 0..16 {
                let mut segs: Vec<([[f32; 3]; 4], [f32; 3], [f32; 3])> = Vec::new();
                p.cadena.tramos(h, ch, ojo, &mut |t| segs.push((t.esq, t.a, t.b)));
                for w in segs.windows(2) {
                    assert_eq!(w[0].0[2], w[1].0[0]);
                    assert_eq!(w[0].0[3], w[1].0[1]);
                    vistos += 1;
                }
                for (q, a, b) in &segs {
                    for (n, e0, e1) in [(a, q[0], q[1]), (b, q[2], q[3])] {
                        let (u, v) = (ptcl::res(e0, *n), ptcl::res(*n, e1));
                        let x = ptcl::cruz(u, v);
                        assert!(ptcl::punto(x, x).sqrt() < 1e-3 * (1.0 + ptcl::punto(u, u)), "{:?}", x);
                    }
                }
            }
        }
        assert!(vistos > 0, "ninguna tira de dos tramos");
    }

    /// Final de la cadena del emisor 27 (EftChain_Update / UpdateStrands): retraso unk5 = 4 y una cadena cada 2
    /// actualizaciones (spawnWait 0,0333 s = 1) desde la 5.ª: en las impares. Cada cadena vive 3..3,57 pasos con
    /// fadeOut 3, así que se libera 4 actualizaciones después de nacer. `ending` (fase de fin 3) en la 20 la para:
    /// con endWait unk6 = 10 sigue creando hasta la 29 (impar: la última), que se libera en la 33; esa misma
    /// actualización no queda ninguna y la parte muere.
    #[test]
    fn cadena_dura_lo_del_juego() {
        let Some((c, mut i, mut p)) = kame() else { return };
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 2, false);
        let h = i.handle(27).expect("cadena del emisor 27");
        for _ in 2..=19 {
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, false);
        }
        for k in 20..=32 {
            paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, true);
            assert!(p.cadena.vivo(h), "paso {}", k);
        }
        paso_kame(&c, &mut i, &mut p, [0.0, -70.0, 300.0], 0, true);
        assert!(!p.cadena.vivo(h), "paso 33");
    }

    // ---- ranuras y clase 0 (efectos/tecnicas.rs: EftShot, eft_g.c / eft_h.c; EftBlast, eft_j.c) con el Kamehameha
    // de Goku (Mid): ranura 2 de c1_param.bin (+0x600: id 0x1CE, 2 s, 400 ×10 km/h, escala 1, flags 0x4000009,
    // forma 1) y el conjunto de c1_r2.bin. Todos los huecos en el nodo 7 = la boca (0, -70, 0); el nodo 0x11 en
    // (0, -170, 0); apuntado +z.
    use tecnicas::{DefRanura, Ranuras};

    fn kame_ranuras() -> Option<(Box<Ranuras>, Box<emisor::Partes>, DefRanura)> {
        let arch = unsafe { emisor::cargar_ruta(&ruta("c1_r2.bin"), buf(256 * 1024)) }?;
        let c = emisor::Conjunto::leer(arch, 4, 1)?;
        let param = std::fs::read(format!("{}c1_param.bin", ASSETS)).ok()?;
        let mut d = DefRanura::de_super(&param, 2)?;
        d.nodos = [7; 6];
        let mut r = Box::new(Ranuras::nuevo());
        r.cargar(2, Some(c), &d);
        r.empezar(2, &d);
        Some((r, Box::new(emisor::Partes::nuevo()), d))
    }
    fn paso_r(r: &mut Ranuras, p: &mut emisor::Partes, atributos: u32, abortado: bool, parado: bool) {
        let nada = |_n: i32| None;
        let ctx = emisor::Ctx { nodo: &nodo_kame, nodo_rival: &nada, escala: 1.0, cuerpo: [1.0; 2], rival_sin_ki: false, dir: [0.0, 0.0, 1.0],
            pos: [0.0; 3] };
        r.paso(atributos, abortado, parado, &ctx, p);
        if !parado {
            p.paso();
        }
    }
    /// Todas las habilidades (ranuras 0 y 1) de todos los personajes, cortadas en cada momento de su animación: diez segundos después no queda ni
    /// el efecto ni una partícula. `golpeado`: el corte es por recibir un golpe.
    #[test]
    fn una_habilidad_cortada_no_deja_nada() {
        let mut quedan = Vec::new();
        let mut vistas = 0;
        for c in 0..161 {
            let Ok(param) = std::fs::read(format!("{}c{}_param.bin", ASSETS, c)) else { continue };
            for ranura in 0..2u8 {
                let Some(arch) = (unsafe { emisor::cargar_ruta(&ruta(&format!("c{}_r{}.bin", c, ranura)), buf(256 * 1024)) }) else { continue };
                let Some(d) = DefRanura::de_skill(&param, ranura).filter(|d| d.clase >= 0) else { continue };
                vistas += 1;
                for golpeado in [false, true] {
                    // (cuándo sale el START, el FIRE y el corte; 999: nunca)
                    for (ini, sale, corta) in [(999, 999, 3), (2, 999, 3), (2, 999, 20), (2, 20, 20), (2, 20, 21), (2, 20, 22), (2, 20, 30), (2, 20, 60)] {
                        let conj = emisor::Conjunto::leer(arch, 4, 1).unwrap();
                        let mut r = Box::new(Ranuras::nuevo());
                        let mut p = Box::new(emisor::Partes::nuevo());
                        r.cargar(ranura, Some(conj), &d);
                        r.empezar(ranura, &d);
                        for k in 0..360 {
                            let a = if k == ini { 0x200 } else { 0 } | if k == sale { 0x400 } else { 0 };
                            r.golpeado = golpeado && k >= corta;
                            paso_r(&mut r, &mut p, if k >= corta { 0 } else { a }, k >= corta, false);
                        }
                        let n = (r.activas(), partes_vivas(&p) + p.quads.vivos() + p.enlace.vivos());
                        if n != (0, 0) {
                            quedan.push(format!("c{c} r{ranura} id {:#x} clase {} golpeado {golpeado} {ini}/{sale}/{corta}: {n:?}", d.id, d.clase));
                        }
                    }
                }
            }
        }
        println!("habilidades con efecto: {vistas}; dejan algo: {}", quedan.len());
        quedan.iter().for_each(|q| println!("  QUEDA {q}"));
        assert!(vistas == 0 || quedan.is_empty(), "{} casos", quedan.len());
    }

    /// START y FIRE: deja el rayo disparado (estado 1).
    fn disparar_r(r: &mut Ranuras, p: &mut emisor::Partes) {
        paso_r(r, p, 0x200, false, false);
        paso_r(r, p, 0x400, false, false);
    }

    #[test]
    fn ranura_de_super_kame() {
        let Ok(param) = std::fs::read(format!("{}c1_param.bin", ASSETS)) else { return };
        let d = DefRanura::de_super(&param, 2).unwrap();
        assert_eq!((d.id, d.kind, d.clase, d.forma, d.flags), (0x1CE, 1, 0, 1, 0x4000009));
        assert_eq!(d.vida, 60.0);
        assert!((d.velocidad - 400.0 * 10.0 * 1000.0 / 3600.0 / 30.0).abs() < 1e-4);
    }

    /// EftBlast_Update estado 0 con FIRE: origin = head = boca (EftEmitNodes.n[1][0], el hueco del FIRE).
    #[test]
    fn cabeza_nace_en_la_boca() {
        let Some((mut r, mut p, _)) = kame_ranuras() else { return };
        paso_r(&mut r, &mut p, 0x200, false, false);
        paso_r(&mut r, &mut p, 0x400, false, false);
        assert_eq!(r.cabeza(2), Some(BOCA));
    }

    /// Estado 1 un paso sin moverse; desde el 2, cada paso head += dir × speed.
    #[test]
    fn avanza_shotspeed() {
        let Some((mut r, mut p, d)) = kame_ranuras() else { return };
        disparar_r(&mut r, &mut p);
        paso_r(&mut r, &mut p, 0, false, false);
        assert_eq!(r.cabeza(2), Some(BOCA));
        for k in 1..=5 {
            paso_r(&mut r, &mut p, 0, false, false);
            let q = r.cabeza(2).unwrap();
            assert!((q[2] - d.velocidad * k as f32).abs() < 1e-3 && q[0] == 0.0 && q[1] == BOCA[1], "{} {:?}", k, q);
            // la cinta del emisor 25 va de la boca a la cabeza: lo que se ve acaba donde golpea
            assert_eq!(puntos_cinta(&p).last().copied(), Some(q), "{}", k);
        }
    }

    /// EftBlast_AddHit: radio = radius × EftEmit_GetTrailWidth, un registro por paso desde el disparo.
    #[test]
    fn radio_por_anchura_de_estela() {
        let Some((mut r, mut p, _)) = kame_ranuras() else { return };
        disparar_r(&mut r, &mut p);
        let mut anchos = Vec::new();
        for _ in 0..20 {
            paso_r(&mut r, &mut p, 0, false, false);
            let regs: Vec<_> = r.registros().collect();
            assert_eq!(regs.len(), 1);
            let esperado = r.radio_objeto(2).unwrap() * r.anchura_estela(2).unwrap();
            assert_eq!(regs[0].radio, esperado);
            assert!(regs[0].rayo && regs[0].boca == BOCA && regs[0].ranura == 2);
            anchos.push(regs[0].radio);
        }
        assert!(anchos.iter().all(|&a| a > 0.0), "{:?}", anchos);
    }

    /// END: flags 9, el temporizador cuenta desde ese paso; a timer >= life (EftEmit_GetEndFrames, 0 en el
    /// Kamehameha) se marca 2 y el paso siguiente la tarea muere (EftBlast_Term → 0xA8, kind 1). Una sola vez.
    #[test]
    fn a8_al_terminar() {
        let Some((mut r, mut p, _)) = kame_ranuras() else { return };
        let arch = unsafe { emisor::cargar_ruta(&ruta("c1_r2.bin"), buf(256 * 1024)) }.unwrap();
        let life = emisor::Conjunto::leer(arch, 4, 1).unwrap().end_frames() as i32;
        // el del Kamehameha vale 0: timer = 1 >= 0 ya en el paso del END; muere en el siguiente
        let n = life.max(1);
        disparar_r(&mut r, &mut p);
        for _ in 0..5 {
            paso_r(&mut r, &mut p, 0, false, false);
        }
        paso_r(&mut r, &mut p, 0x800, false, false);
        assert!(!r.a8());
        for k in 1..n {
            paso_r(&mut r, &mut p, 0, false, false);
            assert!(!r.a8(), "paso {} de {}", k, life);
        }
        paso_r(&mut r, &mut p, 0, false, false);
        assert!(r.a8(), "paso {}", n);
        assert!(!r.a8());
        assert_eq!(r.activas(), 0);
    }

    /// ABORT (el luchador sale de la técnica): flags 4 | 1, sin registros; muere el paso siguiente con 0xA8.
    #[test]
    fn abortar_empieza_el_final() {
        let Some((mut r, mut p, _)) = kame_ranuras() else { return };
        disparar_r(&mut r, &mut p);
        for _ in 0..4 {
            paso_r(&mut r, &mut p, 0, false, false);
        }
        paso_r(&mut r, &mut p, 0, true, false);
        assert_eq!(r.registros().count(), 0);
        assert!(!r.a8());
        paso_r(&mut r, &mut p, 0, true, false);
        assert!(r.a8());
        assert_eq!(r.activas(), 0);
    }

    /// Con `parado` (pausa / hit-stop, BtlScene_IsCharStopped) no cambia ni la cabeza ni el temporizador.
    #[test]
    fn efectos_parados_en_hitstop() {
        let Some((mut r, mut p, _)) = kame_ranuras() else { return };
        disparar_r(&mut r, &mut p);
        for _ in 0..3 {
            paso_r(&mut r, &mut p, 0, false, false);
        }
        let (q, t) = (r.cabeza(2), r.temporizador(2));
        for _ in 0..5 {
            paso_r(&mut r, &mut p, 0, false, true);
            assert_eq!((r.cabeza(2), r.temporizador(2)), (q, t));
            assert_eq!(r.registros().count(), 0);
        }
        paso_r(&mut r, &mut p, 0, false, false);
        assert_ne!(r.cabeza(2), q);
    }

    // ---- segundo nodo y clases 3..8 (efectos/clases.rs): los paquetes de cada personaje con sus eventos a mano

    /// La ranura `r` de `chara` empezada; None sin los archivos.
    fn ranura_de(chara: u32, r: u8) -> Option<(Box<Ranuras>, Box<emisor::Partes>, DefRanura)> {
        let arch = unsafe { emisor::cargar_ruta(&ruta(&format!("c{}_r{}.bin", chara, r)), buf(256 * 1024)) }?;
        let c = emisor::Conjunto::leer(arch, 4, 1)?;
        let param = std::fs::read(format!("{}c{}_param.bin", ASSETS, chara)).ok()?;
        let mut d = DefRanura::de_super(&param, r)?;
        d.nodos = [7; 6];
        let mut x = Box::new(Ranuras::nuevo());
        x.cargar(r, Some(c), &d);
        x.empezar(r, &d);
        Some((x, Box::new(emisor::Partes::nuevo()), d))
    }
    /// Un paso con el rival en (0, -70, 1000).
    fn paso_c(r: &mut Ranuras, p: &mut emisor::Partes, atributos: u32) {
        let rival = |_n: i32| Some([0.0, -70.0, 1000.0]);
        let ctx = emisor::Ctx { nodo: &nodo_kame, nodo_rival: &rival, escala: 1.0, cuerpo: [1.0; 2], rival_sin_ki: false, dir: [0.0, 0.0, 1.0], pos: [0.0; 3] };
        r.paso(atributos, false, false, &ctx, p);
        p.paso();
    }

    /// La Bomba de Espíritu, la bola espiritual de Yamcha y las demás de clase 9: tras el FIRE la bola sale de la mano a la velocidad de la
    /// técnica y acaba donde da. Antes se quedaba en la mano en las que traen un 0 en la cabecera (+0x2C).
    #[test]
    fn la_bola_de_clase_9_sale_de_la_mano() {
        let (mut vistas, mut goku, mut yamcha) = (0, false, false);
        for c in 0..161 {
            for ra in 2..=4 {
                let Some((mut r, mut p, d)) = ranura_de(c, ra) else { continue };
                if d.clase != 9 || d.flags & 2 != 0 || d.velocidad <= 0.0 {
                    continue;
                }
                paso_c(&mut r, &mut p, 0x200);
                paso_c(&mut r, &mut p, 0x400);
                let Some((q0, true)) = r.bola(ra) else { panic!("c{c}_r{ra}: no sale") };
                let mut lejos = 0.0f32;
                for _ in 0..6 {
                    paso_c(&mut r, &mut p, 0);
                    let Some((q, _)) = r.bola(ra) else { break };
                    lejos = lejos.max(((q[0] - q0[0]).powi(2) + (q[1] - q0[1]).powi(2) + (q[2] - q0[2]).powi(2)).sqrt());
                }
                assert!(lejos > 5.0, "c{c}_r{ra} (0x{:X}): la bola se queda en la mano ({lejos})", d.id);
                r.resultado(ra, tecnicas::Resultado::Escenario([1.0, 2.0, 3.0]));
                assert_eq!(r.bola(ra), Some(([1.0, 2.0, 3.0], false)));
                assert_eq!(r.tomar_impacto().is_some(), d.suelo >= 0);
                for _ in 0..200 {
                    paso_c(&mut r, &mut p, 0);
                }
                assert!(r.bola(ra).is_none(), "c{c}_r{ra}: no se apaga");
                vistas += 1;
                goku |= c == 0;
                yamcha |= c == 26;
            }
        }
        assert!(vistas == 0 || goku && yamcha, "{vistas}");
        println!("{vistas} tecnicas de clase 9");
    }

    /// EftShot_GetAttrPair (eft_g.c:1584).
    #[test]
    fn par_de_nodos_del_evento() {
        let r = Box::new(Ranuras::nuevo());
        assert_eq!(r.nodo_evento(2, 0x30000), (0x2D, 0x1F));
        assert_eq!(r.nodo_evento(2, 0x60000), (0x2D, 0x36));
        assert_eq!(r.nodo_evento(2, 0x50000), (0x36, 0x1F));
        assert_eq!(r.nodo_evento(2, 0x70000), (0x36, 0x36));
        assert_eq!(r.nodo_evento(2, 0x10000).1, -1);
    }

    /// 0x180 de Vegeta: con dos nodos en el START, cada emisor de la carga sale dos veces (una por mano).
    #[test]
    fn carga_en_las_dos_manos() {
        let vivos = |dos: bool| -> Option<usize> {
            let (mut r, mut p, _) = ranura_de(34, 3)?;
            r.poner_nodo(3, 0, (7, if dos { 7 } else { -1 }));
            paso_c(&mut r, &mut p, 0x200);
            Some((0..64).filter(|&h| p.ptcl.vivo(h)).count())
        };
        let (Some(una), Some(dos)) = (vivos(false), vivos(true)) else { return };
        assert!(una > 0 && dos == una * 2, "{} {}", una, dos);
    }

    /// 0x1F7 de Arale: la roca en la mano desde el START, después en la cabeza del disparo; al golpear acaba y se quita.
    #[test]
    fn objeto_del_disparo() {
        let Some((mut r, mut p, _)) = ranura_de(156, 2) else { return };
        let ver = |r: &Ranuras| {
            let mut v = None;
            r.dibujos(&mut |d| v = Some((d.que, d.pos)));
            v
        };
        assert!(ver(&r).is_none());
        paso_c(&mut r, &mut p, 0x200);
        assert_eq!(ver(&r), Some((clases::Que::Modelo, BOCA)));
        paso_c(&mut r, &mut p, 0x400);
        for _ in 0..4 {
            paso_c(&mut r, &mut p, 0);
        }
        assert_eq!(ver(&r).unwrap().1, r.cabeza(2).unwrap());
        assert!(r.cabeza(2).unwrap()[2] > 0.0);
        r.resultado(2, tecnicas::Resultado::Golpe([0.0, -70.0, 900.0]));
        paso_c(&mut r, &mut p, 0);
        assert!(ver(&r).is_none());
    }

    /// 0x157 de Krilin: seis discos en la mano (START y evento 0x40), cada FIRE suelta uno; el registro es de radio
    /// trailWidth × 3 y el golpe acaba el disco.
    #[test]
    fn discos_de_la_mano() {
        let Some((mut r, mut p, d)) = ranura_de(25, 4) else { return };
        assert_eq!((d.clase, d.disparos), (5, 6));
        paso_c(&mut r, &mut p, 0x200);
        assert_eq!((r.clases.discos_vivos(), r.clases.registros().count()), (1, 0));
        paso_c(&mut r, &mut p, 0x400);
        paso_c(&mut r, &mut p, 0);
        let g: Vec<_> = r.clases.registros().collect();
        assert_eq!(g.len(), 1);
        assert!((g[0].radio - 13.5).abs() < 1e-3 && g[0].serie & clases::SERIE0 != 0);
        r.resultado_disparo(g[0].serie, tecnicas::Resultado::Golpe(g[0].pos), false, false);
        paso_c(&mut r, &mut p, 0);
        assert_eq!(r.clases.discos_vivos(), 0);
        assert!(r.tomar_impacto().is_some());
    }

    /// 0x26D de Piccolo: 10 tandas de 2; los 20 llegan a su sitio alrededor del rival y levantan 0xA8; con el evento 0x40
    /// salen todos hacia él.
    #[test]
    fn anillo_alrededor_del_rival() {
        let Some((mut r, mut p, d)) = ranura_de(23, 4) else { return };
        assert_eq!((d.clase, d.disparos, d.rafaga), (4, 10, 2));
        paso_c(&mut r, &mut p, 0x200);
        for _ in 0..10 {
            paso_c(&mut r, &mut p, 0x400);
            paso_c(&mut r, &mut p, 0);
        }
        assert!((0..120).any(|_| {
            paso_c(&mut r, &mut p, 0);
            r.a8()
        }));
        let lejos = |r: &Ranuras| r.rafagas.registros().map(|g| {
            let v = ptcl::res(g.pos, [0.0, -70.0, 1000.0]);
            ptcl::punto(v, v).sqrt()
        }).fold(0.0f32, f32::max);
        assert!(r.rafagas.registros().count() == 20 && lejos(&r) > 30.0 && lejos(&r) < 120.0, "{}", lejos(&r));
        paso_c(&mut r, &mut p, 0x4000);
        for _ in 0..40 {
            paso_c(&mut r, &mut p, 0);
        }
        assert!(r.rafagas.registros().count() < 20 || lejos(&r) > 120.0);
    }

    /// 0x19F de Gero: el rayo barre un arco (la punta cambia de lado) y al golpear deja de registrar.
    #[test]
    fn barrido_del_rayo() {
        let Some((mut r, mut p, d)) = ranura_de(104, 3) else { return };
        assert_eq!(d.clase, 3);
        paso_c(&mut r, &mut p, 0x200);
        paso_c(&mut r, &mut p, 0x400);
        let mut xs = Vec::new();
        for _ in 0..16 {
            paso_c(&mut r, &mut p, 0);
            xs.extend(r.clases.registros().map(|g| g.pos[0]));
        }
        assert!(xs.iter().any(|x| *x < -10.0) && xs.iter().any(|x| *x > 10.0), "{:?}", xs);
        let s = r.clases.registros().next().unwrap().serie;
        r.resultado_disparo(s, tecnicas::Resultado::Golpe([0.0; 3]), false, false);
        paso_c(&mut r, &mut p, 0);
        assert_eq!(r.clases.registros().count(), 0);
    }

    /// 0x168 de Buu: al golpear, los tres anillos se quedan en el rival.
    #[test]
    fn anillos_en_el_rival() {
        let Some((mut r, mut p, d)) = ranura_de(115, 2) else { return };
        assert_eq!(d.clase, 8);
        paso_c(&mut r, &mut p, 0x200);
        paso_c(&mut r, &mut p, 0x400);
        for _ in 0..3 {
            paso_c(&mut r, &mut p, 0);
        }
        let s = r.clases.registros().next().unwrap().serie;
        r.resultado_disparo(s, tecnicas::Resultado::Golpe([0.0, -70.0, 1000.0]), false, false);
        paso_c(&mut r, &mut p, 0);
        paso_c(&mut r, &mut p, 0);
        let mut z = Vec::new();
        r.dibujos(&mut |d| {
            assert_eq!(d.que, clases::Que::Anillo);
            z.push(d.pos[2]);
        });
        assert_eq!(z, [1000.0; 3]);
    }

    // ---- unión con el combate (tarea 9): la técnica de Batalla con las ranuras, como main.rs. Sin animaciones, los
    // atributos se ponen a mano: START (0x200) al entrar en la carga (+1), FIRE (0x400) al entrar en el bucle de
    // disparo (+3: el rayo propio sale al final del +2, que no tiene evento en el simulador). Los nodos del luchador
    // están todos en el nodo 0x11 de la batalla (el pecho sin modelo: pos + altura × 0.6).
    use batalla::{Accion, Batalla};

    fn efe_sim(cargar: bool) -> Option<(Sim, Box<Ranuras>, Box<emisor::Partes>, DefRanura)> {
        let arch = unsafe { emisor::cargar_ruta(&ruta("c1_r2.bin"), buf(256 * 1024)) }?;
        let c = emisor::Conjunto::leer(arch, 4, 1)?;
        let param = std::fs::read(format!("{}c1_param.bin", ASSETS)).ok()?;
        let mut d = DefRanura::de_super(&param, 2)?;
        d.nodos = [0x11; 6];
        let mut r = Box::new(Ranuras::nuevo());
        if cargar {
            r.cargar(2, Some(c), &d);
        }
        let mut s = Sim::new(false);
        s.log = false;
        // el simulador no lee c1_param.bin desde las pruebas: la técnica de la ranura 2 con sus datos (+0x600)
        s.p.tec[0] = batalla::Tec { id: 0x1CE, tipo: 0, ki: 30000.0, dano: 1000, vel: 400.0, giro: 0.0, tiempo: 2.0,
            ..Default::default() };
        s.b.ki = 100000.0;
        s.b.fijado = true;
        s.n(20, Entrada::default());
        Some((s, r, Box::new(emisor::Partes::nuevo()), d))
    }
    /// Un cuadro de 60 Hz del combate y, uno de cada dos, el paso de 30 Hz de las ranuras (main.rs).
    fn cuadro_efe(s: &mut Sim, r: &mut Ranuras, p: &mut emisor::Partes, d: &DefRanura, e: Entrada, atr: &mut u32) {
        let antes = s.b.anim;
        s.frame(e);
        if let Some(batalla::Evento::Tecnica(n)) = s.b.evento {
            r.empezar(n, d);
        }
        let base = 0x105 + (s.b.ranura_tec().clamp(2, 4) - 2) * 0x22;
        if s.b.accion == Accion::Tecnica && s.b.anim != antes {
            if s.b.anim == base + 1 {
                *atr |= 0x200;
            }
            if s.b.anim == base + 3 {
                *atr |= 0x400;
            }
        }
        if s.t % 2 == 0 {
            let b: &Batalla = &s.b;
            let pecho = [b.pos[0] * 10.0, -(b.pos[1] + b.altura * 0.6) * 10.0, -b.pos[2] * 10.0];
            let nodo = move |_n: i32| Some(pecho);
            let nada = |_n: i32| None;
            let a = b.apunte();
            let ctx = emisor::Ctx { nodo: &nodo, nodo_rival: &nada, escala: 1.0, cuerpo: [1.0; 2], rival_sin_ki: false, dir: [a[0], -a[1], -a[2]],
                pos: pecho };
            let abortado = s.b.accion != Accion::Tecnica;
            let mut efe = s.b.efe;
            r.paso_con_batalla(&mut efe, s.b.ranura_tec() as u8, *atr, abortado, false, &ctx, p);
            s.b.efe = efe;
            p.paso();
            *atr = 0;
        }
    }
    #[allow(non_snake_case)]
    fn L_TRIANGULO() -> Entrada {
        Entrada { carga: true, blast: true, blast_p: true, ..Entrada::default() }
    }

    /// Con el paquete, la carga (+1) acaba cuando llega 0xA7: 25 actualizaciones desde el START (0.85 s) más las dos
    /// que tarda en verla el manejador (`EfeTec::espera`), y no tras una vuelta de la animación de carga.
    #[test]
    fn kamehameha_carga_hasta_a7() {
        // sin el mapa de colisiones que cargan otras pruebas en paralelo (como las demás con Sim)
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let Some((mut s, mut r, mut p, d)) = efe_sim(true) else { return };
        let mut atr = 0;
        let (mut k_carga, mut k_a7, mut k_disparo) = (None, None, None);
        for k in 0..400u32 {
            let e = if k < 2 { L_TRIANGULO() } else { Entrada::default() };
            cuadro_efe(&mut s, &mut r, &mut p, &d, e, &mut atr);
            let base = 0x105;
            if s.b.anim == base + 1 && k_carga.is_none() {
                k_carga = Some(k);
            }
            if s.b.efe.a7 && k_a7.is_none() {
                k_a7 = Some(k);
            }
            if s.b.anim == base + 2 && k_disparo.is_none() {
                k_disparo = Some(k);
            }
        }
        let (kc, ka, kd) = (k_carga.expect("carga"), k_a7.expect("0xA7"), k_disparo.expect("disparo"));
        assert_eq!(kd, ka, "carga {} a7 {} disparo {}", kc, ka, kd);
        assert!((48..=52).contains(&(ka - kc)), "carga {} a7 {}", kc, ka);
    }

    /// El rayo que golpea tiene el radio del efecto (1 × anchura de estela 11 = 1.1 en el port): disparo desde 30 m y,
    /// con el rayo ya en vuelo, el rival se aparta 1 m del eje: el rayo propio (0.22 + 0.45 del muñeco) pasa de largo y
    /// el del efecto (1.1 + 0.45) le da.
    #[test]
    fn kamehameha_golpe_con_radio_del_efecto() {
        // sin el mapa de colisiones que cargan otras pruebas en paralelo (como las demás con Sim)
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut golpes = [0, 0];
        for (i, con) in [false, true].into_iter().enumerate() {
            let Some((mut s, mut r, mut p, d)) = efe_sim(con) else { return };
            s.b.pos = [0.0, 0.0, 30.0];
            s.r.pos = [0.0, 0.0, 0.0];
            s.b.opp = s.r.pos;
            let mut atr = 0;
            let mut fuego = None;
            for k in 0..400u32 {
                let e = if k < 2 { L_TRIANGULO() } else { Entrada::default() };
                cuadro_efe(&mut s, &mut r, &mut p, &d, e, &mut atr);
                if fuego.is_none() && s.b.anim == 0x105 + 3 {
                    fuego = Some(k);
                }
                if fuego == Some(k.saturating_sub(4)) {
                    s.r.pos[0] += 1.0;
                }
                if matches!(s.b.evento, Some(batalla::Evento::ImpactoTec(..))) {
                    golpes[i] += 1;
                }
            }
            assert!(fuego.is_some());
        }
        assert_eq!(golpes, [0, 1], "sin efecto / con efecto");
    }

    /// La llama del cohete de Mr. Satan (y de los otros dos que la llevan): sale al volar, sigue mientras vuela y se va en el acto al dejarlo.
    #[test]
    fn el_propulsor_se_enciende_al_volar() {
        for c in [55, 152, 153] {
            let Some(a) = (unsafe { emisor::cargar_ruta(&ruta(&format!("c{c}_jet.bin")), buf(48 * 1024)) }) else { return };
            let mut q = propulsor::Propulsor::nuevo();
            (q.conj, q.chara) = (emisor::Conjunto::leer(a, 1, 1), c);
            assert!(q.conj.is_some() && propulsor::lleva(c) && !propulsor::lleva(56));
            let mut p = Box::new(emisor::Partes::nuevo());
            let nodo = |n: i32| Some([0.0, -10.0 - (n & 1) as f32, 0.0]);
            let nada = |_: i32| None;
            let ctx = emisor::Ctx { nodo: &nodo, nodo_rival: &nada, escala: 1.0, cuerpo: [1.0; 2], rival_sin_ki: false, dir: [0.0, 1.0, 0.0],
                pos: [0.0; 3] };
            let mut paso = |on: bool, p: &mut emisor::Partes| {
                q.paso(on, [1.0, 0.0, 0.0], &ctx, p);
                p.paso();
                (q.encendido(), p.ptcl.emisores_vivos() + p.sprite.vivos())
            };
            assert_eq!(paso(false, &mut p), (false, 0));
            let n: Vec<usize> = (0..60).map(|_| paso(true, &mut p).1).collect();
            assert!(n[2..].iter().all(|&x| x > 0), "c{c}: {n:?}");
            assert!(!paso(false, &mut p).0);
            let fin: Vec<usize> = (0..40).map(|_| paso(false, &mut p).1).collect();
            assert_eq!(fin[39], 0, "c{c}: {fin:?}");
        }
    }

    /// El rayo de una ranura con efecto lo dibuja el efecto original: sin el cilindro sustituto de escena.rs.
    #[test]
    fn rayo_con_efecto_sin_sustituto() {
        // sin el mapa de colisiones que cargan otras pruebas en paralelo (como las demás con Sim)
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut sustituto = [None, None];
        for (i, con) in [false, true].into_iter().enumerate() {
            let Some((mut s, mut r, mut p, d)) = efe_sim(con) else { return };
            let mut atr = 0;
            for k in 0..200u32 {
                let e = if k < 2 { L_TRIANGULO() } else { Entrada::default() };
                cuadro_efe(&mut s, &mut r, &mut p, &d, e, &mut atr);
                if let Some(q) = s.b.proyectiles.iter().flatten().find(|q| q.rayo) {
                    sustituto[i] = Some(s.b.dibujar_sustituto(q));
                    break;
                }
            }
        }
        assert_eq!(sustituto, [Some(true), Some(false)], "sin efecto / con efecto");
    }

    /// Transformación con el rayo vivo: después, ninguna instancia y ninguna parte.
    #[test]
    fn cambio_de_personaje_mata_efectos() {
        // sin el mapa de colisiones que cargan otras pruebas en paralelo (como las demás con Sim)
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let Some((mut s, mut r, mut p, d)) = efe_sim(true) else { return };
        let mut atr = 0;
        let mut visto = false;
        for k in 0..200u32 {
            let e = if k < 2 { L_TRIANGULO() } else { Entrada::default() };
            cuadro_efe(&mut s, &mut r, &mut p, &d, e, &mut atr);
            if s.b.efe.rayo.is_some() && p.cinta.primera_viva().is_some() {
                visto = true;
                break;
            }
        }
        assert!(visto, "el rayo no llegó a volar");
        r.cambiar_personaje(&mut p, 21);
        assert_eq!(r.activas(), 0);
        assert!(p.cinta.primera_viva().is_none());
        assert_eq!(p.cadena.vivos() + p.rayos.vivos() + p.animado.vivos() + p.sprite.vivos(), 0);
        assert_eq!(r.hay(), [false; 5]);
    }

    // ---- ki blasts (efectos/kiblast.rs: EftKiBlast, eft_r.c) con c1_kb.bin: lista 1 = r5[3] (tipo 0), lista 2 =
    // r5[4]. Nodos como el Kamehameha: el del evento en el 7 = (0, -70, 0), el 0x11 en (0, -170, 0); el rival en
    // (0, -170, 300) cuando está fijado.
    use kiblast::{KiBlasts, Lanzamiento};

    fn kb() -> Option<(Box<KiBlasts>, Box<emisor::Partes>)> {
        let arch = unsafe { emisor::cargar_ruta(&ruta("c1_kb.bin"), buf(256 * 1024)) }?;
        let mut k = Box::new(KiBlasts::nuevo());
        for l in 1..=2 {
            let c = emisor::Conjunto::leer(arch.anidado(l)?, 1, 10 + l as u8)?;
            k.cargar(l, Some(c));
        }
        Some((k, Box::new(emisor::Partes::nuevo())))
    }
    fn rival_kb(n: i32) -> Option<[f32; 3]> {
        (n == 0x11).then_some([0.0, -170.0, 300.0])
    }
    fn lanz_kb(hueco: u8, serie: u16, dir: [f32; 3]) -> Lanzamiento {
        // registro 0 de Goku (Mid): 4 s, radio 1; velocidad 30 unidades por paso, giro 0.1 rad por paso
        Lanzamiento { dir, nodo: 7, tipo: 0, vida: 120, velocidad: 30.0, giro: 0.1, radio: 1.0, hueco, serie,
            golpea: true, nivel: 0, paleta: 0 }
    }
    fn paso_kb(k: &mut KiBlasts, p: &mut emisor::Partes, fijado: bool, parado: bool) {
        let nada = |_n: i32| None;
        let riv: &dyn Fn(i32) -> Option<[f32; 3]> = if fijado { &rival_kb } else { &nada };
        let ctx = emisor::Ctx { nodo: &nodo_kame, nodo_rival: riv, escala: 1.0, cuerpo: [1.0; 2], rival_sin_ki: false, dir: [0.0, 0.0, 1.0],
            pos: [0.0; 3] };
        k.paso(parado, &ctx, p);
        if !parado {
            p.paso();
        }
    }
    fn disparar_kb(k: &mut KiBlasts, l: &Lanzamiento, fijado: bool) -> bool {
        let nada = |_n: i32| None;
        let riv: &dyn Fn(i32) -> Option<[f32; 3]> = if fijado { &rival_kb } else { &nada };
        let ctx = emisor::Ctx { nodo: &nodo_kame, nodo_rival: riv, escala: 1.0, cuerpo: [1.0; 2], rival_sin_ki: false, dir: [0.0, 0.0, 1.0],
            pos: [0.0; 3] };
        k.disparar(l, &ctx)
    }

    /// EftKiBlast_Init: la posición sale del nodo del evento y la "anterior" del nodo 0x11; el primer paso no se
    /// mueve y publica las dos esferas.
    #[test]
    fn kiblast_sale_del_nodo_del_evento() {
        let Some((mut k, mut p)) = kb() else { return };
        assert!(disparar_kb(&mut k, &lanz_kb(0, 1, [0.0, 0.0, 1.0]), false));
        paso_kb(&mut k, &mut p, false, false);
        let r = k.registros().next().expect("registro del primer paso");
        assert_eq!((r.hueco, r.serie, r.pos, r.prev), (0, 1, BOCA, [0.0, -170.0, 0.0]));
        assert!(r.radio > 0.0);
        paso_kb(&mut k, &mut p, false, false);
        let r = k.registros().next().unwrap();
        // prev se copia solo con MOVED (que pone este paso): sigue en el nodo 0x11
        assert_eq!((r.pos, r.prev), ([0.0, -70.0, 30.0], [0.0, -170.0, 0.0]));
        paso_kb(&mut k, &mut p, false, false);
        let r = k.registros().next().unwrap();
        assert_eq!((r.pos, r.prev), ([0.0, -70.0, 60.0], [0.0, -70.0, 30.0]));
    }

    /// Persigue (EftAim_Home) solo si el dueño estaba fijado al lanzar.
    #[test]
    fn kiblast_persigue_solo_si_fijado() {
        let mut q = [[0.0f32; 3]; 2];
        for (i, fijado) in [false, true].into_iter().enumerate() {
            let Some((mut k, mut p)) = kb() else { return };
            // en diagonal (+x, +z): el rival está en +z, por delante (EftAim_Home no persigue lo que queda a 90° o más)
            let s = core::f32::consts::FRAC_1_SQRT_2;
            disparar_kb(&mut k, &lanz_kb(0, 1, [s, 0.0, s]), fijado);
            for _ in 0..4 {
                paso_kb(&mut k, &mut p, fijado, false);
            }
            q[i] = k.registros().next().unwrap().pos;
        }
        assert!((q[0][0] - q[0][2]).abs() < 1e-3, "sin fijar va recto: {:?}", q[0]);
        assert!(q[1][2] > q[1][0] + 1.0, "fijado gira hacia el rival: {:?}", q[1]);
    }

    /// Con los efectos parados (pausa, hit-stop) no se mueve ni gasta vida.
    #[test]
    fn kiblast_parado_en_hitstop() {
        let Some((mut k, mut p)) = kb() else { return };
        disparar_kb(&mut k, &lanz_kb(0, 1, [0.0, 0.0, 1.0]), false);
        paso_kb(&mut k, &mut p, false, false);
        paso_kb(&mut k, &mut p, false, false);
        let antes = k.pos(0, 1).unwrap();
        for _ in 0..10 {
            paso_kb(&mut k, &mut p, false, true);
        }
        assert_eq!(k.pos(0, 1), Some(antes));
        paso_kb(&mut k, &mut p, false, false);
        assert_eq!(k.pos(0, 1).unwrap()[2], antes[2] + 30.0);
    }

    /// El primer Update ve la máscara 2 de EftKiBlast_Init (el PostUpdate que la borra va después): los emisores de
    /// la fase 1 del conjunto de la lista 1 (partículas, animado, cinta) nacen en el primer paso.
    #[test]
    fn kiblast_crea_partes_en_su_primer_paso() {
        let Some((mut k, mut p)) = kb() else { return };
        disparar_kb(&mut k, &lanz_kb(0, 1, [0.0, 0.0, 1.0]), false);
        paso_kb(&mut k, &mut p, false, false);
        assert!(p.animado.vivos() > 0, "animado (tipo 14)");
        assert!(p.cinta.vivas() > 0, "cinta (tipo 17)");
    }

    /// EftKiBlast_Fire: la lista del tipo 0 tiene 20 huecos; el 21.º se descarta sin romper nada.
    #[test]
    fn veinte_como_maximo() {
        let Some((mut k, mut p)) = kb() else { return };
        for g in 0..21u16 {
            let ok = disparar_kb(&mut k, &lanz_kb(0, g, [0.0, 0.0, 1.0]), false);
            assert_eq!(ok, g < 20, "{}", g);
        }
        assert_eq!(k.vivos(), 20);
        paso_kb(&mut k, &mut p, false, false);
        assert_eq!(k.registros().count(), 20);
    }

    /// Unido a la batalla: con el paquete, un ki blast hacia el rival a 10 m golpea una vez; el
    /// golpe sale del registro del efecto (hubo registro) y el efecto recibe el final (se para y acaba).
    #[test]
    fn kiblast_golpea_con_el_efecto() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut golpes = [0, 0];
        for (i, con) in [false, true].into_iter().enumerate() {
            let Some((mut k, mut p)) = kb() else { return };
            if !con {
                k.cargar(1, None);
                k.cargar(2, None);
            }
            let mut s = Sim::new(false);
            s.log = false;
            s.b.ki = 100000.0;
            s.b.fijado = true;
            s.b.pos = [0.0, 0.0, 10.0];
            s.r.pos = [0.0, 0.0, 0.0];
            s.b.opp = s.r.pos;
            s.n(20, Entrada::default());
            let mut registro = false;
            for t in 0..240u32 {
                let e = if t < 1 { Entrada { blast: true, blast_p: true, ..Entrada::default() } } else { Entrada::default() };
                s.frame(e);
                if matches!(s.b.evento, Some(batalla::Evento::Impacto(..))) {
                    golpes[i] += 1;
                }
                if s.t % 2 == 0 {
                    let b: &Batalla = &s.b;
                    let pecho = [b.pos[0] * 10.0, -(b.pos[1] + b.altura * 0.6) * 10.0, -b.pos[2] * 10.0];
                    let nodo = move |_n: i32| Some(pecho);
                    let r = s.r.pos;
                    let rival = move |n: i32| (n == 0x11).then_some([r[0] * 10.0, -(r[1] + 0.9) * 10.0, -r[2] * 10.0]);
                    let ctx = emisor::Ctx { nodo: &nodo, nodo_rival: &rival, escala: 1.0, cuerpo: [1.0; 2], rival_sin_ki: false, dir: [0.0, 0.0, 1.0],
                        pos: pecho };
                    let mut efe = s.b.efe;
                    k.paso_con_batalla(&mut efe, false, &ctx, &mut p);
                    registro |= efe.kb_reg.iter().any(|x| x.is_some());
                    s.b.efe = efe;
                    p.paso();
                }
            }
            assert_eq!(registro, con, "registro del efecto");
            if con {
                assert_eq!(k.vivos(), 0, "el efecto acabó tras el golpe");
            }
        }
        // sin el paquete el disparo propio puede fallar por la dispersión al azar (±0.2 en la dirección): no se mira
        assert!(golpes[0] <= 1, "sin efecto: {}", golpes[0]);
        assert_eq!(golpes[1], 1, "con efecto");
    }

    // ---- objeto, bombas y discos (efectos/kb_sueltos.rs)

    /// Un combate de prueba con el ki blast 0 del tipo `tipo` y los datos de su personaje; el rival a `dist` m. Devuelve
    /// por actualización: (los que hay, golpes hasta ahí, explosiones hasta ahí, trozos).
    fn suelto(tipo: u8, dist: f32, n: u32, (vel, tiempo): (f32, f32)) -> Vec<(Vec<(u8, [f32; 3], bool)>, u32, u32, usize)> {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::pruebas::poner_suelo();
        let mut k = Box::new(KiBlasts::nuevo());
        let mut p = Box::new(emisor::Partes::nuevo());
        k.sueltos.poner(0x3C);
        let mut s = Sim::new(false);
        s.log = false;
        s.p.kb_tipos[0].tipo = tipo;
        (s.p.kb_tipos[0].vel, s.p.kb_tipos[0].tiempo, s.p.kb_tipos[0].giro) = (vel, tiempo, 0.0);
        s.p.kb_tipos[0].disp = 1; // sin dispersión
        s.b.ki = 100000.0;
        s.b.fijado = true;
        s.b.pos = [0.0, 0.0, dist * 0.5];
        s.r.pos = [0.0, 0.0, -dist * 0.5];
        s.b.opp = s.r.pos;
        s.n(20, Entrada::default());
        let (mut v, mut golpes, mut explosiones) = (Vec::new(), 0, 0);
        for t in 0..n * 2 {
            let e = if t < 1 { Entrada { blast: true, blast_p: true, ..Entrada::default() } } else { Entrada::default() };
            s.frame(e);
            if matches!(s.b.evento, Some(batalla::Evento::Impacto(..))) {
                golpes += 1;
            }
            if s.t % 2 == 0 {
                let b: &Batalla = &s.b;
                let pecho = [b.pos[0] * 10.0, -(b.pos[1] + b.altura * 0.6) * 10.0, -b.pos[2] * 10.0];
                let nodo = move |_n: i32| Some(pecho);
                let r = s.r.pos;
                let rival = move |n: i32| (n & 0xFF == 0x11 || n & 0xFF == 3)
                    .then_some([r[0] * 10.0, -(r[1] + 0.9) * 10.0, -r[2] * 10.0]);
                let ctx = emisor::Ctx { nodo: &nodo, nodo_rival: &rival, escala: 1.0, cuerpo: [1.0; 2], rival_sin_ki: false, dir: [0.0, 0.0, 1.0], pos: pecho };
                let mut efe = s.b.efe;
                k.paso_con_batalla(&mut efe, false, &ctx, &mut p);
                s.b.efe = efe;
                while let Some(a) = k.sueltos.tomar_aviso() {
                    explosiones += matches!(a, kb_sueltos::Aviso::Explosion(_)) as u32;
                }
                v.push((k.sueltos.estado().collect(), golpes, explosiones, k.sueltos.trozos().count()));
            }
        }
        crate::colision::quitar();
        if std::env::var("VER").is_ok() {
            for (i, x) in v.iter().enumerate() { println!("{} {:?}", i, x); }
        }
        v
    }

    /// El objeto vuela, golpea una vez, se rompe en cinco trozos que duran 14 actualizaciones y no queda nada.
    #[test]
    fn objeto_se_rompe_al_golpear() {
        let v = suelto(2, 6.0, 120, (200.0, 5.0));
        let roto = v.iter().position(|x| x.3 == 5).expect("se rompe");
        let visto = v.iter().position(|x| !x.0.is_empty()).unwrap();
        assert!(roto > visto + 1, "vuela: {} {}", visto, roto);
        assert_eq!(v.last().unwrap().1, 1, "un golpe");
        assert_eq!(v.iter().filter(|x| x.3 == 5).count(), 14);
        assert!(v.last().unwrap().0.is_empty());
    }

    /// Las bombas salen de dos en dos; lejos del rival rebotan, se quedan en el suelo y explotan cuando se acaba su vida.
    #[test]
    fn bombas_de_dos_en_dos() {
        let v = suelto(3, 30.0, 260, (200.0, 0.7));
        assert_eq!(v.iter().map(|x| x.0.len()).max(), Some(2));
        let fin = v.last().unwrap();
        assert_eq!((fin.0.len(), fin.1, fin.2), (0, 0, 2), "no llegan al rival y explotan las dos");
        let ini = v.iter().position(|x| x.0.len() == 2).unwrap();
        let boom = v.iter().position(|x| x.2 > 0).unwrap();
        assert!(boom - ini > 60 && boom - ini < 200, "tardan {}", boom - ini);
        let cual = v[boom].0.iter().position(|x| !x.2).expect("ya no se ve");
        let suelo = v[boom - 1].0[cual].1;
        assert!((-7.0..=-4.0).contains(&suelo[1]), "en el suelo: {:?}", suelo);
        assert_eq!(v[boom - 15].0[cual].1, suelo, "quieta");
    }

    /// Cerca del rival explotan (a menos de 28 unidades) y cada una le da un golpe.
    #[test]
    fn bombas_golpean_una_vez_cada_una() {
        let v = suelto(3, 4.0, 200, (200.0, 0.7));
        let fin = v.last().unwrap();
        // (el simulador solo guarda un golpe por actualización: si las dos dan a la vez cuenta uno)
        assert_eq!((fin.0.len(), fin.2), (0, 2));
        assert!((1..=2).contains(&fin.1), "{} golpes", fin.1);
    }

    /// Los discos vuelan al rival y desaparecen al golpear.
    #[test]
    fn discos_golpean_y_acaban() {
        for tipo in [4, 5] {
            let v = suelto(tipo, 20.0, 120, (300.0, 5.0));
            assert!(v.iter().any(|x| x.0.len() == 1), "tipo {}", tipo);
            assert_eq!((v.last().unwrap().0.len(), v.last().unwrap().1), (0, 1), "tipo {}", tipo);
        }
    }

    // ---- impactos (efectos/impacto.rs: EftImpact, eft_v_b.c) con comun_eft.bin: 6 conjuntos de golpe y 8 de
    // explosión con la cabecera en su entrada del archivo común 3; todos con el identificador de dibujo 20.
    use impacto::{Impactos, Peticion};

    fn imp() -> Option<(Box<Impactos>, Box<emisor::Partes>)> {
        let arch = unsafe { emisor::cargar_ruta(&ruta("comun_eft.bin"), buf(700 * 1024)) }?;
        let mut i = Box::new(Impactos::nuevo());
        assert!(i.cargar(Some(arch), 20), "los 14 conjuntos de EftImpactMgr_Init");
        Some((i, Box::new(emisor::Partes::nuevo())))
    }
    /// limpiar_celdas: ninguna celda de las llamas de la explosión 0 (entrada 137, 4 x 4 de 16 texeles, aditiva) aporta color
    /// en su borde, y el dibujo de dentro no cambia.
    #[test]
    fn llamas_sin_borde_de_celda() {
        let hoja = |a: emisor::Archivo| a.entrada(137).expect("entrada 137").0;
        let (Some(a), Some(b)) = (unsafe { emisor::cargar_ruta(&ruta("comun_eft.bin"), buf(700 * 1024)) },
            unsafe { emisor::cargar_ruta_con(&ruta("comun_eft.bin"), buf(700 * 1024), impacto::limpiar_celdas) })
            else { return };
        let r32 = |h: &[u8], o: usize| u32::from_le_bytes(h[o..o + 4].try_into().unwrap()) as usize;
        // color de un texel de la imagen de 64 x 64 a 8 bits (lineal: el sustituto de texpack no la reordena)
        let texel = |h: &[u8], x: usize, y: usize| {
            let i = h[r32(h, 24) + y * 64 + x] as usize;
            let o = r32(h, 28) + i * 4;
            [h[o], h[o + 1], h[o + 2]]
        };
        let borde = |x: usize, y: usize| [x % 16, y % 16].iter().any(|k| *k == 0 || *k == 15);
        let (a, b) = (hoja(a), hoja(b));
        let mut antes = 0;
        for y in 0..64 {
            for x in 0..64 {
                if borde(x, y) {
                    antes = antes.max(*texel(a, x, y).iter().max().unwrap());
                    assert_eq!(texel(b, x, y), [0, 0, 0], "texel {} {}", x, y);
                } else {
                    assert_eq!(texel(b, x, y), texel(a, x, y), "texel {} {}", x, y);
                }
            }
        }
        assert!(antes > 20, "el archivo del juego trae color en el borde: {}", antes);
    }
    fn paso_imp(i: &mut Impactos, p: &mut emisor::Partes, parado: bool) {
        let nada = |_n: i32| None;
        let ctx = emisor::Ctx { nodo: &nada, nodo_rival: &nada, escala: 1.0, cuerpo: [1.0; 2], rival_sin_ki: false, dir: [0.0, 0.0, 1.0], pos: [0.0; 3] };
        i.paso(parado, &ctx, p);
        if !parado {
            p.paso();
        }
    }
    fn partes_vivas(p: &emisor::Partes) -> usize {
        p.ptcl.emisores_vivos() + p.animado.vivos() + p.sprite.vivos() + p.cinta.vivas() + p.rayos.vivos()
            + p.cadena.vivos()
    }
    fn explosion(id: i32, pos: [f32; 3]) -> Peticion {
        Peticion { grupo: 1, id, pos, dir: [0.0, 0.0, 1.0], escala: 1.0, subida: 0.2 }
    }

    /// EftImpact_Init / Update: los huecos de nodos de la máscara del id (explosión 0: el 0; golpe 2: el 3) quedan en el punto y
    /// el conjunto crea sus partes en el primer paso; el impacto acaba solo (cuando no le queda ninguna parte viva).
    #[test]
    fn impacto_en_el_punto() {
        let Some((mut i, mut p)) = imp() else { return };
        let q = [100.0, -50.0, 300.0];
        assert!(i.lanzar(&explosion(0, q)));
        assert!(i.lanzar(&Peticion { grupo: 0, id: 2, pos: q, dir: [1.0, 0.0, 0.0], escala: 0.0, subida: 0.0 }));
        paso_imp(&mut i, &mut p, false);
        assert_eq!(i.vivos(), 2);
        // la explosión sube `subida` (0.2) en su Update antes de poner los huecos (EftImpact_Update)
        assert_eq!(i.hueco(0, 0), Some([q[0], q[1] - 0.2, q[2]]), "explosión: hueco 0");
        assert_eq!(i.hueco(1, 3), Some(q), "golpe 2: hueco 3");
        assert!(partes_vivas(&p) > 0, "el conjunto crea sus partes");
        for _ in 0..600 {
            paso_imp(&mut i, &mut p, false);
        }
        assert_eq!(i.vivos(), 0, "acaba cuando no le quedan partes");
    }

    /// EftImpactMgr_Init: una lista de 30 tareas; el 31.º impacto no sale (BtlTaskList_AddTail da NULL).
    #[test]
    fn treinta_como_maximo() {
        let Some((mut i, mut p)) = imp() else { return };
        for k in 0..31 {
            assert_eq!(i.lanzar(&explosion(k % 13, [0.0, 0.0, k as f32 * 10.0])), k < 30, "{}", k);
        }
        assert_eq!(i.vivos(), 30);
        paso_imp(&mut i, &mut p, false);
        assert_eq!(i.vivos(), 30);
    }

    /// Solo dibujo: con los impactos el combate es el mismo (golpes, salud del rival, posición, ki); y al golpear
    /// el ki blast deja su impacto (EftHit_SpawnBlastImpact: explosión 0, escala 1, subida 0.2 sobre un luchador).
    #[test]
    fn impacto_no_toca_el_combate() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut fin = Vec::new();
        for con in [false, true] {
            let Some((mut k, mut p)) = kb() else { return };
            let Some((mut i, _)) = imp() else { return };
            if !con {
                *i = Impactos::nuevo();
            }
            let mut s = Sim::new(false);
            s.log = false;
            s.b.ki = 100000.0;
            s.b.fijado = true;
            s.b.pos = [0.0, 0.0, 10.0];
            s.r.pos = [0.0, 0.0, 0.0];
            s.b.opp = s.r.pos;
            s.n(20, Entrada::default());
            let (mut golpes, mut pet, mut visto) = (0, None, false);
            for t in 0..240u32 {
                let e = if t < 1 { Entrada { blast: true, blast_p: true, ..Entrada::default() } } else { Entrada::default() };
                s.frame(e);
                if matches!(s.b.evento, Some(batalla::Evento::Impacto(..))) {
                    golpes += 1;
                }
                if s.t % 2 == 0 {
                    let b: &Batalla = &s.b;
                    let pecho = [b.pos[0] * 10.0, -(b.pos[1] + b.altura * 0.6) * 10.0, -b.pos[2] * 10.0];
                    let nodo = move |_n: i32| Some(pecho);
                    let r = s.r.pos;
                    let rival = move |n: i32| (n == 0x11).then_some([r[0] * 10.0, -(r[1] + 0.9) * 10.0, -r[2] * 10.0]);
                    let ctx = emisor::Ctx { nodo: &nodo, nodo_rival: &rival, escala: 1.0, cuerpo: [1.0; 2], rival_sin_ki: false, dir: [0.0, 0.0, 1.0],
                        pos: pecho };
                    let mut efe = s.b.efe;
                    k.paso_con_batalla(&mut efe, false, &ctx, &mut p);
                    s.b.efe = efe;
                    while let Some(x) = k.tomar_impacto() {
                        pet = Some(x);
                        i.lanzar(&x);
                    }
                    i.paso(false, &ctx, &mut p);
                    visto |= i.vivos() > 0;
                    p.paso();
                }
            }
            assert_eq!(visto, con, "impacto vivo");
            let x = pet.expect("petición de impacto al golpear");
            assert_eq!((x.grupo, x.id, x.escala, x.subida), (1, 0, 1.0, 0.2));
            // el punto del golpe en el rival (coordenadas del juego): a menos de 1.5 m de su eje
            assert!(x.pos[0].abs() < 15.0 && x.pos[2].abs() < 15.0, "{:?}", x.pos);
            fin.push((golpes, s.r.salud, s.b.pos, s.b.ki));
        }
        assert_eq!(fin[0], fin[1]);
        assert_eq!(fin[0].0, 1);
    }

    /// EftHit_SpawnTechImpact: el rayo que golpea pide una vez la explosión de su definición (impactFx = BtlSuperData
    /// +0xA5, impactScale = +0x84) con subida 0.5 en el punto del golpe.
    #[test]
    fn rayo_deja_su_impacto() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let Some((mut s, mut r, mut p, d)) = efe_sim(true) else { return };
        s.b.pos = [0.0, 0.0, 30.0];
        s.r.pos = [0.0, 0.0, 0.0];
        s.b.opp = s.r.pos;
        let mut atr = 0;
        let mut pets = Vec::new();
        for k in 0..400u32 {
            let e = if k < 2 { L_TRIANGULO() } else { Entrada::default() };
            cuadro_efe(&mut s, &mut r, &mut p, &d, e, &mut atr);
            while let Some(x) = r.tomar_impacto() {
                pets.push(x);
            }
        }
        assert!(d.impacto >= 0, "Kamehameha con impactFx: {}", d.impacto);
        assert_eq!(pets.len(), 1, "{:?}", pets);
        let x = pets[0];
        assert_eq!((x.grupo, x.id as i16, x.escala, x.subida), (1, d.impacto, d.esc_impacto, 0.5));
        // en la superficie del cilindro del rival más el radio del efecto (0.45 + 1.1 m)
        assert!(x.pos[2].abs() < 20.0, "{:?}", x.pos);
    }

    // ---- quads (tipo 9: EftQuad, eft_x_c.c / eft_y.c; EftEmit_SpawnType9, eft_i.c) con el conjunto 0x192 de la
    // transformación (Goku normal → SSJ): emisor 6, fase 0 (al empezar), nodo 0, retraso unk5 = 8, sin vida propia;
    // definición: 2 quads por actualización (intervalo 1), vida 0,35 s (10,5 actualizaciones), sin claves.

    fn tr_192() -> Option<(emisor::Conjunto, emisor::Instancia, Box<emisor::Partes>)> {
        let arch = unsafe { emisor::cargar_ruta(&ruta("tr_eft.bin"), buf(340 * 1024)) }?;
        let c = emisor::Conjunto::leer(arch, 0x192, 21)?;
        let mut i = emisor::Instancia::nuevo();
        i.iniciar(&c);
        Some((c, i, Box::new(emisor::Partes::nuevo())))
    }
    fn paso_tr(c: &emisor::Conjunto, i: &mut emisor::Instancia, p: &mut emisor::Partes, mask: u32) {
        let nada = |_n: i32| None;
        let nodo = |n: i32| Some([0.0, -10.0 * n as f32, 0.0]);
        let ctx = emisor::Ctx { nodo: &nodo, nodo_rival: &nada, escala: 1.0, cuerpo: [1.0; 2], rival_sin_ki: false, dir: [0.0, 0.0, 1.0], pos: [0.0; 3] };
        i.refrescar_nodos(&ctx);
        i.mask = mask;
        i.crear_partes(c, p, &ctx, false, false, u32::MAX);
        p.paso();
    }

    /// EftQuad_Update: 8 actualizaciones de retraso; desde la 9.ª, 2 quads por actualización que viven hasta que su
    /// edad llega a 10,5 (se quitan en la 10.ª actualización después de nacer): al final de la t hay
    /// 2 · min(t − 8, 10).
    #[test]
    fn quads_de_la_transformacion_salen_tras_su_retraso() {
        let Some((c, mut i, mut p)) = tr_192() else { return };
        paso_tr(&c, &mut i, &mut p, 1);
        let h = i.handle(6).expect("emisor de quads 6");
        assert!(p.quads.vivo(h));
        for _ in 2..=8 {
            paso_tr(&c, &mut i, &mut p, 0);
        }
        assert_eq!(p.quads.cuantos(h), 0);
        paso_tr(&c, &mut i, &mut p, 0);
        assert_eq!(p.quads.cuantos(h), 2);
        for t in 10..=30 {
            paso_tr(&c, &mut i, &mut p, 0);
            assert_eq!(p.quads.cuantos(h), 2 * (t - 8).min(10), "actualización {}", t);
        }
    }

    /// EftQuad_Stop sin retraso de parada ni fundido: deja de emitir al instante y la tarea muere con su último
    /// quad (10 actualizaciones después).
    #[test]
    fn quads_parados_mueren_con_el_ultimo() {
        let Some((c, mut i, mut p)) = tr_192() else { return };
        paso_tr(&c, &mut i, &mut p, 1);
        let h = i.handle(6).expect("emisor de quads 6");
        for _ in 2..=30 {
            paso_tr(&c, &mut i, &mut p, 0);
        }
        p.quads.parar(h);
        for k in 1..=9 {
            p.paso();
            assert_eq!(p.quads.cuantos(h), 20 - 2 * k, "paso {}", k);
            assert!(p.quads.vivo(h));
        }
        p.paso();
        assert!(!p.quads.vivo(h));
    }

    /// EftQuad_BuildCorners: cuadro de semilado h escalado por el tamaño del emisor, girado por los ángulos del
    /// quad, llevado a su posición (por el tamaño), girado a la dirección del emisor (pitch, yaw) y llevado al
    /// origen. Con yaw = pi / 2 (dirección +x), Mtx_RotateY lleva (x, y, z) a (z, y, −x).
    #[test]
    fn esquinas_de_un_quad() {
        let e = quads::esquinas_de(2.0, 3.0, [0.0; 3], [0.0; 3], 0.0, 0.0, [10.0, 20.0, 30.0]);
        assert_eq!(e[0], [4.0, 14.0, 30.0]);
        assert_eq!(e[3], [16.0, 26.0, 30.0]);
        let e = quads::esquinas_de(1.0, 1.0, [0.0; 3], [0.0, 0.0, 5.0], 0.0, core::f32::consts::FRAC_PI_2, [0.0; 3]);
        for (k, s) in [(0usize, [-1.0f32, -1.0]), (1, [1.0, -1.0]), (2, [-1.0, 1.0]), (3, [1.0, 1.0])] {
            let q = [5.0, s[1], -s[0]];
            for j in 0..3 {
                assert!((e[k][j] - q[j]).abs() < 1e-5, "esquina {}: {:?} != {:?}", k, e[k], q);
            }
        }
    }
}

/// El oponente con IA del modo agresivo (cpu.rs) sin animaciones (longitudes y golpes inventados de `largo` /
/// `golpe_de`).
#[cfg(test)]
mod pruebas_cpu {
    use super::*;

    /// Los datos de la IA del juego (export_psp_ia.py) en `assets/`: sin ellos la IA no corre (el oponente se queda
    /// quieto) y las pruebas que necesitan que ataque se saltan.
    fn hay_ia(nombre: &str) -> bool {
        let c = CHARA.load(std::sync::atomic::Ordering::Relaxed);
        let ok = std::path::Path::new("assets/comun_ia.bin").exists()
            && std::path::Path::new(&format!("assets/c{}_ia.bin", c)).exists();
        if !ok {
            eprintln!("{}: sin assets/comun_ia.bin o c{}_ia.bin (datos de la IA), se salta", nombre, c);
        }
        ok
    }

    fn con_cpu() -> Sim {
        let mut s = Sim::new(false);
        s.log = false;
        let mut c = Box::new(cpu::Cpu::nuevo());
        c.empezar(&mut s.r, &s.b, CHARA.load(std::sync::atomic::Ordering::Relaxed), &s.p, &s.p);
        s.c = Some(c);
        s
    }

    /// Con el jugador quieto, la IA se acerca y le pega: el jugador pierde vida, reacciona (Accion::Reaccion con la
    /// animación de la máquina de reacciones) y vuelve a neutral; mientras la IA mueve al rival, el rival está donde
    /// está su batalla.
    #[test]
    fn la_ia_golpea_y_el_jugador_reacciona() {
        if !hay_ia("la_ia_golpea_y_el_jugador_reacciona") {
            return;
        }
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = con_cpu();
        let (mut reacciono, mut volvio) = (false, false);
        for _ in 0..900 {
            s.frame(e());
            let c = s.c.as_ref().unwrap();
            if c.controla {
                assert_eq!(s.r.pos, c.b.pos);
                assert!(matches!(s.r.accion, rival::RAccion::Luchando | rival::RAccion::Guardia));
            }
            if s.b.accion == batalla::Accion::Reaccion {
                reacciono = true;
                assert_eq!(s.b.anim, c.jug.anim);
            } else if reacciono {
                volvio = true;
            }
        }
        let c = s.c.as_ref().unwrap();
        assert!(c.jug.salud < rival::SALUD_MAX, "sin daño al jugador");
        assert!(reacciono && volvio, "reacción {} vuelta {}", reacciono, volvio);
    }

    /// La postura del jugador (○ mantenido + △ -> 0x67) contra el combo de la IA con el resultado 4 contra ella
    /// (+0x2A del registro): resultado 7 de la guardia, el jugador sigue en la postura sin reaccionar, el oponente
    /// queda repelido (0xCA) y la postura sigue con su contraataque (+0x88 a 0: 0x6A).
    #[test]
    fn la_postura_67_contraataca_el_combo() {
        if !hay_ia("la_postura_67_contraataca_el_combo") {
            return;
        }
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = con_cpu();
        s.p.con_atk = true;
        s.p.cadena67 = [0, 0];
        s.p.ki_67 = 0;
        // sin flags2 & 0x80: el golpe en los 10 primeros cuadros de la postura sería el Sonic Sway (prueba aparte)
        s.p.flags2 &= !0x80;
        for i in 0..batalla::ATK_N {
            s.p.atk[i] =
                batalla::AtkRec { react: 3, dano: 300, lanz: 100, guardia_e: if i <= 10 { 4 } else { 3 }, ..Default::default() };
        }
        let (mut contra, mut repelido) = (false, false);
        for t in 0..900u32 {
            s.frame(Entrada { guardia: true, blast: t % 90 < 3, blast_p: t % 90 == 0, ..e() });
            let c = s.c.as_ref().unwrap();
            contra |= s.b.accion == batalla::Accion::Contra6A;
            repelido |= c.b.accion == batalla::Accion::Repelido;
            if s.b.accion == batalla::Accion::Postura67 {
                assert_eq!(s.b.postura(), 0x67);
            }
        }
        assert!(contra && repelido, "contraataque {} repelido {}", contra, repelido);
    }

    /// Sonic Sway (BtlHit_CheckDodge, flag 0x4E): con flags2 & 0x80, el combo de la IA que llega en los 10 primeros
    /// cuadros de la postura 0x67 hace que el jugador pase a 0x41 (anims 0x193..0x195) y la IA al combo automático
    /// 0x45; al acabar este, el jugador contraataca (0x6A). El jugador no recibe daño.
    #[test]
    fn sonic_sway_contra_el_combo() {
        if !hay_ia("sonic_sway_contra_el_combo") {
            return;
        }
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = con_cpu();
        s.p.con_atk = true;
        s.p.cadena67 = [0, 0];
        s.p.ki_67 = 0;
        for i in 0..batalla::ATK_N {
            s.p.atk[i] = batalla::AtkRec { react: 3, dano: 300, guardia_e: 3, ..Default::default() };
        }
        let (mut vaiven, mut auto, mut contra) = (false, false, false);
        for t in 0..1200u32 {
            // △ con ○ mantenido cada 12 actualizaciones: siempre hay una postura recién empezada
            let salud = s.c.as_ref().unwrap().jug.salud;
            let en_vaiven = s.b.accion == batalla::Accion::Vaiven41;
            s.frame(Entrada { guardia: true, blast: t % 24 < 2, blast_p: t % 24 == 0, ..e() });
            let c = s.c.as_ref().unwrap();
            if en_vaiven && s.b.accion == batalla::Accion::Vaiven41 {
                assert_eq!(c.jug.salud, salud, "daño durante el Sonic Sway");
            }
            if s.b.accion == batalla::Accion::Vaiven41 {
                vaiven = true;
                assert!((0x193..=0x195).contains(&s.b.anim) || matches!(s.b.anim, 0 | 0x26), "anim {:#x}", s.b.anim);
            }
            auto |= c.b.accion == batalla::Accion::RushAuto45;
            contra |= vaiven && s.b.accion == batalla::Accion::Contra6A;
        }
        assert!(vaiven && auto && contra, "sway {} auto {} contra {}", vaiven, auto, contra);
    }

    /// Esquiva de desvanecimiento (BtlHit_CheckDodge): ○ pulsado con el objetivo fijado abre +0x1068 (4 actualizaciones
    /// con toda la vida) y el primer golpe de un ataque con el flag 1 en ese tiempo se esquiva: paso 0x20..0x22
    /// forzado, sin daño; pulsar otra vez antes de 30 actualizaciones cierra la ventana.
    #[test]
    fn ventana_de_esquiva() {
        let mut b = batalla::Batalla::nuevo();
        let p = Sim::new(false).p;
        b.fijado = true;
        let pulsa = |b: &mut batalla::Batalla, g: bool| {
            let e = Entrada { guardia: g, ..Default::default() };
            b.solo_defensa(&e, &p);
            b.solo_defensa(&e, &p);
        };
        pulsa(&mut b, false);
        pulsa(&mut b, true);
        assert_eq!(b.defensa.t1068, 4);
        for k in (0..4).rev() {
            pulsa(&mut b, true);
            assert_eq!(b.defensa.t1068, k, "mantener no vuelve a abrir");
        }
        // pulsar en la espera: −1
        pulsa(&mut b, false);
        pulsa(&mut b, true);
        assert_eq!(b.defensa.t1068, -1);
        // con menos del 30 % de vida, 2
        let mut b = batalla::Batalla::nuevo();
        b.fijado = true;
        b.salud_ratio = 0.2;
        pulsa(&mut b, false);
        pulsa(&mut b, true);
        assert_eq!(b.defensa.t1068, 2);
        // sin objetivo fijado no abre
        let mut b = batalla::Batalla::nuevo();
        b.fijado = false;
        pulsa(&mut b, false);
        pulsa(&mut b, true);
        assert_eq!(b.defensa.t1068, -30);
    }

    /// El Z counter de desvanecimiento en combate: el jugador pulsa ○ justo antes del golpe de la IA (registro con el
    /// flag 1): el golpe no entra y el jugador hace el paso 0x20..0x22. Necesita los flags de animación del juego
    /// (assets/comun_animflags.bin en la carpeta de la prueba: la esquiva pide una animación de flags 0xB1); sin ellos
    /// se salta.
    #[test]
    fn esquiva_contra_la_ia() {
        if !crate::anim::hay_flags_anim() {
            eprintln!("esquiva_contra_la_ia: sin assets/comun_animflags.bin, se salta");
            return;
        }
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = con_cpu();
        s.p.con_atk = true;
        for i in 0..batalla::ATK_N {
            s.p.atk[i] = batalla::AtkRec { react: 3, dano: 300, guardia_e: 3, flags: 1, ..Default::default() };
        }
        let mut esquivas = 0;
        let mut antes = batalla::Accion::Neutral;
        let mut ultima = 0u32;
        for t in 0..1800u32 {
            // ○ pulsado (sin mantener, fuera de la espera de 30 actualizaciones) justo antes del golpe de la IA (entre
            // 1 y 3 pasos antes del fotograma del golpe de su animación, `golpe_de`): la IA del juego encadena el combo
            // desde el paso adelante y la ventana de 4 actualizaciones abierta al empezar el ataque ya ha caído
            let c = s.c.as_ref().unwrap();
            let ataca = matches!(c.b.accion, batalla::Accion::Rush | batalla::Accion::AtaqueTabla);
            let antes_del_golpe = golpe_de(c.b.anim).is_some_and(|f| f - c.b.f > 0.0 && f - c.b.f <= 3.0);
            let g = ataca && antes_del_golpe && t >= ultima + 64;
            if g {
                ultima = t;
            }
            s.frame(Entrada { guardia: g || (t > 0 && t == ultima + 1), ..e() });
            if s.b.accion == batalla::Accion::Desvanecer && antes != batalla::Accion::Desvanecer {
                esquivas += 1;
            }
            antes = s.b.accion;
        }
        eprintln!("esquivas: {}", esquivas);
        assert!(esquivas > 0, "sin esquivas");
    }

    /// El Z Counter (BtlHit_CheckGuard, guardia 8): ↑ y □ pulsados en la misma actualización justo antes del golpe de
    /// la IA: el jugador pasa a 0x39 (anim 0xEC) y luego a un ataque de esquiva (0x89..0x8C), la IA queda repelida
    /// (0xCA). Necesita los flags de animación del juego (se salta sin ellos).
    #[test]
    fn z_counter_contra_la_ia() {
        if !crate::anim::hay_flags_anim() {
            eprintln!("z_counter_contra_la_ia: sin assets/comun_animflags.bin, se salta");
            return;
        }
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = con_cpu();
        s.p.con_atk = true;
        for i in 0..batalla::ATK_N {
            s.p.atk[i] = batalla::AtkRec { react: 3, dano: 300, guardia_e: 3, ..Default::default() };
        }
        let (mut z, mut repelido, mut ataque) = (0, false, false);
        let mut antes = batalla::Accion::Neutral;
        // al empezar cada ataque de la IA, ↑ + □ (una actualización) tras 0, 1, 2… actualizaciones, en ciclo: alguna
        // cae justo antes de su golpe
        let (mut ataque_ant, mut prueba, mut cuando) = (false, 0u32, u32::MAX);
        for t in 0..3600u32 {
            let c = s.c.as_ref().unwrap();
            let ataca = matches!(c.b.accion, batalla::Accion::Rush | batalla::Accion::AtaqueTabla);
            if ataca && !ataque_ant {
                cuando = t + 2 * (prueba % 12);
                prueba += 1;
            }
            ataque_ant = ataca;
            let pulsa = t == cuando || t == cuando + 1;
            s.frame(Entrada { sy: if pulsa { -1.0 } else { 0.0 }, rush: pulsa, ..e() });
            let c = s.c.as_ref().unwrap();
            if s.b.accion == batalla::Accion::ZCounter39 && antes != batalla::Accion::ZCounter39 {
                z += 1;
            }
            repelido |= c.b.accion == batalla::Accion::Repelido;
            ataque |= z > 0 && s.b.accion == batalla::Accion::AtaqueTabla;
            antes = s.b.accion;
        }
        eprintln!("z counters: {} repelido {} ataque {} ataques_ia {}", z, repelido, ataque, prueba);
        assert!(z > 0 && repelido, "z counter {} repelido {}", z, repelido);
    }

    /// ○ pulsado sin dirección durante el combo: la postura 0x68 (máscara 0x1000 de BtlDecide_Attack, condición 96).
    #[test]
    fn guardia_en_el_combo_es_la_postura_68() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = Sim::new(true);
        s.log = false;
        s.n(4, Entrada { rush: true, ..e() });
        s.n(4, e());
        assert_eq!(s.b.accion, batalla::Accion::Rush);
        s.n(2, Entrada { guardia: true, ..e() });
        let mut vista = false;
        for _ in 0..60 {
            s.frame(Entrada { guardia: true, ..e() });
            if s.b.accion == batalla::Accion::Postura67 {
                vista = true;
                assert_eq!(s.b.postura(), 0x68);
            }
        }
        assert!(vista);
    }

    /// BtlHit_CheckGuard, flag 0x41: tambaleándose con GUARD mantenido, un golpe con el flag 0x10 se para a tiempo
    /// (resultados 2 / 3 / 4 con ↑ / ↓ / nada -> 0x38 en su retroceso 0xF2 / 0xF4 / 0xF0); sin GUARD, sin el flag del
    /// registro, si la guardia de esa altura no lo para o por la espalda, el golpe entra.
    #[test]
    fn guardia_a_tiempo_desde_el_tambaleo() {
        let casos = [
            (true, 0u8, 0x10u32, 0i8, 0.0f32, 4i32, 0xF0usize),
            (true, rival::MANDO_ARRIBA, 0x10, 0, 0.0, 2, 0xF2),
            (true, rival::MANDO_ABAJO, 0x10, 2, 0.0, 3, 0xF4),
            (false, 0, 0x10, 0, 0.0, 0, 0),
            (true, 0, 0, 0, 0.0, 0, 0),
            (true, 0, 0x10, 3, 0.0, 0, 0),
            (true, 0, 0x10, 0, core::f32::consts::PI, 0, 0),
        ];
        for (guardia, dir, flags, tipo, yaw, resultado, anim) in casos {
            let mut s = Sim::new(false);
            s.log = false;
            s.p.con_atk = true;
            for r in s.p.atk.iter_mut() {
                *r = batalla::AtkRec { react: 3, dano: 500, dano_guardia: 100, flags, guardia_a: tipo, guardia_b: tipo,
                    guardia_c: tipo, ..Default::default() };
            }
            s.b.pos = [0.0, 0.0, -2.2];
            s.n(20, e());
            let mut g = batalla::Golpe { nombre: "combo", id: 1, fuerte: false, rumbo: 0.0, yaw: 0.0, partes: 1,
                violento: false, carga: None, evasiones: 0, n_golpe: 0 };
            s.r.recibir(&g, &s.p);
            s.n(6, e());
            assert_eq!(s.r.accion, rival::RAccion::Tambaleo);
            let vida = s.r.salud;
            s.r.guardia = guardia;
            s.r.mando.dir_h = dir;
            s.r.yaw = core::f32::consts::PI; // de cara al atacante
            g.yaw = yaw;
            s.r.recibir(&g, &s.p);
            assert_eq!(s.r.resultado_guardia, resultado, "dir {} flags {} tipo {}", dir, flags, tipo);
            let d = vida - s.r.salud;
            assert!(if resultado != 0 { d == 100 } else { d >= 500 }, "{}", d);
            if resultado != 0 {
                s.n(3, e());
                assert_eq!((s.r.accion, s.r.anim), (rival::RAccion::Guardia, anim));
            }
        }
    }

    /// Power Guard (BtlAct_TestPoweredSkill(0x40)): en Max Power un golpe con el flag 4 y sin penetración hace daño
    /// pero no lo inmuta; el 0x100 del atacante en Max Power lo anula.
    #[test]
    fn power_guard() {
        let mut p = Sim::new(false).p;
        p.flags &= !0xC;
        p.flags3 |= 0x140;
        let casos =
            [(true, false, 4u32, false), (false, false, 4, true), (true, true, 4, true), (true, false, 0, true)];
        for (d_mp, a_mp, flags, reacciona) in casos {
            let mut s = Sim::new(false);
            s.log = false;
            s.p.con_atk = true;
            for r in s.p.atk.iter_mut() {
                *r = batalla::AtkRec { react: 3, dano: 500, flags, ..Default::default() };
            }
            s.b.pos = [0.0, 0.0, -2.2];
            s.n(20, e());
            s.r.dureza = rival::dureza(&p, d_mp, false, &p, a_mp, false);
            let g = batalla::Golpe { nombre: "combo", id: 1, fuerte: false, rumbo: 0.0, yaw: 0.0, partes: 1,
                violento: false, carga: None, evasiones: 0, n_golpe: 0 };
            let vida = s.r.salud;
            s.r.recibir(&g, &s.p);
            s.n(3, e());
            assert!(s.r.salud < vida);
            assert_eq!(s.r.accion == rival::RAccion::Tambaleo, reacciona, "{} {} {}", d_mp, a_mp, flags);
        }
    }

    /// Flag 0x40 (BtlAct_RushHandler): un golpe de combo contra el que está en su combo queda en la guardia 1: solo el
    /// daño de guardia y el empuje, y su combo sigue; un golpe con id >= 0xB entra.
    #[test]
    fn el_combo_para_los_golpes_de_combo() {
        if !hay_ia("el_combo_para_los_golpes_de_combo") {
            return;
        }
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        for (id, para) in [(1u8, true), (0x20, false)] {
            let mut s = con_cpu();
            s.p.con_atk = true;
            for r in s.p.atk.iter_mut() {
                *r = batalla::AtkRec { react: 3, dano: 500, dano_guardia: 100, empuje_guardia: 30,
                    ..Default::default() };
            }
            s.b.pos = [0.0, 0.0, -8.0];
            s.n(4, Entrada { rush: true, ..e() });
            for _ in 0..60 {
                if s.b.flag_40() {
                    break;
                }
                s.frame(e());
            }
            assert!(s.b.flag_40());
            let mut c = s.c.take().unwrap();
            c.jug.pos = s.b.pos;
            c.jug.flag_40 = true;
            let g = batalla::Golpe { nombre: "combo", id: id as _, fuerte: false, rumbo: 0.0, yaw: s.b.yaw
                + core::f32::consts::PI, partes: 1, violento: false, carga: None, evasiones: 0, n_golpe: 0 };
            let d = c.golpear_jugador(&g, &mut s.b, &s.p, &s.p);
            assert_eq!(d, if para { 100 } else { 500 }, "id {}", id);
            assert_eq!(s.b.accion == batalla::Accion::Rush, para);
            assert_eq!(c.reaccionando, !para);
        }
    }

    /// BtlColl_TryDeflect con el flag 0x41 y la ventana +0x1074: el ki blast se desvía desde la reacción y sale la 0x3B
    /// (flag 0x6B).
    #[test]
    fn desvio_a_tiempo_desde_el_tambaleo() {
        if !hay_ia("desvio_a_tiempo_desde_el_tambaleo") {
            return;
        }
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = con_cpu();
        s.p.flags2 |= 0x20;
        s.p.flags &= !2;
        s.p.con_atk = true;
        for r in s.p.atk.iter_mut() {
            *r = batalla::AtkRec { react: 3, dano: 500, dano_guardia: 100, guardia_a: 3, ..Default::default() };
        }
        s.b.pos = [0.0, 0.0, -30.0];
        s.n(4, e());
        let mut c = s.c.take().unwrap();
        let g = batalla::Golpe { nombre: "combo", id: 1, fuerte: false, rumbo: 0.0, yaw: s.b.yaw
            + core::f32::consts::PI, partes: 1, violento: false, carga: None, evasiones: 0, n_golpe: 0 };
        c.golpear_jugador(&g, &mut s.b, &s.p, &s.p);
        assert!(c.reaccionando);
        s.c = Some(c);
        s.b.fijado = true;
        s.n(2, e());
        // entrada 43: GUARD con una dirección lateral recién pulsada
        s.n(2, Entrada { guardia: true, sx: 1.0, ..e() });
        assert!(s.b.ventana_desvio(), "{}", s.b.defensa.t1074);
        let blast = s.b.blast;
        s.c.as_mut().unwrap().b.desviados += 1; // el ki blast del oponente que le llega
        s.n(3, Entrada { guardia: true, ..e() });
        assert_eq!(s.b.accion, batalla::Accion::Desviar3B);
        assert!(s.b.blast >= blast + 5000);
    }

    /// Violent Rush (BtlAct_RushHandler con BtlAct_TestPoweredSkill(0x10)): en Max Power con flags3 & 0x10 el combo
    /// salta los golpes 0x3B y 0x40 (paso 4 -> 5, 9 -> 0) y sigue sin fin.
    #[test]
    fn violent_rush_sin_golpes_finales() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = Sim::new(true);
        s.log = false;
        s.p.flags3 |= 0x10;
        s.p.mp_tiempo = 1000.0;
        let mut vistos = Vec::new();
        for t in 0..1200u32 {
            s.b.potenciado = true;
            s.b.max_power = 30000;
            s.frame(Entrada { rush: t % 20 < 4, ..e() });
            if s.b.accion == batalla::Accion::Rush && vistos.last() != Some(&s.b.anim)
                && (0x37..=0x40).contains(&s.b.anim)
            {
                vistos.push(s.b.anim);
            }
        }
        assert!(vistos.len() >= 12, "{:x?}", vistos);
        assert!(!vistos.contains(&0x3B) && !vistos.contains(&0x40), "{:x?}", vistos);
        assert!(vistos.contains(&0x3C) && vistos.contains(&0x3F), "{:x?}", vistos);
    }

    /// Secuencia de un rush del jugador (ranura 3, 5 pasos) contra el rival que mueve la IA: el evento del rush hace
    /// víctima al rival (con `dano`) en el mismo paso, como `Evento::Secuencia` en main.rs.
    fn secuencia_contra_ia(dano: i32) -> Sim {
        let mut s = con_cpu();
        s.p.tec[1].pasos = 5;
        s.frame(e());
        assert!(s.c.as_ref().unwrap().controla);
        s.b.probar_secuencia(3);
        let t = s.p.tec[1];
        s.r.empezar_victima(&t, dano, 3);
        s.c.as_mut().unwrap().vigilar(&mut s.r);
        s
    }

    /// BtlColl_StartThrow: la víctima pasa a la acción de la secuencia en el paso del evento; `Cpu::vigilar` ve el cambio
    /// y deja de mover al rival (si no, la IA seguía moviéndolo y la secuencia no llegaba a la víctima).
    #[test]
    fn la_ia_suelta_al_rival_en_la_secuencia() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let s = secuencia_contra_ia(100);
        assert!(!s.c.as_ref().unwrap().controla);
        assert_eq!(s.r.accion, rival::RAccion::Victima);
        assert_eq!(s.r.anim, 0x105 + 0x22 + 0x1C);
    }

    /// Al acabar la secuencia y volver el rival a neutral, la IA lo vuelve a mover.
    #[test]
    fn la_ia_recupera_al_acabar_la_secuencia() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = secuencia_contra_ia(100);
        let mut fin = false;
        for _ in 0..3000 {
            s.frame(e());
            fin |= !s.b.en_secuencia();
            if fin && s.c.as_ref().unwrap().controla {
                break;
            }
        }
        assert!(fin);
        assert!(s.c.as_ref().unwrap().controla, "rival {}", s.r.accion.nombre());
        assert_ne!(s.r.accion, rival::RAccion::Victima);
    }

    /// Un rival que muere con el daño de la secuencia sale de `Victima` al acabar y la IA no lo vuelve a mover.
    #[test]
    fn rival_muerto_en_la_secuencia_no_vuelve_a_la_ia() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = secuencia_contra_ia(1_000_000);
        // hasta 60 pasos después de la secuencia (el modo test revive al rival tras KO_SEGUNDOS_TEST tumbado)
        let mut tras = 0;
        for _ in 0..3000 {
            s.frame(e());
            if !s.b.en_secuencia() {
                tras += 1;
                if tras == 60 {
                    break;
                }
            }
        }
        assert!(!s.b.en_secuencia());
        assert!(s.r.ko());
        assert!(!s.c.as_ref().unwrap().controla);
        assert_ne!(s.r.accion, rival::RAccion::Victima);
    }

    /// A 30 FPS el bucle hace dos pasos de 60 Hz por cuadro dibujado: en cada paso la víctima de la secuencia de un
    /// rush toma la animación (+0x1C + paso) y el fotograma del atacante de ese mismo paso, sin quedarse uno atrás.
    #[test]
    fn victima_a_30_fps() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = Sim::new(true);
        s.log = false;
        s.p.tec[1].pasos = 5;
        s.b.probar_secuencia(3);
        let mut pasos = 0;
        for _ in 0..200 {
            for _ in 0..2 {
                s.frame(e());
                if !s.b.en_secuencia() {
                    break;
                }
                pasos += 1;
                let v = s.b.victima().unwrap();
                assert_eq!(s.r.accion, rival::RAccion::Victima);
                assert_eq!((s.r.anim, s.r.f), (v.anim, v.f));
                assert_eq!(s.r.f, s.b.f);
            }
            if !s.b.en_secuencia() {
                break;
            }
        }
        assert!(pasos > 10, "{}", pasos);
    }

    /// Remate de técnica del combo en Max Power (BtlAct_QueueComboFinish): solo potenciado; columna 1 (otros
    /// ataques) con +0x8F a 0 -> forma rápida de la ranura 2: inicio de 0.1 s directo al disparo, sin gastar ki, con el
    /// 30 % del daño (flag 0xA4: redondeos a 10 y después el +1/5 del Max Power).
    #[test]
    fn remate_de_tecnica_rapido_en_max_power() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = Sim::new(true);
        s.log = false;
        s.p.remate_tec = [3, 0, 0, 0, 0, 0, 0, 0, 0];
        s.p.tec[0] = batalla::Tec { id: 1, tipo: 0, ki: 30000.0, dano: 3000, vel: 300.0, giro: 0.0, tiempo: 1.0,
            enfr: 1.0, golpes: 1, ..Default::default() };
        s.p.mp_tiempo = 1000.0;
        assert_eq!(s.b.probar_remate_tecnica(0x10, &s.p), None, "sin Max Power no hay remate");
        s.b.potenciado = true;
        s.b.max_power = 30000;
        let ki = s.b.ki;
        assert_eq!(s.b.probar_remate_tecnica(0x10, &s.p), Some(2));
        assert_eq!(s.b.ki, ki, "sin coste");
        let base = 0x105;
        let mut disparo_en = None;
        let mut dano = None;
        for t in 0..120u32 {
            s.b.potenciado = true;
            s.frame(e());
            if disparo_en.is_none() && s.b.anim == base + 2 {
                disparo_en = Some(t);
            }
            for i in 0..4 {
                if let Some(d) = s.b.probar_dano_disparo(i) {
                    dano.get_or_insert(d);
                }
            }
        }
        assert!(disparo_en.is_some_and(|t| t <= 8), "{:?}", disparo_en);
        // 3000 -> ×3/10 = 900 -> +1/5 = 1080
        assert_eq!(dano, Some(1080));
    }

    /// El mismo remate tras los desvanecidos (columna 0, +0x8F = 3): 0x2B, 0x2E delante del rival y la forma rápida.
    #[test]
    fn remate_de_tecnica_tras_los_desvanecidos() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        for tipo in [0i8, 8] {
            let mut s = Sim::new(true);
            s.log = false;
            s.b.fijado = true;
            s.p.remate_tec = [3, 0, 0, 0, 0, 0, 0, 0, 0];
            s.p.tec[0] = batalla::Tec { id: 1, tipo, ki: 30000.0, dano: 3000, vel: 300.0, giro: 0.0, tiempo: 1.0,
                vel_rush: 160.0, enfr: 1.0, golpes: 1, ..Default::default() };
            s.p.mp_tiempo = 1000.0;
            (s.b.potenciado, s.b.max_power) = (true, 30000);
            let ki = s.b.ki;
            assert_eq!(s.b.probar_remate_tecnica(0x5A, &s.p), Some(3));
            assert_eq!(s.b.ki, ki, "sin coste");
            let mut vistas = vec![];
            for _ in 0..90 {
                s.b.potenciado = true;
                s.frame(e());
                if vistas.last() != Some(&s.b.accion) {
                    vistas.push(s.b.accion);
                }
            }
            use crate::batalla::Accion::*;
            assert_eq!(vistas[..3], [DesvAtaque, AparecerDelante, Tecnica], "tipo {}", tipo);
        }
    }

    /// Desvío 0x3C (BtlAct_StepInHandler 0x1F con BtlDecide_Attack(0x2000030)): tras el quinto golpe y ✕ (paso
    /// adelante 0x1F), ○ con un ki blast cargado llegando -> 0x3C (anim 0xFD), que acaba en neutral.
    #[test]
    fn desvio_3c_desde_el_paso_adelante() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = Sim::new(true);
        s.log = false;
        let (mut paso, mut desvio, mut fin) = (false, false, false);
        let mut pulsado = false;
        for t in 0..400u32 {
            let mut en = e();
            let en_paso = s.b.accion == batalla::Accion::PasoAdelante;
            if !en_paso && !paso && s.b.anim != 0x3B {
                en.rush = t % 20 < 2;
            }
            if s.b.anim == 0x3B && s.b.accion == batalla::Accion::Rush && t % 4 == 0 && !paso {
                en.dash = true;
            }
            if en_paso {
                paso = true;
                s.b.blast_cargado_llega = true;
                if !pulsado {
                    en.guardia = true;
                    pulsado = true;
                }
            }
            s.frame(en);
            if s.b.accion == batalla::Accion::Desviar3C {
                desvio = true;
                assert_eq!(s.b.anim, 0xFD);
            } else if desvio {
                fin |= s.b.accion == batalla::Accion::Neutral;
            }
            s.b.blast_cargado_llega = false;
        }
        assert!(paso && desvio && fin, "paso {} desvio {} fin {}", paso, desvio, fin);
    }

    /// BtlColl_TryReflect: un ki blast contra el rival con el flag 0x52 que le llega de frente sale devuelto (recto,
    /// sin golpe); por la espalda, golpea.
    #[test]
    fn el_desvio_devuelve_el_ki_blast() {
        for (yaw_rival, devuelto) in [(core::f32::consts::PI, true), (0.0, false)] {
            let mut s = Sim::new(false);
            s.log = false;
            s.b.pos = [0.0, 0.0, 0.0];
            s.b.opp = [0.0, 0.0, 5.0];
            s.b.rival_golpeable = true;
            s.b.rival_refleja = true;
            s.b.rival_yaw = yaw_rival; // PI: mira hacia el disparo (que va hacia +z)
            s.b.probar_disparo([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], 0.2, false);
            s.b.probar_tipo_disparo(0, 1);
            let mut golpe = false;
            for _ in 0..60 {
                s.b.evento = None;
                s.b.probar_mover_disparos();
                golpe |= matches!(s.b.evento, Some(batalla::Evento::Impacto(..)));
            }
            assert_eq!(s.b.probar_tipo_disparo(0, 1), if devuelto { Some(true) } else { None }, "yaw {}", yaw_rival);
            assert_eq!(golpe, !devuelto);
        }
    }

    /// EftKiBlast_Turn: el ki blast desviado o rebotado pasa a ser del rival y puede dar a quien lo disparó (t20/03,
    /// t21/05, 06 y 09). El rebote sale en un cono de 0.3 radianes hacia él: de cerca, casi siempre le da.
    #[test]
    fn el_ki_blast_rebotado_da_a_quien_lo_disparo() {
        let mut dados = 0;
        for semilla in 1..=20u32 {
            let mut s = Sim::new(false);
            s.log = false;
            s.b.sembrar(semilla * 7919);
            (s.b.pos, s.b.opp) = ([0.0; 3], [0.0, 0.0, 2.0]);
            s.b.rival_golpeable = true;
            s.b.rival_rebota = true;
            s.b.propio.golpeable = true;
            s.b.probar_disparo([0.0, 1.0, 0.3], [0.0, 0.0, 1.0], 0.2, false);
            for _ in 0..60 {
                s.b.evento = None;
                s.b.probar_mover_disparos();
                assert!(!matches!(s.b.evento, Some(batalla::Evento::Impacto(..))), "el rebotado no da al rival");
                if let Some((k, partes, _)) = s.b.devuelto.take() {
                    assert_eq!((k, partes), (0, 1));
                    dados += 1;
                    assert!(!s.b.hay_ajenos(), "acaba al dar");
                }
            }
        }
        assert!(dados >= 10, "le dieron {} de 20", dados);
    }

    /// 0x3D (BtlAct_Action3D, BtlColl_TryAbsorb): con el flag 2 del parámetro, GUARD y un lado con un ki blast llegando lo
    /// absorbe: de frente da ki y no golpea, por la espalda sí; al soltar GUARD, a neutral.
    #[test]
    fn absorcion_de_ki_blasts() {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.ki = 20000.0;
        s.p.flags |= 2;
        for t in 0..20 {
            s.b.blast_llega_90 = true;
            s.frame(Entrada { guardia: true, sx: if t > 9 { -1.0 } else { 0.0 }, ..e() });
        }
        assert!(s.b.accion == batalla::Accion::Absorber3D, "{:?}", s.b.anim);
        let (ki, yaw) = (s.b.ki, s.b.yaw);
        assert!(!s.b.absorber_kiblast(&s.p, 0, yaw), "por la espalda");
        assert!(s.b.absorber_kiblast(&s.p, 0, yaw + core::f32::consts::PI), "de frente");
        assert!(s.b.ki > ki);
        s.n(4, e());
        assert!(s.b.accion == batalla::Accion::Neutral);
    }

    /// BtlColl_TryAbsorb con una técnica: solo las de BtlSuper_GetFlags & 4, de frente, en la 0x3D; cada golpe da su
    /// parte del coste.
    #[test]
    fn absorcion_de_tecnicas() {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.ki = 20000.0;
        s.p.flags |= 2;
        for t in 0..20 {
            s.b.blast_llega_90 = true;
            s.frame(Entrada { guardia: true, sx: if t > 9 { -1.0 } else { 0.0 }, ..e() });
        }
        assert!(s.b.accion == batalla::Accion::Absorber3D);
        let t = batalla::Tec { flags: 4, ki: 40000.0, golpes: 8, max_golpes: 3, ..Default::default() };
        let (ki, yaw) = (s.b.ki, s.b.yaw);
        let frente = yaw + core::f32::consts::PI;
        assert!(!s.b.absorber_tecnica(&t, yaw, 1), "por la espalda");
        assert!(!s.b.absorber_tecnica(&batalla::Tec { flags: 0, ..t }, frente, 1), "sin el flag 4");
        assert!(s.b.absorber_tecnica(&t, frente, 1));
        assert!((s.b.ki - ki - 20000.0).abs() < 1.0, "{} {}", ki, s.b.ki); // 40000 / 2 disparos
    }

    /// Una técnica de la ranura 2 con el tipo y los flags dados y las animaciones de verdad: la lista de animaciones
    /// que recorre (sin repetir) y el simulador al acabar. `m`: el mando en cada cuadro.
    fn recorrer_tecnica(t: batalla::Tec, lejos: f32, m: impl Fn(u32, &Batalla) -> Entrada) -> (Vec<usize>, Sim, i32) {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.fijado = true;
        s.b.ki = 100000.0;
        s.b.opp = [0.0, 0.0, -lejos];
        s.p.tec[0] = t;
        s.n(20, e());
        let mut anims = Vec::new();
        let mut dano = 0;
        for k in 0..900u32 {
            let en = if k == 0 { Entrada { carga: true, blast: true, blast_p: true, ..e() } } else { m(k, &s.b) };
            s.frame(en);
            dano += core::mem::take(&mut s.b.dano_propio);
            if s.b.accion == batalla::Accion::Tecnica {
                if anims.last() != Some(&s.b.anim) {
                    anims.push(s.b.anim);
                }
            } else if k > 4 {
                break;
            }
        }
        (anims, s, dano)
    }

    fn tec_de(tipo: i8) -> batalla::Tec {
        batalla::Tec { id: 2, tipo, ki: 20000.0, dano: 3000, dano_guardia: 450, vel: 300.0, giro: 30.0, tiempo: 1.0,
            enfr: 1.0, pasos: 1, react: 3, golpes: 1, disparos: 1, ..Default::default() }
    }

    /// BtlAct_SuperLongBeamHandler (tipo 1): +3 hasta el flag 0xA8, luego +4 y +5 en bucle, y +6.
    #[test]
    fn tecnica_de_dos_etapas() {
        let (a, _, _) = recorrer_tecnica(tec_de(1), 20.0, |_, _| e());
        assert_eq!(a, [0x105, 0x106, 0x107, 0x108, 0x109, 0x10A, 0x10B]);
    }

    /// BtlAct_SuperRepeatHandler (tipo 3): cada disparo cuesta vida; △ en el bucle tira otro hasta el límite.
    #[test]
    fn tecnica_repetida() {
        let t = batalla::Tec { disparos: 3, retroceso: 700, tiempo: 3.0, ..tec_de(3) };
        let (a, _, d) = recorrer_tecnica(t, 60.0, |k, _| Entrada { blast: k % 8 == 0, blast_p: k % 8 == 0, ..e() });
        assert_eq!(a.iter().filter(|&&x| x == 0x107).count(), 3, "{:x?}", a);
        assert_eq!(d, 2100);
        assert_eq!(a.last(), Some(&0x10B));
        let (a, _, d) = recorrer_tecnica(t, 60.0, |_, _| e());
        assert_eq!((a.iter().filter(|&&x| x == 0x107).count(), d), (1, 700), "sin pulsar, uno solo");
    }

    /// BtlAct_SuperWarpBeamHandler (tipo 9): dispara desde delante del rival, a los radios + 4 m.
    #[test]
    fn tecnica_con_teletransporte() {
        let (a, s, _) = recorrer_tecnica(tec_de(9), 40.0, |_, _| e());
        assert_eq!(a[..3], [0x105, 0x106, 0x107]);
        let d = [s.b.pos[0] - s.b.opp[0], s.b.pos[2] - s.b.opp[2]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        assert!(l > 4.0 && l < 7.0, "a {} m", l);
        assert!(!s.b.oculto);
    }

    /// BtlAct_SuperRushFlyHandler (tipo 8): en +3 lo lleva el stick, 7.2° por actualización.
    #[test]
    fn tecnica_de_vuelo_dirigido() {
        let t = batalla::Tec { vel_rush: 100.0, tiempo: 2.0, ..tec_de(8) };
        let r0 = std::cell::Cell::new(None);
        let r1 = std::cell::Cell::new(0.0f32);
        recorrer_tecnica(t, 90.0, |_, b| {
            if b.anim == 0x108 {
                if r0.get().is_none() { r0.set(Some(b.rumbo_mov())); }
                r1.set(b.rumbo_mov());
            }
            Entrada { sx: 1.0, ..e() }
        });
        let g = (r1.get() - r0.get().expect("no llegó a +3")).to_degrees().rem_euclid(360.0);
        // 60 actualizaciones a −7.2° (derecha = rumbo a menos en el port): 432° = 72° más de una vuelta
        assert!(g > 1.0, "no gira: {}", g);
    }

    /// BtlSuper_Finish con el flag 0x4000 y el 0x2000 de los rayos: acaba cayendo y se queda con 1 de vida.
    #[test]
    fn tecnica_que_deja_sin_control() {
        let t = batalla::Tec { flags: 0x6000, ..tec_de(0) };
        let (_, s, d) = recorrer_tecnica(t, 20.0, |_, _| e());
        assert!(s.b.cae);
        assert_eq!(d, i32::MAX);
    }

    /// La absorción a tiempo (flag 0x41 y la ventana +0x1074 con BtlParam_GetFlags & 2): desde un tambaleo el ki blast
    /// no pega, da su ki y sale la 0x3D.
    #[test]
    fn absorcion_a_tiempo() {
        let p = Sim::new(false).p;
        let mut r = rival::Rival::nuevo();
        r.ki = 10000.0;
        assert!(!r.absorbe_a_tiempo(&p, 0, r.yaw + core::f32::consts::PI), "en neutral no tiene el flag 0x41");
        r.probar_estado(rival::RAccion::Tambaleo, 0x9F, 0.0, 0.1);
        assert!(!r.absorbe_a_tiempo(&p, 0, r.yaw), "por la espalda");
        assert!(r.absorbe_a_tiempo(&p, 0, r.yaw + core::f32::consts::PI));
        assert!(r.ki > 10000.0);
    }

    /// +0xDE8 (BtlAct_KiBlastHandler): las manos se alternan, y con el flag 0x100 del parámetro la primera es la 0x71 y
    /// las demás la 0x72 (t16/08, t19/07: Gohan niño).
    #[test]
    fn manos_de_los_ki_blasts() {
        for (flag, manos) in [(false, [0x71, 0x72, 0x71]), (true, [0x71, 0x72, 0x72])] {
            let mut s = Sim::new(false);
            s.log = false;
            s.b.ki = 90000.0;
            s.p.flags = if flag { s.p.flags | 0x100 } else { s.p.flags & !0x100 };
            let mut vistas = Vec::new();
            let mut n = s.b.cuenta_anim();
            for t in 0..80 {
                let toca = t % 12 < 3 && t < 36;
                s.frame(Entrada { blast: toca, blast_p: toca && t % 12 == 0, ..e() });
                if s.b.cuenta_anim() != n && matches!(s.b.anim, 0x71 | 0x72) {
                    vistas.push(s.b.anim);
                }
                n = s.b.cuenta_anim();
            }
            assert_eq!(vistas, manos, "flag {}", flag);
        }
    }

    /// El reposo del final de la 0xAE no decide el combo (BtlDecide_Main 0x81CEA, BtlDecide_Attack 0xC): □ soltado ahí
    /// se pierde (t19/02..04); en neutral, sale.
    #[test]
    fn el_toque_de_rush_se_pierde_en_el_reposo_del_ki_blast() {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.ki = 90000.0;
        for t in 0..4 {
            s.frame(Entrada { blast: true, blast_p: t == 0, ..e() });
        }
        while !(s.b.accion == batalla::Accion::KiBlast && !matches!(s.b.anim, 0x71 | 0x72)) {
            s.frame(e());
            assert!(s.t < 200);
        }
        s.frame(Entrada { rush: true, ..e() });
        s.frame(Entrada { rush: true, ..e() });
        assert!(s.b.accion == batalla::Accion::KiBlast, "sigue en el reposo");
        for _ in 0..30 {
            s.frame(e());
            assert!(s.b.accion != batalla::Accion::Rush);
        }
        for k in 0..12 {
            s.frame(Entrada { rush: k < 4, ..e() });
        }
        assert!(s.b.accion == batalla::Accion::Rush);
    }

    /// Z-Burst Dash 0x35 (BtlAct_VanishDashHandler): en Max Power con flags3 & 8, dirección + ○ -> 0xC -> 0xD a
    /// 2000 km/h invulnerable (flag 0x42) -> 0xE pasadas 13 actualizaciones -> neutral; sin la habilidad, ○ es guardia.
    #[test]
    fn z_burst_dash() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        for habilidad in [true, false] {
            let mut s = Sim::new(false);
            s.log = false;
            s.p.mp_tiempo = 1000.0;
            if habilidad {
                s.p.flags3 |= 8;
            } else {
                s.p.flags3 &= !8;
            }
            let z0 = s.b.pos;
            let (mut dash, mut intocable, mut fin, mut t_e) = (false, false, false, None);
            for t in 0..200u32 {
                s.b.potenciado = true;
                s.b.max_power = 30000;
                let en = Entrada { sx: 1.0, guardia: t < 2, ..e() };
                s.frame(en);
                if s.b.accion == batalla::Accion::DashZ {
                    dash = true;
                    intocable |= s.b.intocable();
                    if s.b.anim == 0xE && t_e.is_none() {
                        t_e = Some(t);
                    }
                } else if dash {
                    fin = true;
                }
            }
            if habilidad {
                assert!(dash && intocable && fin, "dash {} intocable {} fin {}", dash, intocable, fin);
                // 13 actualizaciones = 26 pasos (más el primer cuadro y el fundido)
                assert!(t_e.is_some_and(|t| (24..=30).contains(&t)), "{:?}", t_e);
                let d = ((s.b.pos[0] - z0[0]).powi(2) + (s.b.pos[2] - z0[2]).powi(2)).sqrt();
                assert!(d > 10.0, "recorrido {}", d);
            } else {
                assert!(!dash);
            }
        }
    }

    /// Arrastre 0xBE / 0xBF (BtlAct_DragDown / DraggedDown): el golpe con la reacción 49 deja al rival arrastrado
    /// (0xBF, pegado al jugador) y fuerza al jugador a 0xBE (0x197 bajando a 2000 km/h); al tocar el suelo el rival
    /// pasa a 0xDE con 500 de daño y el jugador sigue con 0x198 -> 0x28 -> neutral.
    #[test]
    fn arrastre_hacia_abajo() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = Sim::new(true);
        s.log = false;
        s.p.con_atk = true;
        for i in 0..batalla::ATK_N {
            s.p.atk[i] = batalla::AtkRec { react: 49, dano: 300, ..Default::default() };
        }
        s.b.pos[1] = 10.0;
        s.b.vuelo = true;
        s.r.pos = [s.b.pos[0], 10.0, s.b.pos[2] - 1.2];
        s.b.opp = s.r.pos; // (el primer cuadro del simulador pone al rival en `opp`)
        s.r.vuelo = true;
        let (mut arrastrado, mut arrastre, mut suelo, mut fin) = (false, false, false, false);
        let mut salud_antes = 0;
        let mut pegado = 0;
        let mut anims = Vec::new();
        for t in 0..400u32 {
            s.frame(Entrada { rush: t < 3, ..e() });
            if s.r.accion == rival::RAccion::Arrastrado {
                if !arrastrado {
                    salud_antes = s.r.salud;
                }
                arrastrado = true;
                assert!(s.b.accion == batalla::Accion::Arrastre, "t {} {}", t, s.b.accion.nombre());
                // (pegado desde la actualización que sigue al golpe)
                pegado += 1;
                assert!(pegado < 2 || (s.r.pos[0] - s.b.pos[0]).abs() < 1e-3 && (s.r.pos[2] - s.b.pos[2]).abs() < 1e-3);
            }
            if arrastrado && s.r.accion == rival::RAccion::Suelo && !suelo {
                suelo = true;
                assert_eq!(salud_antes - s.r.salud, 500);
            }
            if s.b.accion == batalla::Accion::Arrastre {
                arrastre = true;
                if anims.last() != Some(&s.b.anim) {
                    anims.push(s.b.anim);
                }
            } else if arrastre {
                fin |= s.b.accion == batalla::Accion::Neutral;
            }
        }
        assert!(arrastrado && arrastre && suelo && fin, "{} {} {} {}", arrastrado, arrastre, suelo, fin);
        assert_eq!(anims, vec![0x197, 0x198, 0x28]);
    }

    /// Un golpe del jugador saca al rival del control de la IA (su máquina de reacciones) y, libre otra vez, la IA lo
    /// retoma desde donde quedó. La IA del juego (nivel 29) gana el cuerpo a cuerpo a un jugador que solo pulsa □, así
    /// que su mando queda neutro (`bloqueo`, como BATTLE_FLAG_DEMO) hasta que el golpe conecta.
    #[test]
    fn el_golpe_del_jugador_pasa_el_rival_a_sus_reacciones() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = con_cpu();
        let (mut perdio, mut retomo) = (false, false);
        for t in 0..1500u32 {
            s.c.as_mut().unwrap().bloqueo = !perdio;
            s.frame(Entrada { rush: !perdio && t % 40 < 5, ..e() });
            let c = s.c.as_ref().unwrap();
            if !c.controla {
                perdio = true;
                assert_ne!(s.r.accion, rival::RAccion::Luchando);
            } else if perdio {
                retomo = true;
                break;
            }
        }
        assert!(perdio && retomo, "perdió {} retomó {}", perdio, retomo);
        assert!(s.r.salud < rival::SALUD_MAX);
    }

    /// Búsqueda 0x36 (BtlAct_SearchHandler) del jugador con el objetivo perdido por el juego (`perdido`) y el muñeco
    /// justo detrás, a 100 unidades del juego: en neutral la pide la máscara 0x200000; la ventana crece desde 0
    /// (la primera vez) por actualización (tipo 0: 0.0226 rad y 3000 km/h) y lo encuentra cuando el medio ángulo llega a pi (el
    /// alcance ya sobra: 0.15 × alcance > 100). Entonces fija el objetivo, se pone de cara al rival y vuelve a 0xB.
    #[test]
    fn la_busqueda_vuelve_a_fijar_al_rival() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        for tipo in [0u8, 3] {
            let mut s = Sim::new(false);
            s.log = false;
            s.p.tipo_busqueda = tipo;
            s.b.retomar([0.0, 0.0, 0.0], 0.0, false); // mirando a +z, de espaldas al rival
            s.b.opp = [0.0, 0.0, -10.0];
            s.b.fijado = false;
            s.b.perdido = true;
            let (mut n, mut anims, mut fin) = (0u32, Vec::new(), None);
            for t in 0..900u32 {
                s.frame(e());
                if s.b.accion == batalla::Accion::Buscar {
                    if s.b.tick() {
                        n += 1;
                    }
                    if anims.last() != Some(&s.b.anim) {
                        anims.push(s.b.anim);
                    }
                } else if n > 0 {
                    fin = Some(t);
                    break;
                }
            }
            assert!(fin.is_some(), "tipo {}: sin terminar la búsqueda", tipo);
            assert!(s.b.fijado && !s.b.perdido);
            assert_eq!(s.b.accion, batalla::Accion::Neutral);
            let y = s.b.yaw;
            assert!((y.abs() - std::f32::consts::PI).abs() < 1e-3, "tipo {}: rumbo {}", tipo, y);
            // la ventana: tipo 0 crece en cada actualización; el tipo 3 (0x17F primero) solo pasado su 50 %
            let a = [0.02257771464f32, 0.0275165909, 0.06289506145, 0.1100663636][tipo as usize];
            let mut ang = 0.0f32; // la primera búsqueda del combate
            let mut k = 0u32;
            while ang < std::f32::consts::PI - 1e-4 {
                ang = (ang + a).min(std::f32::consts::PI);
                k += 1;
            }
            if tipo == 0 {
                assert_eq!(anims, vec![0x17E]);
                assert!(n.abs_diff(k) <= 1, "tipo 0: {} actualizaciones, se esperaban {}", n, k);
            } else {
                assert_eq!(anims[0], 0x17F, "tipo 3: {:x?}", anims);
                assert!(n > k, "tipo 3: {} actualizaciones (sin crecer antes del 50 % de 0x17F: más de {})", n, k);
            }
        }
    }

    /// BtlChar_UpdateLockOn: con el rival en el desvanecimiento de su teletransporte (flag 0x26 -> 0xB2) se pierde el
    /// objetivo y en neutral se busca, pero la ventana no lo ve (BtlAct_IsOppInSearchWindow, nunca con 0xB2) aunque
    /// esté delante y cerca; al reaparecer lo encuentra en la siguiente actualización y vuelve a 0xB con él fijado.
    /// Sin buscar (andando), cerca vuelve solo.
    #[test]
    fn el_teletransporte_del_rival_quita_el_objetivo() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        for andar in [false, true] {
            let mut s = Sim::new(false);
            s.log = false;
            s.b.retomar([0.0, 0.0, 0.0], 0.0, false);
            s.b.opp = [0.0, 0.0, 2.0];
            s.b.fijado = true;
            let ent = if andar { Entrada { sx: 1.0, ..e() } } else { e() };
            for _ in 0..4 {
                s.frame(ent);
            }
            assert!(s.b.fijado);
            s.b.rival_oculto = true;
            for _ in 0..20 {
                s.frame(ent);
                assert!(!s.b.fijado && s.b.perdido, "andar {}: con 0xB2 no vuelve aunque esté cerca", andar);
            }
            assert_eq!(s.b.accion == batalla::Accion::Buscar, !andar);
            s.b.rival_oculto = false;
            for _ in 0..2 {
                s.frame(ent);
            }
            assert!(s.b.fijado && !s.b.perdido, "andar {}: sin volver a fijarlo", andar);
            if !andar {
                s.frame(ent);
                assert_eq!(s.b.accion, batalla::Accion::Neutral);
            }
        }
    }

    /// Fase 2 de BtlAct_SearchHandler: BtlDecide_Main(0x481FEB) + BtlDecide_Attack(3). Durante la búsqueda la dirección
    /// (andar 0xD), la guardia (0x38) o el combo (toque de □) la dejan; un toque de △ (ki blast, fuera de Attack(3))
    /// no.
    #[test]
    fn la_busqueda_se_deja_con_la_tabla_de_0x481feb() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let casos: [(Entrada, Option<batalla::Accion>); 4] = [
            (Entrada { sx: 1.0, ..e() }, Some(batalla::Accion::Andar)),
            (Entrada { guardia: true, ..e() }, Some(batalla::Accion::Guardia)),
            (Entrada { rush: true, ..e() }, Some(batalla::Accion::Rush)),
            (Entrada { blast: true, ..e() }, None),
        ];
        for (ent, sale) in casos {
            let mut s = Sim::new(false);
            s.log = false;
            s.b.retomar([0.0, 0.0, 0.0], 0.0, false);
            s.b.opp = [0.0, 0.0, -10.0];
            s.b.fijado = false;
            s.b.perdido = true;
            for _ in 0..10 {
                s.frame(e());
            }
            assert_eq!(s.b.accion, batalla::Accion::Buscar);
            // pulsado 4 cuadros y suelto (los toques cuentan al soltar)
            let mut visto = false;
            for t in 0..12 {
                s.frame(if t < 4 { Entrada { blast_p: ent.blast && t == 0, ..ent } } else { e() });
                match sale {
                    Some(a) => visto |= s.b.accion == a,
                    None => assert_eq!(s.b.accion, batalla::Accion::Buscar, "cuadro {}", t),
                }
            }
            if let Some(a) = sale {
                assert!(visto, "{:?} no dejó la búsqueda", a);
            }
        }
    }

    /// Lanzamiento en picado 0xBB / 0xBC (BtlAct_SlamThrow / SlamThrown) con el flag 0x200 del parámetro forzado
    /// (ningún personaje exportado lo lleva) y la reacción 37 en el registro del agarre (0x55): en el aire, el agarre
    /// conecta, el que lanza pasa a 0x96 -> 0x99 bajando con el rival pegado (0x97 -> 0x9A), al tocar el suelo 0x98 y
    /// 0xB; el rival, suelto, cae a 1500 km/h, 0x9B en el suelo y al acabar 0xDE con la sacudida (3, 0.4 s).
    #[test]
    fn el_lanzamiento_en_picado_baja_con_el_rival() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = Sim::new(false);
        s.log = false;
        s.p.flags |= 0x200;
        s.p.con_atk = true;
        s.p.atk[0x55] = batalla::AtkRec { react: 37, dano: 1000, ..Default::default() };
        s.b.retomar([0.0, 4.0, 0.0], std::f32::consts::PI, false);
        s.b.opp = [0.0, 4.0, -1.8];
        s.b.fijado = true;
        s.r.vuelo = true;
        assert!(s.b.vuelo);
        let mut anims_b: Vec<usize> = Vec::new();
        let mut anims_r: Vec<usize> = Vec::new();
        let (mut y_min_99, mut alto_9a, mut ids) = (f32::MAX, false, Vec::new());
        let mut sacudida = false;
        for t in 0..600u32 {
            let ent = if t < 2 || (6..8).contains(&t) { Entrada { dash: true, ..e() } } else { e() };
            s.frame(ent);
            if s.b.accion == batalla::Accion::Agarre && anims_b.last() != Some(&s.b.anim) {
                anims_b.push(s.b.anim);
            }
            if s.r.accion == rival::RAccion::Agarrado {
                if anims_r.last() != Some(&s.r.anim) {
                    anims_r.push(s.r.anim);
                }
                if !ids.contains(&s.r.id_juego()) {
                    ids.push(s.r.id_juego());
                }
                if s.r.anim == 0x9A && s.r.altura_sobre_suelo() > 0.5 {
                    alto_9a = true;
                }
            }
            if s.b.anim == 0x99 {
                y_min_99 = y_min_99.min(s.b.pos[1]);
            }
            // 0xDE (BtlAct_DownHandler, anim 0xCA en Rival::suelo) justo al acabar 0x9B: la rama que pone la sacudida
            sacudida |= s.r.accion == rival::RAccion::Suelo && s.r.anim == 0xCA && anims_r.last() == Some(&0x9B);
            if s.b.accion == batalla::Accion::Neutral && s.r.accion != rival::RAccion::Agarrado && !anims_b.is_empty()
                && anims_b.contains(&0x98)
            {
                break;
            }
        }
        assert!(anims_b.starts_with(&[0x94]) && anims_b.ends_with(&[0x96, 0x99, 0x98]), "lanza: {:x?}", anims_b);
        assert_eq!(anims_r, vec![0x97, 0x9A, 0x9B], "rival: {:x?}", anims_r);
        assert_eq!(ids, vec![0xBC]);
        assert!(alto_9a, "el rival bajó pegado en 0x9A");
        assert!(y_min_99 <= 0.01, "llegó al suelo en 0x99 ({})", y_min_99);
        assert!(sacudida, "sin 0xDE al acabar 0x9B");
        assert_eq!(s.r.accion, rival::RAccion::Suelo);
        assert!(s.r.salud < rival::SALUD_MAX);
    }

    /// El kit de la IA (cpu.rs, `kit_de`): las tres técnicas son utilizables, también la de agarre (alguna reacción
    /// 0x22), desde que el jugador puede ser su víctima (t13/09 con los lados cambiados). Sin datos del juego.
    #[test]
    fn el_kit_de_la_ia_incluye_las_de_agarre() {
        let mut k = [0u8; cpu::KIT];
        let t = 0x600;
        k[t + 0x13E] = 0; // ranura 2: rayo
        k[t + 0x13E + 1] = 6; // ranura 3: rush
        k[t + 0x13E + 2] = 7; // ranura 4: rayo que agarra
        k[t + 0x147 + 2] = 0x22;
        k[t + 0x165] = 3;
        k[t + 0x19C..t + 0x1A0].copy_from_slice(&60000i32.to_le_bytes());
        k[0x880 + 0x94] = 2;
        k[0x880 + 0x9E] = 5;
        let kit = cpu::kit_de(&k);
        assert!(kit.tec[0].usable && kit.tec[1].usable && kit.tec[2].usable);
        assert_eq!((kit.tec[0].clase, kit.tec[0].coste), (3, 60000));
        assert!(kit.tecnica(1).is_some() && kit.tecnica(2).is_some());
        assert_eq!((kit.hab[0].barras, kit.hab[0].tipo), (2, 5));
    }

    /// Un combate de 100000 pasos con el jugador al azar contra la IA de los personajes 0 (Goku: ranura 3 rush,
    /// Ultimate que agarra), 14 y 30 con sus datos: la IA usa técnicas Blast 2 y habilidades (y la Ultimate cuando
    /// no es de rush / agarre), nunca una de agarre, y paga su ki (técnicas) y sus barras de Blast
    /// (habilidades). Sin los datos del juego se salta.
    #[test]
    fn la_ia_usa_su_kit() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        for chara in [0u32, 14, 30] {
            let hay = ["assets/comun_ia.bin".to_string(), format!("assets/c{}_ia.bin", chara),
                format!("assets/c{}_param.bin", chara)].iter().all(|f| std::path::Path::new(f).exists());
            if !hay {
                eprintln!("la_ia_usa_su_kit: sin los datos de c{} en assets/, se salta", chara);
                continue;
            }
            let mut s = Sim::new(false);
            s.log = false;
            s.p = unsafe { batalla::cargar_params(chara) };
            s.p.flags2 = 0xFFFF_FFFF;
            let mut c = Box::new(cpu::Cpu::nuevo());
            c.empezar(&mut s.r, &s.b, chara, &s.p, &s.p);
            s.c = Some(c);
            let mut x: u32 = 4242 + chara;
            let mut e = Entrada::default();
            for t in 0..100000u32 {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                if x % 8 == 0 {
                    let v = x >> 3;
                    e = Entrada { sx: (v % 3) as f32 - 1.0, sy: ((v >> 2) % 3) as f32 - 1.0, dash: v >> 4 & 7 == 0,
                        guardia: v >> 7 & 7 == 0, rush: v >> 10 & 3 == 0, ..Entrada::default() };
                }
                if t % 3000 == 0 {
                    s.b.ki = 100000.0;
                }
                s.frame(e);
            }
            let mut n = [0u32; 5];
            for u in &s.usos_cpu {
                let r = u.ranura as usize;
                n[r.min(4)] += 1;
                if r >= 2 {
                    let tec = s.p.tec[r - 2];
                    // las de rush pagan la mitad al empezar y la otra al conectar (ps2_trazas t12/04: 90000, 60000,
                    // 30000)
                    let paga = if tec.es_rush() { tec.ki / 2.0 } else { tec.ki };
                    assert!(u.ki.0 >= tec.ki && (u.ki.0 - paga - u.ki.1).abs() < 1.0, "c{}: ki {:?}", chara, u);
                } else {
                    let coste = batalla::coste_habilidad(&s.p.hab[r]);
                    assert!(u.blast.0 >= coste, "c{}: sin barras {:?}", chara, u);
                    if s.p.hab[r].flags & 0x80 == 0 {
                        // (más lo que recupera la barra en ese mismo paso)
                        let d = u.blast.1 - (u.blast.0 - coste);
                        assert!((0..1000).contains(&d), "c{}: barras {:?}", chara, u);
                    }
                }
            }
            eprintln!("c{}: usos por ranura {:?}", chara, n);
            assert!(n[2] + n[3] > 0, "c{}: sin técnicas Blast 2 {:?}", chara, n);
            assert!(n[0] + n[1] > 0, "c{}: sin habilidades {:?}", chara, n);
            let ult = s.p.tec[2];
            if !ult.es_rush() && !ult.es_agarre() {
                assert!(n[4] > 0, "c{}: sin Ultimate {:?}", chara, n);
            }
        }
    }
}

/// Decodificadores de Logic/src/sonido contra ffmpeg (vectores sintéticos de pruebas_sonido/, sin datos del juego:
/// los genera un tono y los decodifica ffmpeg 7).
#[cfg(test)]
mod pruebas_sonido {
    use super::*;

    fn raw(nombre: &str) -> Vec<i16> {
        let b = std::fs::read(format!("{}/pruebas_sonido/{}", env!("CARGO_MANIFEST_DIR"), nombre)).unwrap();
        b.chunks(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect()
    }

    /// ADX estéreo de ffmpeg (adpcm_adx): cabecera, bloques intercalados y fin; las muestras, idénticas a las de su
    /// decodificador.
    #[test]
    fn adx_igual_que_ffmpeg() {
        let b = std::fs::read(format!("{}/pruebas_sonido/tono.adx", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let c = adx::cabecera(&b).expect("cabecera");
        assert_eq!((c.canales, c.frecuencia), (2, 44100));
        assert_eq!(c.bucle, None);
        let referencia = raw("tono_adx.raw");
        let mut h = [adx::Historia::default(); 2];
        let mut salida = Vec::new();
        let mut o = c.datos;
        let mut fin = false;
        let mut bl = [[0i16; adx::MUESTRAS_BLOQUE]; 2];
        while o + adx::BYTES_BLOQUE * c.canales <= b.len() && !fin {
            for ch in 0..c.canales {
                if !adx::bloque(&c, &mut h[ch], &b[o + ch * adx::BYTES_BLOQUE..], &mut bl[ch]) {
                    fin = true;
                }
            }
            if !fin {
                for i in 0..adx::MUESTRAS_BLOQUE {
                    for ch in 0..c.canales {
                        salida.push(bl[ch][i]);
                    }
                }
            }
            o += adx::BYTES_BLOQUE * c.canales;
        }
        let n = (c.muestras as usize * c.canales).min(salida.len());
        assert!(n > 0 && referencia.len() >= n, "{} {} {}", n, referencia.len(), salida.len());
        assert_eq!(&salida[..n], &referencia[..n]);
    }

    /// Los coeficientes del filtro (ff_adx_calculate_coeffs) para el corte de 500 Hz que usa ffmpeg, a varias
    /// frecuencias (referencia: la misma fórmula en Python con doble precisión y numpy.rint sobre float32).
    #[test]
    fn adx_coeficientes() {
        let b = std::fs::read(format!("{}/pruebas_sonido/tono.adx", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let corte = ((b[0x10] as u32) << 8) | b[0x11] as u32;
        assert_eq!(corte, 500);
        assert_eq!(adx::coeficientes(500, 44100), (7334, -3283));
        assert_eq!(adx::coeficientes(500, 48000), (7400, -3343));
        assert_eq!(adx::coeficientes(500, 22050), (6569, -2634));
    }

    /// Bucle de la cabecera versión 3 (+0x18) y 4 (+0x24); el cifrado (flags 8 / 9) y lo que no es ADX, rechazados.
    #[test]
    fn adx_cabecera_bucle_y_rechazos() {
        let mut b = vec![0u8; 0x40];
        b[0] = 0x80;
        b[3] = 0x3C; // datos en 0x40
        b[4] = 3;
        b[5] = 18;
        b[6] = 4;
        b[7] = 2;
        b[8..12].copy_from_slice(&48000u32.to_be_bytes());
        b[12..16].copy_from_slice(&100000u32.to_be_bytes());
        b[0x10..0x12].copy_from_slice(&500u16.to_be_bytes());
        b[0x12] = 3;
        b[0x18..0x1C].copy_from_slice(&1u32.to_be_bytes());
        b[0x1C..0x20].copy_from_slice(&4000u32.to_be_bytes());
        b[0x24..0x28].copy_from_slice(&90000u32.to_be_bytes());
        let c = adx::cabecera(&b).unwrap();
        assert_eq!((c.datos, c.bucle), (0x40, Some((4000, 90000))));
        let mut v4 = b.clone();
        v4[0x12] = 4;
        v4[0x18..0x2C].fill(0);
        v4[0x24..0x28].copy_from_slice(&1u32.to_be_bytes());
        v4[0x28..0x2C].copy_from_slice(&2000u32.to_be_bytes());
        v4[0x30..0x34].copy_from_slice(&80000u32.to_be_bytes());
        assert_eq!(adx::cabecera(&v4).unwrap().bucle, Some((2000, 80000)));
        let mut cif = b.clone();
        cif[0x13] = 9;
        assert!(adx::cabecera(&cif).is_none());
        assert!(adx::cabecera(&b[..0x10]).is_none());
        assert!(adx::cabecera(&[0u8; 0x40]).is_none());
    }

    /// PS-ADPCM: un cuerpo de VAG codificado por pruebas (marco inicial vacío, inicio de bucle en el primero con
    /// datos, fin en el último), decodificado igual que adpcm_psx de ffmpeg.
    #[test]
    fn vag_igual_que_ffmpeg() {
        let b = std::fs::read(format!("{}/pruebas_sonido/tono.vagbody", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let referencia = raw("tono_vag.raw");
        let mut h = vag::Historia::default();
        let mut salida = Vec::new();
        let mut flags = Vec::new();
        let mut m = [0i16; vag::MUESTRAS_MARCO];
        for marco in b.chunks(vag::BYTES_MARCO) {
            flags.push(vag::marco(&mut h, marco, &mut m));
            salida.extend_from_slice(&m);
        }
        assert_eq!(salida.len(), referencia.len());
        assert_eq!(salida, referencia);
        assert_eq!((flags[0], flags[1], *flags.last().unwrap()), (0, vag::INICIO_BUCLE, vag::FIN));
    }

    /// Banco con el formato del juego (SndBankFile + HD con el bloque Vagi en la palabra 0xC de la sección; lo
    /// escribe pruebas_sonido/generar_recursos.py): tres muestras, sus inicios / fines en el cuerpo, frecuencias y
    /// bucles; cada una acaba con el flag de fin de su último marco. Y los rechazos.
    #[test]
    fn banco_del_juego() {
        let b = std::fs::read(format!("{}/pruebas_sonido/banco_sintetico.bin", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let k = banco::leer(&b).expect("banco");
        assert_eq!((k.cuerpo, k.tam_cuerpo, k.n), (0x40, 4480, 3));
        let ini_fin: Vec<(u32, u32)> = k.muestras[..3].iter().map(|m| (m.ini, m.fin)).collect();
        assert_eq!(ini_fin, vec![(0, 1280), (1280, 3200), (3200, 4480)]);
        assert!(k.muestras[..3].iter().all(|m| m.frecuencia == 22050 && !m.bucle));
        for m in &k.muestras[..3] {
            let cuerpo = &b[k.cuerpo + m.ini as usize..k.cuerpo + m.fin as usize];
            let mut h = vag::Historia::default();
            let mut s = [0i16; vag::MUESTRAS_MARCO];
            let flags: Vec<u8> = cuerpo.chunks(vag::BYTES_MARCO).map(|f| vag::marco(&mut h, f, &mut s)).collect();
            assert_eq!(flags.iter().filter(|&&f| f & vag::FIN != 0).count(), 1);
            assert_eq!(*flags.last().unwrap() & vag::FIN, vag::FIN);
        }
        assert!(banco::leer(&b[..0x10]).is_none());
        let mut roto = b.clone();
        roto[8..12].copy_from_slice(&(b.len() as u32 + 1).to_le_bytes());
        assert!(banco::leer(&roto).is_none());
    }
}

#[cfg(test)]
mod pruebas_barras {
    use super::*;

    fn sim() -> Sim {
        let mut s = Sim::new(false);
        s.log = false;
        s
    }

    /// BtlDecide_Main: sin carga de ki en Max Power (flag 6).
    #[test]
    fn sin_carga_de_ki_en_max_power() {
        let mut s = sim();
        s.n(20, Entrada { carga: true, ..e() });
        assert_eq!(s.b.accion, batalla::Accion::Carga);
        let mut s = sim();
        s.b.potenciado = true;
        s.b.max_power = 30000;
        s.n(20, Entrada { carga: true, ..e() });
        assert!(s.b.potenciado);
        assert_ne!(s.b.accion, batalla::Accion::Carga);
    }

    /// BtlAct_CanTransform(needBlast) y BtlMember_SubBlast(form.cost) al pasar al cierre: una bajada de 100000 en un
    /// paso (con los parámetros del juego la barra también se rellena con el tiempo, BtlAct_UpdateGauges).
    #[test]
    fn la_transformacion_gasta_sus_barras() {
        let mut s = sim();
        s.b.cambios = otra_forma(100000);
        s.b.blast = 50000;
        s.n(1, Entrada { transformar_p: true, ..e() });
        assert_ne!(s.b.accion, batalla::Accion::Transformacion);
        let mut s = sim();
        s.b.cambios = otra_forma(100000);
        s.b.blast = 250000;
        s.n(1, Entrada { transformar_p: true, ..e() });
        assert_eq!(s.b.accion, batalla::Accion::Transformacion);
        let mut bajadas = Vec::new();
        for _ in 0..200 {
            let antes = s.b.blast;
            s.n(1, e());
            if s.b.blast < antes {
                bajadas.push(antes - s.b.blast);
            }
        }
        assert_eq!(bajadas, vec![100000]);
    }

    /// BtlSkill_GetBlastCost: barras de +0x94, al menos 1.
    #[test]
    fn coste_de_la_habilidad() {
        let h = batalla::Hab { barras: 0, ..Default::default() };
        assert_eq!(batalla::coste_habilidad(&h), 100000);
        let h = batalla::Hab { barras: 3, ..Default::default() };
        assert_eq!(batalla::coste_habilidad(&h), 300000);
    }
}

#[cfg(test)]
mod pruebas_orbita {
    use super::*;

    fn dist(s: &Sim) -> f32 {
        let d = [s.r.pos[0] - s.b.pos[0], s.r.pos[2] - s.b.pos[2]];
        (d[0] * d[0] + d[1] * d[1]).sqrt()
    }

    /// BtlMove_ApplyOrbit: con el objetivo fijado, andar lejos (0xD) de lado da vueltas al rival en vez de alejarse en
    /// línea recta.
    #[test]
    fn andar_de_lado_fijado_da_vueltas() {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.fijado = true;
        s.b.pos = [0.0, 0.0, 13.0]; // a 16 del rival: andar lejos (0xD)
        s.n(1, e());
        let (d0, p0) = (dist(&s), s.b.pos);
        s.n(90, Entrada { sx: 1.0, ..e() });
        let d1 = dist(&s);
        let recorrido = ((s.b.pos[0] - p0[0]).powi(2) + (s.b.pos[2] - p0[2]).powi(2)).sqrt();
        assert!(recorrido > 3.0, "recorrido {}", recorrido);
        // sin la órbita (BtlMove_ApplyOrbit) acaba a 17.36; con ella, lo que queda es el retraso de la cámara
        // (ChrCam_UpdateLockOnYaw gira un cuarto por actualización)
        assert!(d1 - d0 < 1.3, "fijado: {} -> {}", d0, d1);
    }

    /// Con el objetivo fijado, el stick adelante va hacia el rival (BtlMove_TurnYaw modo 0 con chr->camYaw, la cámara
    /// que lo sigue).
    #[test]
    fn adelante_fijado_va_al_rival() {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.fijado = true;
        s.b.pos = [6.0, 0.0, 13.0];
        s.n(1, e());
        let d0 = dist(&s);
        s.n(60, Entrada { sy: -1.0, ..e() });
        let d1 = dist(&s);
        assert!(d1 < d0 - 3.0, "{} -> {}", d0, d1);
        let d = [s.r.pos[0] - s.b.pos[0], s.r.pos[2] - s.b.pos[2]];
        let fw = [batalla::sin(s.b.yaw), batalla::cos(s.b.yaw)];
        assert!((d[0] * fw[0] + d[1] * fw[1]) / d1 > 0.95, "mira al rival");
    }
}

#[cfg(test)]
mod pruebas_paso_3d {
    use super::*;

    /// BtlAct_StepInHandler: BtlMove_Step(2, 1, 3) va hacia el rival también en altura.
    #[test]
    fn paso_adelante_baja_hasta_el_rival() {
        let mut s = Sim::new(true);
        s.log = false;
        s.b.fijado = true;
        s.b.vuelo = true;
        s.b.pos = [0.0, 3.0, 0.0]; // rival en (0, 0, -3): 3 por encima y a 3 en horizontal
        s.n(1, e());
        let y0 = s.b.pos[1];
        s.n(1, Entrada { dash: true, ..e() });
        let mut vista = false;
        for _ in 0..30 {
            s.n(1, e());
            vista |= s.b.accion == batalla::Accion::PasoAdelante;
        }
        assert!(vista, "no hubo paso adelante: {:?}", s.b.accion);
        assert!(s.b.pos[1] < y0 - 1.0, "altura {} -> {}", y0, s.b.pos[1]);
    }
}

/// Choques (combate/choque.rs y las acciones 0xFA..0xFC de batalla.rs) entre el jugador y el oponente del modo
/// agresivo, con la entrada del oponente fija (`Cpu::prueba_entrada`) en vez de la de la IA.
#[cfg(test)]
mod pruebas_choque {
    use super::*;
    use batalla::Accion;

    /// Los dos a 12 de distancia, con el objetivo fijado y en combate (flag 3).
    fn pareja() -> Sim {
        let mut s = Sim::new(false);
        s.log = std::env::var("LOG_CHOQUE").is_ok();
        s.b.pos = [0.0, 0.0, 6.0];
        s.r.pos = [0.0, 0.0, -6.0];
        s.b.opp = s.r.pos;
        s.t = 1;
        let mut c = Box::new(cpu::Cpu::nuevo());
        c.empezar(&mut s.r, &s.b, CHARA.load(std::sync::atomic::Ordering::Relaxed), &s.p, &s.p);
        c.prueba_entrada = Some(e());
        s.c = Some(c);
        s.b.fijado = true;
        s.b.pelea = true;
        s.b.ki = 100000.0;
        let c = s.c.as_mut().unwrap();
        c.b.pelea = true;
        c.b.ki = 100000.0;
        s
    }

    /// Dash dirigido (L + ✕ sin dirección) de los dos a la vez hasta que empieza el choque B.
    fn a_choque_b(s: &mut Sim) {
        let dash = Entrada { carga: true, dash: true, ..e() };
        for k in 0..240 {
            let en = if k < 2 { dash } else { e() };
            s.c.as_mut().unwrap().prueba_entrada = Some(en);
            s.frame(en);
            if s.b.accion == Accion::ChoqueGolpes {
                break;
            }
        }
        s.c.as_mut().unwrap().prueba_entrada = Some(e());
    }

    #[test]
    fn los_dashes_dirigidos_que_se_topan_empiezan_el_choque_b() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = pareja();
        a_choque_b(&mut s);
        let c = s.c.as_ref().unwrap();
        assert!(s.sucesos.contains(&choque::Suceso::Empieza(false)), "sucesos {:?}", s.sucesos);
        assert_eq!(s.b.accion, Accion::ChoqueGolpes);
        assert_eq!(c.b.accion, Accion::ChoqueGolpes);
        assert_eq!(s.b.anim, 0x173);
        assert_eq!(c.b.anim, 0x174);
        assert!(s.b.intocable() && c.b.intocable());
    }

    /// Entrada del jugador que machaca direcciones: el stick cambia de lado cada 2 pasos (una dirección nueva en cada
    /// actualización de 30 Hz, BTLC_DIR_P).
    fn machacar(k: u32) -> Entrada {
        Entrada { sx: if (k / 2) % 2 == 0 { 1.0 } else { -1.0 }, ..e() }
    }

    /// Choque B hasta que la secuencia decide y el perdedor sale volando (o 600 pasos).
    fn jugar_b(s: &mut Sim, mash: bool) -> (bool, i32, i32) {
        let mut decidido = None;
        for k in 0..600u32 {
            s.frame(if mash { machacar(k) } else { e() });
            if decidido.is_none() {
                decidido = s.sucesos.iter().find_map(|x| match x {
                    choque::Suceso::Decidido(g, a, b) => Some((*g, *a, *b)),
                    _ => None,
                });
            }
            let c = s.c.as_ref().unwrap();
            if decidido.is_some() && s.b.accion != Accion::ChoqueGolpes && c.b.accion != Accion::ChoqueGolpes
                && (!c.controla || s.b.accion == Accion::Reaccion) {
                break;
            }
        }
        decidido.expect("sin decidir")
    }

    /// Machacando más que el oponente gana el jugador: 0x175 -> neutral; el oponente 0x176, su daño (cuenta del
    /// jugador × 60) y 0xD5 (sale volando con la máquina de reacciones). El oponente también machaca (el mando
    /// IA del juego, BtlAiStep_Unk14: gira las direcciones de la cruceta): con los datos de la IA su cuenta pasa de la
    /// que daría el reloj solo (una cada 4 actualizaciones); sin ellos la IA no corre.
    #[test]
    fn machacando_mas_gana_el_choque_b() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = pareja();
        a_choque_b(&mut s);
        // ya en el choque, el oponente vuelve a la entrada de su IA
        s.c.as_mut().unwrap().prueba_entrada = None;
        let ia = s.c.as_ref().unwrap().ia.lista();
        let vida0 = s.r.salud;
        let mut vio_175 = false;
        let mut vio_176 = false;
        let mut decidido = None;
        for k in 0..600u32 {
            s.frame(machacar(k));
            vio_175 |= s.b.anim == 0x175;
            vio_176 |= s.c.as_ref().unwrap().b.anim == 0x176;
            if decidido.is_none() {
                decidido = s.sucesos.iter().find_map(|x| match x {
                    choque::Suceso::Decidido(g, a, b) => Some((*g, *a, *b)),
                    _ => None,
                });
            }
            if s.r.accion == rival::RAccion::Volando {
                break;
            }
        }
        let (gana, c0, c1) = decidido.expect("sin decidir");
        assert!(gana, "cuentas {} / {}", c0, c1);
        assert!(c0 > c1, "cuentas {} / {}", c0, c1);
        if ia {
            assert!(c1 > 0x4C / 4 + 4, "el oponente no machaca: {}", c1);
        }
        assert!(vio_175 && vio_176);
        assert_eq!(s.r.accion, rival::RAccion::Volando, "el perdedor sale volando (0xD5)");
        let dano = s.sucesos.iter().find_map(|x| match x {
            choque::Suceso::Dano(false, d) => Some(*d),
            _ => None,
        });
        let d = dano.expect("sin daño al oponente");
        assert!(d > 0 && s.r.salud == vida0 - d, "daño {} vida {} -> {}", d, vida0, s.r.salud);
        // c0 + 1 (el ganador cuenta uno más al recibir 0xBF; y puede contar otro en esa misma actualización) × 60,
        // redondeado a múltiplo de 10
        assert!((d - (c0 + 2) * 60).abs() <= 10 || d < (c0 + 2) * 60, "daño {} cuenta {}", d, c0);
        // el ganador vuelve a neutral
        for _ in 0..200 {
            s.frame(e());
            if s.b.accion == Accion::Neutral {
                break;
            }
        }
        assert_eq!(s.b.accion, Accion::Neutral);
        assert!(!s.c.as_ref().unwrap().controla, "la IA suelta al oponente que sale volando");
    }

    /// Los dos con un rayo que se tocan de frente (held flag 0xAA): 0x130..0x132.
    fn a_choque_de_rayos(s: &mut Sim) {
        s.b.forzar_lucha();
        let c = s.c.as_mut().unwrap();
        c.b.forzar_lucha();
        c.b.igualar_tick(s.b.tick());
        for _ in 0..4 {
            s.frame(e());
            if s.b.accion_choque() == 0x130 && s.c.as_ref().unwrap().b.accion_choque() == 0x130 {
                return;
            }
        }
        panic!("no entran en el choque de rayos: {:#x}", s.b.accion_choque());
    }

    /// BtlClash_UpdateA: 0x6A cuadros, los 0x3C primeros sin mover la ventaja, 0x10 con la cara del que va ganando y de
    /// cuatro en cuatro hasta 0x47. Gana quien más ha pulsado: el perdedor recibe el daño de la técnica del ganador más
    /// la mitad de la suya, 0x104 (0x172) y cae (0xD9); el ganador vuelve a neutral.
    #[test]
    fn machacando_mas_se_gana_el_choque_de_rayos() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        for gana in [true, false] {
            let mut s = pareja();
            a_choque_de_rayos(&mut s);
            assert_eq!(s.b.anim, 0x108); // sin datos de la técnica (kind 0): el bucle de disparo
            assert!(s.b.intocable() && s.c.as_ref().unwrap().b.intocable());
            let vida = [s.c.as_ref().unwrap().jug.salud, s.r.salud];
            let (mut t2, mut t4, mut pasos) = (0, 0, 0);
            let mut fin = None;
            for k in 0..900u32 {
                let m = machacar(k);
                s.c.as_mut().unwrap().prueba_entrada = Some(if gana { e() } else { m });
                s.frame(if gana { m } else { e() });
                pasos += 1;
                match s.ch.estado {
                    2 => t2 += 1,
                    4 => t4 += 1,
                    _ => {}
                }
                if t2 > 0 && t2 < 0x3C * 2 - 4 {
                    assert_eq!(s.ch.ventaja, 0);
                }
                fin = s.sucesos.iter().find_map(|x| match x {
                    choque::Suceso::Rayos { gana_jugador, dano, .. } => Some((*gana_jugador, *dano)),
                    _ => None,
                });
                if fin.is_some() {
                    break;
                }
            }
            let (g, dano) = fin.expect("sin decidir");
            assert_eq!(g, gana);
            // 0x6A actualizaciones en el estado 2 (dos pasos cada una; el primero lo pone el estado 1)
            assert!((t2 as i32 - 0x6A * 2).abs() <= 2, "{} pasos en el estado 2, {} en total", t2, pasos);
            assert!(t4 > 0);
            let c = s.c.as_ref().unwrap();
            let despues = [c.jug.salud, s.r.salud];
            assert_eq!(vida[gana as usize] - despues[gana as usize], dano);
            assert_eq!(vida[!gana as usize], despues[!gana as usize]);
            for _ in 0..4 {
                s.frame(e());
            }
            let c = s.c.as_ref().unwrap();
            let (g, p) = if gana { (&s.b, &c.b) } else { (&c.b, &s.b) };
            assert_eq!(g.accion_choque(), 0);
            assert_eq!((p.accion, p.anim), (Accion::ChoquePierde, 0x172));
            assert!(p.tiempo_parado());
            let mut cae = false;
            for _ in 0..300 {
                s.frame(e());
                let r = if gana { s.r.accion } else { s.c.as_ref().unwrap().jug.accion };
                // en el suelo, la caída 0xD9 pasa en el mismo paso a 0xDC
                cae |= matches!(r, rival::RAccion::Cayendo | rival::RAccion::Suelo);
            }
            assert!(cae, "el perdedor cae sin control (0xD9)");
        }
    }

    /// Sin machacar, gana el oponente (su IA machaca, BtlAiStep_Unk14): el jugador pasa a 0x176, recibe el daño y sale
    /// volando con su máquina de reacciones (Accion::Reaccion). Sin los datos de la IA no corre y se salta.
    #[test]
    fn sin_machacar_pierde_el_jugador() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = pareja();
        a_choque_b(&mut s);
        s.c.as_mut().unwrap().prueba_entrada = None;
        if !s.c.as_ref().unwrap().ia.lista() {
            return;
        }
        let (gana, c0, c1) = jugar_b(&mut s, false);
        assert!(!gana && c1 > c0, "cuentas {} / {}", c0, c1);
        let c = s.c.as_ref().unwrap();
        assert_eq!(s.b.accion, Accion::Reaccion);
        assert_eq!(c.jug.accion, rival::RAccion::Volando);
        assert!(c.jug.salud < rival::SALUD_MAX);
    }

    /// Choque C forzado (el flag 0x62: 0x48 no lo levanta nada del port): 0xFB -> 0xFC; cada intercambio con el
    /// botón pedido es un punto del jugador; con 7 seguidos gana (0x175) y el oponente pierde (0x176, cuenta × 600).
    fn a_choque_c(s: &mut Sim) {
        s.frame(e());
        let tick = s.b.tick();
        let c = s.c.as_mut().unwrap();
        s.b.forzar_choque(true);
        c.b.forzar_choque(true);
        c.b.igualar_tick(tick);
        for _ in 0..200 {
            s.frame(e());
            if s.b.accion == Accion::ChoqueIntercambio {
                break;
            }
        }
        assert_eq!(s.b.accion, Accion::ChoqueIntercambio);
        assert_eq!(s.c.as_ref().unwrap().b.accion, Accion::ChoqueIntercambio);
    }

    /// Juega el choque C: `bien` decide si en cada aviso se pulsa el botón pedido o el siguiente. Devuelve los
    /// puntos (del jugador, del oponente) antes del que decide (o 3000 pasos) y la decisión con las cuentas.
    fn jugar_c(s: &mut Sim, bien: impl Fn(usize) -> bool) -> (u32, u32, Option<(bool, i32, i32)>) {
        let mut n = 0;
        let mut pulsado = false;
        for _ in 0..3000 {
            let aviso = s.ch.aviso(&s.b);
            let mut en = e();
            if s.b.choque.t < 4 {
                pulsado = false; // intercambio nuevo (el aviso ya está en su primera actualización)
            }
            if let Some(choque::Aviso::Boton(b)) = aviso {
                if !pulsado && s.b.choque.t >= 4 {
                    let b = if bien(n) { b } else { (b + 1) & 3 };
                    match b {
                        0 => en.guardia = true,
                        1 => en.dash = true,
                        2 => en.blast = true,
                        _ => en.rush = true,
                    }
                    pulsado = true;
                    n += 1;
                }
            } else {
                pulsado = false;
            }
            s.frame(en);
            if s.sucesos.iter().any(|x| matches!(x, choque::Suceso::Decidido(..))) {
                break;
            }
        }
        let p0 = s.sucesos.iter().filter(|x| **x == choque::Suceso::Punto(true)).count() as u32;
        let p1 = s.sucesos.iter().filter(|x| **x == choque::Suceso::Punto(false)).count() as u32;
        let d = s.sucesos.iter().find_map(|x| match x {
            choque::Suceso::Decidido(g, a, b) => Some((*g, *a, *b)),
            _ => None,
        });
        (p0, p1, d)
    }

    #[test]
    fn choque_c_el_boton_pedido_cuenta_y_siete_deciden() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = pareja();
        a_choque_c(&mut s);
        let vida0 = s.r.salud;
        let (p0, p1, d) = jugar_c(&mut s, |_| true);
        // (el último punto llega como la decisión)
        assert_eq!((p0, p1), (6, 0), "puntos");
        assert_eq!(d, Some((true, 7, 0)));
        // el ganador 0x175 -> neutral; el perdedor 0x176: 7 × 600 de daño y sale volando
        let mut vio = (false, false);
        for _ in 0..400 {
            s.frame(e());
            vio.0 |= s.b.anim == 0x175;
            vio.1 |= s.c.as_ref().unwrap().b.anim == 0x176;
            if s.r.accion == rival::RAccion::Volando && s.b.accion == Accion::Neutral {
                break;
            }
        }
        assert!(vio.0 && vio.1, "{:?}", vio);
        assert_eq!(s.r.accion, rival::RAccion::Volando);
        assert!(s.sucesos.contains(&choque::Suceso::Dano(false, vida0 - s.r.salud)));
        assert!(vida0 - s.r.salud >= 7 * 600 / 2, "daño {}", vida0 - s.r.salud);
    }

    /// El botón equivocado no cuenta (el punto es del oponente); con los puntos repartidos el choque sigue hasta que
    /// alguien va por delante pasados los 7 intercambios.
    #[test]
    fn choque_c_el_boton_equivocado_no_cuenta() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = pareja();
        a_choque_c(&mut s);
        // bien, mal, bien, mal...: 4 / 3 tras 7 -> gana el jugador; el oponente puntúa con los fallos
        let (p0, p1, d) = jugar_c(&mut s, |n| n % 2 == 0);
        assert_eq!((p0, p1), (3, 3));
        assert_eq!(d, Some((true, 4, 3)));
        // todo mal: gana el oponente 0 / 7 y el jugador sale volando
        let mut s = pareja();
        a_choque_c(&mut s);
        let (p0, p1, d) = jugar_c(&mut s, |_| false);
        assert_eq!((p0, p1, d), (0, 6, Some((false, 0, 7))));
        for _ in 0..400 {
            s.frame(e());
            if s.b.accion == Accion::Reaccion {
                break;
            }
        }
        assert_eq!(s.b.accion, Accion::Reaccion);
        assert!(s.c.as_ref().unwrap().jug.salud < rival::SALUD_MAX);
    }
}

/// La transformación del oponente con IA (RemakePSPAlpha_46): BtlAiSense_CheckBit56 (src/battle/btl_ai_act.c:842),
/// BtlCharApi_PickTransformSlot (btl_capi_b.c:618) y, con los datos del juego, un combate en que la CPU se transforma
/// con la acción 0x58 de la IA y paga sus barras de Blast.
#[cfg(test)]
mod pruebas_transformacion_cpu {
    use super::*;
    use crate::ia::{Formas, Ia};

    /// Una IA sin datos con los parámetros de IA 0xF / 0x107 (límite de vida 40 % a cualquier nivel), vida 30 %, siete
    /// barras y la ranura por defecto 0 (destino posible, 1 barra) lista.
    fn ia() -> Ia {
        let mut ia = Ia::nueva();
        ia.param[0xF] = 40;
        ia.param[0x107] = 40;
        ia.m.yo.vida_max = 1000;
        ia.m.yo.vida = 300;
        ia.m.yo.blast = 700000;
        ia.m.yo.formas = Formas { coste: [100000, 200000, 300000, 0], defecto: 0, n: 3,
            posible: [true, true, true, false], ..Default::default() };
        ia
    }

    #[test]
    fn bit56_con_poca_vida_y_barras() {
        let mut a = ia();
        assert!(a.bit56());
        assert_eq!(a.t18, -1);
        assert_eq!(a.coste_transformacion(), 100000);
        assert!(a.puede_transformarse());
    }

    /// Con la vida por encima del límite del nivel, no.
    #[test]
    fn bit56_no_con_la_vida_alta() {
        let mut a = ia();
        a.m.yo.vida = 401;
        assert!(!a.bit56());
        a.m.yo.vida = 400; // 40 % justo: (f32)limit < ratio * 100 no se cumple
        assert!(a.bit56());
    }

    /// BtlCharApi_IsChangingForm: durante el cambio de forma y las 600 actualizaciones siguientes, no.
    #[test]
    fn bit56_no_hasta_600_tras_cambiar_de_forma() {
        let mut a = ia();
        a.m.yo.cambia_forma = true;
        assert!(!a.bit56());
        assert_eq!(a.t18, 600);
        a.m.yo.cambia_forma = false;
        for i in 0..599 {
            assert!(!a.bit56(), "actualización {}", i);
        }
        assert!(a.bit56());
    }

    /// Sin barras para el coste, sin ranura por defecto, con su destino imposible o con coste 0, no.
    #[test]
    fn bit56_no_sin_barras_ni_ranura() {
        let mut a = ia();
        a.m.yo.blast = 99999;
        assert!(!a.bit56());
        let mut a = ia();
        a.m.yo.formas.defecto = -1;
        assert!(!a.bit56());
        assert_eq!(a.coste_transformacion(), 0);
        let mut a = ia();
        a.m.yo.formas.posible[0] = false;
        assert!(!a.bit56());
        let mut a = ia();
        a.m.yo.formas.coste[0] = 0;
        assert!(!a.bit56());
        // sin ranuras con destino, GetTransformCost da 0 aunque la de por defecto tenga coste
        let mut a = ia();
        a.m.yo.formas.n = 0;
        assert!(!a.bit56());
    }

    /// PickTransformSlot: las ranuras con coste que se pueden pagar, y la 3 también con coste 0 (con el 2 %).
    #[test]
    fn eleccion_de_ranura() {
        let mut a = ia();
        // con 0 barras solo la ranura 3 (coste 0)
        a.m.yo.blast = 0;
        for _ in 0..50 {
            assert_eq!(a.elegir_transformacion(), 3);
        }
        // con 2.5 barras: 0, 1 y la 3 (2 % la 3, 58 % la 0, 40 % la 1)
        a.m.yo.blast = 250000;
        let mut n = [0u32; 4];
        for _ in 0..10000 {
            n[a.elegir_transformacion() as usize] += 1;
        }
        assert_eq!(n[2], 0);
        assert!(n[3] > 100 && n[3] < 350, "{:?}", n);
        assert!(n[0] > 5300 && n[0] < 6300, "{:?}", n);
        assert!(n[1] > 3500 && n[1] < 4500, "{:?}", n);
        // sin la 3 (coste 0 de una ranura 3 cuenta; si la 3 cuesta más de lo que hay, no): 0 / 1 al 50 %
        a.m.yo.formas.coste[3] = 900000;
        let mut n = [0u32; 4];
        for _ in 0..10000 {
            n[a.elegir_transformacion() as usize] += 1;
        }
        assert!(n[2] == 0 && n[3] == 0 && n[0] > 4500 && n[1] > 4500, "{:?}", n);
        // nada que pagar: −1
        a.m.yo.blast = 50000;
        assert_eq!(a.elegir_transformacion(), -1);
    }

    /// Con los datos del juego: el oponente con IA es Goku (End) en su forma base (c3, formas c3..c6) o en Super
    /// Saiyan (c4) con la vida al 30 % y barras de Blast; el jugador se mueve al azar. La CPU se transforma (regla
    /// del grupo 56 -> acción 0x58 -> R3 + dirección de la ranura elegida) a un destino de sus ranuras, paga las
    /// barras de la ranura (BtlParam_GetSlotCost de la forma de la que sale) y no vuelve a hacerlo en 600
    /// actualizaciones. Sin los datos se salta.
    #[test]
    fn la_cpu_se_transforma_y_paga_sus_barras() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let charas = vec![3u32, 4, 5, 6];
        let hay = std::path::Path::new("assets/comun_ia.bin").exists()
            && charas.iter().all(|c| std::path::Path::new(&format!("assets/c{}_param.bin", c)).exists()
                && std::path::Path::new(&format!("assets/c{}_ia.bin", c)).exists());
        if !hay {
            eprintln!("la_cpu_se_transforma_y_paga_sus_barras: sin los datos de c3..c6 en assets/, se salta");
            return;
        }
        for inicio in [0usize, 1] {
            let mut s = Sim::new(false);
            s.log = false;
            s.p = unsafe { batalla::cargar_params(charas[inicio]) };
            let mut pr = unsafe { batalla::cargar_params(charas[inicio]) };
            pr.flags2 = 0xFFFF_FFFF;
            s.pr = Some(pr);
            s.formas_cpu = Some((charas.clone(), inicio));
            let mut c = Box::new(cpu::Cpu::nuevo());
            c.poner_formas(&charas, inicio, None);
            c.empezar(&mut s.r, &s.b, charas[inicio], &s.p, s.pr.as_ref().unwrap());
            s.c = Some(c);
            s.r.salud = rival::SALUD_MAX * 3 / 10;
            let mut x: u32 = 99 + inicio as u32;
            let mut e = Entrada::default();
            for t in 0..60000u32 {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                if x % 8 == 0 {
                    let v = x >> 3;
                    e = Entrada { sx: (v % 3) as f32 - 1.0, sy: ((v >> 2) % 3) as f32 - 1.0, guardia: v >> 7 & 3 == 0,
                        ..Entrada::default() };
                }
                // la vida del rival se queda baja (por debajo del límite de la IA) y la del jugador no se acaba
                s.r.salud = s.r.salud.min(rival::SALUD_MAX * 3 / 10).max(1);
                if let Some(c) = s.c.as_mut() {
                    c.jug.salud = rival::SALUD_MAX;
                    // (no en medio de una transformación: falsearía el coste que se comprueba abajo)
                    if t % 600 == 0 && c.b.accion != batalla::Accion::Transformacion {
                        c.b.blast = c.b.blast_max;
                    }
                }
                s.frame(e);
            }
            let formas = &s.formas_cpu.as_ref().unwrap().0;
            eprintln!("c{}: transformaciones de la CPU (cuadro, forma, blast antes, después): {:?}", charas[inicio],
                s.tr_cpu);
            assert!(!s.tr_cpu.is_empty(), "c{}: la CPU no se transformó", charas[inicio]);
            let mut forma = inicio;
            let mut ultima: Option<u32> = None;
            for &(t, n, antes, despues) in &s.tr_cpu {
                // el coste: la ranura de los parámetros de la forma de la que sale cuyo destino es la nueva
                let p = unsafe { batalla::cargar_params(formas[forma]) };
                let ranura = p.tr_destino.iter().position(|&d| d as u32 == formas[n]);
                let coste = ranura.map_or(0, |i| p.tr_coste[i] as i32 * 100000);
                // a una forma que es el destino de una de sus ranuras (BtlAct_CanTransform: +0x98 != 0xFF)
                assert!(p.tr_destino.contains(&(formas[n] as u8)), "t={}: c{} -> c{} sin ranura", t, formas[forma],
                    formas[n]);
                assert!(antes >= coste, "t={}: sin barras {} < {}", t, antes, coste);
                // lo que recupera la barra entre el principio y el cambio de forma (el reloj está parado: nada)
                assert!((despues - (antes - coste)).abs() < 1000, "t={}: {} -> {} con coste {}", t, antes, despues,
                    coste);
                if let Some(u) = ultima {
                    // 600 actualizaciones de 30 Hz = 1200 pasos de 60 Hz desde el final del cambio anterior
                    assert!(t - u > 1200, "t={}: otra transformación a los {} pasos", t, t - u);
                }
                ultima = Some(t);
                forma = n;
            }
        }
    }
}
/// Movimiento con el objetivo fijado (17-12-2026): X solo de lejos hace el dash hacia el rival (condición 3,
/// BtlDecide_Main máscara 0x8) y en vuelo, adelante va directo al rival aunque esté más alto (BtlMove_TurnPitch modo 2
/// en BtlAct_MoveHandler / BtlAct_CloseMoveHandler, con BtlMove_SetDirection 3 / 1).
#[cfg(test)]
mod pruebas_fijado {
    use super::*;
    use batalla::Accion;

    fn lejos(pos: [f32; 3], rival: [f32; 3], vuelo: bool) -> Sim {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.pos = pos;
        s.r.pos = rival;
        s.b.opp = s.r.pos;
        s.b.fijado = true;
        s.b.pelea = true;
        s.b.ki = 100000.0;
        s.b.vuelo = vuelo;
        s.t = 1;
        s
    }

    #[test]
    fn x_solo_de_lejos_hace_el_dash() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = lejos([0.0, 0.0, 30.0], [0.0, 0.0, 0.0], false);
        let mut vio = false;
        for _ in 0..40 {
            s.frame(Entrada { dash: true, ..Entrada::default() });
            vio |= s.b.accion == Accion::Dash;
        }
        assert!(vio, "sin dash: {:?}", s.b.accion);
        assert!(s.b.pos[2] < 20.0 && s.b.pos[0].abs() < 0.5, "no fue hacia el rival: {:?}", s.b.pos);
    }

    #[test]
    fn en_vuelo_adelante_va_al_rival_mas_alto() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut s = lejos([0.0, 2.0, 30.0], [0.0, 12.0, 0.0], true);
        for _ in 0..240 {
            s.r.pos = [0.0, 12.0, 0.0];
            s.frame(Entrada { sy: -1.0, ..Entrada::default() });
        }
        assert!((s.b.pos[1] - 12.0).abs() < 1.0 && s.b.pos[2] < 2.0, "no llegó al rival: {:?}", s.b.pos);
    }
}

/// El agua (combate/agua.rs) en los escenarios que la tienen. Se saltan si faltan sus eNN_col.bin.
#[cfg(test)]
mod pruebas_agua {
    use super::*;
    use crate::batalla::Accion;

    struct Mapa(#[allow(dead_code)] std::sync::MutexGuard<'static, ()>);
    impl Drop for Mapa {
        fn drop(&mut self) {
            colision::quitar();
            agua::poner(None);
        }
    }

    /// Carga el escenario y busca un punto con `hondo` metros de agua o más: (x, z, fondo).
    fn hondo(esc: u32, hondo: f32) -> Option<(Mapa, [f32; 3])> {
        let g = colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        let ruta = format!("{}/../../../BT3Assets/psp/assets/e{:02}_col.bin", env!("CARGO_MANIFEST_DIR"), esc);
        let d = std::fs::read(ruta).ok()?;
        unsafe { *(&raw mut colision::USAR) = true };
        assert!(colision::cargar_de(&d));
        agua::poner(Some(esc));
        let m = Mapa(g);
        let n = agua::nivel(esc).unwrap();
        let lim = colision::limites().unwrap().0 * 0.8;
        let mut hallado = None;
        for i in -40i32..=40 {
            for j in -40i32..=40 {
                let (x, z) = (i as f32 * lim / 40.0, j as f32 * lim / 40.0);
                if x * x + z * z > lim * lim {
                    continue;
                }
                if let Some((y, _)) = colision::suelo(x, z, 70.0) {
                    if y < n - hondo {
                        if hallado.is_none_or(|h: [f32; 3]| x * x + z * z < h[0] * h[0] + h[2] * h[2]) {
                            hallado = Some([x, y, z]);
                        }
                    }
                }
            }
        }
        hallado.map(|h| (m, h))
    }

    fn sim_en(p: [f32; 3]) -> Sim {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.pos = p;
        s.b.fijado = false;
        s.t = 1; // sin la colocación del primer cuadro
        s
    }

    #[test]
    fn cae_al_agua_y_flota() {
        for esc in [2, 10, 11, 12, 14, 22, 33] {
            let Some((_m, h)) = hondo(esc, 4.0) else { continue };
            let n = agua::nivel(esc).unwrap();
            let mut s = sim_en([h[0], n + 4.0, h[2]]);
            s.r.pos = [h[0] + 3.0, n + 4.0, h[2]];
            for _ in 0..240 {
                s.frame(e());
            }
            assert!(s.b.agua.hundido && s.b.vuelo && s.b.pos[1] > h[1] + 1.0, "{} {:?} fondo {:?}", esc, s.b.pos, h);
        }
    }

    #[test]
    fn dash_y_subida_en_el_agua() {
        let Some((_m, h)) = hondo(14, 20.0) else { return };
        let n = agua::nivel(14).unwrap();
        let mut s = sim_en([h[0], n - 8.0, h[2]]);
        s.b.vuelo = true;
        s.r.pos = [h[0], n - 8.0, h[2] + 60.0];
        for _ in 0..4 {
            s.frame(e());
        }
        assert!(s.b.agua.hundido);
        // el dash, a la velocidad 5 de su parámetro
        let a = s.b.pos;
        let mut rapido = 0.0f32;
        for _ in 0..40 {
            let p = s.b.pos;
            s.frame(Entrada { dash: true, ..e() });
            let d = [s.b.pos[0] - p[0], s.b.pos[1] - p[1], s.b.pos[2] - p[2]];
            rapido = rapido.max((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() * 2.0);
        }
        assert!(s.b.accion == Accion::Dash && (rapido - s.p.v(5)).abs() < 0.02, "{} {:?} {:?}", rapido, a, s.b.pos);
        // y con subir sale a la superficie y sigue volando
        for _ in 0..600 {
            s.frame(Entrada { subir: true, ..e() });
        }
        assert!(!s.b.agua.hundido && s.b.pos[1] > n && s.b.vuelo, "{:?} {:?}", s.b.pos, s.b.accion);
    }

    #[test]
    fn tumbado_en_el_agua_flota_y_se_recupera_en_el_aire() {
        let Some((_m, h)) = hondo(14, 20.0) else { return };
        let n = agua::nivel(14).unwrap();
        let mut s = sim_en([h[0], n + 15.0, h[2]]);
        s.b.vuelo = true;
        s.r.pos = [h[0], n + 3.0, h[2]];
        s.r.lanzar_abajo_de_prueba();
        let (mut flota, mut sale) = (false, false);
        for _ in 0..400 {
            s.frame(e());
            flota |= matches!(s.r.anim, 0xD7 | 0xD8);
            sale |= flota && matches!(s.r.anim, 0xEA | 0xEB);
        }
        assert!(flota && sale, "flota {} sale {} {:?}", flota, sale, s.r.pos);
    }
}

/// El ring del Torneo (combate/torneo.rs), con el e04_col.bin real. Se saltan si falta.
#[cfg(test)]
mod pruebas_torneo {
    use super::*;

    struct Mapa(#[allow(dead_code)] std::sync::MutexGuard<'static, ()>);
    impl Drop for Mapa {
        fn drop(&mut self) {
            colision::quitar();
            torneo::poner(None);
        }
    }

    fn torneo() -> Option<Mapa> {
        let g = colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        let d = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../BT3Assets/psp/assets/e04_col.bin")).ok()?;
        unsafe { *(&raw mut colision::USAR) = true };
        assert!(colision::cargar_de(&d));
        torneo::poner(Some(4));
        Some(Mapa(g))
    }

    fn sim(b: [f32; 3], r: [f32; 3]) -> Sim {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.pos = b;
        s.r.pos = r;
        s.t = 1;
        s
    }

    #[test]
    fn libre_flota_fuera_del_ring_y_pisa_dentro() {
        let Some(_m) = torneo() else { return };
        let mut s = sim([30.0, 5.0, 0.0], [0.0, 1.3, 0.0]);
        for _ in 0..240 {
            s.frame(e());
        }
        assert!((s.b.pos[1] - 1.0).abs() < 0.01 && s.b.vuelo && !s.b.ring.fuera, "{:?} {:?}", s.b.pos, s.b.ring);
        assert!((s.r.pos[1] - 1.2).abs() < 0.01 && s.r.cuerpo.en_suelo && !s.r.ring.fuera, "{:?}", s.r.pos);
    }

    #[test]
    fn lanzado_libre_se_recupera_y_vencido_cae_fuera() {
        let Some(_m) = torneo() else { return };
        for vivo in [true, false] {
            let mut s = sim([0.0, 1.3, 0.0], [30.0, 6.0, 0.0]);
            if !vivo {
                s.r.salud = 0;
            }
            s.r.lanzar_abajo_de_prueba();
            for _ in 0..150 {
                s.frame(e());
            }
            assert_eq!(s.r.ring.fuera, !vivo, "vivo {} {:?} anim {:x}", vivo, s.r.pos, s.r.anim);
            assert!(if vivo { s.r.pos[1] >= 1.0 } else { s.r.pos[1] < 0.2 }, "vivo {} {:?}", vivo, s.r.pos);
        }
    }
}

/// Pruebas rápidas (Logic/src/interfaz/pruebas.rs): lectura de `pruebas.txt`.
#[cfg(test)]
mod pruebas_rapidas {
    use crate::pruebas::{Lista, Modo, Valor};

    const NOMBRES: [&str; 4] = ["Goku (Early)", "Goku (Mid)", "Vegeta", "Cell (1st Form)"];

    fn leer(t: &str) -> Box<Lista> {
        let mut l = Box::new(Lista::nueva());
        l.leer(t.as_bytes());
        l
    }

    #[test]
    fn lee_secciones_claves_y_comentarios() {
        let l = leer("\u{feff}# cabecera\r\n[ssj_vs_cell]\r\np1 = 1\r\nP1_Forma = 2 ; comentario\r\np1_traje=3\r\n\
            p1_danado = si\r\np2 = cell\r\nmodo = AGRESIVO\r\ndificultad = 4\r\nmapa = 3\r\ncielo = no\r\n\
            debug = no\r\n\r\n[otra]\r\nmodo = guardia\r\nauto = si\r\n");
        assert_eq!(l.n_errores, 0, "errores: {:?}", &l.errores[..l.n_errores.min(8)]);
        assert_eq!(l.n, 2);
        let p = &l.pruebas[0];
        assert_eq!(p.nombre(), "ssj_vs_cell");
        assert_eq!(p.p[0].personaje, Valor::Num(1));
        assert_eq!(p.p[0].forma, Valor::Num(2));
        assert_eq!(p.p[0].traje, Some(3));
        assert_eq!(p.p[0].danado, Some(true));
        assert_eq!(p.p[1].personaje.texto(), b"cell");
        assert_eq!(p.modo, Modo::Agresivo);
        assert_eq!(p.dificultad, Valor::Num(4));
        assert_eq!(p.mapa, Valor::Num(3));
        assert_eq!(p.cielo.bool(), Some(false));
        assert_eq!(p.debug, Some(false));
        assert!(!p.auto);
        assert_eq!(l.pruebas[1].modo, Modo::Guardia);
        assert_eq!(l.automatica(None), Some(1));
        assert_eq!(l.automatica(Some(b"SSJ_VS_CELL")), Some(0));
        assert_eq!(l.automatica(Some(b"nada")), None);
    }

    #[test]
    fn cuenta_las_lineas_que_no_entiende() {
        // clave antes de la sección, clave desconocida, traje fuera de rango, modo desconocido, sección sin cerrar
        let l = leer("p1 = 0\n[a]\nvelocidad = 2\np1_traje = 7\nmodo = loco\n[b\np2 = 1\n");
        assert_eq!(l.n, 1);
        assert_eq!(l.n_errores, 6);
        assert_eq!(&l.errores[..6], &[1, 3, 4, 5, 6, 7]);
    }

    #[test]
    fn no_pasa_de_16_pruebas() {
        let mut t = String::new();
        for i in 0..20 {
            t += &format!("[p{i}]\nmodo = pasivo\n");
        }
        let l = leer(&t);
        assert_eq!(l.n, crate::pruebas::MAX_PRUEBAS);
        // las 4 secciones de más y sus claves
        assert_eq!(l.n_errores, 8);
    }

    #[test]
    fn busca_por_numero_nombre_exacto_o_parte() {
        let v = |s: &str| {
            let mut l = Lista::nueva();
            l.leer(format!("[x]\np1 = {s}\n").as_bytes());
            l.pruebas[0].p[0].personaje
        };
        let it = || NOMBRES.iter().copied();
        assert_eq!(v("2").buscar(it()), Some(2));
        assert_eq!(v("9").buscar(it()), None);
        assert_eq!(v("vegeta").buscar(it()), Some(2));
        assert_eq!(v("goku").buscar(it()), Some(0));
        assert_eq!(v("mid").buscar(it()), Some(1));
        assert_eq!(v("freezer").buscar(it()), None);
        assert_eq!(Valor::Nada.buscar(it()), None);
    }
}

/// Pruebas rápidas: claves del combate (ready, ki, barras, técnica) y la técnica automática pulsada sobre `Batalla`.
#[cfg(test)]
mod pruebas_rapidas_combate {
    use super::{e, Sim};
    use crate::batalla::{self, Accion, Evento};
    use crate::pruebas::{entrada_tecnica, Cant, Lista, Tecnica};

    #[test]
    fn lee_las_claves_del_combate() {
        let mut l = Box::new(Lista::nueva());
        l.leer(b"[t]\nready = no\np1_ki = max\np1_blast = 3\np1_max_power = si\np1_infinito = si\n\
            p1_tecnica = Ultimate\np2_ki = 20000\np2_blast = max\n[u]\np1_tecnica = 2\n[v]\np1_tecnica = kiblast\n\
            p2_tecnica = ultimate\np1_ki = mucho\n");
        assert_eq!(l.n, 3);
        // p2_tecnica (el P2 lo mueve la IA) y p1_ki = mucho
        assert_eq!(l.n_errores, 2);
        let c = l.pruebas[0].combate;
        assert!(!c.ready);
        assert_eq!(c.r[0].ki, Some(Cant::Max));
        assert_eq!(c.r[0].blast, Some(Cant::N(3)));
        assert!(c.r[0].max_power == Some(true) && c.r[0].infinito);
        assert_eq!(c.tecnica, Some(Tecnica::Ranura(4)));
        assert_eq!(c.r[1].ki, Some(Cant::N(20000)));
        assert_eq!(c.r[1].blast, Some(Cant::Max));
        assert!(l.pruebas[1].combate.ready);
        assert_eq!(l.pruebas[1].combate.tecnica, Some(Tecnica::Ranura(2)));
        assert_eq!(l.pruebas[2].combate.tecnica, Some(Tecnica::KiBlast));
    }

    #[test]
    fn aplica_ki_barras_y_max_power() {
        let mut b = batalla::Batalla::nuevo();
        let mut l = Box::new(Lista::nueva());
        l.leer(b"[t]\np1_ki = 70000\np1_blast = 9\np1_max_power = si\n");
        crate::pruebas::aplicar_recursos(&l.pruebas[0].combate.r[0], &mut b, false);
        assert_eq!(b.ki, 70000.0);
        assert_eq!(b.blast, b.blast_max); // 9 barras se quedan en el máximo
        assert!(b.potenciado && b.max_power == 30000);
        b.ki = 0.0;
        b.blast = 0;
        let mut l = Box::new(Lista::nueva());
        l.leer(b"[t]\np1_infinito = si\n");
        crate::pruebas::recursos_infinitos(&l.pruebas[0].combate.r[0], &mut b);
        assert_eq!((b.ki, b.blast), (batalla::KI_MAX, b.blast_max));
    }

    /// Pulsa la técnica automática sobre la batalla y devuelve los eventos que dio y la acción al terminar.
    fn pulsar(s: &mut Sim, tec: Tecnica) -> (Vec<Evento>, Accion) {
        let mut ev = Vec::new();
        let mut t = 0;
        while let Some(en) = entrada_tecnica(tec, t) {
            s.frame(en);
            if let Some(x) = s.b.evento {
                ev.push(x);
            }
            t += 1;
        }
        (ev, s.b.accion)
    }

    fn sim() -> Sim {
        let mut s = Sim::new(false);
        s.log = false;
        s.b.fijado = true;
        s.b.pelea = true;
        s.b.ki = batalla::KI_MAX;
        // las tres técnicas con datos mínimos (el simulador no lee c<pers>_param.bin desde las pruebas)
        for k in 0..3 {
            s.p.tec[k] = batalla::Tec { id: 0x1CE, tipo: 0, ki: 30000.0, dano: 1000, vel: 400.0, giro: 0.0,
                tiempo: 2.0, ..Default::default() };
        }
        s.n(20, e());
        s
    }

    #[test]
    fn la_tecnica_automatica_lanza_cada_ranura() {
        for r in 2..=4u8 {
            let mut s = sim();
            // la Ultimate pide Max Power (como hace main.rs con p1_tecnica = ultimate)
            crate::pruebas::aplicar_recursos(&crate::pruebas::Recursos::NADA, &mut s.b, r == 4);
            let ki0 = s.b.ki;
            let (mut ev, mut acc) = pulsar(&mut s, Tecnica::Ranura(r));
            // al lado del rival sale antes el paso atrás 0x1B y la técnica después (t39/04)
            for _ in 0..60 {
                if ev.iter().any(|x| matches!(x, Evento::Tecnica(_))) {
                    break;
                }
                s.frame(e());
                ev.extend(s.b.evento);
                acc = s.b.accion;
            }
            assert!(ev.iter().any(|x| matches!(x, Evento::Tecnica(n) if *n == r)), "ranura {r}: {:?}",
                ev.iter().find_map(|x| match x { Evento::TecnicaNo(_, m) => Some(*m), _ => None }));
            assert!(acc == Accion::Tecnica, "ranura {r}: no quedó en la técnica");
            assert!(s.b.ki < ki0, "ranura {r}: no gastó ki");
        }
    }

    #[test]
    fn la_tecnica_automatica_pide_las_habilidades() {
        // ranuras 0 / 1 (L + ○ / L + ↑ + ○): la batalla la usa o dice por qué no (BtlAct_CheckSkillInput)
        for r in 0..=1u8 {
            let mut s = sim();
            let (ev, acc) = pulsar(&mut s, Tecnica::Ranura(r));
            let pedida = ev.iter().any(|x| matches!(x, Evento::Habilidad(n, _) | Evento::TecnicaNo(n, _) if *n == r));
            assert!(pedida || acc == Accion::Habilidad, "ranura {r}: la batalla no vio la pulsación");
        }
    }

    #[test]
    fn la_tecnica_automatica_dispara_un_ki_blast() {
        let mut s = sim();
        let ki0 = s.b.ki;
        pulsar(&mut s, Tecnica::KiBlast);
        s.n(10, e());
        assert!(s.b.ki < ki0, "el ki blast no gastó ki");
    }
}

/// Pruebas rápidas: carteles "Ready" / "Fight!" y señal de fin de los ataques.
#[cfg(test)]
mod pruebas_rapidas_fin {
    use crate::pruebas::{Combate, Fin, Lista, PASOS_CALMA};

    #[test]
    fn carteles_ocultos_en_las_pruebas_salvo_carteles_si() {
        assert!(!Combate::NORMAL.ocultar_carteles(), "el menú Test de batalla los enseña");
        let mut l = Box::new(Lista::nueva());
        l.leer(b"[a]\n[b]\ncarteles = si\n[c]\ncarteles = no\n[d]\ncarteles = quizas\n");
        assert_eq!(l.n_errores, 1);
        let de = |i: usize| Combate { prueba: true, ..l.pruebas[i].combate }.ocultar_carteles();
        assert!(de(0) && !de(1) && de(2));
    }

    #[test]
    fn clave_medir_lectura() {
        let mut l = Box::new(Lista::nueva());
        l.leer(b"[a]\nmedir_lectura = si\n[b]\nmapa = 0\n[c]\nmedir_lectura = quizas\n");
        assert_eq!((l.n, l.n_errores), (3, 1));
        assert!(l.pruebas[0].combate.medir_lectura);
        assert!(!l.pruebas[1].combate.medir_lectura && !l.pruebas[2].combate.medir_lectura);
    }

    #[test]
    fn lee_medir_ge() {
        let mut l = Box::new(Lista::nueva());
        l.leer(b"[a]\nmedir_ge = si\nmedir_cpu = no\n[b]\nmedir_cpu = si\n[c]\nmedir_ge = quizas\n");
        assert!(l.pruebas[1].combate.medir_cpu && !l.pruebas[0].combate.medir_cpu);
        assert_eq!((l.n, l.n_errores), (3, 1));
        assert!(l.pruebas[0].combate.medir_ge && !l.pruebas[1].combate.medir_ge && !l.pruebas[2].combate.medir_ge);
    }

    #[test]
    fn la_senal_sale_una_vez_tras_un_ataque_y_un_segundo_quieto() {
        let mut f = Fin::nuevo();
        // quieto, o el rival moviéndose solo (sin calma), sin ataque del P1: nada
        for k in 0..400 {
            assert!(!f.paso(false, k % 3 == 0));
        }
        // la técnica automática pulsando y luego la técnica en curso (P1 ocupado) y el rival reaccionando
        for _ in 0..6 {
            assert!(!f.paso(true, true));
        }
        for _ in 0..90 {
            assert!(!f.paso(true, false));
        }
        for _ in 0..30 {
            assert!(!f.paso(false, false));
        }
        // calma: la señal al paso PASOS_CALMA, una sola vez
        let mut cuando = None;
        for k in 1..=200 {
            if f.paso(false, true) {
                assert!(cuando.is_none(), "dos señales");
                cuando = Some(k);
            }
        }
        assert_eq!(cuando, Some(PASOS_CALMA));
        assert_eq!(f.n, 1);
        // una pausa corta en medio de los ataques no cuenta
        let mut g = Fin::nuevo();
        g.paso(true, false);
        for _ in 0..PASOS_CALMA - 1 {
            assert!(!g.paso(false, true));
        }
        g.paso(false, false);
        for _ in 0..PASOS_CALMA - 1 {
            assert!(!g.paso(false, true));
        }
        assert!(g.paso(false, true));
        assert_eq!(g.n, 1);
    }
}

/// Pruebas rápidas: batería de habilidades.
#[cfg(test)]
mod pruebas_rapidas_bateria {
    use crate::pruebas::{hex, tipo_tecnica, Bateria, Lista};

    #[test]
    fn recorre_ranuras_formas_y_personajes() {
        // personajes 3..=4: el 3 con 2 formas, el 4 con 1
        let formas = |p: usize| if p == 3 { 2 } else { 1 };
        let mut b = Bateria { pers: 3, forma: 0, ranura: 0, hasta: 4, formas: true, solo: None, n: 1 };
        let mut vistos = vec![(b.pers, b.forma, b.ranura)];
        while b.avanzar(formas) {
            vistos.push((b.pers, b.forma, b.ranura));
        }
        assert_eq!(vistos.len(), 15);
        assert_eq!(b.n, 15);
        assert_eq!(vistos[5], (3, 1, 0));
        assert_eq!(vistos[10], (4, 0, 0));
        assert_eq!(*vistos.last().unwrap(), (4, 0, 4));
        // sin recorrer las formas: la forma 1 del principio, ajustada a las que tenga el personaje siguiente
        let mut b = Bateria { pers: 3, forma: 1, ranura: 4, hasta: 4, formas: false, solo: None, n: 1 };
        assert!(b.avanzar(formas));
        assert_eq!((b.pers, b.forma, b.ranura), (4, 0, 0));
        // bateria_ranura = 4: solo la ultimate de cada forma
        let mut b = Bateria { pers: 3, forma: 0, ranura: 4, hasta: 4, formas: true, solo: Some(4), n: 1 };
        let mut vistos = vec![(b.pers, b.forma, b.ranura)];
        while b.avanzar(formas) {
            vistos.push((b.pers, b.forma, b.ranura));
        }
        assert_eq!(vistos, vec![(3, 0, 4), (3, 1, 4), (4, 0, 4)]);
    }

    #[test]
    fn claves_de_la_bateria_y_secciones_de_auto() {
        let mut l = Box::new(Lista::nueva());
        l.leer(b"[a]\nmodo = pasivo\n");
        l.anadir(b"[bat]\np1 = 3\nbateria = si\nbateria_hasta = 9\nbateria_formas = no\n");
        assert_eq!((l.n, l.n_errores), (2, 0));
        let p = &l.pruebas[1];
        assert!(p.bateria && !p.bateria_formas);
        assert_eq!(p.bateria_hasta, crate::pruebas::Valor::Num(9));
        assert_eq!(l.automatica(Some(b"bat")), Some(1));
    }

    #[test]
    fn hex_y_tipos() {
        let mut b = [0u8; 12];
        assert_eq!(hex(0x1CE, &mut b), b"0x1CE");
        assert_eq!(hex(0, &mut b), b"0x0");
        assert_eq!(tipo_tecnica(5), "rush");
        assert_eq!(tipo_tecnica(0), "rayo");
    }
}

/// Los bancos de voz del disco leídos como en la PSP (sonido/cabezas.rs): la tabla por partes y todos los marcos de todas
/// las muestras, iguales que en el archivo. Se salta sin assets.
#[cfg(test)]
mod pruebas_cabezas {
    use super::*;

    #[test]
    fn los_bancos_de_voz_suenan_igual_leidos_a_trozos() {
        let d = format!("{}/../../../BT3Assets/psp/assets", env!("CARGO_MANIFEST_DIR"));
        let mut n = 0;
        for c in 0..161 {
            let Ok(f) = std::fs::read(format!("{d}/snd_voz_c{c}.bin")) else { continue };
            n += 1;
            let entero = banco::leer(&f).unwrap();
            let (cu, hd, seq) = banco::secciones(&f[..16], f.len()).unwrap();
            let k = banco::leer_hd(cu, hd - cu, &f[hd..seq]).unwrap();
            assert!(k.n <= cabezas::MUESTRAS && seq - hd <= 4096, "c{c}: {} muestras, HD {}", k.n, seq - hd);
            assert_eq!((k.cuerpo, k.tam_cuerpo, k.muestras), (entero.cuerpo, entero.tam_cuerpo, entero.muestras));
            for m in &k.muestras[..k.n] {
                let datos = &f[cu + m.ini as usize..cu + m.fin as usize];
                let mut s = cabezas::Sitio::LIBRE;
                let mut leer = |o: usize, b: &mut [u8]| {
                    b.copy_from_slice(&datos[o..o + b.len()]);
                    true
                };
                for rel in (cabezas::CABEZA..datos.len() / 16 * 16).step_by(16) {
                    assert_eq!(s.marco(rel, datos.len(), &mut leer).unwrap(), datos[rel..rel + 16], "c{c} {rel}");
                }
            }
        }
        eprintln!("{n} bancos de voz");
    }
}
