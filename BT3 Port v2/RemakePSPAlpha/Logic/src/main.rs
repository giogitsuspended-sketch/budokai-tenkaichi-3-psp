//! Test 1: visor/banco de pruebas para PSP en Rust (rust-psp).
//! Menú a la izquierda (personaje, mapa, música, test de batalla, debug, salir), personaje extraído del juego en
//! el centro, cámara frente al personaje (L: gira 90° en horizontal, R: gira 90° en vertical), mapa básico con
//! luz ambiente + sol, muñeco cilíndrico de oponente en el test de batalla y barra de debug arriba.

#![no_std]
#![no_main]
#![feature(asm_experimental_arch)] // ensamblador MIPS en línea (desactivar_excepciones_fpu)

// Módulos por elemento del juego (carpetas de Logic/src); los nombres de módulo no cambian.
#[path = "animacion/anim.rs"]
mod anim;
#[path = "animacion/cache_anim.rs"]
mod cache_anim;
#[path = "animacion/retarget.rs"]
mod retarget;
#[path = "animacion/pista.rs"]
mod pista;
#[path = "animacion/nodo_cadena.rs"]
mod nodo_cadena;
#[path = "animacion/cara.rs"]
mod cara;
#[path = "animacion/vivo.rs"]
mod vivo;
#[path = "combate/lugar.rs"]
mod lugar;
#[path = "graficos/pared.rs"]
mod pared;
#[path = "graficos/pared_ge.rs"]
mod pared_ge;
#[path = "combate/equipo.rs"]
mod equipo;
#[path = "combate/cola.rs"]
mod cola;
#[path = "combate/repeticion.rs"]
mod repeticion;
#[path = "combate/practica.rs"]
mod practica;
#[path = "combate/testigo.rs"]
mod testigo;
#[path = "combate/batalla.rs"]
mod batalla;
#[path = "sonido/adx.rs"]
mod adx;
#[path = "sonido/vag.rs"]
mod vag;
#[path = "sonido/remuestra.rs"]
mod remuestra;
#[path = "sonido/salida.rs"]
mod salida;
#[path = "sonido/cabezas.rs"]
mod cabezas;
#[path = "sonido/banco.rs"]
mod banco;
#[path = "sonido/ambiente.rs"]
mod ambiente;
#[path = "sonido/mezclador.rs"]
mod mezclador;
#[path = "sonido/posicional.rs"]
mod posicional;
#[path = "combate/rival.rs"]
mod rival;
#[path = "ia/ia.rs"]
mod ia;
#[path = "combate/cpu.rs"]
mod cpu;
#[path = "combate/asalto.rs"]
mod asalto;
#[path = "combate/reglas.rs"]
mod reglas;
#[path = "combate/charlas.rs"]
mod charlas;
#[path = "combate/historia.rs"]
mod historia;
#[path = "combate/guia.rs"]
mod guia;
#[path = "combate/caminos.rs"]
mod caminos;
#[path = "combate/choque.rs"]
mod choque;
#[path = "combate/lucha.rs"]
mod lucha;
#[path = "combate/parada.rs"]
mod parada;
#[path = "combate/agua.rs"]
mod agua;
#[path = "combate/torneo.rs"]
mod torneo;
#[path = "combate/colision_golpe.rs"]
mod colision_golpe;
#[path = "combate/contacto.rs"]
mod contacto;
#[path = "combate/puestas.rs"]
mod puestas;
#[path = "combate/objetos.rs"]
mod objetos;
#[path = "combate/estadisticas.rs"]
mod estadisticas;
#[path = "combate/sonidos.rs"]
mod sonidos;
#[path = "combate/chispa.rs"]
mod chispa;
#[path = "combate/guion.rs"]
mod guion;
#[path = "red/red.rs"]
mod red;
#[path = "camara/camara_juego.rs"]
mod camara_juego;
#[path = "datos/lector.rs"]
mod lector;
#[path = "datos/velocidad.rs"]
mod velocidad;
#[path = "datos/dormir.rs"]
mod dormir;
#[path = "datos/lector_esc.rs"]
mod lector_esc;
#[path = "datos/carpeta.rs"]
mod carpeta;
#[path = "datos/orden.rs"]
mod orden;
#[path = "datos/mods.rs"]
mod mods;
#[path = "datos/paquetes.rs"]
mod paquetes;
#[path = "datos/rutas.rs"]
mod rutas;
#[path = "combate/choque_boton.rs"]
mod choque_boton;
#[path = "datos/medida_lectura.rs"]
mod medida_lectura;
#[path = "datos/cuerpo.rs"]
mod cuerpo;
#[path = "graficos/escena.rs"]
mod escena;
#[path = "interfaz/registro.rs"]
mod registro;
#[path = "interfaz/menu.rs"]
mod menu;
#[path = "interfaz/pruebas.rs"]
mod pruebas;
#[path = "interfaz/idioma.rs"]
mod idioma;
#[path = "graficos/modelo.rs"]
mod modelo;
#[path = "interfaz/indices.rs"]
mod indices;
#[path = "graficos/reserva_esc.rs"]
mod reserva_esc;
#[path = "graficos/celshading.rs"]
mod celshading;
#[path = "graficos/partes.rs"]
mod partes;
#[path = "graficos/destello.rs"]
mod destello;
#[path = "graficos/tinte.rs"]
mod tinte;
#[path = "graficos/tiras.rs"]
mod tiras;
#[path = "graficos/vertices16.rs"]
mod vertices16;
#[path = "graficos/estado_ge.rs"]
mod estado_ge;
#[path = "graficos/terreno_seguido.rs"]
mod terreno_seguido;
#[path = "graficos/medida_ge.rs"]
mod medida_ge;
#[path = "datos/a_medida.rs"]
mod a_medida;
#[path = "datos/especial.rs"]
mod especial;
#[path = "animacion/reparto.rs"]
mod reparto;
#[path = "graficos/caida.rs"]
mod caida;
#[path = "graficos/medida_cpu.rs"]
mod medida_cpu;
#[path = "graficos/sombra_simple.rs"]
mod sombra_simple;
#[path = "graficos/huesos_ge.rs"]
mod huesos_ge;
#[path = "graficos/aura_corte.rs"]
mod aura_corte;
#[path = "graficos/aura_media.rs"]
mod aura_media;
#[path = "graficos/celshading_ge.rs"]
mod celshading_ge;
#[path = "graficos/ritmo_pose.rs"]
mod ritmo_pose;
#[path = "graficos/sombra_suelo.rs"]
mod sombra_suelo;
#[path = "graficos/glare.rs"]
mod glare;
#[path = "graficos/filtro.rs"]
mod filtro;
#[path = "graficos/lejania_ge.rs"]
mod lejania_ge;
#[path = "graficos/glare_ge.rs"]
mod glare_ge;
#[path = "graficos/desenfoque_ge.rs"]
mod desenfoque_ge;
#[path = "efectos/onda_pantalla.rs"]
mod onda_pantalla;
#[path = "graficos/onda_ge.rs"]
mod onda_ge;
#[path = "graficos/agua_ge.rs"]
mod agua_ge;
#[path = "efectos/propulsor.rs"]
mod propulsor;
#[path = "graficos/brillo.rs"]
mod brillo;
#[path = "graficos/brillo_ge.rs"]
mod brillo_ge;
#[path = "efectos/rayos_cuerpo.rs"]
mod rayos_cuerpo;
#[path = "efectos/resplandor.rs"]
mod resplandor;
#[path = "graficos/seam.rs"]
mod seam;
#[path = "graficos/texto.rs"]
mod texto;
#[path = "graficos/texpack.rs"]
mod texpack;
#[path = "graficos/aura.rs"]
mod aura;
#[path = "graficos/ptcl.rs"]
mod ptcl;
#[path = "graficos/carga.rs"]
mod carga;
#[path = "efectos/linea_tiempo.rs"]
#[allow(dead_code)]
mod linea_tiempo;
#[path = "efectos/emisor.rs"]
mod emisor;
#[path = "efectos/arena.rs"]
mod arena_ef;
#[path = "efectos/partes/cinta.rs"]
mod cinta;
#[path = "efectos/partes/sprite.rs"]
mod sprite;
#[path = "efectos/partes/animado.rs"]
mod animado;
#[path = "efectos/partes/rayos.rs"]
mod rayos;
#[path = "efectos/partes/cadena.rs"]
mod cadena;
#[path = "efectos/partes/quads.rs"]
mod quads;
#[path = "efectos/partes/enlace.rs"]
#[allow(dead_code)]
mod enlace;
#[path = "efectos/partes/anillos.rs"]
mod anillos;
#[path = "efectos/partes/trazos.rs"]
mod trazos;
#[path = "efectos/partes/orbe.rs"]
mod orbe;
#[path = "efectos/partes/rafaga.rs"]
mod rafaga;
#[path = "efectos/rush.rs"]
mod rush;
#[path = "efectos/pantalla.rs"]
mod pantalla;
#[path = "efectos/tecnicas.rs"]
#[allow(dead_code)]
mod tecnicas;
#[path = "efectos/volea.rs"]
mod volea;
#[path = "efectos/clases.rs"]
mod clases;
#[path = "graficos/objetos_tec.rs"]
mod objetos_tec;
#[path = "graficos/luna.rs"]
mod luna;
#[path = "graficos/partner.rs"]
mod partner;
#[path = "efectos/absorber.rs"]
#[allow(dead_code)]
mod absorber;
#[path = "efectos/kb_sueltos.rs"]
#[allow(dead_code)]
mod kb_sueltos;
#[path = "efectos/kiblast.rs"]
#[allow(dead_code)]
mod kiblast;
#[path = "efectos/impacto.rs"]
#[allow(dead_code)]
mod impacto;
#[path = "efectos/tinte_cuerpo.rs"]
mod tinte_cuerpo;
#[path = "efectos/remate.rs"]
mod remate;
#[path = "efectos/aire.rs"]
#[allow(dead_code)]
mod aire;
#[path = "efectos/dibujo/aire.rs"]
mod aire_ge;
#[path = "efectos/humo.rs"]
mod humo;
#[path = "efectos/dibujo/humo.rs"]
mod humo_ge;
#[path = "efectos/agua_fx.rs"]
mod agua_fx;
#[path = "efectos/dibujo/agua_fx.rs"]
mod agua_fx_ge;
#[path = "efectos/lineas_desv.rs"]
mod lineas_desv;
#[path = "efectos/lineas_vel.rs"]
mod lineas_vel;
#[path = "efectos/polvo.rs"]
mod polvo;
#[path = "efectos/combate_fx.rs"]
mod combate_fx;
#[path = "efectos/dibujo/combate_ge.rs"]
mod combate_ge;
#[path = "efectos/transformacion.rs"]
#[allow(dead_code)]
mod transformacion;
#[path = "interfaz/hud.rs"]
mod hud;
#[path = "interfaz/hud_combo.rs"]
mod hud_combo;
#[path = "interfaz/hud_aviso.rs"]
mod hud_aviso;
#[path = "interfaz/aviso_boton.rs"]
mod aviso_boton;
#[path = "interfaz/barra_depuracion.rs"]
mod barra_depuracion;
#[path = "interfaz/fila_botones.rs"]
mod fila_botones;
#[path = "interfaz/rotulo.rs"]
mod rotulo;
#[path = "interfaz/aviso_final.rs"]
mod aviso_final;
#[path = "interfaz/reloj.rs"]
mod reloj;
#[path = "interfaz/letra.rs"]
mod letra;
#[path = "interfaz/letra_ge.rs"]
mod letra_ge;
#[path = "interfaz/menu_batalla.rs"]
mod menu_batalla;
#[path = "interfaz/menu_batalla_ge.rs"]
mod menu_batalla_ge;
#[path = "interfaz/fundido.rs"]
mod fundido;
#[path = "graficos/cielo.rs"]
mod cielo;
#[path = "graficos/escenario.rs"]
mod escenario;
#[path = "graficos/superficies.rs"]
mod superficies;
#[path = "combate/colision.rs"]
mod colision;
#[path = "combate/destructibles.rs"]
mod destructibles;
#[path = "graficos/animados.rs"]
mod animados;
#[path = "graficos/impostor.rs"]
mod impostor;
#[path = "graficos/profundidad.rs"]
mod profundidad;

use core::ffi::c_void;
use core::f32::consts::PI;
use psp::sys::{
    self, ClearBuffer, CtrlButtons, CtrlMode, DepthFunc, DisplayPixelFormat, FrontFaceDirection, GuContextType,
    GuPrimitive, GuState, GuSyncBehavior, GuSyncMode, SceCtrlData, ScePspFMatrix4, ScePspFVector3, ScePspFVector4,
    ShadingModel, TexturePixelFormat, VertexType,
};
use psp::vram_alloc::get_vram_allocator;
use psp::{Align16, BUF_WIDTH, SCREEN_HEIGHT, SCREEN_WIDTH};

use menu::{App, Botones, Id, Menu, ModoTest, Texto, anadir, anadir_num, texto};

psp::module!("test1_menu", 1, 0);

/// Dos listas del GE (256 KB cada una; el cuadro más cargado, medido en la PSP real, usa 157 KB: no bajarlas), una por
/// paridad de cuadro. La CPU arma la del cuadro k (contexto Send: el GE no la toca hasta sceGuSendList) mientras el
/// GE dibuja la del cuadro k-1; así el cuadro dura max(CPU, GE) y no la suma.
const LISTA_PALABRAS: usize = 0x10000;
static mut LISTAS_GE: Align16<[[u32; LISTA_PALABRAS]; 2]> = Align16([[0; LISTA_PALABRAS]; 2]);

/// Paridad del cuadro que arma la CPU (0/1): elige la lista del GE y los búferes de vértices que
/// se escriben cada cuadro (escenario, cielo, disparos), que el GE lee un cuadro después.
static mut PAR: usize = 0;
pub fn par() -> usize {
    unsafe { PAR }
}

/// sceKernelGetSystemTimeLow cuando el GE terminó la última lista (lo apunta el callback de fin, `ge_fin`).
static mut GE_FIN_T: u32 = 0;
/// The list of the last frame sent is still being drawn.
static mut GE_OCUPADO: bool = false;
extern "C" fn ge_fin(_id: i32, _arg: *mut c_void) {
    unsafe {
        core::ptr::write_volatile(&raw mut GE_FIN_T, sys::sceKernelGetSystemTimeLow());
        core::ptr::write_volatile(&raw mut GE_OCUPADO, false);
    }
}

/// Frames that make up the average of `rendimiento`.
const MEDIR_N: u32 = 120;

/// The GE hasn't finished the last frame and the fight owes a whole update.
#[inline(never)]
fn ge_atrasado(deuda: u32, no: bool) -> bool {
    !no && deuda >= 2 && unsafe { core::ptr::read_volatile(&raw const GE_OCUPADO) }
}

/// The log lines of the frame loop, apart: psp_main is at the limit of what a branch can jump over.
#[inline(never)]
fn anotar_rendimiento(nombre: &str, fps: u32, medir_suma: &[u64], st_prev: &Stats) {
    let media = |k: usize| (medir_suma[k] / MEDIR_N as u64) as i64;
    let mut b = [[0u8; 24]; 8];
    let [b0, b1, b2, b3, b4, b5, b6, b7] = &mut b;
    registro::linea(&[b"rendimiento ", nombre.as_bytes(), b": FPS ", registro::num(fps as i64, b0),
        b" Map ", registro::num(media(0), b1), b" S ", registro::num(st_prev.cielo_us as i64, b2),
        b" P ", registro::num(media(1), b3), b" C ", registro::num(media(2), b4),
        b" G ", registro::num(media(3), b5), b" Tm ", registro::num(st_prev.mapa_tris as i64, b6),
        b" RAM ", registro::num((RAM_MAX_1000.saturating_sub(unsafe { sys::sceKernelTotalFreeMemSize() }) / 1024) as i64, b7)]);
}

#[inline(never)]
fn anotar_rendimiento_carga(nombre: &str, fps: u32, suma: &[u64]) {
    let media = |k: usize| (suma[k] / MEDIR_N as u64) as i64;
    let mut b = [[0u8; 24]; 6];
    let [b0, b1, b2, b3, b4, b5] = &mut b;
    registro::linea(&[b"rendimiento carga ", nombre.as_bytes(), b": FPS ", registro::num(fps as i64, b0),
        b" Map ", registro::num(media(0), b1), b" P ", registro::num(media(1), b2),
        b" C ", registro::num(media(2), b3), b" G ", registro::num(media(3), b4),
        b" Car ", registro::num(media(4), b5)]);
}

#[inline(never)]
fn anotar_memoria(libre_antes: usize, liberado: bool) {
    let (mut b1, mut b2) = ([0u8; 24], [0u8; 24]);
    registro::linea(&[b"escenario: memoria libre ", registro::num(libre_antes as i64 / 1024, &mut b1),
        b" KB, tras quitar el mapa ",
        registro::num(unsafe { sys::sceKernelTotalFreeMemSize() } as i64 / 1024, &mut b2), b" KB: ",
        if liberado { b"liberado" } else { b"SIN LIBERAR" }]);
}

/// What is left out when the GE can't keep up, so that the fight stays smooth: 1, the sun's glare and the blur of the
/// distance; 2, only when it's far behind (giants, auras), the outline between the parts of a body. It comes back when there has been room to spare for a
/// while. The screen filter of the settings always stays: whoever picks it wants to see it (the user, 30-12-2026). With «Frame Rate: 30», the speed of the PS2, a frame has twice the time.
#[derive(Default)]
struct Calidad {
    nivel: u8,
    alto: u16,
    bajo: u16,
}

impl Calidad {
    #[inline(never)]
    fn cuadro(&mut self, ge_us: u32) {
        if graficos() & CALIDAD_MAX != 0 {
            return;     // nothing is ever left out
        }
        let v = vblanks_cuadro();
        self.alto = if ge_us > if self.nivel < 1 { 16_800 } else { 20_500 } * v { self.alto + 1 } else { 0 };
        self.bajo = if ge_us > 0 && ge_us < 12_500 * v { self.bajo + 1 } else { 0 };
        if self.alto >= 6 && self.nivel < 2 {
            (self.nivel, self.alto) = (self.nivel + 1, 0);
        } else if self.bajo >= 240 && self.nivel > 0 {
            (self.nivel, self.bajo) = (self.nivel - 1, 0);
        }
    }
}

/// The slowest seconds of the fight, for registro.txt when it ends (writing to the card during the fight would slow it down more).
#[derive(Default)]
struct Lentos {
    peores: [[i32; 10]; 8],
    n: usize,
    ge: u32,
    cpu: u32,
    logica: u32,
    omitidos: i32,
}

impl Lentos {
    #[inline(never)]
    fn cuadro(&mut self, st: &Stats, omitido: bool) {
        self.ge = self.ge.max(st.ge_us);
        self.cpu = self.cpu.max(st.cpu_us);
        self.logica = self.logica.max(st.logica_us);
        self.omitidos += omitido as i32;
    }

    #[inline(never)]
    fn segundo(&mut self, fps: u32, nivel: u8, bat: &batalla::Batalla, rival: &batalla::Batalla, anim: usize) {
        let (acc, anim) = ([bat.id_sonido(), rival.id_sonido()], [bat.anim, anim]);
        let x = [fps as i32, self.ge as i32, self.cpu as i32, self.logica as i32, self.omitidos, nivel as i32, acc[0] as i32, acc[1] as i32,
            anim[0] as i32, anim[1] as i32];
        (self.ge, self.cpu, self.logica, self.omitidos) = (0, 0, 0, 0);
        if fps >= 57 {
            return;
        }
        if self.n < self.peores.len() {
            self.peores[self.n] = x;
            self.n += 1;
        } else if let Some(p) = self.peores.iter_mut().max_by_key(|p| p[0]).filter(|p| p[0] > x[0]) {
            *p = x;
        }
    }

    #[inline(never)]
    fn escribir(&mut self) {
        especial::anotar();
        for p in &self.peores[..self.n] {
            let mut b = [[0u8; 24]; 10];
            let [b0, b1, b2, b3, b4, b5, b6, b7, b8, b9] = &mut b;
            let n = |k: usize, b| registro::num(p[k] as i64, b);
            registro::linea(&[b"slow: FPS ", n(0, b0), b" GE ", n(1, b1), b" CPU ", n(2, b2), b" logic ", n(3, b3), b" skipped ", n(4, b4), b" quality ",
                n(5, b5), b" actions ", n(6, b6), b" ", n(7, b7), b" anims ", n(8, b8), b" ", n(9, b9)]);
        }
        self.n = 0;
    }
}

/// Espera a que el GE termine todo lo enviado. Hace falta antes de cargar algo que el GE puede estar leyendo (modelo,
/// texturas de la carga, cielo, terreno): mientras la CPU prepara un cuadro, el GE dibuja el anterior.
unsafe fn esperar_ge() {
    unsafe { sys::sceGuSync(GuSyncMode::Finish, GuSyncBehavior::Wait) };
}

/// Texturas del HUD (assets/hud_tex.bin, 148960 bytes), de las llamas del aura (assets/aura_tex.bin, 22768) y sus
/// parámetros (assets/aura_prm.bin, 4224): se leen una vez al arrancar.
static mut HUD_TEX: Align16<[u8; 146 * 1024]> = Align16([0; 146 * 1024]);
/// Texturas de la parte de combo del HUD (assets/hud_combo_tex.bin, 71952 bytes).
static mut HUD_COMBO_TEX: Align16<[u8; 71 * 1024]> = Align16([0; 71 * 1024]);
/// Texturas de la parte de avisos del HUD (assets/hud_aviso_tex.bin, 268192 bytes: K.O., Perfect...).
static mut HUD_AVISO_TEX: Align16<[u8; 264 * 1024]> = Align16([0; 264 * 1024]);
/// Texturas del aviso de botón (assets/hud_boton_tex.bin, 32112 bytes: la llama, el stick, la mano y los botones).
static mut HUD_BOTON_TEX: Align16<[u8; 32 * 1024]> = Align16([0; 32 * 1024]);
/// El rótulo de la demostración y de las repeticiones (assets/hud_rotulo_tex.bin, 51 248 bytes; interfaz/rotulo.rs): se lee la primera vez
/// que hace falta.
static mut HUD_ROTULO_TEX: Align16<[u8; 51 * 1024]> = Align16([0; 51 * 1024]);
static mut ROTULO: (rotulo::Rotulo, Option<texpack::Paquete>, bool) = (rotulo::Rotulo::nuevo(), None, false);

#[inline(never)]
unsafe fn rotulo_del_hud(demostracion: bool, repeticion: bool, paso: bool, st: &mut Stats) {
    if !demostracion && !repeticion {
        return;
    }
    unsafe {
        let (r, tex, leido) = &mut *(&raw mut ROTULO);
        if !*leido {
            *leido = true;
            *tex = texpack::cargar(b"assets/hud_rotulo_tex.bin\0", &mut (*(&raw mut HUD_ROTULO_TEX)).0);
        }
        if paso {
            r.paso();
        }
        if let Some(t) = tex.as_ref() {
            r.dibujar(t, demostracion, st);
        }
    }
}

/// Hoja de la cara del personaje para el HUD (assets/c<pers>_cara.bin, 10288 bytes).
static mut CARA_TEX: Align16<[u8; 10496]> = Align16([0; 10496]);
/// La del rival: sigue en su forma base cuando el jugador se transforma.
static mut CARA_TEX_RIVAL: Align16<[u8; 10496]> = Align16([0; 10496]);

/// El escenario del juego del mapa elegido en el menú (detrás de los de `escena::MAPAS`).
fn escenario_del_juego(mapa: usize) -> Option<u8> {
    escenario::escenarios().get(mapa.checked_sub(escena::MAPAS.len())?).map(|e| e.1)
}

/// Escenarios con luna (StgData +0x74, bit 0x10; BtlStage_HasMoon, stg_b.c:336), leídos por export_psp_fusion.py.
const CON_LUNA: [u8; 6] = [15, 24, 26, 27, 30, 32];

/// A qué puede cambiar cada uno (`formas::cambios_de`): sus formas, la luna y los de su equipo.
#[inline(never)]
fn poner_cambios(bat: &mut batalla::Batalla, cpu: &mut cpu::Cpu, params: &batalla::Params, app: &menu::App,
    equipos: &[equipo::Equipo; 2], altura: Option<f32>) {
    let luna = escenario_del_juego(app.mapa).is_some_and(|e| CON_LUNA.contains(&e));
    let chara = |p: usize, f: usize| modelo::personajes().get(p).and_then(|x| x.formas.get(f)).map_or(u32::MAX, |f| f.chara);
    let charas = |p: usize| core::array::from_fn::<u32, 8, _>(|f| chara(p, f));
    bat.cambios = batalla::cambios_de(params, &charas(app.personaje), luna, &equipos[0].socios(chara));
    bat.rival_tecnica = cpu.controla && cpu.b.en_tecnica();
    bat.blast_max = if bat.blast_tope > 0 { bat.blast_tope } else { params.stocks * 100000 };
    bat.blast = bat.blast.min(bat.blast_max);
    (cpu.luna, cpu.socios) = (luna, equipos[1].socios(chara));
    let n = modelo::personajes()[app.p2.personaje].formas.len().min(8);
    cpu.poner_formas(&charas(app.p2.personaje)[..n], app.p2.transformacion, altura);
}

/// The next form of each fighter (R3 without a direction), its costume and model file as the loader wants them, to read them ahead
/// (`lector::adelantar`) while nobody moves: the poses before the fight and the pause.
#[inline(never)]
fn adelantar_formas(app: &menu::App, params: &batalla::Params, quietos: bool) {
    if !quietos {
        return lector::descansar();
    }
    let luna = escenario_del_juego(app.mapa).is_some_and(|e| CON_LUNA.contains(&e));
    let de = |pers: usize, p: &batalla::Params, traje: usize, danado: bool| {
        let formas = modelo::personajes().get(pers)?.formas;
        let charas = core::array::from_fn::<u32, 8, _>(|f| formas.get(f).map_or(u32::MAX, |f| f.chara));
        let c = batalla::cambios_de(p, &charas, luna, &[]).transformacion(0.0, 0.0)?;
        let f = formas.get(c.forma as usize)?;
        Some((f.chara, (traje as u32).min(f.trajes.saturating_sub(1)) + if danado && !c.entero { 4 } else { 0 }))
    };
    let rival = app.modo == ModoTest::Agresivo;
    lector::adelantar([de(app.personaje, params, app.traje, app.danado),
        de(app.p2.personaje, params_riv(), app.p2.traje, app.p2.danado).filter(|_| rival)]);
}

/// `Evento::Transformar`: la forma nueva queda pedida y, si es una fusión, los objetos de los dos se juntan y el otro sale del
/// equipo (BtlChar_OnModelLoaded, 0xF1 / 0xF2). Las barras, cuando estén sus parámetros (`tras_cambiar`). Devuelve el nombre.
#[inline(never)]
fn cambiar_forma(l: usize, c: batalla::Cambio, stocks: i32, app: &mut menu::App, b: &mut batalla::Batalla, salud: &mut rival::Rival,
    equipo: &mut equipo::Equipo) -> &'static str {
    let (pers, forma, traje, danado) = if l == 0 {
        (app.personaje, &mut app.transformacion, &mut app.traje, &mut app.danado)
    } else {
        (app.p2.personaje, &mut app.p2.transformacion, &mut app.p2.traje, &mut app.p2.danado)
    };
    let f = modelo::personajes()[pers].formas[c.forma as usize];
    *forma = c.forma as usize;
    *traje = if c.socio.is_some() { 0 } else { (*traje).min((f.trajes as usize).max(1) - 1) };
    *danado &= !c.entero;
    b.blast_tope = 0;
    if let Some(i) = c.socio.map(|i| i as usize) {
        let a = equipo.activo;
        let suyos = |i: usize, e: &equipo::Equipo| e.m[i].fusion.unwrap_or(app.combate.objetos[l][i]);
        equipo.m[a].fusion = Some(suyos(a, equipo).unir(&suyos(i, equipo)));
        // gauge.blastMax se busca con el personaje de antes: hasta otro cambio caben las barras de aquel
        b.blast_tope = stocks * 100000;
        salud.fusionado = true;
        equipo.m[i].ausente = true;
    }
    registro::linea(&[b"evento: cambio de forma ", if l == 0 { b"(jugador): " } else { b"(rival): " }, f.nombre.as_bytes()]);
    f.nombre
}

/// BtlChar_OnModelLoaded, las barras: la vida y la de su pareja en una fusión, y lo que da la forma nueva (parámetro +0xAD).
#[inline(never)]
fn tras_cambiar(c: batalla::Cambio, p: &batalla::Params, b: &mut batalla::Batalla, salud: &mut rival::Rival, equipo: &mut equipo::Equipo) {
    if let Some(i) = c.socio.map(|i| i as usize) {
        salud.salud += equipo.m[i].salud;
        salud.salud_max += equipo.m[i].salud_max;
        equipo.m[i].salud = 0;
        equipo.destino();
        if p.tr_ad & 8 != 0 {
            (b.potenciado, b.max_power, b.ki) = (true, 30000, batalla::KI_MAX);
        }
    }
    salud.salud += [0, 5000, 10000, 15000][(p.tr_ad & 3) as usize];
    if p.tr_ad & 4 != 0 {
        b.ki = batalla::KI_MAX;
    }
    salud.salud = salud.salud.clamp(1, salud.salud_max);
    salud.ki = b.ki;
}

/// La ropa rota de cada uno (jugador, rival), en las dos batallas: cada una lleva la del otro y la suya.
fn poner_ropa(rota: [bool; 2], bat: &mut batalla::Batalla, cpu: &mut cpu::Cpu) {
    (bat.ropa_rota, cpu.b.ropa_rota) = ([rota[1], rota[0]], rota);
}

/// Whose clothes are torn (player, rival).
fn ropa_de(bat: &batalla::Batalla, cpu: &cpu::Cpu) -> [bool; 2] {
    [bat.ropa_rota[1] || cpu.b.ropa_rota[0], bat.ropa_rota[0] || cpu.b.ropa_rota[1]]
}

/// Some clothes were torn in the last step and their model isn't on yet.
#[inline(never)]
fn ropa_por_poner(vista: &[bool; 2], bat: &batalla::Batalla, cpu: &cpu::Cpu) -> bool {
    let r = ropa_de(bat, cpu);
    r[0] && !vista[0] || r[1] && !vista[1]
}

/// Al empezar otro combate o salir de él: la ropa que se rompió en el que acaba vuelve a estar entera.
fn remendar(nueva: &mut [bool; 2], app: &mut menu::App, recarga_cpu: &mut bool) {
    let [j, r] = core::mem::take(nueva);
    if j && app.danado {
        (app.danado, app.recargar) = (false, true);
    }
    if r && app.p2.danado {
        (app.p2.danado, app.recargar_p2, *recarga_cpu) = (false, true, true);
    }
}

/// La aureola (habilidad 0x79) de los dos y la del compañero en escena, que es de `dueno`: en una fusión, por los objetos del otro
/// (BtlMember_HasAbilityOf); en la técnica 0x2E8, por los suyos.
#[inline(never)]
fn aureolas(b: [&batalla::Batalla; 2], p: [&batalla::Params; 2], dueno: Option<usize>, app: &menu::App, equipos: &[equipo::Equipo; 2],
    partes: &mut [u32; 2]) {
    for (x, p) in partes.iter_mut().zip(p) {
        *x = partes::aureola(*x, p.flags & partes::CON_AUREOLA != 0 && p.objetos.tiene(0x79));
    }
    let Some(d) = dueno else { return };
    let pr = unsafe { &mut *(&raw mut PARTNER) };
    let si = if b[d].cambio_objeto_anim().is_some() {
        let e = &equipos[d];
        (0..e.n.min(5)).any(|i| {
            let m = &e.m[i];
            let c = modelo::personajes().get(m.personaje).and_then(|x| x.formas.get(m.forma)).map(|f| f.chara as i32);
            i != e.activo && c.is_some() && c == pr.quien() && app.combate.objetos[d][i].tiene(0x79)
        })
    } else {
        p[d].tec[b[d].ranura_tec().clamp(2, 4) - 2].id == 0x2E8 && p[d].objetos.tiene(0x79)
    };
    pr.aureola(si);
}

/// De quién es el compañero que hay en escena.
fn partner_lado(jugador: &batalla::Batalla) -> usize {
    (jugador.cambio_objeto_anim().is_none() && jugador.partner_anim().is_none()) as usize
}

/// Lo que pide al efecto (efectos/transformacion.rs) la animación del cambio de forma en la última actualización, y la del compañero.
#[inline(never)]
fn atributos_de_cambio(l: usize, b: &batalla::Batalla, mov: Option<&anim::Movimiento>, y: f32) -> transformacion::Atributos {
    static mut VISTO: [(usize, f32); 2] = [(0, 0.0); 2];
    let mut a = transformacion::Atributos::default();
    let suyos = unsafe { (*(&raw mut PARTNER)).tomar_atributos() };
    if b.accion_cambio().is_none() {
        return a;
    }
    let antes = unsafe { core::mem::replace(&mut VISTO[l & 1], (b.anim, b.f)) };
    if let Some(m) = mov.filter(|m| m.id == b.anim && antes != (b.anim, b.f)) {
        let f0 = if antes.0 == b.anim && antes.1 < b.f { antes.1 } else { -2.0 };
        a.bajo = anim::atributos(m, f0, b.f);
        a.nodos = [0x200, 0x400, 0x2000].map(|k| anim::mascara_a_nodo(anim::argumentos(m, k, f0, b.f)) as i32);
    }
    if suyos & 0x1000 != 0 {
        let (base, yaw) = b.cambio_base();
        a.socio = unsafe { (*(&raw const PARTNER)).nodo(0x36, [base[0], y, base[2]], yaw) }.map(|p| [p[0] * 10.0, -p[1] * 10.0, -p[2] * 10.0]);
    }
    a
}

/// BtlPartner_HandleEvents (btl_char_fx_c.c:629), en una fusión: con los pendientes, el compañero dice su frase 0x62; en el baile
/// mueve la boca (0x5F..0x61, sin pista de labios en el port). Al acabar, el reproductor vuelve a ser del otro luchador.
#[inline(never)]
fn voz_de_companero(b: [&batalla::Batalla; 2], bajo: u32, alto: u32, voces_de: &mut Option<(usize, u32)>) {
    let habla = bajo & 0x8000 != 0 || alto & 0x80 != 0;
    let accion = b[0].accion_cambio().or(b[1].accion_cambio());
    if habla && matches!(accion, Some(batalla::formas::BAILE | batalla::formas::PENDIENTES)) {
        cara::cara(2).grito();
    }
    if let Some((l, chara)) = *voces_de {
        if b[l].accion_cambio() != Some(batalla::formas::PENDIENTES) {
            mezclador::abrir_voces(1 - l, chara);
            *voces_de = None;
        } else if habla {
            mezclador::tocar_voz(1 - l, 0x62, 0x7F, 0);
        }
    }
}

/// La cámara de las transformaciones con escena y de las fusiones (DemoCam_PlayCharAnim0..2), del que esté en una. `puesta`: de
/// quién es lo cargado en el sitio de las cámaras de las técnicas; al acabar vuelven las del jugador.
#[inline(never)]
unsafe fn camara_de_cambio(bat: &mut batalla::Batalla, cpu: &cpu::Cpu, riv_pos: [f32; 3], charas: [u32; 2], puesta: &mut Option<u32>) {
    unsafe {
        let l = if bat.cambio_camara().is_some() { 0 } else { 1 };
        let b = if l == 0 { &*bat } else { &cpu.b };
        let Some((n, t)) = b.cambio_camara().filter(|_| l == 0 || cpu.controla) else {
            if puesta.take().is_some() {
                camara_juego::cargar_camtec(charas[0]);
            }
            return;
        };
        let (base, yaw) = b.cambio_base();
        let pos = if l == 0 { bat.pos } else { riv_pos };
        // la 2 va con el nodo 0 del modelo (DemoCam_SetObj); las otras, con su objeto (DemoCam_SetChr)
        let base = if n == 2 { pos } else { [base[0], pos[1], base[2]] };
        if *puesta != Some(charas[l]) {
            camara_juego::cargar_camtr(charas[l]);
            *puesta = Some(charas[l]);
        }
        let r = 2 + n as usize;
        let c = centro_de(l == 1, pos, b.radio_esfera);
        bat.cam.demo_tecnica(r, t.min(camara_juego::largo_demo(r)), base, yaw, c);
    }
}

/// Centro de la esfera del cuerpo (BtlObjBody_UpdateSphere) de un lado con la última pose, puesto en `pos`: de donde barren el
/// escenario las cámaras de demostración (BtlCharApi_GetCamUnk460).
fn centro_de(rival: bool, pos: [f32; 3], radio: f32) -> [f32; 3] {
    let nodo = if rival { anim::nodo_pos_rival(0x11) } else { anim::nodo_pos(0x11) };
    [pos[0], pos[1] + colision::alto_centro(nodo.map_or(1.8 * 0.6, |p| -p[1] * 0.1), radio), pos[2]]
}

/// Lee la hoja de la cara de `chara` para el lado del rival del HUD. None sin el archivo.
unsafe fn cargar_cara_rival(chara: u32) -> Option<texpack::Paquete> {
    let mut ruta = [0u8; 32];
    modelo::ruta_txt(&mut ruta, chara, b"_cara.bin");
    unsafe { texpack::cargar(&ruta, &mut (*(&raw mut CARA_TEX_RIVAL)).0) }
}

/// Lee la hoja de la cara de `chara` para el lado del jugador del HUD. None sin el archivo.
unsafe fn cargar_cara(chara: u32) -> Option<texpack::Paquete> {
    let mut ruta = [0u8; 32];
    modelo::ruta_txt(&mut ruta, chara, b"_cara.bin");
    unsafe { texpack::cargar(&ruta, &mut (*(&raw mut CARA_TEX)).0) }
}
static mut AURA_TEX: Align16<[u8; 23 * 1024]> = Align16([0; 23 * 1024]);
static mut AURA_PRM: Align16<[u8; 0x1100]> = Align16([0; 0x1100]);
/// Los paquetes de efectos de la forma de cada luchador (0 = jugador, 1 = Player 2), uno detrás de otro
/// (efectos/arena.rs): el de la carga (assets/c<pers>_carga.bin, hasta 76 496 bytes) y, detrás, los de las ranuras 0..4
/// (c<pers>_r<n>.bin; el mayor del plantel, c3_r4.bin de la Genkidama, 230 432 bytes) y el de los ki blasts
/// (c<pers>_kb.bin, hasta 75 664 bytes).
/// Lo que piden las animaciones y los efectos de cada personaje (assets/tamanos.bin).
static mut TAMANOS: a_medida::Tamanos = a_medida::Tamanos::nuevo();
static mut PREVISTO_EF: [usize; 2] = [0; 2];

/// Antes de cargar a `chara` en `lado`: aparta lo que pedirá la mayor de sus formas, o de las de su equipo o su cola, para no pedir otro
/// bloque en mitad de la pelea.
#[inline(never)]
unsafe fn prever(lado: usize, chara: u32, app: &menu::App) {
    unsafe {
        static mut LEIDO: bool = false;
        if !LEIDO {
            LEIDO = true;
            let mut b = [0u8; 16 + a_medida::PERSONAJES * 8];
            if leer_trozo(b"assets/tamanos.bin\0", 0, &mut b[..16]) {
                let n = 16 + (u32::from_le_bytes([b[8], b[9], b[10], b[11]]) as usize).min(a_medida::PERSONAJES) * 8;
                if leer_trozo(b"assets/tamanos.bin\0", 0, &mut b[..n]) {
                    (*(&raw mut TAMANOS)).leer(&b[..n]);
                }
            }
        }
        let (e, t) = (&app.combate.equipos[lado & 1], &*(&raw const TAMANOS));
        let mut v = t.mayor([chara].into_iter());
        v.1 = v.1.max(pide_efectos(chara));
        for (i, p) in modelo::personajes().iter().enumerate() {
            let sale = p.formas.iter().any(|f| f.chara == chara) || e.m[..(e.n as usize).min(5)].iter().any(|m| m.0 as usize == i)
                || lado == 1 && cola::cola().lleva(i);
            if sale {
                let x = t.mayor(p.formas.iter().map(|f| f.chara));
                v = (v.0.max(x.0), v.1.max(x.1));
                v.1 = p.formas.iter().map(|f| pide_efectos(f.chara)).fold(v.1, usize::max);
            }
        }
        anim::prever(lado, v.0);
        PREVISTO_EF[lado & 1] = v.1;
        registro::linea(&[b"a medida: lado ", registro::num(lado as i64, &mut [0u8; 24]), b", animaciones ", registro::num(v.0 as i64 / 1024, &mut [0u8; 24]),
            b" KB, efectos ", registro::num(v.1 as i64 / 1024, &mut [0u8; 24]), b" KB"]);
    }
}

static mut ARENA_EF: [arena_ef::Arena; 2] = [const { arena_ef::Arena::nueva() }; 2];
/// Lo más que ocupa cada archivo (uno mayor no se carga). TEC_LARGO y KB_LARGO, también en
/// Scripts/extraccion/limites_psp.py: el exportador borra los que pasan.
const CARGA_LARGO: usize = 80 * 1024;
const TEC_LARGO: usize = 226 * 1024;
const KB_LARGO: usize = 80 * 1024;
const ABS_LARGO: usize = 32 * 1024;
/// Aura de carga del jugador. Estáticas y no locales de psp_main_inner (también la reserva de partes, ~100 KB): el
/// hilo principal de rust-psp tiene 256 KB de pila y con la carga como local el marco de la función pedía 448 KB, lo
/// que en la PSP real cuelga al arrancar (pantalla negra y reinicio; PPSSPP no lo detecta).
static mut CARGA_J: carga::Carga = carga::Carga::nuevo();
/// Reserva común de las partes de los efectos (efectos/emisor.rs), como las reservas del juego.
static mut PARTES: emisor::Partes = emisor::Partes::nuevo();
/// Modelos y mallas de las técnicas de clase 5, 6 y 8 (graficos/objetos_tec.rs).
static mut OBJETOS: objetos_tec::Objetos = objetos_tec::Objetos::nuevo();
/// El partner de las técnicas (graficos/partner.rs): uno para los dos luchadores.
static mut PARTNER: partner::Partner = partner::Partner::nuevo();
/// Identificadores de los conjuntos para el dibujo (`emisor::Conjunto::id`): la carga y, desde CONJ_TEC0, cada
/// ranura de técnica (CONJ_TEC0 + ranura).
const CONJ_CARGA: u8 = 0;
const CONJ_TEC0: u8 = 1;
/// Ranuras de técnica del jugador (efectos/tecnicas.rs: EftShotChar); estáticas como la carga.
static mut RANURAS: tecnicas::Ranuras = tecnicas::Ranuras::nuevo();
/// Ki blasts del jugador (efectos/kiblast.rs: EftKiBlast); sus dos conjuntos tienen los identificadores CONJ_KB0 +
/// lista (1 o 2).
static mut KIBLASTS: kiblast::KiBlasts = kiblast::KiBlasts::nuevo();
const CONJ_KB0: u8 = 10;
/// Impactos (efectos/impacto.rs: EftImpact) y el paquete común assets/comun_eft.bin (662 320 bytes), leído una vez al
/// arrancar; sus 14 conjuntos comparten el identificador CONJ_IMP (las hojas se piden por su entrada del archivo).
static mut IMPACTOS: impacto::Impactos = impacto::Impactos::nuevo();
const CONJ_IMP: u8 = 20;
const COMUN_LARGO: usize = 648 * 1024;
static mut COMUN_BUF: Align16<[u8; COMUN_LARGO]> = Align16([0; COMUN_LARGO]);
/// Trazos de las técnicas (efectos/partes/trazos.rs: EftStreak) y su paquete assets/trazos_eft.bin (19 952 bytes),
/// leído una vez al arrancar.
const TRAZOS_LARGO: usize = 20 * 1024;
static mut TRAZOS_BUF: Align16<[u8; TRAZOS_LARGO]> = Align16([0; TRAZOS_LARGO]);
/// Estela del orbe de las técnicas de golpes (efectos/partes/orbe.rs: EftOrbTail) y su paquete assets/orbe_eft.bin.
const CONJ_ORBE: u8 = 25;
const CONJ_ORBE_R: u8 = 39;
const ORBE_LARGO: usize = 33 * 1024;
static mut ORBE_BUF: Align16<[u8; ORBE_LARGO]> = Align16([0; ORBE_LARGO]);
/// Ondas de pantalla (efectos/onda_pantalla.rs).
static mut ONDAS: onda_pantalla::Ondas = onda_pantalla::Ondas::nuevo();
/// Efecto de la transformación (efectos/transformacion.rs: EftTransform) y su paquete assets/tr_eft.bin (347 024
/// bytes), leído una vez al arrancar; sus 8 conjuntos comparten el identificador CONJ_TR.
static mut TRANSF: transformacion::Transformacion = transformacion::Transformacion::nuevo();
/// Efectos de cuerpo a cuerpo (efectos/combate_fx.rs) y sus hojas, assets/combate_fx.bin (12 800 bytes).
static mut COMBATE: combate_fx::CombateFx = combate_fx::CombateFx::nuevo();
static mut COMBATE_BUF: Align16<[u8; 12864]> = Align16([0; 12864]);
const CONJ_TR: u8 = 21;
/// Disparos contra disparos y choque de rayos (combate/lucha.rs: EftDet_ClashPass y EftStruggle) y el conjunto de su
/// chispa, assets/lucha_eft.bin (74 896 bytes), leído una vez al arrancar.
static mut LUCHA: lucha::Lucha = lucha::Lucha::nueva();
const CONJ_LUCHA: u8 = 22;
const LUCHA_LARGO: usize = 76 * 1024;
static mut LUCHA_BUF: Align16<[u8; LUCHA_LARGO]> = Align16([0; LUCHA_LARGO]);
/// Textura de las ráfagas de rayos (efectos/partes/rafaga.rs), assets/rayos.bin (2 080 bytes).
static mut RAYOS_BUF: Align16<[u8; 2112]> = Align16([0; 2112]);
/// Rayos del cuerpo de los dos luchadores (efectos/rayos_cuerpo.rs) y sus datos, assets/rayos_cuerpo.bin (10 544 bytes).
static mut RAYOS_C: [rayos_cuerpo::Cuerpo; 2] = [const { rayos_cuerpo::Cuerpo::nuevo() }; 2];
static mut RAYOS_C_BUF: Align16<[u8; 11 * 1024]> = Align16([0; 11 * 1024]);
/// Resplandor del movimiento rápido (efectos/resplandor.rs) y sus datos, assets/resplandor.bin (27 600 bytes).
static mut RESP: [resplandor::Resplandor; 2] = [const { resplandor::Resplandor::nuevo() }; 2];
static mut RESP_BUF: Align16<[u8; 27 * 1024]> = Align16([0; 27 * 1024]);
/// Tipo de aura (EftAura_SetType) con el Kaioken: la roja (197, 86, 132).
const AURA_KAIOKEN: i32 = 6;
// 347 024 bytes con las hojas del disco (128 x 128 y 64 x 64 de 8 bits); hay copias de assets con ellas reducidas a la
// cuarta parte y 16 colores (125 264 bytes), que dejan ver el cuadrado de cada partícula
const TR_LARGO: usize = 340 * 1024;
static mut TR_BUF: Align16<[u8; TR_LARGO]> = Align16([0; TR_LARGO]);
/// assets/c<pers>_param.bin (10 256 bytes): BtlSuperData en +0x600 para las definiciones de las ranuras.
static mut PARAM_BUF: [u8; 10368] = [0; 10368];

/// Efectos propios del Player 2 (el rival): aura de carga, ranuras de técnica y ki blasts, con sus paquetes (ARENA_EF)
/// y conjuntos aparte de los del jugador (antes el rival no tenía efectos: sus ki blasts salían con el sustituto). Los
/// mismos sistemas que los del jugador, con otros identificadores de conjunto para el dibujo (`hoja_efecto`).
static mut CARGA_R: carga::Carga = carga::Carga::nuevo();
static mut RANURAS_R: tecnicas::Ranuras = tecnicas::Ranuras::nuevo();
static mut KIBLASTS_R: kiblast::KiBlasts = kiblast::KiBlasts::nuevo();
static mut PARAM_BUF_R: [u8; 10368] = [0; 10368];
const CONJ_CARGA_R: u8 = 30;
/// El efecto del remate de golpes seguidos (efectos/remate.rs) de cada lado, su archivo y sus conjuntos (CONJ_REMATE + lado).
static mut REMATES: [remate::Remate; 2] = [const { remate::Remate::nuevo() }; 2];
#[repr(C, align(64))]
struct RemateBuf([[u8; remate::LARGO]; 2]);
static mut REMATE_BUF: RemateBuf = RemateBuf([[0; remate::LARGO]; 2]);
const CONJ_REMATE: u8 = 23;
const CONJ_TEC0_R: u8 = 31;
const CONJ_KB0_R: u8 = 40;
/// La llama del cohete de Mr. Satan (efectos/propulsor.rs), una por lado, y su archivo, que solo se aparta con quien lo lleva.
const CONJ_JET: u8 = 44;
const JET_LARGO: usize = 48 * 1024;
static mut PROPULSORES: [propulsor::Propulsor; 2] = [const { propulsor::Propulsor::nuevo() }; 2];
static mut JET_BUF: [a_medida::Bloque; 2] = [const { a_medida::Bloque::VACIO }; 2];
/// Las ondas de la vista bajo el agua (graficos/agua_ge.rs).
static mut ONDA_AGUA: agua_ge::Onda = agua_ge::Onda::nueva();

/// `c<pers>_jet.bin` del lado `lado`; quien no tiene propulsor suelta su sitio.
#[inline(never)]
unsafe fn cargar_propulsor(lado: usize, chara: u32) {
    unsafe {
        let (q, b) = (&mut (*(&raw mut PROPULSORES))[lado], &mut (*(&raw mut JET_BUF))[lado]);
        (q.conj, q.chara) = (None, chara);
        q.vaciar();
        if !propulsor::lleva(chara) {
            b.soltar();
            return;
        }
        let mut r = [0u8; 32];
        modelo::ruta_txt(&mut r, chara, b"_jet.bin");
        if b.asegurar(JET_LARGO, 0) {
            q.conj = emisor::cargar_ruta(&r, b.ver()).and_then(|a| emisor::Conjunto::leer(a, 1, CONJ_JET + lado as u8));
        }
        registro::linea(&[b"  propulsor: ", if q.conj.is_some() { b"ok" } else { b"no" }]);
    }
}

/// BtlFx_UpdateCharaFx (0x1D1298): encendido en vuelo y fuera del agua (held flags 0xE y 0x11). Las acciones que lo piden aparte (petición 0x3A:
/// los dashes) o lo apagan (0x3B: las reacciones y la secuencia de un rush) se miran por la acción. `b`: la batalla de ese lado; `suya`: la lleva
/// ella y no la máquina de reacciones; `tapado`: no se dibuja (flag 0x12B). `giro`: inclinación y rumbo con los que se dibuja el modelo.
#[inline(never)]
unsafe fn mover_propulsor(lado: usize, b: &batalla::Batalla, suya: bool, tapado: bool, giro: (f32, f32), ctx: &emisor::Ctx,
    partes: &mut emisor::Partes) {
    unsafe {
        let q = &mut (*(&raw mut PROPULSORES))[lado];
        if q.conj.is_none() {
            return;
        }
        use batalla::Accion as A;
        let on = suya && !tapado && !b.en_secuencia() && b.accion != A::Reaccion
            && (matches!(b.accion, A::Dash | A::DashDragon | A::DashCircular | A::DashZ | A::DashPersecucion | A::DashSmash | A::PatadaDash)
                || b.vuelo && !b.agua.hundido);
        let eje = anim::nodo_ref(propulsor::nodo_eje(q.chara) as u32, lado == 1).map_or([1.0, 0.0, 0.0], |(m, _)| {
            let w = a_mundo([m[0][0], m[0][1], m[0][2]], giro.0, giro.1, [0.0; 3]);
            [w[0], -w[1], -w[2]]
        });
        q.paso(on, eje, ctx, partes);
    }
}

/// Parámetros de batalla del Player 2 (`batalla::Params` de su forma): la batalla del oponente con IA, sus golpes y
/// sus barras. Estáticos como las demás estructuras grandes (pila de 256 KB del hilo principal). Antes el rival usaba
/// los del jugador (combate espejo).
static mut PARAMS_RIV: core::mem::MaybeUninit<batalla::Params> = core::mem::MaybeUninit::uninit();

/// El contacto de los volúmenes del golpe del jugador con el cuerpo del rival (en `Batalla::contacto`), los dos posados
/// como acaban la actualización: fotograma, posición y fundido. Fuera del bucle principal, como `preparar_guion`.
#[inline(never)]
unsafe fn contacto_jugador(bat: &mut batalla::Batalla, cpu: &cpu::Cpu, riv: &rival::Rival,
    cuerpos: [Option<&modelo::Cargado>; 2], movs: [Option<&anim::Movimiento>; 3], params: &batalla::Params) {
    if let (Some(c), Some(m)) = (cuerpos[0], movs[0].filter(|m| m.id == bat.anim)) {
        let capa1 = movs[1].map(|x| (x, bat.mix));
        anim::INCLINA[0] = bat.inclinacion();
        let fun = anim::adelantar_fundidos();
        c.posar(Some(m), bat.f, capa1, false);
        if let Some(cr) = cuerpos[1] {
            cr.posar(movs[2], (riv.f + 1.0).min(riv.largo), None, true);
        }
        anim::volver_fundidos(fun);
        // como el dibujo: en la secuencia la altura de la raíz ya está en bat.pos
        let raiz_j = if bat.en_secuencia() {
            anim::raiz(m, bat.f).map(|r| -r[1] * 0.1).unwrap_or(0.0)
        } else {
            cpu.raiz_victima()
        };
        // los dos donde acaban la actualización (ver `Batalla::avance`)
        let (aj, ar, pr) = (bat.avance(), bat.rival_vel, riv.pos_dibujo());
        let col_j = contacto::Colocacion { yaw: bat.yaw, inclinacion: 0.0,
            pos: [bat.pos[0] + aj[0], bat.pos[1] + aj[1] - raiz_j, bat.pos[2] + aj[2]] };
        let col_r = contacto::Colocacion { yaw: riv.yaw, inclinacion: riv.inclinacion,
            pos: [pr[0] + ar[0], pr[1] + ar[1], pr[2] + ar[2]] };
        let esc = bat.escala_volumen(params, params_riv());
        bat.contacto = contacto::cuerpo_de(true, &col_r).map(|cu| {
            contacto::ataques(m, bat.f, bat.f_anterior(), &col_j, false, esc)
                .is_some_and(|a| contacto::toca(&a, &cu))
        });
        if DIAG_PASO_CONTACTO {
            let (mut b1, mut b2) = ([0u8; 24], [0u8; 24]);
            registro::linea(&[b"contacto anim ", registro::num(bat.anim as i64, &mut b1), b" f ",
                registro::num(bat.f as i64, &mut b2), match bat.contacto {
                    Some(true) => b" toca" as &[u8],
                    Some(false) => b" no toca",
                    None => b" sin cuerpo",
                }]);
        }
    }
}

/// `contacto_jugador` del golpe del oponente (`b`) contra el jugador. `cuerpos` y `movs`: el suyo y el del jugador.
#[inline(never)]
unsafe fn contacto_rival(b: &mut batalla::Batalla, bat: &batalla::Batalla, cuerpos: [Option<&modelo::Cargado>; 2],
    movs: [Option<&anim::Movimiento>; 2], params: &batalla::Params) {
    if !b.quiere_contacto() {
        return;
    }
    let (Some(cr), Some(m), Some(c)) =
        (cuerpos[0], movs[0].filter(|m| m.id == b.anim), cuerpos[1])
    else {
        return;
    };
    let fun = anim::adelantar_fundidos();
    cr.posar(Some(m), b.f, None, true);
    if let Some(mj) = movs[1].filter(|m| m.id == bat.anim) {
        c.posar(Some(mj), bat.f.min(bat.largo), None, false);
    }
    anim::volver_fundidos(fun);
    let ar = b.avance();
    let col_r = contacto::Colocacion { yaw: b.yaw, inclinacion: 0.0,
        pos: [b.pos[0] + ar[0], b.pos[1] + ar[1], b.pos[2] + ar[2]] };
    let col_j = contacto::Colocacion { pos: bat.pos, yaw: bat.yaw, inclinacion: 0.0 };
    let esc = b.escala_volumen(params_riv(), params);
    b.contacto = contacto::cuerpo_de(false, &col_j).map(|cu| {
        contacto::ataques(m, b.f, b.f_anterior(), &col_r, true, esc)
            .is_some_and(|a| contacto::toca(&a, &cu))
    });
}

/// Las esferas del cuerpo de cada luchador en su pose, si vuela contra él un ki blast suyo (`Batalla::propio`). Fuera del
/// bucle principal por la misma razón que `preparar_guion`.
#[inline(never)]
unsafe fn esferas_propias(bat: &mut batalla::Batalla, cpu: &mut cpu::Cpu, riv: &rival::Rival,
    cuerpos: [Option<&modelo::Cargado>; 2], movs: [Option<&anim::Movimiento>; 2]) {
    if bat.hay_ajenos() {
        if let (Some(c), Some(m)) = (cuerpos[0], movs[0].filter(|m| m.id == bat.anim)) {
            unsafe { c.posar(Some(m), bat.f.min(bat.largo), None, false) };
            let col = contacto::Colocacion { pos: bat.pos, yaw: bat.yaw, inclinacion: 0.0 };
            bat.propio.n = contacto::esferas_cuerpo(false, &col, &mut bat.propio.esferas);
        }
    }
    if cpu.b.hay_ajenos() {
        if let (Some(c), Some(m)) = (cuerpos[1], movs[1]) {
            unsafe { c.posar(Some(m), riv.f.min(riv.largo), None, true) };
            let col = contacto::Colocacion { pos: riv.pos_dibujo(), yaw: riv.yaw, inclinacion: riv.inclinacion };
            cpu.b.propio.n = contacto::esferas_cuerpo(true, &col, &mut cpu.b.propio.esferas);
        }
    }
}

/// Lo que pone un guion de prueba al empezar (fuera del bucle principal, que ya
/// está en el límite de lo que saltan las ramas del MIPS).
#[inline(never)]
unsafe fn preparar_guion(g: &guion::Guion, bat: &mut batalla::Batalla, cpu: &mut cpu::Cpu, riv: &mut rival::Rival,
    params: &mut batalla::Params, rival_ant: &mut [f32; 3]) {
    if let Some((p, y)) = g.pos[0] {
        bat.pos = p;
        bat.retomar(p, y, false);
        if let Some(v) = g.vuelo[0] {
            bat.poner_vuelo(v);
        }
    }
    if let Some((p, y)) = g.pos[1] {
        riv.pos = p;
        riv.yaw = y;
        bat.opp = p;
        *rival_ant = p;
        cpu.b.retomar(p, y, false);
        if let Some(v) = g.vuelo[1] {
            cpu.b.poner_vuelo(v);
            riv.vuelo = v;
        }
    }
    if let Some(k) = g.ki[0] {
        bat.ki = k as f32;
    }
    if let Some(k) = g.ki[1] {
        riv.ki = k as f32;
        cpu.b.ki = k as f32;
    }
    if let Some(v) = g.blast[0] {
        bat.blast = v;
    }
    if let Some(v) = g.blast[1] {
        riv.blast = v;
        cpu.b.blast = v;
    }
    if let Some(v) = g.salud[0] {
        cpu.jug.salud = v;
    }
    if let Some(v) = g.salud[1] {
        riv.salud = v;
    }
    bat.sin_burla();
    cpu.b.sin_burla();
    for (l, f) in g.flags.iter().enumerate() {
        let p = if l == 0 {
            &mut *params
        } else {
            unsafe { (*(&raw mut PARAMS_RIV)).assume_init_mut() }
        };
        p.flags = f[0].unwrap_or(p.flags);
        p.flags2 = f[1].unwrap_or(p.flags2);
        p.flags3 = f[2].unwrap_or(p.flags3);
    }
    if let Some(v) = g.variantes[0] {
        cpu.jug.variante = v;
    }
    if let Some(v) = g.variantes[1] {
        riv.variante = v;
    }
    if let Some(s) = g.semilla {
        bat.sembrar(s.wrapping_mul(0x9E37_79B9));
        cpu.b.sembrar(s.wrapping_mul(0x85EB_CA6B));
        cpu::sembrar_ia(cpu, s);
        sembrar_efectos(s);
    }
    for (l, b) in [&mut *bat, &mut cpu.b].into_iter().enumerate() {
        if let Some(c) = g.cuadro {
            b.poner_cuadro(c);
        }
        b.tr_esperas = if l == 0 { g.esperas } else { [0; 2] };
        if g.max_power[l] {
            (b.potenciado, b.max_power) = (true, 30000);
        }
        if let Some(f) = g.fijado[l] {
            b.fijado = f;
        }
        if let Some(y) = g.camara[l] {
            b.cam.girar_a(y);
            if g.lado_camara[l] != 0 {
                b.cam.poner_lado(g.lado_camara[l] as f32);
            }
        }
    }
}

/// Lee los parámetros del Player 2 y los plazos de sus ataques (`calcular_plazos` con sus animaciones; deja en el
/// búfer 2 otra animación: quien llama suelta `rmov`). En su propio marco para no agrandar el de psp_main_inner.
#[inline(never)]
unsafe fn cargar_params_riv(chara: u32, anims: Option<&anim::Animaciones>) {
    let p = unsafe { &mut *(&raw mut PARAMS_RIV) };
    p.write(unsafe { batalla::cargar_params(chara) });
    unsafe { menu_batalla_ge::cargar_lista(1, chara) };
    unsafe { calcular_plazos(p.assume_init_mut(), anims) };
}

/// Los parámetros del Player 2 (ya leídos por `cargar_params_riv` al arrancar).
fn params_riv() -> &'static batalla::Params {
    unsafe { (*(&raw const PARAMS_RIV)).assume_init_ref() }
}

/// Los mismos, para ponerles la escala de sus estadísticas al empezar cada paso.
fn params_riv_mut() -> &'static mut batalla::Params {
    unsafe { (*(&raw mut PARAMS_RIV)).assume_init_mut() }
}

/// El nodo 0x11 (pecho) del rival en el mundo, con su inclinación (como contacto::matriz); None sin modelo posado.
#[inline(never)]
fn pecho_rival(riv: &rival::Rival) -> Option<[f32; 3]> {
    nodo_rival(riv, 0x11)
}

/// Un nodo del rival en el mundo.
fn nodo_rival(riv: &rival::Rival, n: u32) -> Option<[f32; 3]> {
    let q = anim::nodo_pos_rival(n)?;
    let (p, y, i) = (riv.pos_dibujo(), riv.yaw, riv.inclinacion);
    let (s, c) = unsafe { (psp::math::sinf(y), psp::math::cosf(y)) };
    let (si, ci) = unsafe { (psp::math::sinf(i), psp::math::cosf(i)) };
    let l = [q[0] * 0.1, -q[1] * 0.1, -q[2] * 0.1];
    let l = [l[0], ci * l[1] - si * l[2], si * l[1] + ci * l[2]];
    Some([p[0] + l[0] * c + l[2] * s, p[1] + l[1], p[2] - l[0] * s + l[2] * c])
}

/// Mata los efectos vivos de los dos lados (las partes de la reserva común se acaban de vaciar: sus asas ya no valen);
/// los conjuntos cargados se quedan.
#[inline(never)]
unsafe fn vaciar_efectos_vivos() {
    unsafe {
        (*(&raw mut KIBLASTS)).vaciar();
        (*(&raw mut KIBLASTS_R)).vaciar();
        (*(&raw mut PROPULSORES)).iter_mut().for_each(|q| q.vaciar());
        (*(&raw mut RANURAS)).vaciar();
        (*(&raw mut RANURAS_R)).vaciar();
        (*(&raw mut CARGA_J)).reiniciar();
        (*(&raw mut CARGA_R)).reiniciar();
        (*(&raw mut REMATES)).iter_mut().for_each(|r| r.reiniciar());
        (*(&raw mut IMPACTOS)).vaciar();
        (*(&raw mut CHISPAS)).vaciar();
        (*(&raw mut LUCHA)).vaciar();
        (*(&raw mut orbe::ORBES)).vaciar();
    }
}

/// La hoja de texturas `i` del conjunto `id` (para el dibujo de las partes).
#[inline(never)]
fn hoja_efecto(id: u8, i: usize) -> Option<texpack::Paquete> {
    let c = unsafe { (*(&raw const CARGA_J)).conj.as_ref() };
    match id {
        CONJ_CARGA => c.and_then(|c| c.hoja(i)),
        CONJ_IMP => unsafe { (*(&raw const IMPACTOS)).conjunto() }.and_then(|c| c.hoja(i)),
        CONJ_TR => unsafe { (*(&raw const TRANSF)).conjunto() }.and_then(|c| c.hoja(i)),
        CONJ_REMATE..=24 => unsafe { (*(&raw const REMATES))[(id - CONJ_REMATE) as usize].conj.as_ref() }
            .and_then(|c| c.hoja(i)),
        CONJ_LUCHA => unsafe { (*(&raw const LUCHA)).conjunto() }.and_then(|c| c.hoja(i)),
        CONJ_ORBE | CONJ_ORBE_R => unsafe { (*(&raw const orbe::ORBES)).arch }.and_then(|a| a.hoja(i)),
        CONJ_JET..=45 => unsafe { (*(&raw const PROPULSORES))[(id - CONJ_JET) as usize].conj.as_ref() }.and_then(|c| c.hoja(i)),
        CONJ_CARGA_R => unsafe { (*(&raw const CARGA_R)).conj.as_ref() }.and_then(|c| c.hoja(i)),
        k if k > CONJ_KB0_R => unsafe { (*(&raw const KIBLASTS_R)).conjunto((k - CONJ_KB0_R) as usize) }
            .and_then(|c| c.hoja(i)),
        k if k >= CONJ_TEC0_R && k < CONJ_KB0_R => unsafe { (*(&raw const RANURAS_R)).conjunto(k - CONJ_TEC0_R) }
            .and_then(|c| c.hoja(i)),
        k if k > CONJ_KB0 => unsafe { (*(&raw const KIBLASTS)).conjunto((k - CONJ_KB0) as usize) }
            .and_then(|c| c.hoja(i)),
        _ => unsafe { (*(&raw const RANURAS)).conjunto(id.wrapping_sub(CONJ_TEC0)) }.and_then(|c| c.hoja(i)),
    }
}

/// Suelta lo que apunta a los paquetes de las técnicas y los ki blasts del lado `lado` (sus conjuntos, sus efectos vivos
/// y las partes, EftShot_DestroyChar; los efectos vivos de los dos lados tienen asas de las partes) y deja su sitio de
/// la arena libre. Las partes de la transformación siguen: leen tr_eft.bin. Quien llama ya esperó al GE.
unsafe fn soltar_tecnicas(lado: usize) {
    unsafe {
        let ranuras = &mut *(if lado == 1 { &raw mut RANURAS_R } else { &raw mut RANURAS });
        ranuras.cambiar_personaje(&mut *(&raw mut PARTES), CONJ_TR);
        let kb = &mut *(if lado == 1 { &raw mut KIBLASTS_R } else { &raw mut KIBLASTS });
        kb.cargar(1, None);
        kb.cargar(2, None);
        kb.absorber.conj = None;
        kb.sueltos.poner(0);
        vaciar_efectos_vivos();
        (*(&raw mut PROPULSORES))[lado].conj = None;
        especial::anular(especial::EFECTOS + lado);
        emisor::poner_residente(lado, emisor::NADIE);
        (*(&raw mut LUEGO_ESP))[lado] = None;
        arena_ef::soltar_tecnicas(&raw mut ARENA_EF[lado]);
    }
}

/// Lee los paquetes de efectos de las ranuras 0..4 de `chara` detrás del de su carga y sus definiciones (BtlSuperData
/// de su parámetro); antes mata los efectos de las ranuras y las partes (EftShot_DestroyChar: los búferes se reutilizan).
unsafe fn cargar_tecnicas(chara: u32) {
    unsafe { cargar_tecnicas_lado(0, chara) }
}

/// The effects of the blasts of a new form, that are loaded in the frame after its model (a third of what a change of form takes). Nobody
/// can use one meanwhile: the animation of the change goes on.
static mut LUEGO: [Option<u32>; 2] = [None; 2];
/// And its three specials, in the frame after those: they are the biggest files. What `cargar_especiales` needs.
static mut LUEGO_ESP: [Option<(u32, u8, [tecnicas::DefRanura; 3], [bool; 3])>; 2] = [const { None }; 2];
static mut EN_DOS: bool = false;

#[inline(never)]
unsafe fn tecnicas_o_luego(lado: usize, chara: u32, en_batalla: bool) {
    unsafe {
        if en_batalla && lector::activo() {
            soltar_tecnicas(lado);
            LUEGO[lado] = Some(chara);
        } else {
            LUEGO[lado] = None;
            cargar_tecnicas_lado(lado, chara);
        }
    }
}

fn tecnicas_por_cargar() -> bool {
    unsafe { (*(&raw const LUEGO)).iter().any(|l| l.is_some()) || (*(&raw const LUEGO_ESP)).iter().any(|l| l.is_some()) }
}

#[inline(never)]
unsafe fn cargar_las_de_luego() {
    unsafe {
        let esp = (0..2).find(|&l| (*(&raw const LUEGO_ESP))[l].is_some());
        let Some(l) = esp.or_else(|| (0..2).find(|&l| LUEGO[l].is_some())) else { return };
        let t = sys::sceKernelGetSystemTimeWide();
        esperar_ge();
        registro::agrupar(true);
        if let Some((chara, conj, defs, hay)) = (*(&raw mut LUEGO_ESP))[l].take() {
            cargar_especiales(l, chara, conj, defs, hay);
        } else {
            EN_DOS = true;
            cargar_tecnicas_lado(l, (*(&raw mut LUEGO))[l].take().unwrap_or(0));
            EN_DOS = false;
        }
        registro::linea(&[b"  blast effects, a frame later: ", registro::num((sys::sceKernelGetSystemTimeWide() - t) / 1000, &mut [0u8; 24]), b" ms"]);
        registro::agrupar(false);
        if !tecnicas_por_cargar() {
            lector::soltar();
        }
    }
}

/// `cargar_tecnicas` del lado `lado` (0 = jugador, 1 = Player 2, con sus estáticos y sus conjuntos `*_R`).
#[inline(never)]
unsafe fn cargar_tecnicas_lado(lado: usize, chara: u32) {
    unsafe { soltar_tecnicas(lado) };
    let ranuras = unsafe { &mut *(if lado == 1 { &raw mut RANURAS_R } else { &raw mut RANURAS }) };
    let arena = unsafe { &raw mut ARENA_EF[lado] };
    let (conj_tec0, conj_kb0) = if lado == 1 { (CONJ_TEC0_R, CONJ_KB0_R) } else { (CONJ_TEC0, CONJ_KB0) };
    let mut r = [0u8; 32];
    modelo::ruta_txt(&mut r, chara, b"_param.bin");
    let param = unsafe { &mut *(if lado == 1 { &raw mut PARAM_BUF_R } else { &raw mut PARAM_BUF }) };
    let n = unsafe {
        let fd = crate::lector::abrir(r.as_ptr(), sys::IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            0
        } else {
            let n = crate::lector::leer(fd, param.as_mut_ptr() as *mut c_void, param.len() as u32);
            crate::lector::cerrar(fd);
            n.max(0) as usize
        }
    };
    let mut defs = [tecnicas::DefRanura::VACIA; 3];
    let mut hay = [false; 3];
    for ranura in 0u8..=4 {
        // las habilidades, aquí; los especiales, al final (`cargar_especiales`)
        let def = if ranura < 2 {
            tecnicas::DefRanura::de_skill(&param[..n], ranura).filter(|d| d.clase >= 0)
        } else {
            tecnicas::DefRanura::de_super(&param[..n], ranura)
        };
        let Some(def) = def else { continue };
        if ranura >= 2 {
            defs[ranura as usize - 2] = def;
            hay[ranura as usize - 2] = true;
            continue;
        }
        let suf = [b'_', b'r', b'0' + ranura, b'.', b'b', b'i', b'n'];
        modelo::ruta_txt(&mut r, chara, &suf);
        let conj = unsafe { arena_ef::leer(arena, &r, TEC_LARGO) }
            .and_then(|a| emisor::Conjunto::leer(a, 4, conj_tec0 + ranura));
        let mut b = [0u8; 24];
        registro::linea(&[b"  tecnica r", registro::num(ranura as i64, &mut b), b": ",
            if conj.is_some() { b"ok" } else { b"no" }]);
        ranuras.cargar(ranura, conj, &def);
    }
    // los tipos de sus ki blasts (13 registros de 0x34 en +0x100, tipo en +2): los 2 a 5 llevan un modelo o un disco
    let tipos = (0..13).map(|k| 0x102 + k * 0x34).filter(|&o| o < n && param[o] < 8).fold(0u8, |t, o| t | 1 << param[o]);
    let con_modelo = unsafe { (*(&raw mut OBJETOS)).cargar(lado, chara, &defs, tipos) };
    // ki blasts: c<pers>_kb.bin, lista 1 = r5[3] y lista 2 = r5[4] con la cabecera en su entrada 1
    // (EftKiBlastMgr_Init); las partes que leían el búfer ya están muertas (cambiar_personaje)
    let kb = unsafe { &mut *(if lado == 1 { &raw mut KIBLASTS_R } else { &raw mut KIBLASTS }) };
    kb.vaciar();
    kb.sueltos.poner(con_modelo);
    unsafe {
        (*(&raw mut IMPACTOS)).vaciar();
        (*(&raw mut CHISPAS)).vaciar();
    }
    modelo::ruta_txt(&mut r, chara, b"_kb.bin");
    let arch = unsafe { arena_ef::leer(arena, &r, KB_LARGO) };
    for lista in 1..=2usize {
        let conj = arch.and_then(|a| a.anidado(lista))
            .and_then(|s| emisor::Conjunto::leer(s, 1, conj_kb0 + lista as u8));
        let mut b = [0u8; 24];
        registro::linea(&[b"  ki blast lista ", registro::num(lista as i64, &mut b), b": ",
            if conj.is_some() { b"ok" } else { b"no" }]);
        kb.cargar(lista, conj);
    }
    // el brillo de absorber: solo lo traen los seis que roban ki (la entrada 11 de su paquete común)
    modelo::ruta_txt(&mut r, chara, b"_abs.bin");
    kb.absorber.conj = unsafe { arena_ef::leer(arena, &r, ABS_LARGO) }.and_then(|a| emisor::Conjunto::leer(a, 1, conj_kb0 + 3));
    unsafe {
        cargar_propulsor(lado, chara);
        if EN_DOS {
            (*(&raw mut LUEGO_ESP))[lado] = Some((chara, conj_tec0, defs, hay));
        } else {
            cargar_especiales(lado, chara, conj_tec0, defs, hay);
        }
    }
}

/// Bytes del archivo `suf` de `chara` (0 si no está).
unsafe fn mide(chara: u32, suf: &[u8]) -> usize {
    unsafe {
        let mut r = [0u8; 32];
        modelo::ruta_txt(&mut r, chara, suf);
        let fd = lector::abrir(r.as_ptr(), sys::IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return 0;
        }
        let n = lector::tamano(fd);
        lector::cerrar(fd);
        n
    }
}

fn sufijo_tec(ranura: u8) -> [u8; 7] {
    [b'_', b'r', b'0' + ranura, b'.', b'b', b'i', b'n']
}

/// Los paquetes de las ranuras 2 a 4: sus tablas se quedan y sus hojas pasan de una en una por el mismo sitio. Queda puesta la 2.
#[inline(never)]
unsafe fn cargar_especiales(lado: usize, chara: u32, conj_tec0: u8, defs: [tecnicas::DefRanura; 3], hay: [bool; 3]) {
    unsafe {
        let ranuras = &mut *(if lado == 1 { &raw mut RANURAS_R } else { &raw mut RANURAS });
        let arena = &raw mut ARENA_EF[lado];
        let largo = (2..=4).map(|k| mide(chara, &sufijo_tec(k))).max().unwrap_or(0).min(TEC_LARGO);
        let sitio: Option<*mut [u8]> = arena_ef::apartar(arena, largo.next_multiple_of(64)).map(|h| h as *mut [u8]);
        let mut r = [0u8; 32];
        for ranura in [4u8, 3, 2] {
            let i = ranura as usize - 2;
            if !hay[i] {
                continue;
            }
            modelo::ruta_txt(&mut r, chara, &sufijo_tec(ranura));
            let conj = sitio.and_then(|h| arena_ef::leer_especial(arena, h, &r, lado, ranura))
                .and_then(|a| emisor::Conjunto::leer(a, 4, conj_tec0 + ranura));
            registro::linea(&[b"  tecnica r", registro::num(ranura as i64, &mut [0u8; 24]), b": ", if conj.is_some() { b"ok" } else { b"no" }]);
            ranuras.cargar(ranura, conj, &defs[i]);
        }
        REINTENTOS[lado] = arena_ef::Reintento::NUEVO;
    }
}

/// `lado` hace el especial `ranura`: encarga al hilo sus movimientos y las hojas de sus efectos, si no están. En cada paso mientras dura.
#[inline(never)]
unsafe fn traer_especial(lado: usize, ranura: u8, ritmo: &mut ritmo_pose::Efectos) {
    unsafe {
        if !(2..=4).contains(&ranura) {
            return;
        }
        anim::encargar(lado, ranura as usize - 2);
        let k = especial::EFECTOS + lado;
        if emisor::residente(lado) == ranura || !especial::libre(k) || !(*(&raw mut REINTENTOS))[lado].toca() {
            return;
        }
        let ranuras = &*(if lado == 1 { &raw const RANURAS_R } else { &raw const RANURAS });
        let Some((a, n)) = ranuras.conjunto(ranura).and_then(|c| c.arch.sitio_de_las_hojas()) else { return };
        let mut r = [0u8; 32];
        modelo::ruta_txt(&mut r, (*(&raw const PERSONAJE_EF))[lado], &sufijo_tec(ranura));
        // la lista que se repite y la que dibuja el GE aún leen las que hay: el hilo empieza cuando acabe
        emisor::poner_residente(lado, emisor::NADIE);
        ritmo.no_repetir();
        PENDIENTE[lado] = ranura;
        if !especial::pedir(k, &r, 0, n, a) {
            let t = sys::sceKernelGetSystemTimeLow();
            esperar_ge();
            let bien = emisor::cargar_ruta(&r, core::slice::from_raw_parts_mut(a, n)).is_some();
            especial::apuntar_espera(t);
            (*(&raw mut REINTENTOS))[lado].acaba(bien);
            emisor::poner_residente(lado, if bien { ranura } else { emisor::NADIE });
        }
    }
}

/// Cuándo se vuelven a pedir las hojas de un especial de cada lado que no se han podido leer.
static mut REINTENTOS: [arena_ef::Reintento; 2] = [arena_ef::Reintento::NUEVO; 2];
/// La ranura encargada de cada lado y de quién son sus efectos.
static mut PENDIENTE: [u8; 2] = [emisor::NADIE; 2];
static mut PERSONAJE_EF: [u32; 2] = [0; 2];

/// Una vez por cuadro: las hojas que hayan llegado ya se ven.
unsafe fn recoger_especiales() {
    unsafe {
        for lado in 0..2 {
            if let Some(bien) = especial::tomar(especial::EFECTOS + lado) {
                (*(&raw mut REINTENTOS))[lado].acaba(bien);
                if !bien {
                    registro::linea(&[b"especial: no se han podido leer sus texturas; se vuelven a pedir"]);
                }
                emisor::poner_residente(lado, if bien { PENDIENTE[lado] } else { emisor::NADIE });
            }
        }
    }
}

/// Los bytes justos que piden los paquetes de efectos de `chara`: lo de assets/tamanos.bin, o la cuenta de sus archivos (la misma de
/// export_psp_tamanos.py) si no está o si un mod trae alguno. Antes, con cualquier mod, se calculaba a ojo y salían 104 KB de más: en plena
/// pelea se soltaba el bloque bueno por otro que, con la memoria partida, ya no cabía, y la forma nueva se quedaba sin especiales.
unsafe fn pide_efectos(chara: u32) -> usize {
    unsafe {
        let suyo = (*(&raw const TAMANOS)).mayor([chara].into_iter()).1;
        let mut r = [0u8; 32];
        let mut de_otro = |s: &[u8]| {
            r = [0; 32];
            modelo::ruta_txt(&mut r, chara, s);
            mods::de_otro(&r)
        };
        const FIJOS: [&[u8]; 5] = [b"_carga.bin", b"_r0.bin", b"_r1.bin", b"_kb.bin", b"_abs.bin"];
        if suyo > 0 && !FIJOS.iter().any(|s| de_otro(s)) && !(2..=4).any(|k| de_otro(&sufijo_tec(k))) {
            return suyo;
        }
        let fijos: usize = FIJOS.iter().map(|s| mide(chara, s).next_multiple_of(64)).sum();
        let hojas = (2..=4).map(|k| mide(chara, &sufijo_tec(k)).next_multiple_of(64)).max().unwrap_or(0);
        suyo.max(fijos + hojas + (2..=4).map(|k| mide_tablas(chara, &sufijo_tec(k)).next_multiple_of(64)).sum::<usize>())
    }
}

/// Lo que ocupa un paquete de efectos sin sus hojas (`Archivo::tablas`), leyendo solo su índice. 0 si no está.
#[inline(never)]
unsafe fn mide_tablas(chara: u32, suf: &[u8]) -> usize {
    unsafe {
        let mut r = [0u8; 32];
        modelo::ruta_txt(&mut r, chara, suf);
        let mut b = [0u8; 512];
        if !leer_trozo(&r, 0, &mut b[..16]) || &b[..4] != b"BT3C" {
            return 0;
        }
        let n = u32::from_le_bytes([b[8], b[9], b[10], b[11]]) as usize;
        let mut s = 16 + n * 16;
        let mut i = 1;
        while i < n {
            let k = (n - i).min(b.len() / 16);
            if !leer_trozo(&r, 16 + i * 16, &mut b[..k * 16]) {
                return s;
            }
            let u = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as usize;
            s += (0..k).filter(|e| u(e * 16 + 8) != 1).map(|e| u(e * 16 + 4).next_multiple_of(16)).sum::<usize>();
            i += k;
        }
        s
    }
}

/// Sitio para los paquetes de efectos de `chara`: los suyos y lo previsto para sus formas (`prever`).
unsafe fn medir_efectos(lado: usize, chara: u32) {
    unsafe {
        PERSONAJE_EF[lado] = chara;
        let n = pide_efectos(chara);
        arena_ef::medir(&raw mut ARENA_EF[lado], n.max((*(&raw const PREVISTO_EF))[lado]));
    }
}

/// Lee el conjunto de la carga de `chara` al principio de la arena de su lado (el anterior se suelta antes, y también las
/// técnicas y los ki blasts, que van detrás: hasta la siguiente `cargar_tecnicas` el lado no tiene; las partes que leían
/// los archivos anteriores se borran). Las de la transformación siguen: leen tr_eft.bin, que no cambia, y el cambio de
/// modelo llega en mitad del blanco con sus emisores vivos (en el juego nada las mata al cambiar de forma).
unsafe fn cargar_carga(c: &mut carga::Carga, chara: u32) {
    unsafe { cargar_carga_lado(c, 0, chara) }
}

/// `cargar_carga` del lado `lado` (1 = Player 2: `CARGA_R`, su búfer y `CONJ_CARGA_R`).
#[inline(never)]
unsafe fn cargar_carga_lado(c: &mut carga::Carga, lado: usize, chara: u32) {
    c.poner_conjunto(None);
    unsafe { soltar_tecnicas(lado) };
    unsafe { medir_efectos(lado, chara) };
    let arch = unsafe { arena_ef::leer_carga(&raw mut ARENA_EF[lado], chara, CARGA_LARGO) };
    let conj = arch.and_then(|a| carga::leer(a, if lado == 1 { CONJ_CARGA_R } else { CONJ_CARGA }));
    registro::linea(&[b"  carga: ", if conj.is_some() { b"ok" } else { b"no" }]);
    c.poner_conjunto(conj);
    unsafe { cargar_remate(lado, chara) };
}

/// Which finisher of its rushes `chara` has (assets/remates.bin, that is read once).
pub fn remate_de(chara: u32) -> Option<u8> {
    static mut TABLA: ([u8; 256], bool) = ([0xFF; 256], false);
    unsafe {
        let t = &mut *(&raw mut TABLA);
        if !t.1 {
            t.1 = true;
            let fd = lector::abrir(b"assets/remates.bin\0".as_ptr(), sys::IoOpenFlags::RD_ONLY, 0);
            if fd.0 >= 0 {
                lector::mover(fd, 16, sys::IoWhence::Set);
                lector::leer(fd, t.0.as_mut_ptr() as *mut c_void, 256);
                lector::cerrar(fd);
            }
        }
        t.0.get(chara as usize).copied().filter(|&k| k < 10)
    }
}

/// El conjunto del remate de golpes seguidos de `chara`, si no es el que ya tiene ese lado.
unsafe fn cargar_remate(lado: usize, chara: u32) {
    unsafe {
        let k = [remate_de(chara).unwrap_or(0xFF)];
        let r = &mut (*(&raw mut REMATES))[lado];
        r.reiniciar();
        if r.cual == k[0] {
            return;
        }
        (r.conj, r.cual) = (None, k[0]);
        if k[0] < 10 {
            let mut ruta = *b"assets/remate_0.bin\0";
            ruta[14] += k[0];
            r.conj = emisor::cargar_ruta(&ruta, &mut (*(&raw mut REMATE_BUF)).0[lado])
                .and_then(|a| emisor::Conjunto::leer(a, 1, CONJ_REMATE + lado as u8));
        }
        registro::linea(&[b"  remate de golpes: ", if r.conj.is_some() { b"ok" } else { b"no" }]);
    }
}

/// Búferes de los archivos de colocación de la secuencia de un rush (`c<pers>_lugar.bin` 8660 bytes,
/// `escenarios_lugar.bin` 884 bytes): estáticos, no en la pila del hilo principal.
static mut LUGAR_PERS: [u8; 8704] = [0; 8704];
static mut LUGAR_ESC: [u8; 896] = [0; 896];

/// `e<NN>_pared.bin` (5248 bytes en el Yermo; export_psp_pared.py) y las mallas de la pared de los dos luchadores
/// (EftBoundChar.wall): estáticos, no en la pila del hilo principal.
static mut PARED_BUF: Align16<[u8; 5376]> = Align16([0; 5376]);
static mut PAREDES: [pared::Malla; 2] = [pared::Malla::nueva(), pared::Malla::nueva()];

/// BtlStage_BindPaths: los caminos del escenario `esc` (combate/caminos.rs).
#[inline(never)]
fn cargar_caminos(esc: Option<usize>) {
    const R: &[u8] = b"assets/escenarios_caminos.bin\0";
    let mut t = [0u8; 8];
    let hay = esc.is_some_and(|e| unsafe { leer_trozo(R, caminos::CABECERA + e * 8, &mut t) });
    let u = |o: usize| u32::from_le_bytes([t[o], t[o + 1], t[o + 2], t[o + 3]]) as usize;
    let n = if hay { u(4) } else { 0 };
    // el último escenario acaba antes de llenar el búfer: vale lo que se lea
    caminos::caminos().poner(n, &mut |b| unsafe {
        let fd = crate::lector::abrir(R.as_ptr(), sys::IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return false;
        }
        crate::lector::mover(fd, u(0) as i32, sys::IoWhence::Set);
        let leidos = crate::lector::leer(fd, b.as_mut_ptr() as *mut c_void, b.len() as u32);
        crate::lector::cerrar(fd);
        leidos > 0
    });
}

/// Las texturas de los efectos del agua (e<NN>_agua.bin, 29 KB; export_psp_agua_fx.py) y sus partículas: estáticos, no en la pila.
static mut AGUA_BUF: Align16<[u8; 29 * 1024]> = Align16([0; 29 * 1024]);
static mut AGUA_FX: agua_fx::AguaFx = agua_fx::AguaFx::nuevo();

/// El tiempo o las burbujas del escenario (e<NN>_aire.bin, hasta 19 KB; efectos/aire.rs).
static mut AIRE_BUF: Align16<[u8; 20 * 1024]> = Align16([0; 20 * 1024]);
static mut AIRE: aire::Estado = aire::Estado::nuevo();
static mut AIRE_TEX: Option<texpack::Paquete> = None;

#[inline(never)]
unsafe fn cargar_aire(esc: Option<usize>) {
    unsafe {
        if animados::hay() || humo_ge::hay() {
            esperar_ge();
        }
        animados::cargar(esc);
        humo_ge::cargar(esc);
        (*(&raw mut AIRE)).que = aire::Aire::Nada;
        AIRE_TEX = None;
        let Some(esc) = esc else { return };
        let mut r = *b"assets/e00_aire.bin\0";
        (r[8], r[9]) = (b'0' + (esc / 10 % 10) as u8, b'0' + (esc % 10) as u8);
        let fd = crate::lector::abrir(r.as_ptr(), sys::IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return;
        }
        let buf = &mut (*(&raw mut AIRE_BUF)).0;
        let n = crate::lector::leer(fd, buf.as_mut_ptr() as *mut c_void, buf.len() as u32).max(0) as usize;
        crate::lector::cerrar(fd);
        sys::sceKernelDcacheWritebackAll();
        if (*(&raw mut AIRE)).cargar(&buf[..n]) {
            AIRE_TEX = texpack::desde_memoria(&(&*(&raw const AIRE_BUF)).0[aire::TEX..n]);
        }
    }
}

/// Un paso (si toca, `paso`) y el dibujo del humo, los géiseres y la tormenta. Antes que las auras y las técnicas: esas no escriben profundidad, y
/// el humo, que está más allá del borde, se veía por delante de ellas.
#[inline(never)]
unsafe fn humo_del_escenario(bat: &batalla::Batalla, oscuro: f32, paso: bool, ver: bool, st: &mut Stats) {
    unsafe {
        if humo_ge::hay() {
            let g = |w: [f32; 3]| [w[0] * 10.0, -w[1] * 10.0, -w[2] * 10.0];
            if paso {
                let up = bat.cam.arriba;
                (*(&raw mut humo_ge::E)).paso(&aire::vista(g(bat.cam.ojo), g(bat.cam.mira), [up[0], -up[1], -up[2]]));
            }
            if ver {
                humo_ge::dibujar(g(bat.cam.ojo), oscuro, st);
            }
        }
    }
}

/// Un paso (si toca, `paso`) y el dibujo de lo que flota en el escenario. `oscuro`: el tinte de las técnicas (StgTint, 0..1).
#[inline(never)]
unsafe fn aire_del_escenario(bat: &batalla::Batalla, cpu: &cpu::Cpu, riv: &rival::Rival, oscuro: f32, paso: bool, ver: bool,
                             st: &mut Stats) {
    unsafe {
        let Some(t) = (*(&raw const AIRE_TEX)).as_ref() else { return };
        let a = &mut *(&raw mut AIRE);
        let g = |w: [f32; 3]| [w[0] * 10.0, -w[1] * 10.0, -w[2] * 10.0];
        if paso {
            let up = bat.cam.arriba;
            let v = aire::vista(g(bat.cam.ojo), g(bat.cam.mira), [up[0], -up[1], -up[2]]);
            let de = |pos: [f32; 3], yaw: f32, altura: f32, hundido| {
                let (s, c) = (psp::math::sinf(yaw), psp::math::cosf(yaw));
                (g(pos), [s, 0.0, -c], altura * 10.0, hundido)
            };
            let a_r = if riv.accion == rival::RAccion::Luchando { cpu.b.agua } else { riv.agua };
            let a_j = if bat.accion == batalla::Accion::Reaccion { cpu.jug.agua } else { bat.agua };
            let (j, r) = (de(bat.pos, bat.yaw, bat.altura, a_j.hundido), de(riv.pos, riv.yaw, cpu.b.altura, a_r.hundido));
            let (s, c) = (psp::math::sinf(bat.yaw), psp::math::cosf(bat.yaw));
            let nodo = |n: i32| -> Option<[f32; 3]> {
                let q = (n >= 0).then(|| anim::nodo_pos(n as u32)).flatten()?;
                let l = [q[0] * 0.1, -q[1] * 0.1, -q[2] * 0.1];
                Some(g([bat.pos[0] + l[0] * c + l[2] * s, bat.pos[1] + l[1], bat.pos[2] - l[0] * s + l[2] * c]))
            };
            let nada = |_: i32| None;
            a.paso(&v, oscuro, agua::del_escenario().map(|n| n * -10.0), [
                aire::Buzo { nodo: &nodo, pos: j.0, dir: j.1, altura: j.2, hundido: j.3 },
                aire::Buzo { nodo: &nada, pos: r.0, dir: r.1, altura: r.2, hundido: r.3 }]);
        }
        if ver {
            aire_ge::dibujar(a, t, st);
        }
    }
}

/// EftWater_Init: las texturas del escenario `esc`. None sin agua o sin el archivo.
#[inline(never)]
unsafe fn cargar_agua(esc: Option<usize>) -> Option<texpack::Paquete> {
    unsafe {
        cargar_aire(esc);
        (*(&raw mut AGUA_FX)).vaciar();
        let esc = esc.filter(|&e| agua::nivel_juego(e as u32).is_some())?;
        let mut r = *b"assets/e00_agua.bin\0";
        (r[8], r[9]) = (b'0' + (esc / 10 % 10) as u8, b'0' + (esc % 10) as u8);
        texpack::cargar(&r, &mut (*(&raw mut AGUA_BUF)).0)
    }
}

/// EftBoundMgr_Init: lee la pared del escenario `esc` (parámetros, color y textura). None sin archivo.
#[inline(never)]
unsafe fn cargar_pared(esc: Option<usize>) -> Option<(pared::Prm, texpack::Paquete)> {
    unsafe { *(&raw mut PAREDES) = [pared::Malla::nueva(), pared::Malla::nueva()] };
    let esc = esc?;
    let mut r = *b"assets/e00_pared.bin\0";
    r[8] = b'0' + (esc / 10 % 10) as u8;
    r[9] = b'0' + (esc % 10) as u8;
    let buf = unsafe { &mut (*(&raw mut PARED_BUF)).0 };
    let fd = unsafe { crate::lector::abrir(r.as_ptr(), sys::IoOpenFlags::RD_ONLY, 0) };
    if fd.0 < 0 {
        return None;
    }
    let n = unsafe { crate::lector::leer(fd, buf.as_mut_ptr() as *mut c_void, buf.len() as u32) }.max(0) as usize;
    unsafe { crate::lector::cerrar(fd) };
    let p = pared::Prm::leer(&buf[..n])?;
    let t = texpack::desde_memoria(&buf[pared::TEX..n])?;
    Some((p, t))
}

/// BtlSuper_MeasureRushStep: los eventos de golpe de todos los pasos de la secuencia de la ranura (abre las
/// animaciones en el búfer 2: quien llama olvida la del rival).
#[inline(never)]
fn golpes_secuencia(a: Option<&anim::Animaciones>, ranura: usize, pasos: i32) -> (i32, (f32, f32)) {
    let base = 0x105 + (ranura - 2) * 0x22 + 0x17;
    let mut golpes = 0;
    // rushFrameA / rushFrameB: el primer evento 0x20000 y el último 0x40000 del primer paso que los tiene, contando los
    // fotogramas de los pasos de antes; y no más allá de 30 fotogramas del final (BtlSuper_SetupRushDamage)
    let (mut total, mut ventana) = (0.0f32, [0.0f32; 2]);
    let mut visto = [false; 2];
    let largos = unsafe { &mut *(&raw mut LARGOS_SECUENCIA) };
    *largos = [0.0; 5];
    for k in 0..pasos.clamp(1, 5) as usize {
        if let Some(m) = a.and_then(|a| unsafe { a.abrir_capa(base + k, 2) }) {
            golpes += anim::contar_eventos_alto(&m, 2) as i32;
            largos[k] = m.longitud;
            for (i, bit) in [0x2_0000u32, 0x4_0000].into_iter().enumerate() {
                if !visto[i] {
                    let e = anim::fotogramas_evento(&m, bit);
                    ventana[i] += e.map_or(m.longitud + 1.0, |e| if i == 0 { e.0 } else { e.1 });
                    visto[i] = e.is_some();
                }
            }
            total += m.longitud + 1.0;
        }
    }
    let [x, y] = ventana.map(|v| v.min(total - 31.0));
    (golpes, (x.min(y), x.max(y)))
}

/// Los fotogramas de cada paso de la secuencia en curso (chr + 0xEFC: BtlCharApi_GetChargedUnkC78).
static mut LARGOS_SECUENCIA: [f32; 5] = [0.0; 5];

/// Una actualización de un lanzamiento o un rush que drena (cinco lanzamientos y cinco técnicas: Dr. Gero, el Androide
/// 19, Cell...): lo que pierde la víctima se lo queda el que lo hace (BtlMembers_UpdateQueuedDamage), y los sonidos 0x51
/// mientras dura y 0x52 al acabar (BtlAct_Throw).
#[inline(never)]
fn drenar(l: usize, b: &mut batalla::Batalla, p: &batalla::Params, salud: &mut i32, max: i32, victima: &mut rival::Rival) {
    let Some((desde, hasta)) = victima.drenando() else { return };
    let lanza = b.lanzando().is_some();
    if !lanza && !b.en_secuencia() {
        return;
    }
    let mut f = b.f;
    if lanza {
        // BtlAnim_InFrameRange y BtlAnim_PassedFrame
        let antes = b.f - 2.0;
        if antes <= hasta && desde <= b.f {
            b.efe.chupa = true; // petición 0x38
            son().de(sonidos::Fase::Accion, l, sonidos::COMUN, 0x51);
        }
        if antes <= hasta && hasta < b.f {
            son().de(sonidos::Fase::Accion, l, sonidos::COMUN, 0x52);
        }
    } else {
        let k = b.anim.saturating_sub(0x105 + (b.ranura_tec() - 2) * 0x22 + 0x17).min(5);
        let largos = unsafe { *(&raw const LARGOS_SECUENCIA) };
        f += largos[..k].iter().map(|x| x + 1.0).sum::<f32>();
    }
    let (vida, ki) = victima.paso_drenaje(f);
    // flag 0x13C (ataque 0x20000000): no se lo queda
    if !(lanza && p.registro(b.id_ataque()).is_some_and(|r| r.flags & 0x2000_0000 != 0)) {
        *salud = (*salud + vida).min(max);
        b.ki = (b.ki + ki).min(batalla::KI_MAX);
    }
}

/// BtlActThrow_SetupDamage, la parte que drena: la víctima, si no es un androide (BtlParam_GetUnk0 & 0x80).
#[inline(never)]
fn drenaje_del_lanzamiento(m: &anim::Movimiento, r: Option<batalla::AtkRec>, inmune: bool, victima: &mut rival::Rival) {
    let [vida, ki] = r.map_or([0; 2], |r| r.drena.map(|x| x as i32));
    if (vida > 0 || ki > 0) && !inmune {
        let desde = anim::fotogramas_evento(m, 0x2_0000).map_or(-1.0, |e| e.0);
        let hasta = anim::fotogramas_evento(m, 0x4_0000).map_or(-1.0, |e| e.1);
        victima.preparar_drenaje(vida, ki, desde, hasta);
    }
}

/// Los eventos 0x200000000 de una animación (BtlSuper_SetupRushDamage con fromAnim; abre el búfer 2, como la anterior).
#[inline(never)]
fn golpes_de(a: Option<&anim::Animaciones>, id: usize) -> i32 {
    a.and_then(|a| unsafe { a.abrir_capa(id, 2) }).map(|m| anim::contar_eventos_alto(&m, 2) as i32).unwrap_or(0)
}

/// BtlScene_CheckStageChange no mira nada en los modos 4 a 7: ahí ninguna Ultimate manda a la 0x104.
static mut REMATE: bool = true;

/// Los sucesos de un golpe de técnica: 0x29 y 0x2A, una habilidad que hace daño; 0x2E a 0x30, del que para una técnica.
fn sucesos_tecnica(atacante: usize, r: u8, parada: bool, dano: i32) {
    if dano > 0 && !parada {
        testigo::tecnica(atacante, r);
    }
    match r {
        0 | 1 if dano > 0 => testigo::suceso(atacante, 0x29 + r as u32),
        2..=4 if parada => testigo::suceso(1 - atacante, 0x2C + r as u32),
        _ => {}
    }
}

/// Un golpe de una técnica del jugador al rival (BtlColl_ProcessFighter): devuelve el daño aplicado.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn impacto_tec_a_rival((r, d, dg, yaw, veces, fuerte): (u8, i32, i32, f32, u8, bool), bat: &mut batalla::Batalla,
                       cpu: &mut cpu::Cpu, riv: &mut rival::Rival, params: &batalla::Params, agresivo: bool,
                       anims: Option<&anim::Animaciones>, rmov: &mut Option<anim::Movimiento>) -> (i32, i32) {
    let t = params.tec[(r as usize).clamp(2, 4) - 2];
    // un golpe del rayo, o los de la técnica a la vez (BtlSuper_GetHitCount), cada uno con su daño (ya escalado)
    let seguidos = veces;
    let veces = if veces == 0 { t.golpes } else { veces as i32 };
    let aplicado = if r < 2 {
        riv.impacto_habilidad(&params.hab[r as usize], yaw)
    } else if agresivo && cpu.absorbe_tecnica_oponente(&t, yaw, veces) {
        son().de(sonidos::Fase::Efectos, 1, sonidos::COMUN, 0x37); // BtlColl_TryAbsorb
        bat.tecnica_absorbida();
        return (0, veces);
    } else {
        riv.impacto_tecnica(&t, d, dg, yaw, veces, fuerte)
    };
    // cada disparo de una ráfaga que toca en la misma actualización pide el suyo (t41/03)
    for _ in 0..seguidos.max(1) {
        suena_tecnica(params, r, fuerte, 1, riv.pos, riv.bloqueado || riv.captura.is_some());
    }
    sucesos_tecnica(0, r, riv.bloqueado, aplicado);
    // la técnica lo atrapó: 0x12A y 0x133 en la actualización siguiente
    if let Some(bucle) = riv.captura.take() {
        let ranura = (r as usize).clamp(2, 4);
        let total = bat.empezar_cierre(&t);
        riv.empezar_captura(&t, total, ranura, bucle);
        *rmov = None; // golpes_de usa su búfer
        let cierre = 0x105 + (ranura - 2) * 0x22 + 0x15;
        riv.preparar_cola_rush(golpes_de(anims, cierre));
    }
    if !riv.bloqueado && aplicado > 0 {
        unsafe { (*(&raw mut COMBATE)).destello(1) };
        if agresivo && r >= 2 && unsafe { REMATE } && t.remata() && !riv.ko() && !(bat.ropa_rota[0] || cpu.b.ropa_rota[1]) {
            cpu.rematar_oponente(riv);
        }
    }
    (aplicado, veces)
}

/// Lo mismo con una técnica del oponente y el jugador de víctima.
#[inline(never)]
fn impacto_tec_a_jugador((r, d, dg, yaw, veces, fuerte): (u8, i32, i32, f32, u8, bool), bat: &mut batalla::Batalla,
                         cpu: &mut cpu::Cpu, anims_riv: Option<&anim::Animaciones>,
                         rmov: &mut Option<anim::Movimiento>) -> i32 {
    let p = params_riv();
    let aplicado = cpu.impacto_tecnica_jugador(r, d, dg, yaw, veces, fuerte, bat, p);
    if core::mem::take(&mut cpu.absorbido) {
        son().de(sonidos::Fase::Efectos, 0, sonidos::COMUN, 0x37); // BtlColl_TryAbsorb
        cpu.b.tecnica_absorbida();
        return 0;
    }
    for _ in 0..veces.max(1) {
        suena_tecnica(p, r, fuerte, 0, bat.pos, cpu.jug.bloqueado || cpu.jug.captura.is_some());
    }
    sucesos_tecnica(1, r, cpu.jug.bloqueado, aplicado);
    if let Some(bucle) = cpu.jug.captura.take() {
        let ranura = (r as usize).clamp(2, 4);
        let n = golpes_de(anims_riv, 0x105 + (ranura - 2) * 0x22 + 0x15);
        *rmov = None; // golpes_de usa su búfer
        cpu.atrapar_jugador(bat, &p.tec[ranura - 2], ranura, bucle, n);
    }
    if aplicado > 0 && r >= 2 && !cpu.jug.bloqueado && p.tec[(r as usize).clamp(2, 4) - 2].remata() && unsafe { REMATE } && !cpu.jug.ko()
        && !(bat.ropa_rota[1] || cpu.b.ropa_rota[0])
    {
        cpu.rematar_jugador(bat);
    }
    aplicado
}

/// Un luchador (`l`) se libra de una técnica del otro, la de la ranura `r`: de un golpe (None) o de su carrera.
#[inline(never)]
fn tecnica_esquivada(l: usize, r: u8, carrera: Option<batalla::Fallo>, bat: &mut batalla::Batalla, cpu: &mut cpu::Cpu,
                     riv: &mut rival::Rival) {
    let (a_tiempo, es) = match carrera {
        None => (None, false),
        Some(batalla::Fallo::ATiempo) => (Some(true), true),
        Some(batalla::Fallo::Sola) => (Some(false), true),
        Some(batalla::Fallo::Suelto) => {
            if l == 0 { cpu.suelta_jugador(bat) } else { cpu.esquivar(batalla::Esquiva::AgarreRoto, riv) }
            suena_esquiva(batalla::Esquiva::AgarreRoto, 1 - l);
            return;
        }
    };
    let r = r as usize;
    if l == 0 { cpu.librar_jugador(a_tiempo, es, r, bat) } else { cpu.librar_oponente(a_tiempo, es, r, riv) }
}

/// Los objetos Z del que pelea en cada lado.
fn objetos_de(app: &menu::App, equipos: &[equipo::Equipo; 2]) -> [objetos::Objetos; 2] {
    [0, 1].map(|l| {
        let i = equipos[l].activo.min(4);
        equipos[l].m[i].fusion.unwrap_or(app.combate.objetos[l][i])
    })
}

/// Un aviso con un número (fuera del bucle principal, que está en el límite de las ramas del MIPS).
#[inline(never)]
fn aviso_de(a: &str, nombre: &str, b: &str, n: i32, c: &str) -> menu::Texto {
    let mut t = texto(a);
    anadir(&mut t, nombre);
    anadir(&mut t, b);
    anadir_num(&mut t, n as i64);
    anadir(&mut t, c);
    t
}

/// Un golpe cuerpo a cuerpo del jugador al rival (BtlHit_TestHit). Devuelve el aviso de depuración. Fuera del bucle
/// principal, que está en el límite de las ramas del MIPS.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn golpe_del_jugador(g: &batalla::Golpe, bat: &mut batalla::Batalla, cpu: &mut cpu::Cpu, riv: &mut rival::Rival,
                     params: &batalla::Params, agresivo: bool, parada: &mut parada::Parada,
                     mov: Option<&anim::Movimiento>) -> menu::Texto {
    let aviso;
    // BtlHit_TestHit: antes de la guardia, la esquiva (BtlHit_CheckDodge) con la IA de
    // defensor (su batalla lleva las ventanas y su mando) y la armadura
    // (BtlHit_CheckArmor); las dos levantan el held flag 0x5C del atacante y el golpe no
    // hace nada más
    let esquiva = if agresivo {
        let d = if red::activa() { cpu.b.defensor(bat.cuadro()) } else { cpu.defensor_cpu(g, params, bat.cuadro()) };
        riv.esquiva(g, params, params_riv(), &d)
    } else if riv.inmune_al_agarre(g, params, params_riv()) {
        Some(batalla::Esquiva::AgarreFallido)
    } else {
        None
    };
    if let Some(r) = esquiva {
        if r == batalla::Esquiva::ZCounter {
            parada.golpe(0, parada::GUARDIA_A_TIEMPO); // resultado 8 de la guardia
            cpu::sacudida_del_z_counter(g, params, &mut cpu.b.cam, &mut bat.cam);
        }
        cpu.esquivar(r, riv);
        riv.anotar_esquiva(r);
        if let (Some(r), Some(res)) = (params.registro(g.id), riv.efecto_golpe) {
            let col = contacto::Colocacion { pos: bat.pos, yaw: bat.yaw, inclinacion: 0.0 };
            pedir_chispa(&r, res, mov, bat.f, bat.pos, &col, false, bat.altura, riv.pos);
            suena_golpe(0, &r, riv);
        }
        suena_esquiva(r, 0);
        bat.golpe_esquivado(r, g.n_golpe);
        aviso = texto(match r {
            batalla::Esquiva::Paso { .. } | batalla::Esquiva::Sola { .. } => "Rival: esquiva (desvanecimiento)",
            batalla::Esquiva::Pagada => "Rival: esquiva con contraataque",
            batalla::Esquiva::Vaiven => "Rival: Sonic Sway",
            batalla::Esquiva::ZCounter => "Rival: Z Counter",
            batalla::Esquiva::AgarreRoto => "Rival: rompe el agarre",
            batalla::Esquiva::AgarreFallido => "Rival: agarre sin efecto",
        });
    } else if riv.armadura(g, params) {
        bat.golpe_sin_efecto();
        aviso = texto("Golpe sin efecto (armadura)");
    } else {
        let d = riv.recibir(g, params);
        if riv.efecto_golpe.is_none() {
            bat.golpe_sin_efecto(); // BtlHit_IsVoid o reacción 1: held flag 0x5C
        }
        if let Some(q) = riv.pide_parada.take() {
            parada.golpe(0, q);
        }
        // chispa del golpe (bits de efecto 0x1B..0x27 del atacante, BtlChar_SpawnHitFx)
        if let (Some(r), Some(res)) = (params.registro(g.id), riv.efecto_golpe) {
            if res == chispa::Resultado::Golpe {
                testigo::golpe(0, g.id);
            }
            let col = contacto::Colocacion { pos: bat.pos, yaw: bat.yaw, inclinacion: 0.0 };
            pedir_chispa(&r, res, mov, bat.f, bat.pos, &col, false, bat.altura, riv.pos);
            suena_golpe(0, &r, riv);
            if res == chispa::Resultado::Guardia(5) {
                pedir_guardia_rota(&contacto::Colocacion { pos: riv.pos_dibujo(), yaw: riv.yaw,
                    inclinacion: riv.inclinacion }, true, riv_altura(bat));
            }
            // BtlHit_ApplyHit: registro +0x23 distinto de 0 -> bit 0x1D del defensor (amarillo)
            if res == chispa::Resultado::Golpe && r.chispa != 0 {
                unsafe { (*(&raw mut COMBATE)).destello(1) };
            }
        }
        // golpe que conecta (BtlHit_ApplyHit, no la guardia): ki del registro y medidor +0xD80
        if !riv.bloqueado && riv.efecto_golpe.is_some() {
            if let Some(r) = params.registro(g.id) {
                bat.ganar_por_golpe(&r);
            }
        } else if riv.resultado_guardia == 5 {
            // BtlHit_ApplyGuard, resultado 5: el atacante suma 50000 al medidor +0xD80
            bat.medidor = (bat.medidor + 50000).min(100000);
        }
        // flag de ataque 0x800: ChrCam_AddShake(atk, fuerza, tiempo) también en la cámara del
        // atacante, que es la que se ve (BtlHit_ApplyHit)
        if let Some((f, t)) = riv.temblor.take() {
            if riv.temblor_dos {
                bat.cam.temblor(f, t);
            }
            cpu.b.cam.temblor(f, t);
        }
        // resultados 6 / 7 de la guardia: el atacante queda repelido (flag 0x6F -> 0xCA)
        if riv.repele {
            bat.repelido();
        }
        if riv.bloqueado {
            bat.golpe_parado(); // flag 0x5C del atacante
        }
        aviso = aviso_de(if riv.bloqueado { "Guardia: " } else { "Golpe: " },
            g.nombre, " -", d, "");
        // unkFB0 != 1: la reacción cierra la ventana de esquiva de la IA en su siguiente
        // actualización
        if !riv.bloqueado && agresivo {
            cpu.b.golpeado = true;
        }
    }
    aviso
}

/// La habilidad de id 1, la Llamarada Solar, asusta a `l` y lo ciega lo que dura (BtlHit_CheckGrab, con su voz 0). Al que ya está ciego no le hace
/// nada (flag 0x137).
#[inline(never)]
fn susto(bat: &mut batalla::Batalla, cpu: &mut cpu::Cpu, riv: &mut rival::Rival, l: usize, yaw: f32) {
    if if l == 0 { bat.cegado } else { cpu.b.cegado } {
        return;
    }
    if if l == 0 { cpu.asustar_jugador(yaw, bat) } else { riv.asustar(yaw) } {
        son().voz(sonidos::Fase::Golpe, l, 0);
        if l == 0 {
            bat.cegar(cpu.b.dura_habilidad());
        } else {
            cpu.b.cegar(bat.dura_habilidad());
        }
    }
}

/// La cuenta de la ceguera de los dos, una vez por actualización; la de un luchador quieto espera.
#[inline(never)]
fn pasar_ceguera(a: &mut batalla::Batalla, b: &mut batalla::Batalla) {
    for l in [a, b] {
        if !l.congelado {
            l.paso_ceguera();
        }
    }
}

/// Un ki blast del jugador da al rival. BtlColl_TryAbsorb antes que el golpe: el oponente con IA en su 0x3D se lo come.
#[inline(never)]
fn impacto_kb_a_rival((d, yaw, k): (i32, f32, u8), cpu: &mut cpu::Cpu, riv: &mut rival::Rival,
                      params: &batalla::Params, agresivo: bool) {
    if agresivo && cpu.absorbe_oponente(k, yaw, riv, params) {
        son().de(sonidos::Fase::Efectos, 1, sonidos::COMUN, 0x37); // BtlColl_TryAbsorb
        return;
    }
    riv.impacto_ki(&params.kb_golpe_de(k), d, yaw);
    suena_ki_blast(kb_tipo(params, k), 1, riv.pos, riv.bloqueado, riv.ni_se_inmuta);
    if !riv.bloqueado && !riv.inmune_ki() {
        unsafe { (*(&raw mut COMBATE)).destello(1) };
    }
}

/// EftDet_FighterPass de los ki blasts, los de los dos, con los cuerpos ya puestos por `golpes_de_efectos`.
#[inline(never)]
fn golpes_de_kiblasts(bat: &mut batalla::Batalla, cpu: &mut cpu::Cpu, riv: &mut rival::Rival, params: &batalla::Params,
                      agresivo: bool) {
    let destello = |l: usize| unsafe { (*(&raw mut COMBATE)).destello(l) };
    for _ in 0..4 {
        let ev = bat.golpe_de_kiblast();
        let vuelta = bat.devuelto.take();
        if let Some(batalla::Evento::Impacto(d, yaw, k)) = ev {
            let antes = core::mem::take(&mut cpu.b.efe.come);
            impacto_kb_a_rival((d, yaw, k), cpu, riv, params, agresivo);
            bat.kb_absorbido(cpu.b.efe.come);
            cpu.b.efe.come |= antes;
            if agresivo {
                cpu.vigilar(riv);
            }
        } else if let Some(d) = vuelta {
            let antes = core::mem::take(&mut bat.efe.come);
            cpu.devuelto_al_jugador(d, bat, params_riv());
            let comio = bat.efe.come;
            bat.kb_absorbido(comio);
            bat.efe.come |= antes;
            suena_ki_blast_jugador(cpu, d.0, bat.pos);
            if !cpu.jug.bloqueado && !cpu.jug.inmune_ki() {
                destello(0);
            }
        } else {
            break;
        }
    }
    for _ in 0..if agresivo { 4 } else { 0 } {
        let ev = cpu.b.golpe_de_kiblast();
        let vuelta = cpu.b.devuelto.take();
        if let Some(batalla::Evento::Impacto(d, yaw, k)) = ev {
            let antes = core::mem::take(&mut bat.efe.come);
            cpu.impacto_jugador(d, yaw, k, bat, params_riv());
            cpu.b.kb_absorbido(bat.efe.come);
            bat.efe.come |= antes;
            suena_ki_blast_jugador(cpu, k, bat.pos);
            if !cpu.jug.bloqueado && !cpu.jug.inmune_ki() {
                destello(0);
            }
        } else if let Some(d) = vuelta {
            let antes = core::mem::take(&mut cpu.b.efe.come);
            let da = cpu.devuelto_al_oponente(d, riv, params);
            let comio = cpu.b.efe.come;
            cpu.b.kb_absorbido(comio);
            cpu.b.efe.come |= antes;
            suena_ki_blast(kb_tipo(params, d.0), 1, riv.pos, !da, riv.ni_se_inmuta);
            if da && !riv.inmune_ki() {
                destello(1);
            }
            cpu.vigilar(riv);
        } else {
            break;
        }
    }
}

/// Los registros de golpe de las técnicas que cruzan el agua o van a ras de ella (EftWater_UpdateBlast), antes de que la pasada de golpes
/// los consuma, con el número de serie de los de las ráfagas.
type RegsAgua = [Option<(agua_fx::RegTec, Option<u16>)>; 12];

#[inline(never)]
unsafe fn registros_en_el_agua(sal: &[Option<batalla::EfeTec>; 2], bat: &batalla::Batalla, cpu: &cpu::Cpu) -> RegsAgua {
    let mut regs: RegsAgua = [None; 12];
    let Some(n) = agua::del_escenario() else { return regs };
    let g = |w: [f32; 3]| [w[0] * 10.0, -w[1] * 10.0, -w[2] * 10.0];
    let mut i = 0;
    for (l, (e, b)) in sal.iter().zip([bat, &cpu.b]).enumerate() {
        let Some(e) = e else { continue };
        let calla = e.calla.get(b.ranura_fx()).copied().unwrap_or(0);
        let rayo = e.rayo.map(|(a, b, r)| (a, b, r, None));
        for (p, a, r, serie) in rayo.into_iter().chain(e.vol_reg.iter().flatten().map(|v| (v.pos, v.prev, v.radio, Some(v.serie)))) {
            let (bajo, alto) = (p[1].min(a[1]), p[1].max(a[1]));
            if bajo - 1.0 < n && n < alto + 1.5 && i < regs.len() {
                regs[i] = Some((agua_fx::RegTec { lado: l as u8, pos: g(p), prev: g(a), radio: r * 10.0, golpe: None, calla }, serie));
                i += 1;
            }
        }
    }
    regs
}

/// Con el resultado de la pasada de golpes: los que tocaron el escenario no mojan, y los que acabaron en un luchador, donde le dieron.
#[inline(never)]
unsafe fn mojar_tecnicas(regs: RegsAgua, bat: &batalla::Batalla, cpu: &cpu::Cpu) {
    let Some(n) = agua::del_escenario() else { return };
    let fx = unsafe { &mut *(&raw mut AGUA_FX) };
    let esc = agua::escenario();
    let g = |w: [f32; 3]| [w[0] * 10.0, -w[1] * 10.0, -w[2] * 10.0];
    for (mut r, serie) in regs.into_iter().flatten() {
        let b = if r.lado == 0 { bat } else { &cpu.b };
        match serie {
            None => match b.efe.resultado {
                Some((false, _)) => continue,
                Some((true, q)) if b.efe.fin => r.golpe = Some(g(q)),
                _ => {}
            },
            Some(s) => match b.efe.vol_res.iter().flatten().find(|x| x.0 == s) {
                Some((_, _, 0)) => continue,
                Some((_, q, 1)) if !b.efe.varios => r.golpe = Some(g(*q)),
                _ => {}
            },
        }
        fx.tecnica(n * -10.0, esc, b.altura * 0.5, &r);
    }
}

/// EftDet_FighterPass de los disparos de las técnicas: en el juego corre al final de la actualización, con los efectos
/// ya movidos, y la reacción empieza en la siguiente. Aquí, al empezar la siguiente y antes de que nadie se mueva: los
/// registros de golpe que dejó el paso de los efectos contra los dos cuerpos tal como quedaron.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn golpes_de_efectos(sal: [Option<batalla::EfeTec>; 2], bat: &mut batalla::Batalla, cpu: &mut cpu::Cpu,
                     riv: &mut rival::Rival, params: &batalla::Params, agresivo: bool,
                     modelos: [Option<&modelo::Cargado>; 2], anims: [Option<&anim::Animaciones>; 2],
                     mov: Option<&anim::Movimiento>, rmov: &mut Option<anim::Movimiento>) {
    let agua = unsafe { registros_en_el_agua(&sal, bat, cpu) };
    let [j, r] = sal;
    let mut golpes = [None, None];
    cpu.refrescar_blancos(bat, riv, agresivo);
    if let Some(e) = j {
        bat.efe = e;
        bat.rival_esferas.1 = 0;
        if let (true, Some(c), Some(m)) = (bat.quiere_cuerpo(), modelos[1], rmov.as_ref()) {
            unsafe { c.posar(Some(m), riv.f.min(riv.largo), None, true) };
            let col = contacto::Colocacion { pos: riv.pos_dibujo(), yaw: riv.yaw, inclinacion: riv.inclinacion };
            bat.rival_esferas.1 = contacto::esferas_cuerpo(true, &col, &mut bat.rival_esferas.0);
        }
        golpes[0] = bat.golpes_de_efectos();
    }
    if let (true, Some(e)) = (agresivo, r) {
        cpu.b.efe = e;
        cpu.b.rival_esferas.1 = 0;
        if let (true, Some(c), Some(m)) = (cpu.b.quiere_cuerpo(), modelos[0], mov.filter(|m| m.id == bat.anim)) {
            unsafe { c.posar(Some(m), bat.f.min(bat.largo), None, false) };
            let col = contacto::Colocacion { pos: bat.pos, yaw: bat.yaw, inclinacion: 0.0 };
            cpu.b.rival_esferas.1 = contacto::esferas_cuerpo(false, &col, &mut cpu.b.rival_esferas.0);
        }
        golpes[1] = cpu.b.golpes_de_efectos();
    }
    unsafe { mojar_tecnicas(agua, bat, cpu) };
    if let Some(batalla::Evento::ImpactoTec(r, d, dg, yaw, n, f)) = golpes[0] {
        impacto_tec_a_rival((r, d, dg, yaw, n, f), bat, cpu, riv, params, agresivo, anims[0], rmov);
        if agresivo {
            cpu.vigilar(riv);
        }
    }
    if let Some(batalla::Evento::ImpactoTec(r, d, dg, yaw, n, f)) = golpes[1] {
        impacto_tec_a_jugador((r, d, dg, yaw, n, f), bat, cpu, anims[1], rmov);
    }
    for l in 0..2 {
        if let (true, Some(batalla::Evento::TecEsquivada(r))) = (agresivo, golpes[1 - l]) {
            tecnica_esquivada(l, r, None, bat, cpu, riv);
        }
    }
    if agresivo {
        unsafe { esferas_propias(bat, cpu, riv, modelos, [mov, rmov.as_ref()]) };
    }
    golpes_de_kiblasts(bat, cpu, riv, params, agresivo);
}

/// pose->rootRot.y de la última actualización, para la búsqueda 0x36 (BtlOpp_GetYawFromFacing): sin objetivo fijado.
#[inline(never)]
fn girar_mirada(bat: &mut batalla::Batalla, m: Option<&anim::Movimiento>, b: &mut batalla::Batalla,
                r: Option<&anim::Movimiento>) {
    if bat.en_tick() {
        return;
    }
    for (b, m) in [(bat, m), (b, r)] {
        if let Some(m) = m.filter(|m| (!b.fijado || b.en_relevo()) && m.id == b.anim) {
            b.giro_raiz = anim::yaw_raiz(m, b.f);
        }
    }
}

/// The turn of the body in a reaction that ends facing the other way (`Rival::rumbo_al_salir`).
#[inline(never)]
fn giro_de_la_reaccion(r: &mut rival::Rival, m: Option<&anim::Movimiento>) {
    if let Some(m) = m.filter(|m| r.gira() && m.id == r.anim) {
        r.giro_raiz = anim::yaw_raiz(m, r.f);
    }
}

/// BtlChars_UpdateHold con el jugador de víctima (`Rival::sujetar` sobre su copia): su nodo de sujeción va al nodo 0x34
/// del oponente. `at` / `vi`: animación abierta y modelo del atacante y de la víctima.
#[inline(never)]
fn sujetar_jugador(cpu: &mut cpu::Cpu, bat: &mut batalla::Batalla, at: (&anim::Movimiento, &modelo::Cargado),
                   vi: (&anim::Movimiento, &modelo::Cargado)) {
    let m_l = |p: [f32; 3]| [p[0] * 0.1, -p[1] * 0.1, -p[2] * 0.1];
    let b = &cpu.b;
    let mz = cpu.jug.mezcla_sujecion();
    let l34 = anim::nodo_mezclado(&at.1.nodos[..at.1.nnodos], at.0, b.f, 0x34, mz.map(|x| (1, x))).map(m_l);
    let lv = anim::nodo_mezclado(&vi.1.nodos[..vi.1.nnodos], vi.0, bat.f, anim::nodo_sujecion(vi.0, bat.f), mz.map(|x| (0, x))).map(m_l);
    if let (Some(l), Some(lv)) = (l34, lv) {
        let raiz_y = if b.en_secuencia() { anim::raiz(at.0, b.f).map(|r| -r[1] * 0.1).unwrap_or(0.0) } else { 0.0 };
        let (s, co) = unsafe { (psp::math::sinf(b.yaw), psp::math::cosf(b.yaw)) };
        let p = [b.pos[0] + l[0] * co + l[2] * s, b.pos[1] - raiz_y + l[1], b.pos[2] - l[0] * s + l[2] * co];
        let ya = b.en_secuencia() || b.sujeta_ya();
        cpu.jug.sujetar(p, lv, ya);
        bat.pos = cpu.jug.pos;
    }
}

/// Llena `bat.lugar_paso` con la colocación de cada paso de las tres ranuras del atacante `chara` en el escenario
/// `esc` (BtlChar_PlaceRelative: punto del escenario caído al suelo + place[]; `combate/lugar.rs`). Sin escenario o sin
/// los archivos queda vacío y la secuencia se coloca donde conecta (etapa 1). Se llama al cargar el escenario o al
/// cambiar la forma del jugador, nunca durante una secuencia del bucle de 60 Hz.
#[inline(never)]
unsafe fn llenar_lugar(bat: &mut batalla::Batalla, chara: u32, esc: Option<usize>) {
    bat.lugar_paso = [[None; 5]; 3];
    let Some(esc) = esc else { return };
    let leer = |ruta: *const u8, buf: *mut u8, cap: usize| -> usize {
        let fd = unsafe { crate::lector::abrir(ruta, sys::IoOpenFlags::RD_ONLY, 0) };
        if fd.0 < 0 {
            return 0;
        }
        let n = unsafe { crate::lector::leer(fd, buf as *mut c_void, cap as u32) };
        unsafe { crate::lector::cerrar(fd) };
        n.max(0) as usize
    };
    let mut r = [0u8; 32];
    modelo::ruta_txt(&mut r, chara, b"_lugar.bin");
    let pers = unsafe { &mut *(&raw mut LUGAR_PERS) };
    let escs = unsafe { &mut *(&raw mut LUGAR_ESC) };
    let np = leer(r.as_ptr(), pers.as_mut_ptr(), pers.len());
    let ne = leer(b"assets/escenarios_lugar.bin\0".as_ptr(), escs.as_mut_ptr(), escs.len());
    let (Some(tabla), Some((punto, target))) = (lugar::Tabla::leer(&pers[..np]), lugar::punto_escenario(&escs[..ne], esc))
    else {
        registro::linea(&[b"  lugar de secuencias: no"]);
        return;
    };
    // BtlStage_GetPlace: el punto se deja caer al suelo desde y = -700 del juego (70 m del port)
    let suelo = colision::suelo(punto[0] * 0.1, punto[2] * 0.1, 70.0).map(|s| s.0).unwrap_or(0.0);
    for ranura in 2..=4 {
        for paso in 0..5 {
            bat.lugar_paso[ranura - 2][paso] =
                tabla.registro(ranura, esc, paso).map(|rec| lugar::colocacion(punto, target, suelo, rec));
        }
    }
    registro::linea(&[b"  lugar de secuencias: ok"]);
}

/// Posiciones iniciales del combate de cada escenario (assets/escenarios_inicio.bin, 1748 bytes).
static mut INICIO_BUF: [u8; 1792] = [0; 1792];

/// Lee `n` bytes de `ruta` desde `despl`. Falso si no están todos.
#[inline(never)]
unsafe fn leer_trozo(ruta: &[u8], despl: usize, buf: &mut [u8]) -> bool {
    unsafe {
        let fd = crate::lector::abrir(ruta.as_ptr(), sys::IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return false;
        }
        crate::lector::mover(fd, despl as i32, sys::IoWhence::Set);
        let n = crate::lector::leer(fd, buf.as_mut_ptr() as *mut c_void, buf.len() as u32);
        crate::lector::cerrar(fd);
        n == buf.len() as i32
    }
}

/// Monta el pelo y la cabeza (animacion/vivo.rs) del modelo recién cargado en el lado `lado`: la ficha de `chara` de
/// assets/cadenas.bin. Sin el archivo, la pose queda como la da la animación.
#[inline(never)]
unsafe fn montar_vivo(lado: usize, chara: u32, c: Option<&modelo::Cargado>) {
    let mut prm = [0u8; vivo::TAM];
    let ok = unsafe { leer_trozo(b"assets/cadenas.bin\0", vivo::despl(chara), &mut prm) };
    let Some(c) = c else { return vivo::vivo(lado).montar(None, core::iter::empty()) };
    c.poner_cara(lado);
    vivo::vivo(lado).montar(ok.then_some(&prm[..]), c.nodos[..c.nnodos].iter().map(|n| (n.id, n.padre)));
}

/// Flag 0x30 (oculto) tras los atributos `a` de un paso de la animación: el evento 0x2000000 lo pone y el 0x4000000 lo
/// quita, en ese orden (BtlFx_HandleFlag30Events, src/battle/btl_char_fx_c.c:186). `antes` ya es false si la animación
/// empieza en este paso: BtlAnim_Play limpia el flag (btl_char_status_anim.c:123) antes de leer sus eventos.
fn flag_oculto(antes: bool, a: u32) -> bool {
    (antes || a & 0x2000000 != 0) && a & 0x4000000 == 0
}

/// El jugador tiene vida: en el modo pasivo no recibe daño.
fn agresivo_vivo(agresivo: bool, cpu: &cpu::Cpu) -> bool {
    !agresivo || !cpu.jug.ko()
}

/// Flag 0x13B de los dos luchadores (`Batalla::flag_13b`; el del que lanza, con la víctima en `Agarrado`).
fn f13b(bat: &batalla::Batalla, p: &batalla::Params, cpu: &cpu::Cpu, pr: &batalla::Params, riv: &rival::Rival) -> [bool; 2] {
    let lanza = |v: &rival::Rival| v.accion == rival::RAccion::Agarrado && v.silencio;
    [bat.flag_13b(p) || lanza(riv), cpu.controla && cpu.b.flag_13b(pr) || lanza(&cpu.jug)]
}

/// Eventos de la cara (animacion/cara.rs) de la animación `m` de `lado` en (f0, f1]: animación nueva, bocas y ojos fijos, y
/// las dos frases de la técnica en uso (`tec` = su ranura; BtlCharSnd_PlayTechSounds: 0x8000 y 0x8000000000). Los eventos de
/// impacto 0x80 / 0x100 hacen quejarse al otro, o al propio con el flag 0x10 de la animación (BtlFx_HandleImpactEvents), y
/// el evento 0x200000000 (un golpe de la cola de daño, BtlMembers_UpdateQueuedDamage) le deja un segundo la boca de dolor.
/// `vivos`: tienen vida; `f13b`: su flag 0x13B (`Batalla::flag_13b`).
#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn eventos_cara(lado: usize, m: &anim::Movimiento, nueva: bool, f0: f32, f1: f32, tec: Option<usize>, vivos: [bool; 2],
                f13b: [bool; 2]) {
    let c = cara::cara(lado);
    if nueva {
        c.animacion();
    }
    let bajo = anim::atributos(m, f0, f1);
    if bajo & 0x180 != 0 {
        let quien = if anim::flags_anim(m.id) & 0x10 != 0 { lado } else { 1 - lado };
        if vivos[quien] && !f13b[1 - quien] {
            cara::cara(quien).queja(1);
        }
    }
    let alto = anim::atributos_alto(m, f0, f1);
    if alto & 2 != 0 && !f13b[lado] {
        cara::cara(1 - lado).golpe_cola();
    }
    c.eventos(alto);
    if let Some(r) = tec.filter(|&r| r < 5) {
        if bajo & 0x8000 != 0 {
            c.frase(r * 2);
        }
        if alto & 0x80 != 0 {
            c.frase(r * 2 + 1);
        }
    }
}

/// Coloca a los dos luchadores en las posiciones iniciales del escenario `esc` (StgPlace de cada lado, caídas al suelo
/// como BtlStage_GetPlace) mirando a su destino. Sin escenario o sin el archivo quedan donde estaban.
#[inline(never)]
unsafe fn colocar_inicio(bat: &mut batalla::Batalla, riv: &mut rival::Rival, esc: Option<usize>) {
    let Some(esc) = esc else { return };
    let buf = unsafe { &mut *(&raw mut INICIO_BUF) };
    if !unsafe { leer_trozo(b"assets/escenarios_inicio.bin\0", 0, &mut buf[..1748]) } {
        return;
    }
    let Some(lados) = lugar::inicio(buf, esc) else { return };
    let [j, r] = lados.map(|(p, t)| {
        let suelo = colision::suelo(p[0], p[2], 70.0).map(|s| s.0).unwrap_or(0.0);
        ([p[0], suelo, p[2]], lugar::rumbo_inicio(p, t))
    });
    destructibles::reiniciar();
    bat.cuerpo.reiniciar();
    riv.cuerpo.reiniciar();
    bat.opp = r.0;
    bat.retomar(j.0, j.1, false);
    (riv.pos, riv.yaw) = r;
    bat.cam.saltar();
}

/// BtlChar_PlaceRestart (flag 0xF3, al empezar la pose del final, BtlAct_Action02 / 03): el que posa va al segundo punto de salida
/// del escenario (BtlStage_GetStartPlace(…, 1)), caído al suelo y mirando a su destino, acabara donde acabara. El otro no se mueve.
#[inline(never)]
unsafe fn colocar_final(bat: &mut batalla::Batalla, esc: Option<usize>) {
    let Some(esc) = esc else { return };
    let buf = unsafe { &mut *(&raw mut LUGAR_ESC) };
    if !unsafe { leer_trozo(b"assets/escenarios_final.bin\0", 0, &mut buf[..20 + 36 * 24]) } {
        registro::linea(&[b"pose del final: sin assets/escenarios_final.bin, donde acabo"]);
        return;
    }
    let Some((p, t)) = lugar::punto_escenario(buf, esc) else { return };
    let (p, t) = (p.map(|v| v * 0.1), t.map(|v| v * 0.1));
    let suelo = colision::suelo(p[0], p[2], 70.0).map(|s| s.0).unwrap_or(0.0);
    bat.cuerpo.reiniciar();
    bat.cuerpo.suelo = suelo;
    bat.retomar([p[0], suelo, p[2]], lugar::rumbo_inicio(p, t), false);
}

/// El movimiento de la raíz del que posa al final (`Asalto::avance`), siguiendo el suelo.
#[inline(never)]
unsafe fn mover_final(asalto: &mut asalto::Asalto, bat: &mut batalla::Batalla, m: &anim::Movimiento, f: f32) {
    let Some(r) = anim::raiz_tabla(m, f) else { return };
    let d = asalto.avance(r, bat.yaw);
    if d != [0.0; 2] {
        bat.pos[0] += d[0];
        bat.pos[2] += d[1];
        if let Some((y, _)) = colision::suelo(bat.pos[0], bat.pos[2], bat.pos[1] + 1.0) {
            bat.pos[1] = y;
            bat.cuerpo.suelo = y;
        }
    }
}

/// El punto de BtlStage_GetPlace y los dos del principio (BtlStage_GetStartPlace), con su rumbo, para el relevo de los
/// equipos (combate/relevo.rs).
#[inline(never)]
unsafe fn sitios_relevo(esc: Option<usize>) -> Option<(([f32; 3], f32), [([f32; 3], f32); 2])> {
    let esc = esc?;
    let en_suelo = |p: [f32; 3], t: [f32; 3]| {
        let suelo = colision::suelo(p[0], p[2], 70.0).map(|s| s.0).unwrap_or(0.0);
        ([p[0], suelo, p[2]], lugar::rumbo_inicio(p, t))
    };
    let buf = unsafe { &mut *(&raw mut INICIO_BUF) };
    if !unsafe { leer_trozo(b"assets/escenarios_inicio.bin\0", 0, &mut buf[..1748]) } {
        return None;
    }
    let lados = lugar::inicio(buf, esc)?.map(|(p, t)| en_suelo(p, t));
    let escs = unsafe { &mut *(&raw mut LUGAR_ESC) };
    let n = escs.len();
    let centro = if unsafe { leer_trozo(b"assets/escenarios_lugar.bin\0", 0, &mut escs[..n.min(20 + 36 * 24)]) } {
        lugar::punto_escenario(escs, esc).map(|(p, t)| en_suelo(p.map(|v| v * 0.1), t.map(|v| v * 0.1)))
    } else {
        None
    };
    Some((centro.unwrap_or(lados[0]), lados))
}

/// El equipo de un lado al empezar la pelea (BtlChar_Reset): los de la lista, con su vida y su ki enteros.
#[inline(never)]
unsafe fn montar_equipo(lado: usize, l: &pruebas::Plantilla, objetos: &[objetos::Objetos; 5]) -> equipo::Equipo {
    let mut e = equipo::Equipo::NADIE;
    e.cola = lado == 1 && cola::cola().hay();
    if l.n < 2 && !e.cola {
        return e;
    }
    for &(pers, forma, traje, danado) in &l.m[..(l.n as usize).min(equipo::MAX)] {
        let Some(f) = modelo::personajes().get(pers as usize).and_then(|p| p.formas.get(forma as usize)) else { continue };
        let (salud, ki, barras) = unsafe { batalla::leer_vida(f.chara) };
        let o = &objetos[e.n];
        let salud = o.vida_max(salud);
        e.m[e.n] = equipo::Miembro { personaje: pers as usize, forma: forma as usize, traje: traje as usize, danado, nivel: 0,
            salud, salud_max: salud, ki: o.ki_inicial(ki), blast: if o.blast_lleno() { barras * 100000 } else { 0 },
            burlas: 0, ausente: false, fusion: None };
        unsafe { hud::equipo::cargar_cara(lado, e.n, f.chara) };
        e.n += 1;
    }
    e.activo = (l.primero as usize).min(e.n.max(1) - 1);
    e.destino();
    e
}

/// La cola del modo 3, desde el primero.
#[inline(never)]
fn empieza_la_cola(c: &mut pruebas::Combate) {
    if let Some(p) = cola::cola().empezar() {
        (c.equipos[1].n, c.equipos[1].primero, c.equipos[1].m[0]) = (1, 0, p.quien);
        (c.objetos[1][0], c.tipos_ia[0], c.vida[1][0]) = (p.objetos, p.tipo_ia, p.vida);
        unsafe { ia::NIVELES[0] = p.nivel };
    }
}

/// La vida con la que empieza cada uno (BtlMember_LoadParams).
#[inline(never)]
fn vidas_del_principio(equipos: &mut [equipo::Equipo; 2], c: &pruebas::Combate, r: [&mut rival::Rival; 2]) {
    for (l, r) in r.into_iter().enumerate() {
        for i in 0..equipos[l].n {
            let x = &mut equipos[l].m[i];
            x.salud = (x.salud_max as i64 * c.vida[l][i] as i64 / 100).max(1) as i32;
        }
        let v = c.vida[l][equipos[l].activo.min(4)] as i64;
        if v < 100 {
            r.salud = (r.salud_max as i64 * v / 100).max(1) as i32;
        }
    }
}

#[inline(never)]
fn apuntar_fin(a: &asalto::Asalto) {
    let (mut b1, mut b2, mut b3) = ([0u8; 24], [0u8; 24], [0u8; 24]);
    registro::linea(&[b"fin: ", if a.empate { b"empate" as &[u8] } else if a.gana_jugador { b"gana el 1" } else { b"gana el 2" },
        b", motivo ", registro::num(a.motivo as i64, &mut b1), b", caidos ", registro::num(testigo::caidos() as i64, &mut b2),
        b", combo ", registro::num(testigo::combos()[0].1 as i64, &mut b3)]);
    if repeticion::viendo() {
        repeticion::rep().fin();
    }
}

/// Hud_PreUpdate: las barras de los dos. `v`: el lado del luchador de esta consola; `b`: la batalla del rival, si pelea.
#[inline(never)]
fn poner_medidores(h: &mut hud::Hud, v: usize, (hp, vivo, iconos): (i32, bool, (u32, u32)), bat: &batalla::Batalla, b: Option<&batalla::Batalla>,
    riv: &rival::Rival, suyos: (u32, u32)) {
    h.poner(v, &hud::Valores { hp, ki: bat.ki as i32, ki_reserva: 0, max_power: bat.max_power, blast: bat.blast, blast_max: bat.blast_max,
        potenciado: bat.potenciado, vivo, iconos: iconos.0, iconos_suben: iconos.1 });
    let (max_power, potenciado) = b.map_or((0, false), |b| (b.max_power, b.potenciado));
    h.poner(1 ^ v, &hud::Valores { hp: riv.salud.max(0), ki: riv.ki as i32, ki_reserva: 0, max_power, blast: riv.blast,
        blast_max: unsafe { params_riv() }.stocks * 100000, potenciado, vivo: !riv.ko(), iconos: suyos.0, iconos_suben: suyos.1 });
}

/// ¿Estaba la bola de dragón de la historia en lo que acaba de romper el jugador? Con su sonido (StreamSe_PlayDefault(0, 0x8D3A)).
#[inline(never)]
fn busca_bola(siempre: bool) -> bool {
    let sale = destructibles::buscar_bola(if siempre { 0 } else { unsafe { sys::sceKernelGetSystemTimeLow() }.wrapping_mul(0x41C6_4E6D) });
    if sale {
        mezclador::tocar_efecto_largo(0, 0x8D3A, 0x40, 0);
        registro::linea(&[b"bola de dragon encontrada"]);
    }
    sale
}

/// Las órdenes `Y` del guion de prueba.
#[inline(never)]
fn vidas_del_guion(g: &guion::Guion, r: [&mut rival::Rival; 2]) {
    for (l, r) in r.into_iter().enumerate() {
        if let Some(s) = g.vida_ahora(l).filter(|_| r.salud > 0) {
            r.salud = s.min(r.salud_max);
        }
    }
}

/// El equipo de `l` en este paso: la vida del que pelea, lo que descansan los demás, el medidor del relevo y a quién traería.
/// `salud`: la del que pelea; None mientras entra otro. `corre`: el juego anda. Devuelve si puede pedir el relevo.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn paso_equipo(l: usize, e: &mut equipo::Equipo, c: &mut pruebas::Combate, salud: Option<i32>, segundo: bool, corre: bool, relevo_s: f32,
    elige: i32, en_relevo: bool, con_guia: bool, hud: Option<&mut hud::Hud>) -> bool {
    if let Some(s) = salud {
        e.m[e.activo].salud = s.max(0);
    }
    if e.cola && e.vivos() == 0 {
        unsafe { entra_de_la_cola(e, c) };
    }
    if segundo {
        e.descansar(&c.objetos[l]);
    }
    if corre {
        e.cargar(relevo_s);
    }
    if elige != 0 && e.vivos() >= 3 && !en_relevo {
        if elige > 0 { e.siguiente() } else { e.anterior() }
        if let Some(h) = hud {
            h.equipo[if l == 0 { red::yo() } else { 1 - red::yo() }].girar(elige as f32); // flags 0xE4 / 0xE5
        }
    }
    e.puede() && !con_guia
}

/// El siguiente de la cola del modo 3, en el sitio que le toca del equipo del rival. false si no queda nadie.
#[inline(never)]
unsafe fn entra_de_la_cola(e: &mut equipo::Equipo, c: &mut pruebas::Combate) -> bool {
    let Some(i) = cola::sitio(e) else { return false };
    let Some(p) = cola::cola().siguiente() else { return false };
    let (pers, forma, traje, danado) = p.quien;
    let Some(f) = modelo::personajes().get(pers as usize).and_then(|p| p.formas.get(forma as usize)) else { return false };
    let (salud, ki, barras) = unsafe { batalla::leer_vida(f.chara) };
    let o = &p.objetos;
    let max = o.vida_max(salud);
    e.m[i] = equipo::Miembro { personaje: pers as usize, forma: forma as usize, traje: traje as usize, danado, nivel: p.nivel,
        salud: (max as i64 * p.vida as i64 / 100).max(1) as i32, salud_max: max, ki: o.ki_inicial(ki),
        blast: if o.blast_lleno() { barras * 100000 } else { 0 }, burlas: 0, ausente: false, fusion: None };
    e.n = e.n.max(i + 1);
    e.destino();
    (c.objetos[1][i], c.tipos_ia[i], c.vida[1][i]) = (p.objetos, p.tipo_ia, p.vida as _);
    unsafe { ia::NIVELES[i] = p.nivel };
    let mut b = [0u8; 24];
    registro::linea(&[b"cola: el siguiente, tras ", registro::num(cola::cola().cuenta(true) as i64, &mut b)]);
    true
}

/// Tipo de aura del personaje: byte +3 de su parámetro general (BtlParam_GetAuraKind, sin las habilidades que lo
/// cambian), primeros bytes de assets/c<chara>_param.bin.
/// Parámetro +0x00 del personaje (BtlCharApi_ObjGetParamFlags0); 0 sin el archivo.
#[inline(never)]
unsafe fn flags0(chara: u32) -> u32 {
    let mut r = [0u8; 32];
    modelo::ruta_txt(&mut r, chara, b"_param.bin");
    let mut b = [0u8; 4];
    if unsafe { leer_trozo(&r, 0, &mut b) } { u32::from_le_bytes(b) } else { 0 }
}

/// The tint of each fighter's palettes and the weight of their glow in this frame (efectos/tinte_cuerpo.rs). `mueve`: they are in a fast move.
#[inline(never)]
unsafe fn colores_del_cuerpo(en_batalla: bool, mueve: [bool; 2], aura: [i32; 2], params: &batalla::Params) {
    unsafe {
        (modelo::BRILLO_PLANO, modelo::TINTE) = ([None; 2], [None; 2]);
        if !en_batalla {
            return;
        }
        let fx = &*(&raw const COMBATE);
        for l in 0..2 {
            let p = if l == 0 { params } else { params_riv() };
            let suma = mueve[l].then(|| tinte_cuerpo::movimiento(p.chara, p.objetos.aura(aura[l])));
            modelo::BRILLO_PLANO[l] = tinte_cuerpo::peso(fx.cuerpo(l), mueve[l]);
            modelo::TINTE[l] = fx.cuerpo(l).tinte(suma);
        }
    }
}

#[inline(never)]
unsafe fn tipo_aura(chara: u32) -> i32 {
    let mut r = [0u8; 32];
    modelo::ruta_txt(&mut r, chara, b"_param.bin");
    let mut b = [0u8; 16];
    unsafe {
        let fd = crate::lector::abrir(r.as_ptr(), sys::IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return 0;
        }
        let n = crate::lector::leer(fd, b.as_mut_ptr() as *mut c_void, 16);
        crate::lector::cerrar(fd);
        if n < 4 {
            return 0;
        }
    }
    b[3] as i32
}

/// Contadores de dibujo de un fotograma.
#[derive(Default, Clone, Copy)]
pub struct Stats {
    pub triangulos: u32,
    pub llamadas: u32,
    /// microsegundos de CPU calculando la pose (muestreo de pistas + matrices de hueso)
    pub pose_us: u32,
    /// microsegundos de CPU preparando el cielo (cielo::Cielo::dibujar, sin contar el trabajo del GE)
    pub cielo_us: u32,
    /// triángulos del cielo mandados al GE
    pub cielo_tris: u32,
    /// microsegundos de CPU preparando el terreno del escenario (escenario::Escenario::dibujar)
    pub mapa_us: u32,
    /// lotes del escenario dibujados por el GE, por la CPU, y triángulos recortados en la CPU
    pub mapa_ge: u32,
    pub mapa_cpu: u32,
    pub mapa_rec: u32,
    /// triángulos y llamadas del terreno enviados al GE (también van en `triangulos` y `llamadas`)
    pub mapa_tris: u32,
    pub mapa_llam: u32,
    /// de mapa_us, los microsegundos del recorrido del árbol y los del camino de la CPU (por_cpu)
    pub mapa_rec_us: u32,
    pub mapa_cpu_us: u32,
    /// cambios de textura del terreno (CLUT + niveles + TexFlush) enviados al GE
    pub mapa_tex: u32,
    /// teselas del terreno dibujadas: [nivel 0, niveles 1 y 2]
    pub mapa_t: [u16; 2],
    /// microsegundos de CPU armando la lista del cuadro (de sceGuStart a sceGuFinish), del GE dibujando la lista del
    /// cuadro anterior (de sceGuSendList a su fin) y de la CPU esperando a que el GE la acabe (0 = manda la CPU)
    pub cpu_us: u32,
    pub ge_us: u32,
    pub espera_us: u32,
    /// KB usados de la lista del GE del cuadro (de 256)
    pub lista_kb: u32,
    /// microsegundos abriendo movimientos (descomprimir BPE o copiar de la caché, anim::tomar_desc) y el máximo del
    /// último segundo, para ver los picos de un cuadro (cambios de animación)
    pub desc_us: u32,
    pub desc_pico: u32,
    /// microsegundos de CPU del aura de carga (paso de los emisores y partículas + armado de su dibujo)
    pub carga_us: u32,
    /// microsegundos de CPU del paso de las ranuras de técnica (efectos/tecnicas.rs) en el último paso de 30 Hz
    pub ef_us: u32,
    /// microsegundos de CPU de la lógica del cuadro (todos sus pasos de 60 Hz: entrada, cámara, batalla, rival)
    pub logica_us: u32,
    /// microsegundos de CPU de las colisiones con el escenario (colisionar de los dos luchadores, todos los pasos)
    pub col_us: u32,
}

/// Fotogramas de animación por cuadro de 60 Hz a velocidad x1: el juego avanza 2 fotogramas por actualización de
/// 30 Hz (BtlMove_ResetAnimStep: BtlAnim_SetStep(chr, 2.0); BtlAnim_Advance: frame += step), es decir 60 por segundo,
/// uno por cuadro de 60 Hz. Entre fotogramas se interpola (posición lineal, rotación nlerp).
const RITMO_JUEGO: f32 = 1.0;
/// Pasos de la lógica de 60 Hz por cuadro como mucho: 2 mantiene la velocidad del juego hasta 30 FPS; por debajo se
/// ralentiza (cada paso cuesta CPU, y tras una carga larga no se recupera el tiempo perdido).
const MAX_PASOS: u32 = 2;
/// Vblanks sin dar que se guardan como mucho (un cuadro nunca da más de MAX_PASOS), y lo más largo que puede ser un cuadro para que
/// cuente: una carga no se recupera.
const DEUDA_MAX: u32 = 6;
const TIRON_MAX: u32 = 8;
/// Desplazamiento horizontal del encuadre en coordenadas de pantalla normalizadas (-1..1): positivo = derecha.
/// 0.42 centra al personaje en el hueco entre el menú (x ~205) y el borde derecho (480): x ~342.
const ENCUADRE_X: f32 = 0.42;

/// Memoria de usuario de una PSP-1000 (modelo de referencia del debug).
const RAM_MAX_1000: usize = 24 * 1024 * 1024;

/// «Debug Info» de los ajustes de la PSP (interfaz/barra_depuracion.rs) y la memoria libre al arrancar.
static mut BARRA: bool = false;
static mut LIBRE_AL_ARRANCAR: usize = 0;

/// Lo que ocupan los dos bloques del mapa `mapa` con el cielo `cielo` (graficos/reserva_esc.rs).
unsafe fn bytes_soltable(mapa: usize) -> usize {
    unsafe {
        mapa.checked_sub(escena::MAPAS.len()).and_then(|i| escenario::escenarios().get(i))
            .map_or(0, |&(_, e)| escenario::bytes(e) + superficies::bytes(e))
    }
}
unsafe fn bytes_fijo(mapa: usize, cielo: usize) -> usize {
    unsafe {
        mapa.checked_sub(escena::MAPAS.len()).and_then(|i| escenario::escenarios().get(i))
            .map_or(escena::BYTES_SUELO, |&(_, e)| colision::bytes(e) + destructibles::bytes(e))
            + cielo::cielos().get(cielo).map_or(0, |&(_, e)| cielo::bytes(e))
    }
}
/// Mapa y cielo elegidos que aún no están cargados (los luchadores se cargan antes que el mapa).
static mut MAPA_POR_CARGAR: Option<(usize, usize)> = None;

/// Memoria que un luchador tiene que dejar libre si pide un bloque aparte (graficos/modelo.rs): el mapa que falta por cargar y, para
/// los bancos de voz y lo que se pide durante el combate, 1,2 MB.
pub unsafe fn memoria_por_pedir() -> usize {
    unsafe {
        MAPA_POR_CARGAR.map_or(0, |(m, c)| {
            let l = escenario::LECTURA;
            escenario::LECTURA = escenario::PEDIDA;
            let n = bytes_soltable(m) + bytes_fijo(m, c);
            escenario::LECTURA = l;
            n
        }) + 1200 * 1024
    }
}

/// Vblanks que dura como poco un cuadro: 1, hasta 60 FPS; 2, siempre 30. Por internet, siempre 30: una espera corta cabe dentro del cuadro.
static mut VBLANKS_CUADRO: u32 = 1;

/// A 30 while something big is being read (a new form, torn clothes) and in the scenes of the techniques: the processor time left over goes to the
/// threads that read and build it, and the pace doesn't jump between 30 and 60 (the user, 30-12-2026).
static mut A_30: bool = false;
fn vblanks_cuadro() -> u32 {
    unsafe { if A_30 || red::en_linea() { VBLANKS_CUADRO.max(2) } else { VBLANKS_CUADRO } }
}

/// «Frame Rate» del menú (MenuPSP/Logic/combate/traspaso.rs).
#[allow(dead_code)]
pub fn poner_30(si: bool) {
    unsafe { VBLANKS_CUADRO = 1 + si as u32 };
}

/// La página «Video» del menú: los bits 13 a 21 de `reservado` (`Ajustes_Bits`, MenuPSP/Logic/psp/ajustes.c). A 0, como siempre.
static mut GRAFICOS: u32 = 0;
const BLUR_LEVE: u32 = 1 << 13;
/// No se quita nada aunque el GE no dé abasto (`Calidad`).
const CALIDAD_MAX: u32 = 1 << 14;
const AURA_ENTERA: u32 = 1 << 15;
const SOMBRA_ENTERA: u32 = 1 << 16;
const SIN_SOMBRA: u32 = 1 << 17;
const SIN_BRILLO_SOL: u32 = 1 << 18;
const SIN_CONTORNO: u32 = 1 << 19;
/// Sin los archivos ligeros de mods/Rendimiento.
const EFECTOS_FIELES: u32 = 1 << 20;
/// Los mapas ligeros de data/stages_low.
const MAPAS_LIGEROS: u32 = 1 << 21;
/// «Map Quality: Auto»: los ligeros si la pelea no tiene la memoria extendida.
const MAPAS_AUTO: u32 = 1 << 25;
fn graficos() -> u32 {
    unsafe { GRAFICOS }
}

/// La pide el menú (MenuPSP/Logic/combate/traspaso.rs). Antes de `mods::iniciar`.
#[allow(dead_code)]
pub fn poner_graficos(bits: u32) {
    unsafe { GRAFICOS = bits }
    if bits & EFECTOS_FIELES != 0 {
        mods::sin_ligeros();
    }
    let extendida = unsafe { LIBRE_AL_ARRANCAR } > RAM_MAX_1000;
    let ligeros = bits & MAPAS_LIGEROS != 0 || (bits & MAPAS_AUTO != 0 && !extendida);
    lector_esc::poner_ligeros(ligeros);
    registro::linea(&[b"mapas: ", if ligeros { b"ligeros" } else { b"normales" }, if extendida { b", memoria extendida" } else { b"" }]);
    if bits & BLUR_LEVE != 0 {
        lejania_ge::pedir_leve();
    }
}

/// La pide el menú (MenuPSP/Logic/combate/traspaso.rs).
#[allow(dead_code)]
pub fn poner_barra(si: bool) {
    unsafe { BARRA = si }
}

/// La barra, encima de todo. Con 64 MB (PSP-2000 y posteriores y el programa que los pide) el usuario tiene 52.
#[inline(never)]
unsafe fn dibujar_barra(fps: u32, us: u32, st: &mut Stats) {
    unsafe {
        if !BARRA {
            return;
        }
        let (libre, inicio) = (sys::sceKernelTotalFreeMemSize(), LIBRE_AL_ARRANCAR);
        let total = if inicio > RAM_MAX_1000 { 52 * 1024 * 1024 } else { RAM_MAX_1000 };
        let kb = |b: usize| (b / 1024) as u32;
        let l = barra_depuracion::linea(fps, us, kb(total.saturating_sub(libre)), kb(total), kb(inicio.saturating_sub(libre)), kb(inicio));
        let letras: usize = l.iter().map(|t| t.n).sum::<usize>() + 4;
        sys::sceGuDisable(GuState::DepthTest);
        sys::sceGuDisable(GuState::Lighting);
        sys::sceGuDisable(GuState::Texture2D);
        sys::sceGuEnable(GuState::Blend);
        rect(0, 0, letras as i32 * 8 + 4, 11, 0xB0000000, st);
        let mut x = 2;
        for t in &l {
            texto::dibujar(x, 2, t.color, &t.letras.map(barra_depuracion::msx), st);
            x += (t.n as i32 + 2) * 8;
        }
    }
}
/// Distancia del punto `p` a la cámara `ojo` (m), para el ritmo de la pose del rival (graficos/ritmo_pose.rs).
fn distancia(ojo: [f32; 3], p: [f32; 3]) -> f32 {
    let d = [p[0] - ojo[0], p[1] - ojo[1], p[2] - ojo[2]];
    sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2])
}

/// Dos listas de llamada del GE para los efectos (graficos/ritmo_pose.rs `Efectos`): del mismo tamaño que la lista del
/// cuadro, así que lo que cabía en ella cabe aquí.
static mut LISTAS_EF: Align16<[[u32; LISTA_PALABRAS]; 2]> = Align16([[0; LISTA_PALABRAS]; 2]);

// ---------------------------------------------------------------- cámara

/// Matriz de vista. `sceGumLookAt` de rust-psp (e4cc06f) descarta su resultado, por eso se arma aquí.
#[inline(never)]
fn look_at(eye: [f32; 3], center: [f32; 3], up: [f32; 3]) -> ScePspFMatrix4 {
    fn norm(a: [f32; 3]) -> [f32; 3] {
        let l = sqrt(a[0] * a[0] + a[1] * a[1] + a[2] * a[2]);
        [a[0] / l, a[1] / l, a[2] / l]
    }
    fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    }
    fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }
    let f = norm([center[0] - eye[0], center[1] - eye[1], center[2] - eye[2]]);
    let s = norm(cross(f, up));
    let u = cross(s, f);
    let c = |x: f32, y: f32, z: f32, w: f32| ScePspFVector4 { x, y, z, w };
    ScePspFMatrix4 {
        x: c(s[0], u[0], -f[0], 0.0),
        y: c(s[1], u[1], -f[1], 0.0),
        z: c(s[2], u[2], -f[2], 0.0),
        w: c(-dot(s, eye), -dot(u, eye), dot(f, eye), 1.0),
    }
}

static mut CORTES: medida_cpu::Cortes = medida_cpu::Cortes::nuevo();
/// Midiendo la CPU por partes (graficos/medida_cpu.rs).
static mut MIDE_CPU: bool = false;

static mut CAIDA: caida::Caida = caida::Caida::nueva();
/// Las señales de las dos listas del GE (graficos/caida.rs), por `PAR`, y si la lista en curso las lleva.
static mut SENALES: [caida::Lista; 2] = [caida::Lista::VACIA; 2];
static mut CON_SENALES: bool = false;
/// Las horas a las que el GE llegó a cada señal de la lista que dibuja.
static mut HORAS: [u32; caida::MARCAS] = [0; caida::MARCAS];
static mut HORAS_N: usize = 0;

extern "C" fn ge_senal(_id: i32, _arg: *mut c_void) {
    unsafe {
        let n = core::ptr::read_volatile(&raw const HORAS_N);
        if n < caida::MARCAS {
            core::ptr::write_volatile((&raw mut HORAS as *mut u32).add(n), sys::sceKernelGetSystemTimeLow());
            core::ptr::write_volatile(&raw mut HORAS_N, n + 1);
        }
    }
}

/// Con la lista del cuadro recién empezada.
unsafe fn abrir_senales() {
    unsafe {
        SENALES[PAR] = caida::Lista::VACIA;
        CON_SENALES = (*(&raw const CAIDA)).midiendo();
    }
}

/// El GE avisa al llegar aquí. En rust-psp los dos argumentos de sceGuSignal van al revés: el segundo es el que manda (2, seguir sin
/// esperar) y el primero, un número que no se usa.
unsafe fn senal_ge(p: medida_cpu::Parte) {
    unsafe {
        if !CON_SENALES {
            return;
        }
        if p == medida_cpu::Parte::Fin {
            CON_SENALES = false; // la lista ya está cerrada
        } else if (*(&raw mut SENALES))[PAR].anotar(p as u8) {
            sys::sceGuSignal(sys::SignalBehavior::Suspend, 2);
        }
    }
}

/// Un cuadro acabado: si la pelea va lenta, mide las partes y las apunta. `t_ini`: cuándo se envió la lista que acaba de dibujar el GE.
#[inline(never)]
unsafe fn mirar_caida(us: u32, st: &Stats, partes: Option<[u32; medida_cpu::N]>, datos: &dyn Fn(&mut caida_texto::Texto)) {
    unsafe {
        let cpu = if MIDE_CPU { (*(&raw mut CORTES)).tomar() } else { [0; medida_cpu::N] };
        let m = (*(&raw mut CAIDA)).cuadro(us, st.ge_us, st.cpu_us, partes, &cpu);
        MIDE_CPU = (*(&raw const CAIDA)).midiendo();
        if let Some(m) = m {
            let t = &mut *(&raw mut caida_texto::PENDIENTE);
            t.poner(b"FPS ").num(m.fps10 as i64 / 10).poner(b" GE ").num(m.g as i64).poner(b" CPU ").num(m.c as i64);
            datos(t);
            for (n, v) in [(&b"\r\n  ge:"[..], &m.ge), (&b"\r\n  cpu:"[..], &m.cpu)] {
                t.poner(n);
                for (n, v) in medida_cpu::NOMBRES.iter().zip(v).filter(|x| *x.1 > 0) {
                    t.poner(b" ").poner(n.as_bytes()).poner(b" ").num(*v as i64).poner(b",");
                }
            }
            t.poner(b"\r\n");
            t.muestras += 1;
        }
    }
}

/// Las muestras por escribir. Abrir el archivo en plena pelea se nota: se hace cada varias, en la pausa y al acabar.
mod caida_texto {
    pub struct Texto {
        b: [u8; 8192],
        n: usize,
        pub muestras: u32,
    }
    pub static mut PENDIENTE: Texto = Texto { b: [0; 8192], n: 0, muestras: 0 };

    impl Texto {
        pub fn poner(&mut self, t: &[u8]) -> &mut Texto {
            let n = t.len().min(self.b.len() - self.n);
            self.b[self.n..self.n + n].copy_from_slice(&t[..n]);
            self.n += n;
            self
        }
        pub fn num(&mut self, v: i64) -> &mut Texto {
            self.poner(crate::registro::num(v, &mut [0u8; 24]))
        }
        /// `ya`: hay un parón a mano.
        pub fn escribir(&mut self, ya: bool) {
            if self.muestras > 0 && (ya || self.muestras >= 8) {
                crate::registro::anadir_a(b"caida_fps.txt\0", &[&self.b[..self.n]]);
                (self.n, self.muestras) = (0, 0);
            }
        }
    }
}

/// Lo hecho desde la marca anterior es de `p`. Sin medida en marcha no mira el reloj.
pub fn medida_cpu_marca(p: medida_cpu::Parte) {
    unsafe {
        senal_ge(p);
        if MIDE_CPU {
            (*(&raw mut CORTES)).corte(p, sys::sceKernelGetSystemTimeLow());
        }
    }
}

/// rust-psp no comprueba que la lista de los efectos quepa: aviso (una vez) si pasa de 3/4.
#[inline(never)]
unsafe fn avisar_lista_ef(usada: usize, b: usize) {
    static mut DICHO: bool = false;
    unsafe {
        if usada > core::mem::size_of_val(&(*(&raw const LISTAS_EF)).0[b]) * 3 / 4 && !DICHO {
            DICHO = true;
            registro::linea(&[b"AVISO: lista de los efectos con ", registro::num(usada as i64, &mut [0u8; 24]), b" bytes"]);
        }
    }
}

/// Graba el aura de carga a baja resolución de los peleadores que la tienen, se ven grandes y pisan suelo llano; los demás, como
/// siempre. `activa`: cargan ki ahora (sus partículas duran algo más).
#[inline(never)]
unsafe fn grabar_aura(activa: [bool; 2], bat: &batalla::Batalla, riv: &rival::Rival, pelvis: [Option<[f32; 3]>; 2],
                      st: &mut Stats) {
    /// Grabaciones (30 Hz) que se siguen mirando tras acabar la carga.
    const RESTO: u8 = 90;
    static mut QUEDA: [u8; 2] = [0; 2];
    /// Dónde se miró el suelo por última vez, cuántas grabaciones hace y si era llano.
    static mut SUELO: [([f32; 3], u8, bool); 2] = [([f32::INFINITY; 3], 0, false); 2];
    unsafe {
        let pos = [(bat.pos, bat.cuerpo.suelo), (riv.pos, riv.cuerpo.suelo)];
        let lados = core::array::from_fn(|l| {
            QUEDA[l] = if activa[l] { RESTO } else { QUEDA[l].saturating_sub(1) };
            if QUEDA[l] == 0 || !aura_corte::cerca(modelo::RECT[l]) {
                return None;
            }
            let (p, suelo) = pos[l];
            let r = aura_corte::RADIO;
            let g = &mut SUELO[l];
            g.1 = g.1.saturating_add(1);
            if g.1 > 30 || !((p[0] - g.0[0]).abs() + (p[2] - g.0[2]).abs() < 0.3 && (suelo - g.0[1]).abs() < 0.05) {
                let mut llano = true;
                colision::triangulos_sombra([p[0] - r, suelo - 2.0, p[2] - r], [p[0] + r, suelo + 2.0, p[2] + r], |t| {
                    llano &= aura_corte::llano(core::iter::once(t), [p[0], p[2]], suelo);
                });
                *g = ([p[0], suelo, p[2]], 0, llano);
            }
            g.2.then_some(aura_media::Lado { suelo })
        });
        let oculto = [bat.oculto || modelo::OCULTO[0], modelo::OCULTO[1]];
        let pelvis = core::array::from_fn(|l| {
            let p = pos[l].0;
            (!oculto[l] || activa[l]).then(|| pelvis[l].unwrap_or([p[0], p[1] + 1.0, p[2]]))
        });
        let o = bat.cam.ojo;
        aura_media::grabar(lados, pelvis, &hoja_efecto, &mut |st| {
            (*(&raw const PARTES)).dibujar(&hoja_efecto, [o[0] * 10.0, -o[1] * 10.0, -o[2] * 10.0], st);
        }, st);
    }
}

/// La medida automática del GE en marcha (graficos/medida_ge.rs; diseño en Docs/port/GE_OPTIMIZACION_DISENO.md).
struct Midiendo {
    med: medida_ge::Medidor,
    /// escenario de medida_ge::ESCENARIOS en curso
    k: usize,
    /// cámara fija (ojo, mira, arriba): la del primer cuadro medido de cada escenario
    cam: Option<([f32; 3], [f32; 3], [f32; 3])>,
    /// cuadros que faltan para que la escena se asiente tras cargar el escenario
    asienta: u32,
    t: u32,
    /// lo que tenía puesto el usuario
    antes: medida_ge::Opciones,
    aura_antes: bool,
    mapa: (usize, usize),
    diag: escenario::Diag,
    diag_ge: usize,
    /// Some = la medida es la de la CPU por partes, no la de variantes del GE
    cpu: Option<medida_cpu::MedidorCpu>,
}

/// El contorno (ObjOutline_Draw) y después el brillo (ObjGlow_Draw) de los peleadores, como en BtlObj_BeginDraw.
#[inline(never)]
unsafe fn contorno_y_brillo(contorno: bool, fb: brillo_ge::Pagina, a: brillo_ge::Pagina, b: brillo_ge::Pagina) {
    unsafe {
        if contorno || modelo::CERCA != [false; 2] {
            let lineas = (contorno && modelo::CONTORNO_COMPLETO).then_some(&*(&raw const modelo::LINEAS));
            celshading_ge::contorno(fb.1 as *const u8, modelo::RECT, modelo::CERCA, lineas);
        }
        medida_cpu_marca(medida_cpu::Parte::Contorno);
        if modelo::BRILLO {
            brillo_ge::dibujar(fb, modelo::RECT, &*(&raw const modelo::NIVELES), a, b);
            medida_cpu_marca(medida_cpu::Parte::Brillo);
        }
    }
}

impl Midiendo {
    #[inline(never)]
    unsafe fn empezar(app: &mut App) -> Midiendo {
        unsafe {
            let mut b = [[0u8; 24]; 2];
            let [b0, b1] = &mut b;
            let cpu = app.combate.medir_cpu;
            MIDE_CPU = cpu;
            anotar_medida(&[if cpu { b"medir CPU por partes: empieza, CPU " as &[u8] } else { b"medir: empieza, CPU " }, registro::num(sys::scePowerGetCpuClockFrequencyInt() as i64, b0),
                b" MHz, bus ", registro::num(sys::scePowerGetBusClockFrequencyInt() as i64, b1), b" MHz"]);
            let antes = medida_ge::Opciones { lectura: escenario::PEDIDA, sombra: app.sombra, brillo: app.glare, texto: app.debug,
                contorno: app.contorno_completo, lejania: app.lejania };
            let mut md = Midiendo { med: medida_ge::Medidor::nuevo(), k: 0, cam: None, asienta: 0, t: 0, antes,
                mapa: (app.mapa, app.cielo), diag: app.diag, diag_ge: app.diag_ge,
                cpu: cpu.then(medida_cpu::MedidorCpu::nuevo), aura_antes: app.aura_rapida };
            app.aura_rapida = false;
            (app.diag, app.diag_ge) = (escenario::DIAG, 0);
            md.escenario(app, 0);
            md
        }
    }

    unsafe fn poner(app: &mut App, o: medida_ge::Opciones) {
        unsafe {
            (app.sombra, app.glare, app.debug, app.contorno_completo) = (o.sombra, o.brillo, o.texto, o.contorno);
            app.lejania = o.lejania;
            if escenario::PEDIDA != o.lectura {
                escenario::PEDIDA = o.lectura;
                app.mapa_cargado = usize::MAX;
            }
        }
    }

    /// Carga el escenario `k` (o el siguiente que esté); false = no quedan.
    unsafe fn escenario(&mut self, app: &mut App, k: usize) -> bool {
        unsafe {
            self.med = medida_ge::Medidor::nuevo();
            (self.k, self.cam, self.asienta) = (k, None, ASIENTA_MEDIDA);
            Midiendo::poner(app, medida_ge::BASE);
            if let Some(m) = self.cpu.as_mut() {
                // la CPU se mide con lo que trae el juego por defecto
                *m = medida_cpu::MedidorCpu::nuevo();
                (app.sombra, app.contorno_completo) = (medida_ge::Sombra::Ligera, true);
            }
            while let Some(&e) = medida_ge::ESCENARIOS.get(self.k) {
                if let Some(i) = escenario::escenarios().iter().position(|x| x.1 == e) {
                    app.mapa = escena::MAPAS.len() + i;
                    app.cielo = cielo::cielos().iter().position(|c| c.1 == e).unwrap_or(cielo::cielos().len());
                    return true;
                }
                self.no_esta();
                self.k += 1;
            }
            false
        }
    }

    fn no_esta(&self) {
        anotar_medida(&[b"medir e", registro::num(medida_ge::ESCENARIOS[self.k] as i64, &mut [0u8; 24]), b": no esta"]);
    }

    /// Un cuadro ya enviado al GE con sus medidas `st`; `lectura` = la del terreno cargado (None = no se pudo cargar).
    /// false = la medida se acabó.
    #[inline(never)]
    unsafe fn cuadro(&mut self, app: &mut App, bat: &batalla::Batalla, st: &Stats,
                     lectura: Option<terreno_seguido::Lectura>) -> bool {
        use medida_ge::Orden;
        unsafe {
            let t = sys::sceKernelGetSystemTimeLow();
            let cuadro_us = t.wrapping_sub(self.t);
            self.t = t;
            if self.k >= medida_ge::ESCENARIOS.len() {
                return false; // no está ninguno
            }
            if app.mapa_cargado != app.mapa || app.cielo_cargado != app.cielo {
                return true; // la carga pedida se hace en el cuadro siguiente
            }
            let Some(lectura) = lectura else {
                self.no_esta();
                let k = self.k + 1;
                return self.escenario(app, k);
            };
            if self.asienta > 0 {
                self.asienta -= 1;
                return true;
            }
            if self.cam.is_none() {
                self.cam = Some((bat.cam.ojo, bat.cam.mira, bat.cam.arriba));
            }
            if let Some(m) = self.cpu.as_mut() {
                let us = (*(&raw mut CORTES)).tomar();
                if let Some((t, v, g)) = m.cuadro(&us, st.ge_us) {
                    let fin = m.acabado();
                    let e = medida_ge::ESCENARIOS[self.k] as i64;
                    let mut b = [[0u8; 24]; 3];
                    let [b0, b1, b2] = &mut b;
                    anotar_medida(&[b"cpu e", registro::num(e, b0), b" ", medida_cpu::TRAMOS[t].as_bytes(), b": cuadro ",
                        registro::num(v.iter().map(|x| *x as i64).sum(), b1), b" G ", registro::num(g as i64, b2)]);
                    for (n, x) in medida_cpu::NOMBRES.iter().zip(v) {
                        anotar_medida(&[b"    ", n.as_bytes(), b" ", registro::num(x as i64, &mut [0u8; 24])]);
                    }
                    if fin {
                        let k = self.k + 1;
                        return self.escenario(app, k);
                    }
                }
                app.aura_rapida = m.tramo() == 3;
                return true;
            }
            if lectura != self.med.actual().lectura {
                self.med.sin_memoria();
            }
            let e = medida_ge::ESCENARIOS[self.k] as i64;
            let mut b = [[0u8; 24]; 12];
            let [b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11] = &mut b;
            match self.med.cuadro(medida_ge::Muestra { g: st.ge_us, c: st.cpu_us, tris: st.triangulos, cuadro_us }) {
                Orden::Nada => {}
                Orden::Poner(o) => {
                    let mapa = app.mapa_cargado;
                    Midiendo::poner(app, o);
                    if app.mapa_cargado != mapa {
                        self.asienta = ASIENTA_MEDIDA;
                    }
                }
                Orden::Escribir(r) => anotar_medida(&[b"medir e", registro::num(e, b0), b" ",
                    medida_ge::VARIANTES[r.variante].0.as_bytes(), b": G ", registro::num(r.t.g as i64, b1), b" max ",
                    registro::num(r.t.g_max as i64, b2), b" C ", registro::num(r.t.c as i64, b3), b" FPS ",
                    registro::num(r.t.fps10 as i64 / 10, b4), b".", registro::num(r.t.fps10 as i64 % 10, b5), b" T ",
                    registro::num(r.t.tris as i64, b6), b" libre ",
                    registro::num(sys::sceKernelTotalFreeMemSize() as i64 / 1024, b7), b" | base ",
                    registro::num(r.antes as i64, b8), b" ", registro::num(r.despues as i64, b9), b" C ",
                    registro::num(r.c_base as i64, b11), b" | gana ",
                    registro::num(r.ganancia as i64, b10), if r.dudosa { b" DUDOSA" } else { b"" }]),
                Orden::SinMemoria(v) => anotar_medida(&[b"medir e", registro::num(e, b0), b" ",
                    medida_ge::VARIANTES[v].0.as_bytes(), b": sin memoria"]),
                Orden::FinEscenario => {
                    let k = self.k + 1;
                    return self.escenario(app, k);
                }
            }
            true
        }
    }

    /// Devuelve las opciones del usuario y vuelve al menú.
    #[inline(never)]
    unsafe fn acabar(&self, app: &mut App, entera: bool) {
        unsafe {
            MIDE_CPU = false;
            Midiendo::poner(app, self.antes);
            app.aura_rapida = self.aura_antes;
            (app.diag, app.diag_ge) = (self.diag, self.diag_ge);
            (app.mapa, app.cielo) = self.mapa;
            app.modo = ModoTest::Ninguno;
            app.combate = pruebas::Combate::NORMAL;
            anotar_medida(&[b"medir: ", if entera { b"terminado" as &[u8] } else { b"cancelado" }]);
            registro::archivo(b"fin_prueba.txt\0", &[b"fin 1"]);
            app.aviso = texto(if entera { "Medida terminada: ver registro.txt" } else { "Medida cancelada" });
        }
    }
}
/// Una línea de la medida en registro.txt y en medida_ge.txt (el arranque borra el registro anterior; este otro no).
fn anotar_medida(trozos: &[&[u8]]) {
    registro::linea(trozos);
    registro::anadir_a(b"medida_ge.txt\0", trozos);
}
/// Cuadros que se dejan pasar tras cargar un escenario antes de medir.
const ASIENTA_MEDIDA: u32 = 90;

/// Diagnóstico del golpe por volúmenes (`contacto.rs`) frente al golpe por ALCANCE: con `true`, una línea en
/// `registro.txt` por animación de ataque ("contacto anim N: volumenes si/no, alcance si/no"). Apagado: escribir en la
/// tarjeta en mitad del combate puede costar cuadros en una PSP.
const DIAG_CONTACTO: bool = false;
/// Registro de cada prueba de contacto que decide un golpe (la del combate, antes de `paso`).
const DIAG_PASO_CONTACTO: bool = false;

/// Los modelos de los ki blasts sueltos de los dos luchadores (objetos y bombas), con la luz del suyo.
#[inline(never)]
unsafe fn dibujar_kb_modelos(st: &mut Stats) {
    unsafe {
        for (lado, k) in [&*(&raw const KIBLASTS), &*(&raw const KIBLASTS_R)].into_iter().enumerate() {
            k.sueltos.dibujos(&mut |d| {
                if d.que == clases::Que::Modelo {
                    modelo::LUZ_PARTNER = modelo::LUZ[lado];
                    (*(&raw const OBJETOS)).dibujar_modelo(lado, d, st);
                }
            });
        }
    }
}

/// Sus discos y los trozos de los objetos rotos, con los efectos.
#[inline(never)]
unsafe fn dibujar_kb_mallas(ojo: [f32; 3], mira: [f32; 3], arriba: [f32; 3], st: &mut Stats) {
    unsafe {
        let g = |p: [f32; 3]| [p[0] * 10.0, -p[1] * 10.0, -p[2] * 10.0];
        for (lado, k) in [&*(&raw const KIBLASTS), &*(&raw const KIBLASTS_R)].into_iter().enumerate() {
            k.sueltos.dibujos(&mut |d| (*(&raw const OBJETOS)).dibujar_malla(lado, d, st));
            if let (true, Some(t)) = (k.sueltos.trozos().next().is_some(), (*(&raw const OBJETOS)).trozo(lado)) {
                combate_ge::trozos(&t, k.sueltos.trozos(), g(ojo), g(mira), [arriba[0], -arriba[1], -arriba[2]], st);
            }
        }
    }
}

/// Lo que piden los ki blasts sueltos en su paso: la explosión de una bomba con su sonido (BtlCharApi_PlaySoundAt, 0x1B o
/// 0x11) y el polvo de lo que toca el suelo (EftGndDust_SpawnImpact).
#[inline(never)]
unsafe fn avisos_kb(imp: &mut impacto::Impactos) {
    unsafe {
        for k in [&mut *(&raw mut KIBLASTS), &mut *(&raw mut KIBLASTS_R)] {
            while let Some(a) = k.sueltos.tomar_aviso() {
                match a {
                    kb_sueltos::Aviso::Explosion(q) => {
                        imp.lanzar(&q);
                        son().toca_ki_blast([q.pos[0] * 0.1, -q.pos[1] * 0.1, -q.pos[2] * 0.1], 0, false);
                    }
                    kb_sueltos::Aviso::Impacto(q) => {
                        imp.lanzar(&q);
                    }
                    kb_sueltos::Aviso::Polvo(p) => (*(&raw mut COMBATE)).polvo.pies([Some(p), None], p[1], 1.0),
                }
            }
        }
    }
}

/// Al empezar a cargar un ki blast: el nodo del que saldrá, del evento de su animación de disparo (dos más allá:
/// BtlAct_PlaySubAnim). La animación se abre en `capa`, que quien llama vuelve a llenar.
#[inline(never)]
unsafe fn carga_kb(a: &anim::Animaciones, b: &mut batalla::Batalla, capa: usize, p: &batalla::Params) {
    if b.es_kiblast() && matches!(b.anim, 0x7B | 0x84 | 0x87 | 0x8A | 0x8D) {
        let n = unsafe { a.abrir_capa(b.anim + 2, capa) }.and_then(|m| anim::evento_disparo(&m, -1.0));
        if let Some((_, n, _)) = n {
            b.carga_kiblast(n, p);
        }
    }
}

/// Una línea del diagnóstico de contacto: la animación de ataque, si sus volúmenes tocaron el cuerpo del rival y si
/// el golpe conectó por ALCANCE.
#[inline(never)]
fn diag_volcar(d: Option<(usize, bool, bool)>) {
    if let Some((id, vol, alc)) = d {
        let mut b = [0u8; 24];
        let si_no = |x: bool| -> &'static [u8] { if x { b"si" } else { b"no" } };
        registro::linea(&[b"contacto anim ", registro::num(id as i64, &mut b), b": volumenes ", si_no(vol),
            b", alcance ", si_no(alc)]);
    }
}

/// Plazo de los ataques de tabla con previa 3 (0x2B + 0x2E) o 6 (0x31), los únicos que lo usan
/// (`TablaAtaques::plazo`, BtlAct_PlayAttackPart): con 2 partes, la longitud de la primera animación (BtlObj + 0xBDC,
/// la longitud de la capa 1 en sesentavos) × 30 / 60 / ritmo, y en la última el primer HIT_BEGIN más el primer
/// HIT_END de su animación (BtlObjAnim_QueryEvent(obj, 1 / 2, 1, 0): -1 si no hay) × 0.5 × 30 / 60. Las animaciones
/// de las partes son la de la fila y la siguiente + 2 (BtlAct_PrepareAttack: motion[1] = anim + 2). Se descomprimen en
/// la capa 2 (la del rival): solo al cargar el personaje, cuando el rival vuelve a abrir la suya.
#[inline(never)]
unsafe fn calcular_plazos(params: &mut batalla::Params, anims: Option<&anim::Animaciones>) {
    params.ataques.plazo = [[0.0; 2]; 62];
    params.ataques.plazo_desv = [0.0; 4];
    let Some(a) = anims else { return };
    params.ataques.nodo_66 = unsafe { a.abrir_capa(0x19B, 2) }
        .map_or(0x15, |m| remate::nodo_de_golpe(anim::argumentos(&m, 1, -2.0, f32::MAX)));
    // BtlAct_SmashVanishHandler (btl_act_a.c:1446): longitud de la animación del desvanecimiento + la mitad de la
    // ventana de golpe de la del golpe (+2), redondeado (TablaAtaques::plazo_desv)
    for (k, id) in [0x5Fusize, 0x62, 0x65, 0x68].into_iter().enumerate() {
        let largo = unsafe { a.abrir_capa(id, 2) }.map(|m| m.longitud).unwrap_or(0.0);
        let ventana = match unsafe { a.abrir_capa(id + 2, 2) } {
            Some(m) => {
                let b = anim::evento(&m, 1).map(|(f, _)| f).unwrap_or(-1.0);
                let e = anim::evento(&m, 2).map(|(f, _)| f).unwrap_or(-1.0);
                (b + e) * 0.5 * 30.0 / 60.0
            }
            None => 0.0,
        };
        if largo > 0.0 {
            // floorf(x + 0.5)
            params.ataques.plazo_desv[k] = (largo * 30.0 / 60.0 + ventana + 0.5).max(0.0) as i32 as f32;
        }
        let (mut b1, mut b2) = ([0u8; 24], [0u8; 24]);
        registro::linea(&[b"  plazo del desvanecimiento ", registro::num(id as i64, &mut b1), b": ",
            registro::num(params.ataques.plazo_desv[k] as i64, &mut b2)]);
    }
    if !params.ataques.ok {
        return;
    }
    for i in 0..62 {
        let r = params.ataques.t[i];
        if !matches!(r.previa, 3 | 6) {
            continue;
        }
        let ritmo = if r.ritmo > 0 { r.ritmo as f32 * 0.1 } else { 1.0 };
        let mitad_ventana = |id: usize| -> f32 {
            match unsafe { a.abrir_capa(id, 2) } {
                Some(m) => {
                    let b = anim::evento(&m, 1).map(|(f, _)| f).unwrap_or(-1.0);
                    let e = anim::evento(&m, 2).map(|(f, _)| f).unwrap_or(-1.0);
                    (b + e) * 0.5 * 30.0 / 60.0
                }
                None => -0.5,
            }
        };
        let anim0 = r.anim as usize;
        params.ataques.plazo[i] = if r.partes >= 2 {
            let largo = unsafe { a.abrir_capa(anim0, 2) }.map(|m| m.longitud).unwrap_or(0.0);
            [largo * 30.0 / 60.0 / ritmo, mitad_ventana(anim0 + 2)]
        } else {
            [mitad_ventana(anim0), 0.0]
        };
        // en décimas de actualización, para el registro
        let (mut b1, mut b2, mut b3) = ([0u8; 24], [0u8; 24], [0u8; 24]);
        registro::linea(&[b"  plazo de la fila ", registro::num(0x70 + i as i64, &mut b1), b" (decimas): ",
            registro::num((params.ataques.plazo[i][0] * 10.0) as i64, &mut b2), b" + ",
            registro::num((params.ataques.plazo[i][1] * 10.0) as i64, &mut b3)]);
    }
}

/// Clases de partes de los modelos (graficos/partes.rs), de `assets/clases_modelo.bin`.
static mut CLASES: partes::Clases = partes::Clases::nuevo();

/// Lee `assets/clases_modelo.bin` (export_psp_clase_modelo.py) una vez al arrancar.
#[inline(never)]
fn cargar_clases() -> bool {
    let mut b = [0u8; 1024];
    unsafe {
        let fd = crate::lector::abrir(b"assets/clases_modelo.bin\0".as_ptr(), sys::IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return false;
        }
        let n = crate::lector::leer(fd, b.as_mut_ptr() as *mut core::ffi::c_void, b.len() as u32);
        crate::lector::cerrar(fd);
        n > 0 && (*(&raw mut CLASES)).leer(&b[..n as usize])
    }
}

/// Tamaño del cuerpo de cada modelo (unidades del juego), de `assets/alturas.bin` (export_psp_alturas.py): BtlObj
/// +0xFF4, lo que devuelve BtlCharApi_GetHeight (src/battle/btl_capi_a.c:87). Sin el archivo (todo 0) se usa la altura
/// de la malla que lleva el modelo.
static mut ALTURAS: [f32; 170 * 8] = [0.0; 170 * 8];

/// Lee `assets/alturas.bin` ('ALTU' v1, 170 personajes, 8 modelos) una vez al arrancar.
#[inline(never)]
fn cargar_alturas() -> bool {
    unsafe {
        let fd = crate::lector::abrir(b"assets/alturas.bin\0".as_ptr(), sys::IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return false;
        }
        let mut c = [0u32; 4];
        let n = crate::lector::leer(fd, c.as_mut_ptr() as *mut core::ffi::c_void, 16);
        let largo = core::mem::size_of_val(&*(&raw const ALTURAS)) as u32;
        let bien = n == 16 && c == [u32::from_le_bytes(*b"ALTU"), 1, 170, 8]
            && crate::lector::leer(fd, &raw mut ALTURAS as *mut core::ffi::c_void, largo) == largo as i32;
        crate::lector::cerrar(fd);
        if !bien {
            *(&raw mut ALTURAS) = [0.0; 170 * 8];
        }
        bien
    }
}

/// El modelo recién cargado (`n`: traje, + 4 dañado) con la clase de partes de su personaje y el tamaño de su cuerpo.
#[inline(never)]
fn con_clase(m: Option<modelo::Cargado>, chara: u32, n: u32) -> Option<modelo::Cargado> {
    m.map(|mut c| {
        let h = unsafe { (*(&raw const ALTURAS)).get((chara * 8 + n.min(7)) as usize).copied().unwrap_or(0.0) };
        if h > 0.0 && h < 1000.0 {
            c.altura = h * 0.1;
        }
        c.clase = unsafe { (*(&raw const CLASES)).de(chara) };
        c
    })
}

/// Chispas de los golpes cuerpo a cuerpo (combate/chispa.rs) pedidas en los pasos de 60 Hz; las vacía en IMPACTOS el
/// paso de 30 Hz de los efectos.
static mut CHISPAS: chispa::Cola = chispa::Cola::nueva();

/// BtlFx_SpawnClashFlash (bits 0x2C, escala 3, y 0x2D, escala 6): los impactos 6 y 0xD a medio camino entre los dos. Devuelve el punto.
#[inline(never)]
fn destello_de_choque(cabezas: [[f32; 3]; 2], yaw: f32, escala: f32) -> [f32; 3] {
    let p = [0, 1, 2].map(|i| (cabezas[0][i] + cabezas[1][i]) * 0.5);
    let dir = [batalla::sin(yaw), 0.0, -batalla::cos(yaw)];
    for id in [6, 0xD] {
        unsafe { (*(&raw mut CHISPAS)).poner(impacto::Peticion { escala, ..chispa::peticion(id, p, dir) }) };
    }
    p
}

/// BtlChar_SpawnHitFx de un golpe cuerpo a cuerpo que llegó a BtlHit_ApplyHit / ApplyGuard (`res`): elige el impacto y
/// su punto y lo deja en CHISPAS. El atacante: registro `r`, su movimiento `mov` en el fotograma `f` (evento de golpe),
/// sus pies `pos`, cómo está dibujado `col` (`rival` = el modelo del rival) y su altura; `defensor`: los pies del otro.
#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn pedir_chispa(r: &batalla::AtkRec, res: chispa::Resultado, mov: Option<&anim::Movimiento>, f: f32, pos: [f32; 3],
    col: &contacto::Colocacion, rival: bool, altura: f32, defensor: [f32; 3]) {
    // (el sonido del golpe, con BtlChar_FrameMod(2), lo pone `suena_golpe`)
    let Some((id, _)) = chispa::tipo(r, res, 0, con_arma(rival as usize)) else { return };
    let nodo = mov.and_then(|m| anim::evento_arg(m, 1, f)).and_then(chispa::bit_de_evento).and_then(|b| {
        let n = anim::mascara_a_nodo(b);
        if rival { anim::nodo_pos_rival(n) } else { anim::nodo_pos(n) }
    });
    let a = chispa::Atacante { pos, yaw: col.yaw, altura, nodo: nodo.map(|q| contacto::al_mundo(col, q)) };
    let d = chispa::Defensor { pos: defensor, radio: colision::RADIO_CUERPO };
    if let Some(p) = chispa::punto(r, &a, &d) {
        let mut q = chispa::peticion(id, p, chispa::direccion(r, col.yaw));
        q.escala = impacto::escala_de(altura * 10.0, id);
        unsafe { (*(&raw mut CHISPAS)).poner(q) };
    }
}

// ---------------------------------------------------------------- sonidos del combate (combate/sonidos.rs)

static mut SONIDOS: sonidos::Sonidos = sonidos::Sonidos::nuevo();

fn son() -> &'static mut sonidos::Sonidos {
    unsafe { &mut *(&raw mut SONIDOS) }
}

/// El mezclador como salida de los sonidos del combate.
struct AlMezclador;

impl sonidos::Salida for AlMezclador {
    fn tocar(&mut self, mascara: u32, id: i32, vol: i32, pan: i32) -> i32 {
        mezclador::tocar_ex(mascara, id, vol, pan, 0)
    }
    fn parar(&mut self, asa: i32) {
        mezclador::parar_asa(asa);
    }
    fn es_bucle(&self, mascara: u32, id: i32) -> bool {
        id >= 0 && mezclador::es_bucle(mascara, id as usize)
    }
    fn cinta(&mut self, reproductor: usize, archivo: i32, vol: i32, pan: i32) {
        mezclador::tocar_efecto_largo(reproductor, archivo, vol, pan);
    }
    fn frase(&mut self, lado: usize, frase: i32, vol: i32, pan: i32) {
        mezclador::tocar_voz(lado, frase, vol, pan);
    }
    fn callar(&mut self, lado: usize) {
        mezclador::callar_voz(lado);
    }
}

/// Lo que está cargado para el sonido del combate y la animación vista de cada lado (para sus eventos).
struct SonCarga {
    chara: [u32; 2],
    comun: bool,
    /// Los efectos largos, abiertos (se cierran con `soltar_sonido_combate`).
    largos: bool,
    en_combate: bool,
    visto: [(u32, usize, f32); 2],
    /// `Batalla::ya_toco` de la actualización anterior: los efectos van antes que los golpes.
    toco: [bool; 2],
    /// Hay una actualización pedida y sin tocar.
    pendiente: bool,
    /// El fondo del escenario: el que suena y su volumen.
    ambiente: Option<(u32, i32)>,
    fondo: ambiente::Ambiente,
}

static mut SON_CARGA: SonCarga =
    SonCarga { chara: [u32::MAX; 2], comun: false, largos: false, en_combate: false, visto: [(u32::MAX, 0, 0.0); 2],
        toco: [false; 2], pendiente: false, ambiente: None, fondo: ambiente::Ambiente::nuevo() };

/// Los bancos y los paquetes de este combate (battle_load.c:499): el común de combate, el del escenario, y el banco y
/// las frases de cada luchador. Solo lee lo que cambia; al transformarse, lo de la forma nueva.
#[inline(never)]
fn cargar_sonido_combate(charas: [u32; 2]) {
    let c = unsafe { &mut *(&raw mut SON_CARGA) };
    let mut largos = true;
    if !c.largos {
        c.largos = true;
        largos = mezclador::abrir_efectos_largos();
    }
    if !c.comun {
        c.comun = true;
        let mut t = [0u8; sonidos::VOCES * 8];
        let voces = leer_trozo_en(b"assets/comun_voces.bin\0", &mut t) && son().poner_tabla(&t);
        let banco = mezclador::cargar_banco(4, b"assets/snd_14a.bin\0");
        let si = |b: bool| if b { b"si" as &[u8] } else { b"no" };
        registro::linea(&[b"sonido del combate: banco ", si(banco), b", voces ", si(voces), b", efectos largos ", si(largos)]);
    }
    for l in 0..2 {
        if c.chara[l] != charas[l] {
            c.chara[l] = charas[l];
            let (banco, frases) = (mezclador::abrir_banco_voz(l, charas[l]), mezclador::abrir_voces(l, charas[l]));
            // las pistas de labios de sus frases, en el mismo idioma
            let mut leer = |o: usize, d: &mut [u8]| unsafe { leer_trozo(b"assets/charlas.bin\0", o, d) };
            unsafe { (*(&raw mut charlas::LABIOS))[l].cargar(&mut leer, charas[l], mezclador::en_japones()) };
            if !banco || !frases {
                let mut b = [0u8; 24];
                registro::linea(&[b"sonido: faltan voces del personaje ", registro::num(charas[l] as i64, &mut b)]);
            }
        }
    }
}

/// La entrada de cada luchador para el otro en `assets/charlas.bin`.
#[inline(never)]
fn tablas_charla(charas: [u32; 2]) -> [charlas::Entrada; 2] {
    let mut leer = |o: usize, d: &mut [u8]| unsafe { leer_trozo(b"assets/charlas.bin\0", o, d) };
    [0, 1].map(|l| charlas::leer_entrada(&mut leer, charas[l], charas[1 - l]).unwrap_or(charlas::SIN_TABLA))
}

/// Voice_PlayChara de una entrada o del final, con su pista de labios. Falso si no hay voces de ese personaje.
#[inline(never)]
fn decir(lado: usize, charas: [u32; 2], frase: u8, japones: bool) -> bool {
    cargar_sonido_combate(charas);
    let mut leer = |o: usize, d: &mut [u8]| unsafe { leer_trozo(b"assets/charlas.bin\0", o, d) };
    let pista = charlas::leer_pista(&mut leer, charas[lado & 1], frase, japones);
    unsafe { (*(&raw mut cara::CHARLAS))[lado & 1] = pista.unwrap_or(charlas::Pista::NINGUNA) };
    cara::cara(lado).frase(cara::FRASE_CHARLA);
    mezclador::tocar_voz(lado, frase as i32, 0x80, 0)
}

/// La clave `i` de la pista de labios `n` de un lado (animacion/cara.rs).
fn labio(lado: usize, c: Option<&modelo::Cargado>, n: usize, i: usize) -> Option<(f32, bool)> {
    if n == cara::FRASE_CHARLA {
        return cara::clave_charla(lado, i);
    }
    // las de las técnicas (0x53..0x5C), en el idioma que suena: las del modelo son siempre las inglesas
    let l = unsafe { &(*(&raw const charlas::LABIOS))[lado & 1] };
    if n < cara::FRASES && l.vale() { l.clave(0x53 + n, i) } else { c?.labio(n, i) }
}

/// Lee `b.len()` bytes del principio de un archivo.
fn leer_trozo_en(ruta: &[u8], b: &mut [u8]) -> bool {
    unsafe { leer_trozo(ruta, 0, b) }
}

/// BtlHit_ApplyHit / ApplyGuard y BtlChar_SpawnHitFx: la voz del que recibe el golpe y el sonido que pone el atacante.
#[inline(never)]
fn suena_golpe(atacante: usize, r: &batalla::AtkRec, defensor: &rival::Rival) {
    let Some(res) = defensor.efecto_golpe else { return };
    let s = son();
    let voz = if res == chispa::Resultado::Golpe { defensor.voz_golpe } else { None };
    if res == chispa::Resultado::Guardia(7) {
        s.voz(sonidos::Fase::Golpe, 1 - atacante, 0x12);
        testigo::suceso(1 - atacante, 0x43);
    }
    if res == chispa::Resultado::Guardia(5) {
        s.guardia_rota(1 - atacante);
        testigo::suceso(atacante, 0x57);
    }
    let id = chispa::sonido(r, res, s.modulo(2), con_arma(atacante));
    s.golpe(atacante, voz, id);
}

/// BtlHit_ResolveTrades con la misma prioridad: bit de efecto 0x22 en los dos, cada uno con su chispa y su sonido.
/// Los modos de batalla sin menú del resultado (PauseMenu_GetMenu(1)): con qué se dejan cuando han acabado. El 7, la demostración, sin
/// siquiera el K.O. (BtlSeqFight_Update) o en cuanto se pulsa START; el 5 y el 6, sin la pose, y el 6 vuelve a empezar tras un Ring Out
/// (BtlSeq_Update); del 2 al 4, detrás de la pose.
#[inline(never)]
#[inline(never)]
fn sale_solo(modo: u8, a: &asalto::Asalto, start: bool, reloj: &reglas::Reloj) -> Option<menu_batalla::Sale> {
    use asalto::Estado;
    let sin_pose = matches!(a.estado, Estado::Pose | Estado::Resultado);
    match modo {
        // the title demo (45 s) fades away during its last two seconds, instead of stopping on "Time Up"
        7 if start || (1..=2).contains(&reloj.queda()) || a.estado != Estado::Combate => Some(menu_batalla::Sale::Fin),
        6 if sin_pose && a.motivo == asalto::RING => Some(menu_batalla::Sale::OtraVez),
        5 | 6 if sin_pose => Some(menu_batalla::Sale::Fin),
        2..=4 if a.resultado() => Some(menu_batalla::Sale::Fin),
        _ => None,
    }
}

const PILOTO_NADIE: (u32, usize, i32) = (u32::MAX, 0, 0);

/// El mando que pone la IA del luchador 1 (`cpu::Piloto`). `ahora`: su personaje, su sitio en el equipo y el nivel; si no son los de
/// `antes` (empieza la pelea, un relevo o una transformación), su IA empieza otra vez (BtlAiMgr_ResetSide).
#[inline(never)]
fn mando_piloto(antes: &mut (u32, usize, i32), ahora: (u32, usize, i32), tipo: i32, bat: &mut batalla::Batalla, cpu: &cpu::Cpu,
    riv: &rival::Rival, params: &batalla::Params) -> batalla::Entrada {
    let Some(p) = cpu::piloto() else { return batalla::Entrada::default() };
    if core::mem::replace(antes, ahora) != ahora {
        p.empezar(ahora.0, tipo, bat, cpu, riv, params, params_riv());
    }
    p.paso(bat, cpu, riv, params, params_riv())
}

#[inline(never)]
fn chispas_cruzadas(g: [&batalla::Golpe; 2], bat: &batalla::Batalla, otro: &batalla::Batalla, riv: &rival::Rival,
                    params: &batalla::Params, mov: Option<&anim::Movimiento>, rmov: Option<&anim::Movimiento>) {
    const RES: chispa::Resultado = chispa::Resultado::Guardia(1);
    if let Some(r) = params.registro(g[0].id) {
        let col = contacto::Colocacion { pos: bat.pos, yaw: bat.yaw, inclinacion: 0.0 };
        pedir_chispa(&r, RES, mov, bat.f, bat.pos, &col, false, bat.altura, riv.pos);
        son().golpe(0, None, chispa::sonido(&r, RES, son().modulo(2), con_arma(0)));
    }
    if let Some(r) = params_riv().registro(g[1].id) {
        let col = contacto::Colocacion { pos: riv.pos_dibujo(), yaw: riv.yaw, inclinacion: riv.inclinacion };
        pedir_chispa(&r, RES, rmov, otro.f, riv.pos, &col, true, otro.altura, bat.pos);
        son().golpe(1, None, chispa::sonido(&r, RES, son().modulo(2), con_arma(1)));
    }
}

/// Lo que marca el mando, con el reparto de botones del menú. `choca`: la acción de choque del que lo lleva; `actualiza`: en este
/// paso cae la actualización del juego.
#[inline(never)]
fn entrada_de_mando(b: CtrlButtons, nuevo: CtrlButtons, pad: &SceCtrlData, reglas: &reglas::Reglas, choca: u16,
    choque_b: &mut choque_boton::ChoqueBoton, actualiza: bool) -> batalla::Entrada {
    // los cuatro botones frontales, con el reparto del menú (Options > Controller, SaveData.key)
    let boton = |accion: u8| [CtrlButtons::CIRCLE, CtrlButtons::CROSS, CtrlButtons::SQUARE, CtrlButtons::TRIANGLE][reglas.boton(accion)];
    // los choques con □ (ajustes de PSP): el botón deja de ser botón mientras duran
    let mut b = b;
    // (en los cruces 0xFB y 0xFC no se gira el stick: piden un botón, que puede ser □)
    let en_choque = reglas.choque_boton && matches!(choca, 0xFA | 0x130..=0x132);
    let real = (eje(pad.lx), eje(pad.ly));
    let stick = if reglas.choque_boton {
        choque_b.paso(en_choque, b.contains(CtrlButtons::SQUARE), actualiza)
    } else {
        choque_b.girar(matches!(choca, 0xFA | 0x130..=0x132), real.0, real.1, actualiza)
    }
    .unwrap_or(real);
    if en_choque {
        b -= CtrlButtons::SQUARE;
    }
    // SELECT con la cruceta de lado es el SELECT de la PS2 (la distancia de la cámara), y entonces no es R3
    let lados = CtrlButtons::LEFT | CtrlButtons::RIGHT;
    let con_select = b.contains(CtrlButtons::SELECT);
    let camara_p = con_select && nuevo.intersects(lados);
    let (transformar_p, fusion_p) = toque_r3(con_select && !b.contains(CtrlButtons::LTRIGGER), con_select && b.intersects(lados));
    batalla::Entrada {
        sx: stick.0,
        sy: stick.1,
        dash: b.contains(boton(reglas::IMPULSO)),
        guardia: b.contains(boton(reglas::GUARDIA)),
        carga: b.contains(CtrlButtons::LTRIGGER),
        subir: b.contains(CtrlButtons::UP),
        bajar: b.contains(CtrlButtons::DOWN),
        rush: b.contains(boton(reglas::PELEA)),
        blast: b.contains(boton(reglas::KI)),
        blast_p: nuevo.contains(boton(reglas::KI)),
        fijar_p: nuevo.contains(CtrlButtons::RTRIGGER),
        transformar_p,
        fusion_p,
        relevo_p: nuevo.contains(CtrlButtons::SELECT) && b.contains(CtrlButtons::LTRIGGER),
        miembro: if con_select { 0 } else { nuevo.contains(CtrlButtons::RIGHT) as i8 - nuevo.contains(CtrlButtons::LEFT) as i8 },
        camara_p,
    }
}

/// El azar de los efectos, de la semilla de la pelea. El de los disparos que golpean va aparte del de las partículas.
#[inline(never)]
fn sembrar_efectos(s: u32) {
    unsafe {
        (*(&raw mut PARTES)).sembrar(s);
        (*(&raw mut RANURAS)).sembrar(s);
        (*(&raw mut RANURAS_R)).sembrar(!s);
    }
}

/// Una cuenta que sale igual en las dos consolas y al ver la repetición.
#[inline(never)]
fn al_azar(n_cuadro: u64) -> u32 {
    let r = repeticion::rep();
    if red::activa() {
        red::n()
    } else if r.modo != repeticion::Modo::Nada {
        r.n
    } else {
        n_cuadro as u32
    }
}

/// BtlReplay_Rewind, y todo el azar de la pelea a partir de una sola semilla: la que se grabó, o una nueva. Con un guion de prueba,
/// siempre la misma.
#[inline(never)]
fn empieza_la_repeticion(cabe: bool, prueba: bool, azar: u32, bat: &mut batalla::Batalla, cpu: &mut cpu::Cpu) -> u32 {
    if red::activa() {
        repeticion::rep().empezar(false, 0, 0);
        // las dos consolas pueden venir de peleas distintas
        destructibles::sembrar(azar.wrapping_mul(0x27D4_EB2F));
        sembrar_efectos(azar);
        return azar;
    }
    let azar = repeticion::rep().empezar(cabe, if cabe { red::programa() } else { 0 }, if prueba { 0x2F6B } else { azar });
    if cabe || !prueba {
        bat.sembrar(azar.wrapping_mul(0x9E37_79B9));
        cpu.b.sembrar(azar.wrapping_mul(0x85EB_CA6B));
        destructibles::sembrar(azar.wrapping_mul(0x27D4_EB2F));
        sembrar_efectos(azar);
    }
    azar
}

/// BtlReplay_Record / BtlReplay_Play: lo que llega a los luchadores en este paso es lo que se graba, o lo que se grabó.
#[inline(never)]
fn paso_de_la_repeticion(e: batalla::Entrada, bat: &mut batalla::Batalla, cpu: &mut cpu::Cpu, riv: &rival::Rival, asalto: &mut asalto::Asalto)
    -> batalla::Entrada {
    let l = repeticion::Lectura { modelo: bat.tr_listo, ropa: bat.ropa_lista };
    let r = {
        let (b, c) = (&*bat, &*cpu);
        repeticion::rep().paso(e, l, || suma_de_la_pelea(b, c, riv))
    };
    let Some((e, l)) = r else {
        // BTL_REPLAY_END con la pelea sin acabar (se llenó al grabarla): BTL_RESULT_OTHER, sin ganador
        asalto.acaba(None, 0x4_0000);
        return batalla::Entrada::default();
    };
    (bat.tr_listo, cpu.b.tr_listo) = (l.modelo, l.modelo);
    (bat.relevo.listo, cpu.b.relevo.listo) = (l.modelo, l.modelo);
    (bat.ropa_lista, cpu.b.ropa_lista) = (l.ropa, l.ropa);
    e
}

/// BtlReplay_UpdateViewer: izquierda y derecha cambian de lado, y arriba y abajo lo que se ve del HUD.
#[inline(never)]
fn mirar_la_repeticion(nuevo: CtrlButtons, pausa: bool, cpu: &cpu::Cpu) {
    let r = repeticion::rep();
    if r.modo != repeticion::Modo::Ve {
        camara_juego::mirar_del_rival(false, &cpu.b.cam);
        return;
    }
    let n = |b| nuevo.contains(b) as i32;
    r.mirar(n(CtrlButtons::RIGHT) - n(CtrlButtons::LEFT), if pausa { 0 } else { n(CtrlButtons::DOWN) - n(CtrlButtons::UP) });
    camara_juego::mirar_del_rival(r.lado == 1, &cpu.b.cam);
}

/// BtlCam_GetPriorityView: los cortes con prioridad del oponente (sus técnicas, transformaciones, golpes cargados a tope) se ven en toda
/// la pantalla si el jugador no está en uno suyo. `en_choque`: manda la cámara del choque.
#[inline(never)]
fn la_camara_que_se_ve(agresivo: bool, en_choque: bool, bat: &mut batalla::Batalla, cpu: &mut cpu::Cpu, riv: &rival::Rival) {
    // en la consola del luchador 2, al revés: la de siempre es la suya. Y viendo una repetición, la del lado que se mira
    if (cpu.b.humano || camara_juego::vista().is_some()) && !cpu.controla {
        cpu.b.camara_en_reaccion(riv.pos, riv.yaw, bat.pos);
    }
    let suya = !en_choque && if red::yo() == 1 {
        cpu.b.cam.con_prioridad() || !bat.cam.con_prioridad()
    } else {
        agresivo && cpu.controla && cpu.b.cam.con_prioridad() && !bat.cam.con_prioridad()
    };
    let suya = suya && !bat.cam.en_demo();
    let otra = match camara_juego::vista() {
        Some(v) => {
            v.temblar_como(&bat.cam);
            (!suya && !bat.cam.con_prioridad() && !bat.cam.en_demo() && !en_choque).then(|| [v.ojo, v.mira, v.arriba])
        }
        None => None,
    };
    bat.cam.prestar(otra.or_else(|| suya.then(|| [cpu.b.cam.ojo, cpu.b.cam.mira, cpu.b.cam.arriba])));
}

/// Lo que tiene que ser igual en las dos consolas, o al ver la repetición.
#[inline(never)]
fn suma_de_la_pelea(bat: &batalla::Batalla, cpu: &cpu::Cpu, riv: &rival::Rival) -> u32 {
    let s = cpu.b.suma(bat.suma(red::protocolo::Suma::NUEVA));
    riv.pos.iter().fold(s, |s, &x| s.real(x)).mas(riv.salud as u32).mas(cpu.jug.salud as u32).mas(riv.anim as u32).0
}

fn eje(v: u8) -> f32 {
    let x = (v as f32 - 128.0) / 127.0;
    if x.abs() < 0.25 { 0.0 } else { x }
}

/// Lo del mando que miran los menús de la batalla, para enviarlo (red/protocolo.rs): las direcciones y los tres botones.
#[inline(never)]
fn mando_menus(b: CtrlButtons, nuevo: CtrlButtons, pad: &SceCtrlData) -> u32 {
    use red::protocolo::bit;
    let (sx, sy) = (eje(pad.lx), eje(pad.ly));
    let d = (b.contains(CtrlButtons::UP) || sy < -0.5) as u32 | ((b.contains(CtrlButtons::DOWN) || sy > 0.5) as u32) << 1
        | ((b.contains(CtrlButtons::LEFT) || sx < -0.5) as u32) << 2 | ((b.contains(CtrlButtons::RIGHT) || sx > 0.5) as u32) << 3;
    let si = |x: CtrlButtons, v: u32| if nuevo.contains(x) { v } else { 0 };
    d << bit::MENU_DIR | si(CtrlButtons::CROSS, bit::ACEPTA_P) | si(CtrlButtons::TRIANGLE, bit::ATRAS_P) | si(CtrlButtons::START, bit::START_P)
}

fn botones_de_menus(b: u32) -> CtrlButtons {
    use red::protocolo::bit;
    let mut r = CtrlButtons::empty();
    for (v, x) in [(1 << bit::MENU_DIR, CtrlButtons::UP), (2 << bit::MENU_DIR, CtrlButtons::DOWN), (4 << bit::MENU_DIR, CtrlButtons::LEFT),
        (8 << bit::MENU_DIR, CtrlButtons::RIGHT), (bit::ACEPTA_P, CtrlButtons::CROSS), (bit::ATRAS_P, CtrlButtons::TRIANGLE),
        (bit::START_P, CtrlButtons::START)] {
        if b & v != 0 {
            r |= x;
        }
    }
    r
}

/// R3 (SELECT) soltado menos de 13 actualizaciones después de pulsarlo (BtlInput_TestAction, condiciones 99..103), y mantenido
/// justo 12 (104..106). `otra_cosa`: esta pulsación ya no cuenta.
#[inline(never)]
fn toque_r3(pulsado: bool, otra_cosa: bool) -> (bool, bool) {
    use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
    static CUADROS: AtomicU32 = AtomicU32::new(0);
    let n = CUADROS.load(Relaxed);
    CUADROS.store(if otra_cosa { 26 } else if pulsado { n.saturating_add(1) } else { 0 }, Relaxed);
    (!pulsado && n > 0 && n < 26, pulsado && n == 24)
}

/// BtlHit_CheckThrowBreak y la esquiva pagada o automática (BtlColl_TryDodge) ante el golpe de `atacante`.
fn suena_esquiva(e: batalla::Esquiva, atacante: usize) {
    match e {
        batalla::Esquiva::AgarreRoto => son().agarre_roto(atacante, true),
        batalla::Esquiva::AgarreFallido => son().agarre_roto(atacante, false),
        _ => {}
    }
}

fn kb_tipo(p: &batalla::Params, k: u8) -> u8 {
    p.kb_tipos.get(k as usize).map_or(0, |t| t.tipo)
}

/// El golpe de un ki blast del tipo `tipo` (BtlColl_HitByBlast / GuardBlast) en el luchador `victima`.
#[inline(never)]
fn suena_ki_blast(tipo: u8, victima: usize, pos: [f32; 3], parado: bool, inmutable: bool) {
    let s = son();
    s.toca_ki_blast([pos[0], pos[1] + 1.0, pos[2]], tipo, parado);
    if !parado && !inmutable {
        s.voz(sonidos::Fase::Efectos, victima, 0);
    }
}

/// BtlCharApi_HasWeaponOut (btl_capi_a.c:1262): el luchador `l` lleva un arma en la mano, con los flags de su parámetro
/// (0x40 la parte 2, 0x80 la 3) y las partes encendidas de su modelo. Lo apunta `sonidos_combate`.
static mut ARMADOS: [bool; 2] = [false; 2];

fn con_arma(l: usize) -> bool {
    unsafe { ARMADOS[l & 1] }
}

/// Un ki blast del oponente llega al jugador: su golpe, o el de haberlo absorbido.
#[inline(never)]
fn suena_ki_blast_jugador(cpu: &mut cpu::Cpu, k: u8, pos: [f32; 3]) {
    if core::mem::take(&mut cpu.absorbido) {
        son().de(sonidos::Fase::Efectos, 0, sonidos::COMUN, 0x37); // BtlColl_TryAbsorb
    } else {
        suena_ki_blast(kb_tipo(params_riv(), k), 0, pos, cpu.jug.bloqueado, cpu.jug.ni_se_inmuta);
    }
}

/// El golpe de una técnica (BtlColl_PlayHitSound): `clase` del último golpe o de los demás.
#[inline(never)]
fn suena_tecnica(p: &batalla::Params, ranura: u8, fuerte: bool, victima: usize, pos: [f32; 3], parado: bool) {
    let clase = if ranura < 2 {
        p.hab[ranura as usize].sonido
    } else {
        p.tec[(ranura as usize - 2).min(2)].sonido_golpe[fuerte as usize] as u8
    };
    son().toca_tecnica(Some([pos[0], pos[1] + 1.0, pos[2]]), clase, (!parado).then_some(victima));
}

/// BtlAct_Action01: si la animación de una entrada carga ki en el fotograma `f` (del evento 0x200 al 0x400), y si suelta el estallido al pasar por
/// el 0x400. Fuera del bucle principal, que está al límite del salto de MIPS.
#[inline(never)]
fn carga_posando(m: &anim::Movimiento, f0: f32, f: f32) -> (bool, bool) {
    if !matches!(m.id, 0x180 | 0x181) {
        return (false, false);
    }
    let e = |b| anim::evento(m, b).map(|x| x.0);
    (e(0x200).is_some_and(|a| a < f) && e(0x400).is_none_or(|b| f <= b), e(0x400).is_some_and(|b| f0 < b && b <= f))
}

/// Lo mismo en una escena de la historia: lo manda su guion.
#[inline(never)]
fn carga_de_la_escena(g: &mut guia::Guia, carga: &mut [bool; 2], estalla: &mut [bool; 2]) {
    for l in 0..2 {
        carga[l] |= g.carga[l];
        estalla[l] |= core::mem::take(&mut g.estalla[l]);
    }
}

/// Una actualización de 30 Hz de los sonidos: lo que piden los dos luchadores y lo que ha quedado pedido, a la cámara.
#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn sonidos_combate(bat: &mut batalla::Batalla, cpu: &mut cpu::Cpu, riv: &rival::Rival, params: &batalla::Params,
    mov: [Option<&anim::Movimiento>; 2], choque: (u8, i32, i32), charas: [u32; 2], esc: u32, posa: [[bool; 2]; 2]) {
    let c = unsafe { &mut *(&raw mut SON_CARGA) };
    if !c.en_combate {
        c.en_combate = true;
        c.visto = [(u32::MAX, 0, 0.0); 2];
        c.pendiente = false;
        son().empezar();
    }
    cargar_sonido_combate(charas);
    fondo_del_escenario(c, esc, bat.cam.ojo);
    let s = son();
    s.cuadro = bat.cuadro();
    let pr = params_riv();
    let suya = riv.accion == rival::RAccion::Luchando;
    for l in 0..2 {
        let (b, p) = if l == 0 { (&*bat, params) } else { (&cpu.b, pr) };
        // con una reacción en curso manda su máquina (la del jugador, `cpu.jug`)
        let reac = if l == 0 { bat.accion == batalla::Accion::Reaccion } else { !suya };
        let mut v = if reac {
            let Some(v) = (if l == 0 { &cpu.jug } else { riv }).vista_sonido() else { continue };
            sonidos::Vista { unk0: p.unk0 as u32, flags: p.flags, tamano: p.unk2, ..v }
        } else {
            b.vista_sonido(p)
        };
        (v.posa_carga, v.posa_estallido) = (posa[0][l], posa[1][l]);
        v.ya_toco = core::mem::replace(&mut c.toco[l], !reac && b.ya_toco());
        v.recibe = anim::flags_anim(if l == 0 { bat.anim } else { riv.anim }) & 0x10 != 0;
        let partes = unsafe { (*(&raw const modelo::PARTES))[l] };
        let tiene = |bit: u32, parte: u32| p.flags as u32 & bit != 0
            && partes & (partes::VISIBLE | parte) == partes::VISIBLE | parte;
        v.arma = tiene(0x40, partes::PARTE2) || tiene(0x80, partes::PARTE3);
        unsafe { (*(&raw mut ARMADOS))[l] = v.arma };
        let (f, largo, pos) = if l == 0 { (bat.f, bat.largo, bat.pos) } else { (riv.f, riv.largo, riv.pos_dibujo()) };
        let vida = if l == 0 { &cpu.jug } else { riv };
        v.muerto = vida.ko();
        v.rota = bat.ropa_rota[1 - l] || cpu.b.ropa_rota[l];
        v.de_cara = batalla::ang(bat.yaw - riv.yaw).abs() > core::f32::consts::FRAC_PI_2;
        v.anim = if l == 0 { bat.anim } else { riv.anim } as u16;
        v.congelado |= if l == 0 { bat.congelado } else { riv.congelado };
        let largo = largo.max(1.0);
        v.avance = (f / largo).min(1.0);
        if let Some(m) = mov[l] {
            // los eventos en (antes, ahora]; una animación nueva, desde antes del fotograma 0; un bucle que ha dado la
            // vuelta, también lo que quedaba
            let ant = c.visto[l];
            let nueva = ant.0 != v.anim_n || ant.1 != m.id;
            let f0 = if nueva { -2.0 } else { ant.2 };
            let bits = |a: f32, b: f32| anim::atributos(m, a, b) as u64 | (anim::atributos_alto(m, a, b) as u64) << 32;
            v.eventos = if f < f0 { bits(f0, f32::MAX) | bits(-2.0, f) } else { bits(f0, f) };
            v.antes = if f < f0 || nueva { 0.0 } else { (f0 / largo).min(1.0) };
            c.visto[l] = (v.anim_n, m.id, f);
            if let Some(r) = if reac { None } else { b.chispa_de_evento(p, if f < f0 { -2.0 } else { f0 }, f) } {
                let col = contacto::Colocacion { pos, yaw: b.yaw, inclinacion: 0.0 };
                let otro = if l == 0 { riv.pos } else { bat.pos };
                pedir_chispa(&r, chispa::Resultado::Evento, Some(m), f, b.pos, &col, l == 1, b.altura, otro);
                s.golpe(l, None, chispa::sonido(&r, chispa::Resultado::Evento, s.modulo(2), con_arma(l)));
            }
        }
        v.cuerpo = [pos[0], pos[1] + 1.0, pos[2]];
        v.cabeza = [pos[0], pos[1] + 1.6, pos[2]];
        s.mirar(l, v);
        // el relevo de un equipo (combate/relevo.rs)
        let r = if l == 0 { &mut bat.relevo.pide } else { &mut cpu.b.relevo.pide };
        let (comun, voz) = (core::mem::take(&mut r.comun), core::mem::take(&mut r.voz));
        if comun != 0 {
            s.de(sonidos::Fase::Accion, l, sonidos::COMUN, comun as i32);
        }
        if voz != 0 {
            s.voz(sonidos::Fase::Accion, l, voz as i32);
        }
    }
    s.choque(choque.0, choque.1, choque.2);
    c.pendiente = true;
}

/// BtlCharSnd_PlayRequests, al final de la actualización: tras la pasada de golpes de los efectos, que aquí corre al
/// empezar la siguiente (`golpes_de_efectos`).
#[inline(never)]
fn sonidos_tocar(bat: &mut batalla::Batalla, cpu: &mut cpu::Cpu, riv: &rival::Rival, params: &batalla::Params,
    guion: Option<&guion::Guion>) {
    if !core::mem::take(unsafe { &mut (*(&raw mut SON_CARGA)).pendiente }) {
        return;
    }
    let s = son();
    let pr = params_riv();
    // los ki blasts desviados, devueltos o contra el escenario
    for (l, b) in [&mut *bat, &mut cpu.b].into_iter().enumerate() {
        if let Some(n) = b.efe.son_hab.take() {
            s.habilidad(l, b.ranura_fx(), n);
        }
    }
    let hechos = [&mut bat.son_kb, &mut cpu.b.son_kb].map(|x| core::mem::replace(x, [None; 4]));
    for (l, h) in hechos.into_iter().enumerate().flat_map(|(l, h)| h.into_iter().map(move |h| (l, h))) {
        let p = if l == 0 { params } else { pr };
        let tipo = |k: u8| p.kb_tipos.get(k as usize).map_or(0, |t| t.tipo);
        match h {
            Some(batalla::SonKb::Gira { kb, devuelto, rival, rebota }) => {
                let q = if rival { 1 - l } else { l };
                s.desvia(q, tipo(kb), devuelto, !rebota);
                // petición 0x2E (BtlColl_TryDeflect / TryReflect): el impacto 0xB en su nodo 0x11, hacia donde venía el disparo
                if !rebota {
                    pedir_destello(0xB, 0x11, &colocados(bat, riv)[q], q == 1, [bat.altura, riv_altura(bat)][q]);
                }
            }
            Some(batalla::SonKb::Pared { kb, pos }) => s.toca_ki_blast(pos, tipo(kb), true),
            Some(batalla::SonKb::ParedTec { ranura, pos }) => {
                let clase = if ranura < 2 {
                    p.hab[ranura as usize].sonido
                } else {
                    p.tec[(ranura as usize - 2).min(2)].sonido_golpe[1] as u8
                };
                s.toca_tecnica(Some(pos), clase, None);
            }
            None => {}
        }
    }
    let (o, m) = (bat.cam.ojo, bat.cam.mira);
    let oido = sonidos::Oido { pos: o, frente: [m[0] - o[0], m[1] - o[1], m[2] - o[2]] };
    s.tocar(&mut AlMezclador, &oido);
    // los golpes de la actualización siguiente piden su sonido antes que `sonidos_combate`
    s.cuadro = s.cuadro.wrapping_add(1);
    if let Some(g) = guion.filter(|g| g.t >= 0 && g.t < g.largo) {
        guion::trazar_sonidos(g.t, &s.tocadas);
    }
    for l in 0..2 {
        match s.boca[l].take() {
            // las frases de las habilidades (ranuras 0 y 1): `eventos_cara` solo lleva las de los ataques especiales
            Some(sonidos::Boca::Frase(n @ 0x53..=0x56)) => cara::cara(l).frase(n as usize - 0x53),
            Some(sonidos::Boca::Frase(0x57..=0x5C)) | None => {}
            // BtlChar_PlayVoice de una frase: BtlObj_SetSubState(2, línea), sus labios; sin pista la boca no cambia
            Some(sonidos::Boca::Frase(n)) if unsafe { (*(&raw const charlas::LABIOS))[l].vale() } => {
                let p = unsafe { (*(&raw const charlas::LABIOS))[l].pista(n as usize) };
                if p.n > 0 {
                    unsafe { (*(&raw mut cara::CHARLAS))[l] = p };
                    cara::cara(l).frase(cara::FRASE_CHARLA);
                }
            }
            Some(_) => cara::cara(l).grito(),
        }
    }
}

/// Bgm_Play(Battle_GetBgm() + 0x10B16) al empezar el combate (battle_work.c:61): la elegida en el menú o, con la del
/// título puesta, una al azar de las nueve de combate (8 + Rand_Range(9), menu_k_f.c:970).
#[inline(never)]
fn musica_combate(elegida: usize, cuantas: usize) {
    let n = if elegida == 0 { 8 + unsafe { sys::sceKernelGetSystemTimeLow() } as usize / 64 % 9 } else { elegida };
    if n < cuantas {
        mezclador::musica_pista(n);
    }
}

/// StgAmb_Start al cambiar de escenario y StgAmb_Update en cada actualización (sonido/ambiente.rs).
#[inline(never)]
fn fondo_del_escenario(c: &mut SonCarga, esc: u32, ojo: [f32; 3]) {
    if c.ambiente.is_none_or(|a| a.0 != esc) {
        mezclador::ambiente(ambiente::PISTA + esc as usize);
        c.fondo.empezar(esc, unsafe { sys::sceKernelGetSystemTimeLow() });
        c.ambiente = Some((esc, -1));
    }
    let (vol, trueno) = c.fondo.paso([ojo[0] * 10.0, -ojo[1] * 10.0, -ojo[2] * 10.0]);
    if c.ambiente != Some((esc, vol)) {
        mezclador::volumen_ambiente(vol);
        c.ambiente = Some((esc, vol));
    }
    if let Some(t) = trueno {
        mezclador::tocar_ex(8, 10, t.vol, t.pan, 0);
    }
}

/// Antes de cargar un mapa: cierra los archivos del sonido del combate y del fondo, que con los siete del mapa pasarían de los 10 que
/// admite la PSP real. La siguiente actualización del combate los vuelve a abrir.
#[inline(never)]
fn soltar_sonido_combate() {
    let c = unsafe { &mut *(&raw mut SON_CARGA) };
    if core::mem::take(&mut c.largos) {
        mezclador::soltar_archivos();
        mezclador::parar_ambiente();
        c.chara = [u32::MAX; 2];
        c.ambiente = None;
    }
}

/// Fuera del combate: calla lo que sonara y vuelve la música del título.
fn sonidos_fuera() {
    let c = unsafe { &mut *(&raw mut SON_CARGA) };
    if core::mem::take(&mut c.en_combate) {
        son().callar(&mut AlMezclador);
        mezclador::parar_ambiente();
        c.ambiente = None;
        mezclador::parar_bancos(4 | 8 | 0x10 | 0x20);
        mezclador::parar_efectos_largos();
        mezclador::musica_pista(0);
    }
}

fn riv_altura(bat: &batalla::Batalla) -> f32 {
    bat.opp_altura.unwrap_or(bat.altura)
}

/// Petición 0x20 (chispa::guardia_rota) del defensor cuya guardia se rompe (`rival` = el modelo del rival).
fn pedir_guardia_rota(col: &contacto::Colocacion, rival: bool, altura: f32) {
    pedir_destello(0xE, 0x2E, col, rival, altura);
}

/// EftImpact_SpawnHit de un luchador en uno de sus nodos.
fn pedir_destello(id: i32, n: u32, col: &contacto::Colocacion, rival: bool, altura: f32) {
    if let Some(q) = if rival { anim::nodo_pos_rival(n) } else { anim::nodo_pos(n) } {
        unsafe { (*(&raw mut CHISPAS)).poner(chispa::destello(id, contacto::al_mundo(col, q), col.yaw, altura, None)) };
    }
}

fn colocados(bat: &batalla::Batalla, riv: &rival::Rival) -> [contacto::Colocacion; 2] {
    [contacto::Colocacion { pos: bat.pos, yaw: bat.yaw, inclinacion: 0.0 },
        contacto::Colocacion { pos: riv.pos_dibujo(), yaw: riv.yaw, inclinacion: riv.inclinacion }]
}

/// El principio de la onda 0x42 (petición 0x2B, btl_act_c.c:1255): el impacto 0xD en el nodo 0x10.
#[inline(never)]
fn destellos_de_accion(bat: &batalla::Batalla, cpu: &cpu::Cpu, riv: &rival::Rival) {
    static mut ANTES: [bool; 2] = [false; 2];
    let antes = unsafe { &mut *(&raw mut ANTES) };
    let onda = [bat.accion == batalla::Accion::Onda42, cpu.controla && cpu.b.accion == batalla::Accion::Onda42];
    for l in 0..2 {
        if onda[l] && !antes[l] {
            pedir_destello(0xD, 0x10, &colocados(bat, riv)[l], l == 1, [bat.altura, cpu.b.altura][l]);
        }
    }
    *antes = onda;
}

/// Punto medio de dos nodos del último modelo dibujado (anim::nodo_pos), en metros del port: (x, -y, -z) × 0.1.
fn medio_nodos(a: u32, b: u32, rival: bool) -> Option<[f32; 3]> {
    let n = |i| if rival { anim::nodo_pos_rival(i) } else { anim::nodo_pos(i) };
    let (p, q) = (n(a)?, n(b)?);
    Some([(p[0] + q[0]) * 0.05, -(p[1] + q[1]) * 0.05, -(p[2] + q[2]) * 0.05])
}

/// En un cuadro de dos pasos, la pose que se habría dibujado entre uno y otro. La pelea lee sus nodos (el pecho que choca con el
/// escenario, la cabeza, la pelvis que sigue la cámara): sin esto el segundo paso leía los de la actualización anterior y a 30 FPS la
/// pelea no era la misma que a 60, ni al ver una repetición ni en dos consolas a distinto ritmo.
#[inline(never)]
unsafe fn pose_entre_pasos(c: [Option<&modelo::Cargado>; 2], m: [Option<&anim::Movimiento>; 2], (fotograma, mov1): (f32, Option<&anim::Movimiento>),
    bat: &batalla::Batalla, cpu: &mut cpu::Cpu, riv: &rival::Rival, pelvis: (&mut Option<[f32; 3]>, &mut Option<[f32; 3]>)) {
    unsafe {
        modelo::RECALCULAR = [true; 2];
        if let Some(r) = c[0] {
            vivo::vivo(1).empezar(distancia(bat.cam.ojo, riv.pos));
            r.poner_pose(m[0], riv.f.min(riv.largo), None, true);
            vivo::vivo(1).terminar(vivo::vivo(0).mirado());
            *pelvis.0 = medio_nodos(3, 3, true);
        }
        if let Some(j) = c[1] {
            vivo::vivo(0).empezar(distancia(bat.cam.ojo, bat.pos));
            j.poner_pose(m[1], fotograma, mov1.map(|x| (x, bat.mix)), false);
            vivo::vivo(0).terminar(vivo::vivo(1).mirado());
            *pelvis.1 = pelvis_en_el_mundo(bat, cpu, m[1], fotograma);
            cpu.pelvis_jug = *pelvis.1;
        }
    }
}

/// La pelvis (3) del jugador, tal como está posado, en el mundo.
#[inline(never)]
fn pelvis_en_el_mundo(bat: &batalla::Batalla, cpu: &cpu::Cpu, mov: Option<&anim::Movimiento>, fotograma: f32) -> Option<[f32; 3]> {
    let raiz_y = if bat.en_secuencia() {
        mov.and_then(|m| anim::raiz(m, fotograma)).map(|r| -r[1] * 0.1).unwrap_or(0.0)
    } else {
        cpu.raiz_victima()
    };
    let (s, co) = unsafe { (psp::math::sinf(bat.yaw), psp::math::cosf(bat.yaw)) };
    medio_nodos(3, 3, false).map(|l| [bat.pos[0] + l[0] * co + l[2] * s, bat.pos[1] - raiz_y + l[1], bat.pos[2] - l[0] * s + l[2] * co])
}

/// Un nodo del modelo dibujado (coordenadas del juego, sin girar) en el mundo del port: inclinación del cuerpo (x),
/// rumbo (y) y posición de los pies.
#[inline(never)]
fn a_mundo(q: [f32; 3], inclina: f32, yaw: f32, pos: [f32; 3]) -> [f32; 3] {
    let (si, ci, s, c) = unsafe {
        (psp::math::sinf(inclina), psp::math::cosf(inclina), psp::math::sinf(yaw), psp::math::cosf(yaw))
    };
    let l = [q[0] * 0.1, -q[1] * 0.1, -q[2] * 0.1];
    let l = [l[0], ci * l[1] - si * l[2], si * l[1] + ci * l[2]];
    [pos[0] + l[0] * c + l[2] * s, pos[1] + l[1], pos[2] - l[0] * s + l[2] * c]
}

/// Raíz cuadrada con la instrucción `sqrt.s` de la FPU de la PSP (antes: 20 pasos de Newton con una división cada
/// uno, ~20 veces más lento; se usa en cada normalización de partículas, aura y cámara). 0 para x <= 0 o NaN, como
/// la versión anterior.
#[inline]
fn sqrt(x: f32) -> f32 {
    if !(x > 0.0) {
        return 0.0;
    }
    let r: f32;
    unsafe {
        core::arch::asm!("sqrt.s {r}, {x}", r = out(freg) r, x = in(freg) x, options(pure, nomem, nostack));
    }
    r
}

/// Órbita alrededor del personaje. Pasos de 90°; el ángulo mostrado se acerca suavemente al objetivo.
struct Camara {
    yaw: f32,
    pitch: f32,
    yaw_obj: f32,
    pitch_obj: f32,
}

impl Camara {
    fn paso(&mut self) {
        self.yaw += (self.yaw_obj - self.yaw) * 0.2;
        self.pitch += (self.pitch_obj - self.pitch) * 0.2;
    }
    /// Ojo y vector "arriba" para una órbita completa (también pasa por encima / debajo sin voltearse).
    fn vista(&self, pivote: [f32; 3], dist: f32) -> ScePspFMatrix4 {
        let (sy, cy, sp, cp) = unsafe {
            (psp::math::sinf(self.yaw), psp::math::cosf(self.yaw), psp::math::sinf(self.pitch), psp::math::cosf(self.pitch))
        };
        let dir = [sy * cp, sp, cy * cp];
        let up = [-sy * sp, cp, -cy * sp];
        let eye = [pivote[0] + dir[0] * dist, pivote[1] + dir[1] * dist, pivote[2] + dir[2] * dist];
        look_at(eye, pivote, up)
    }
}

// ---------------------------------------------------------------- 2D: paneles y texto

#[repr(C, align(4))]
struct V2 {
    color: u32,
    x: i16,
    y: i16,
    z: i16,
    _p: i16,
}

#[inline(never)]
unsafe fn rect(x: i32, y: i32, w: i32, h: i32, color: u32, st: &mut Stats) {
    unsafe {
        let v = sys::sceGuGetMemory(2 * core::mem::size_of::<V2>() as i32) as *mut V2;
        *v = V2 { color, x: x as i16, y: y as i16, z: 0, _p: 0 };
        *v.add(1) = V2 { color, x: (x + w) as i16, y: (y + h) as i16, z: 0, _p: 0 };
        sys::sceGuDrawArray(
            GuPrimitive::Sprites,
            VertexType::COLOR_8888 | VertexType::VERTEX_16BIT | VertexType::TRANSFORM_2D,
            2,
            core::ptr::null(),
            v as *const c_void,
        );
    }
    st.llamadas += 1;
}

/// Toda la pantalla de un color: mezclado con su alfa o, con `suma`, añadiendo su luz. Fuera del bucle principal, que roza el tamaño máximo de
/// una función en MIPS (saltos de 16 bits).
#[inline(never)]
unsafe fn cubrir(color: u32, suma: bool, st: &mut Stats) {
    unsafe {
        sys::sceGuDisable(GuState::DepthTest);
        sys::sceGuDisable(GuState::Texture2D);
        sys::sceGuEnable(GuState::Blend);
        if suma {
            sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::Fix, sys::BlendFactor::Fix, 0x00FF_FFFF, 0x00FF_FFFF);
        } else {
            sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::SrcAlpha, sys::BlendFactor::OneMinusSrcAlpha, 0, 0);
        }
        rect(0, 0, SCREEN_WIDTH as i32, SCREEN_HEIGHT as i32, color, st);
        sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::SrcAlpha, sys::BlendFactor::OneMinusSrcAlpha, 0, 0);
        sys::sceGuDisable(GuState::Blend);
        sys::sceGuEnable(GuState::DepthTest);
    }
}

unsafe fn texto_en(x: i32, y: i32, color: u32, t: &Texto, st: &mut Stats) {
    unsafe { texto::dibujar(x, y, color, t, st) }
}

const PANEL_X: i32 = 4;
const PANEL_Y: i32 = 36;
const PANEL_W: i32 = 200;
const LINEA: i32 = 10;
const VISIBLES: usize = 21;

/// Dibuja la pila de menús: cada submenú se abre encima del anterior, un poco desplazado.
#[inline(never)]
unsafe fn dibujar_menu(m: &Menu, app: &App, st: &mut Stats) {
    unsafe {
        for nivel in 0..=m.nivel {
            let (id, cur) = m.pila[nivel];
            let it = menu::items(id, app);
            let activo = nivel == m.nivel;
            let x = PANEL_X + nivel as i32 * 10;
            let y = PANEL_Y + nivel as i32 * 8;
            // filas que caben entre el panel y la barra inferior
            let caben = ((SCREEN_HEIGHT as i32 - 24 - y - 20) / LINEA).max(3) as usize;
            let visibles = caben.min(VISIBLES);
            let filas = it.n.min(visibles);
            let h = 16 + filas as i32 * LINEA + 4;
            rect(x, y, PANEL_W, h, if activo { 0xe0201810 } else { 0x90201810 }, st);
            rect(x, y, PANEL_W, 13, 0xe0805020, st);
            texto_en(x + 6, y + 3, 0xffffffff, &it.titulo, st);
            let inicio = if cur >= visibles { cur + 1 - visibles } else { 0 };
            for (fila, i) in (inicio..it.n).take(visibles).enumerate() {
                let yy = y + 16 + fila as i32 * LINEA;
                if i == cur {
                    rect(x + 2, yy - 1, PANEL_W - 4, LINEA, if activo { 0xc000a0ff } else { 0x80008080 }, st);
                }
                let col = if i == cur && activo { 0xff000000 } else { 0xffe0e0e0 };
                texto_en(x + 8, yy, col, &it.txt[i], st);
            }
        }
    }
}

// ---------------------------------------------------------------- programa

fn psp_main() {
    unsafe { psp_main_inner() }
}

/// Desactiva las excepciones de la FPU del hilo actual (como pspSdkDisableFPUExceptions del SDK de C: deja solo el
/// bit de condición 23 del registro de control FCR31). En la PSP real vienen activadas y una división entre cero o
/// un 0/0 de coma flotante cuelga la consola (pantalla congelada y reinicio); PPSSPP no las emula y devuelve
/// infinito / NaN. Con esto la PSP da los mismos resultados IEEE que el emulador (el código ya comprueba is_finite
/// donde importa). Visto el 2026-12-02 en la carga de ki: las partículas (ptcl.rs) dividen por tiempos que pueden
/// ser 0.
/// Devuelve el FCR31 que había (bits 7..11 = excepciones activadas), para el registro.
#[inline(never)]
unsafe fn desactivar_excepciones_fpu() -> u32 {
    let antes: u32;
    unsafe {
        core::arch::asm!(
            "cfc1 $9, $31",
            "lui $8, 0x80",
            "and $8, $9, $8",
            "ctc1 $8, $31",
            // $t0 y $t1 fijos (como el SDK): con un registro libre el compilador podía elegir $at, reservado al
            // ensamblador (pasó al usarla también en el hilo de la precarga)
            out("$9") antes,
            out("$8") _,
            options(nostack),
        );
    }
    antes
}

unsafe fn psp_main_inner() {
    unsafe {
        let fcr31_antes = desactivar_excepciones_fpu();
        psp::callback::setup_exit_callback().unwrap();
        mods::carpetas(); // antes de abrir nada
        LIBRE_AL_ARRANCAR = sys::sceKernelTotalFreeMemSize();
        dormir::iniciar();
        // CPU a 333 MHz (bus 166): el sistema arranca los homebrew a 222 MHz; a 333 la lógica, la pose y el armado de
        // la lista del GE tardan ~2/3 (el máximo que permite el firmware, como los juegos comerciales que lo piden)
        velocidad::poner();
        escena::init();
        texto::init();
        // tabla común de cortes de cámara (assets/comun_cortes.bin): la usan 0xED y las acciones que piden (1, n)
        camara_juego::cargar_comunes();
        // bocas y mandíbula al hablar (animacion/cara.rs, export_psp_caras.py); sin el archivo no se mueven al hablar
        leer_trozo(b"assets/caras.bin\0", 0, &mut *(&raw mut cara::TABLAS));
        leer_trozo(b"assets/voces.bin\0", 0, &mut *(&raw mut cara::VOCES)); // espera entre dos quejas
        anim::cargar_flags_anim(); // flags de animación del juego (assets/comun_animflags.bin)

        let alloc = get_vram_allocator().unwrap();
        let fbp0 = alloc.alloc_texture_pixels(BUF_WIDTH, SCREEN_HEIGHT, TexturePixelFormat::Psm8888).unwrap();
        let fbp1 = alloc.alloc_texture_pixels(BUF_WIDTH, SCREEN_HEIGHT, TexturePixelFormat::Psm8888).unwrap();
        // tercer búfer de pantalla (triple búfer): 3 x 557 KB + 278 KB de profundidad = 1 950 de los 2 048 KB de VRAM
        let fbp2 = alloc.alloc_texture_pixels(BUF_WIDTH, SCREEN_HEIGHT, TexturePixelFormat::Psm8888).unwrap();
        let zbp = alloc.alloc_texture_pixels(BUF_WIDTH, SCREEN_HEIGHT, TexturePixelFormat::Psm4444).unwrap();
        // la misma memoria como página de color, para la vista bajo el agua (graficos/agua_ge.rs)
        let pagina_z = (zbp.as_mut_ptr_from_zero() as *mut c_void, zbp.as_mut_ptr_direct_to_vram() as *const c_void);
        // páginas del brillo del sol (graficos/glare_ge.rs): 128 x 128 y 64 x 64 de 16 bits = 40 KB de los ~144 libres
        let pag_a = alloc
            .alloc_texture_pixels(glare_ge::A_ANCHO as u32, glare_ge::A_ANCHO as u32, TexturePixelFormat::Psm5650)
            .unwrap();
        let pag_b = alloc
            .alloc_texture_pixels(glare_ge::B_ANCHO as u32, glare_ge::B_ANCHO as u32, TexturePixelFormat::Psm5650)
            .unwrap();
        // segunda página del desenfoque radial (graficos/desenfoque_ge.rs), 32 KB; la otra es la A del brillo del sol
        let pag_d = alloc
            .alloc_texture_pixels(desenfoque_ge::LADO as u32, desenfoque_ge::LADO as u32, TexturePixelFormat::Psm5650)
            .unwrap();
        // copia del cuadro de las ondas de pantalla (graficos/onda_ge.rs), 64 KB
        let pag_o = alloc
            .alloc_texture_pixels(onda_ge::ANCHO as u32, onda_ge::ALTO as u32, TexturePixelFormat::Psm5650)
            .unwrap();
        let pagina_o = (pag_o.as_mut_ptr_from_zero() as *mut c_void, pag_o.as_mut_ptr_direct_to_vram() as *const c_void);
        let pagina_d = (pag_d.as_mut_ptr_from_zero() as *mut c_void, pag_d.as_mut_ptr_direct_to_vram() as *const c_void);
        let paginas_glare = glare_ge::Paginas {
            a_dib: pag_a.as_mut_ptr_from_zero() as _,
            a_tex: pag_a.as_mut_ptr_direct_to_vram() as _,
            b_dib: pag_b.as_mut_ptr_from_zero() as _,
            b_tex: pag_b.as_mut_ptr_direct_to_vram() as _,
        };

        // página del aura a baja resolución (graficos/aura_media.rs): las cuatro de arriba, que van seguidas y a esas alturas del
        // cuadro ya no hacen falta (o aún no)
        let pagina_aura = {
            let (a, fin) = (pag_a.as_mut_ptr_direct_to_vram() as usize, pag_o.as_mut_ptr_direct_to_vram() as usize
                + (onda_ge::ANCHO * onda_ge::ALTO * 2) as usize);
            let hay = fin > a && fin - a >= aura_media::BYTES && fin - a <= aura_media::BYTES + 8 * 1024
                && pag_b.as_mut_ptr_direct_to_vram() as usize > a && (pag_d.as_mut_ptr_direct_to_vram() as usize) < fin;
            if !hay {
                registro::linea(&[b"aura rapida: las paginas de la VRAM no van seguidas"]);
            }
            hay.then(|| (pag_a.as_mut_ptr_from_zero() as *mut c_void, pag_a.as_mut_ptr_direct_to_vram() as *const c_void))
        };

        sys::sceGumLoadIdentity();
        // búferes de pantalla (triple búfer): el cuadro k se dibuja en fb[k % 3] (desde 0 de la VRAM, para el GE) y se
        // muestra con fb_ver[k % 3] (dirección de la VRAM, para sceDisplaySetFrameBuf)
        let fb = [fbp0.as_mut_ptr_from_zero(), fbp1.as_mut_ptr_from_zero(), fbp2.as_mut_ptr_from_zero()];
        let fb_ver = [fbp0.as_mut_ptr_direct_to_vram() as *const u8, fbp1.as_mut_ptr_direct_to_vram() as *const u8,
                      fbp2.as_mut_ptr_direct_to_vram() as *const u8];
        // búfer de pantalla del cuadro que arma la CPU (0..3) y sceDisplayGetVcount del último cambio de búfer mostrado
        let mut fb_i = 0usize;
        let mut vc_cambio = sys::sceDisplayGetVcount();
        sys::sceGuInit();
        sys::sceGuSetCallback(sys::GuCallbackId::Finish, Some(ge_fin));
        sys::sceGuSetCallback(sys::GuCallbackId::Signal, Some(ge_senal));
        let mut t_caida = 0u32;
        sys::sceGuStart(GuContextType::Direct, (*(&raw mut LISTAS_GE)).0[0].as_mut_ptr() as *mut _);
        sys::sceGuDrawBuffer(DisplayPixelFormat::Psm8888, fbp0.as_mut_ptr_from_zero() as _, BUF_WIDTH as i32);
        sys::sceGuDispBuffer(SCREEN_WIDTH as i32, SCREEN_HEIGHT as i32, fbp1.as_mut_ptr_from_zero() as _, BUF_WIDTH as i32);
        sys::sceGuDepthBuffer(zbp.as_mut_ptr_from_zero() as _, BUF_WIDTH as i32);
        sys::sceGuOffset(2048 - (SCREEN_WIDTH / 2), 2048 - (SCREEN_HEIGHT / 2));
        sys::sceGuViewport(2048, 2048, SCREEN_WIDTH as i32, SCREEN_HEIGHT as i32);
        sys::sceGuDepthRange(65535, 0);
        sys::sceGuScissor(0, 0, SCREEN_WIDTH as i32, SCREEN_HEIGHT as i32);
        sys::sceGuEnable(GuState::ScissorTest);
        sys::sceGuDepthFunc(DepthFunc::GreaterOrEqual);
        sys::sceGuFrontFace(FrontFaceDirection::CounterClockwise);
        sys::sceGuDisable(GuState::CullFace);
        sys::sceGuShadeModel(ShadingModel::Smooth);
        sys::sceGuEnable(GuState::ClipPlanes);
        sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::SrcAlpha, sys::BlendFactor::OneMinusSrcAlpha, 0, 0);
        escena::luces();
        sys::sceGuFinish();
        sys::sceGuSync(GuSyncMode::Finish, GuSyncBehavior::Wait);
        sys::sceDisplayWaitVblankStart();
        sys::sceGuDisplay(true);

        sys::sceCtrlSetSamplingCycle(0);
        sys::sceCtrlSetSamplingMode(CtrlMode::Analog);

        let mut app = App {
            lado: 0,
            p2: menu::Jugador2::nuevo(),
            recargar_p2: false,
            personaje: 0,
            estado: 0,
            transformacion: 0,
            traje: 0,
            danado: false,
            recargar: false,
            anim: 0,
            anim_otro: 0,
            anim_largo: 0,
            pausa: false,
            velocidad: 2,
            anim_pedida: None,
            anim_paso: 0,
            // por defecto el Yermo del juego (el primero tras los mapas propios), con su cielo
            mapa: escena::MAPAS.len(),
            mapa_cargado: usize::MAX,
            cielo: 0,
            cielo_cargado: usize::MAX,
            montanas: true,
            cielo_cpu: false,
            anim_pj: false, // por defecto la animación de los peleadores a 60 (pedido del usuario del 10-12-2026)
            anim_efectos: true,
            cel: true,
            contorno: true,
            contorno_completo: true,
            sombra: medida_ge::Sombra::Ligera,
            glare: true,
            lejania: true,
            aura_rapida: true,
            diag_ge: 0,
            pag_pers: 0,
            pag_mapa: 0,
            pag_cielo: 0,
            diag: escenario::DIAG,
            cancion: 0,
            canciones: 0,
            volumen: 9,
            debug: true,
            modo: ModoTest::Ninguno,
            rival_guardia: false,
            salir: false,
            cargar: None,
            aviso: texto(""),
            prueba_pendiente: None,
            ultima_prueba: None,
            combate: pruebas::Combate::NORMAL,
            bateria: None,
        };
        let mut m = Menu::nuevo();
        registro::empezar();
        carpeta::buscar();
        if mods::en_data() {
            registro::linea(&[b"datos: carpeta data"]);
        }
        let g = graficos();
        app.aura_rapida = g & AURA_ENTERA == 0;
        app.glare = g & SIN_BRILLO_SOL == 0;
        app.contorno = g & SIN_CONTORNO == 0;
        app.sombra = if g & SIN_SOMBRA != 0 { medida_ge::Sombra::No } else if g & SOMBRA_ENTERA != 0 { medida_ge::Sombra::Entera } else { medida_ge::Sombra::Ligera };
        registro::linea(&[b"video: ", registro::num((g >> 13 & 0xFF) as i64, &mut [0u8; 24])]);
        if let (n @ 1.., archivos) = mods::iniciar() {
            let (mut a, mut b) = ([0u8; 24], [0u8; 24]);
            registro::linea(&[b"mods: ", registro::num(n as i64, &mut a), b", archivos ", registro::num(archivos as i64, &mut b)]);
        }
        // con otro jugador en otra consola (la sesión la deja el menú): los módulos de red, antes que nada
        red::iniciar();
        registro::carga(true);
        if lector::iniciar() {
            registro::linea(&[b"assets en carpetas: si"]);
        }
        registro::linea(&[b"BudokaiTenkaichi 3 Dev: arranque"]);
        // sonido (Logic/src/sonido): el hilo de audio, el banco común (archivo 0x14B, máscara 1: Snd_LoadBankFile al
        // arrancar) y la música del título (Bgm_Play(MENU_BGM_TITLE = 0x10B16), src/menu/menu_a_b.c)
        mezclador::iniciar();
        let banco_comun = mezclador::cargar_banco(1, b"assets/snd_14b.bin\0");
        app.canciones = mezclador::contar_pistas();
        if app.canciones > 0 {
            mezclador::musica_pista(0);
        }
        {
            let mut b = [0u8; 24];
            registro::linea(&[b"sonido: banco comun ", if banco_comun { b"si" as &[u8] } else { b"no" }, b", pistas ",
                registro::num(app.canciones as i64, &mut b)]);
        }
        {
            let mut b = [0u8; 24];
            registro::linea(&[b"FPU: FCR31 al arrancar ", registro::num(fcr31_antes as i64, &mut b),
                b" (excepciones activadas = bits 7..11), ahora desactivadas"]);
        }
        // índices de la Memory Stick (Docs/port/EXPORTAR_TODO_DISENO.md §6.3) antes de la primera carga
        modelo::cargar_indice();
        // clases de partes de los modelos (graficos/partes.rs): sin el archivo, la regla general
        let clases_ok = cargar_clases();
        registro::linea(&[b"clases de modelo (clases_modelo.bin): ", if clases_ok { b"ok" } else { b"no" }]);
        // tamaño del cuerpo de los modelos (BtlCharApi_GetHeight): sin el archivo, la altura de la malla
        let alturas_ok = cargar_alturas();
        registro::linea(&[b"alturas (alturas.bin): ", if alturas_ok { b"ok" } else { b"no" }]);
        escenario::cargar_indice();
        cielo::cargar_indice();
        // pruebas rápidas (interfaz/pruebas.rs, herramienta del port): la de auto.txt o la primera con "auto = si"
        // entra al combate sin pasar por los menús (cuando terminan las recargas, ver `prueba_pendiente` abajo)
        if let Some(i) = menu::recargar_pruebas(&mut app) {
            menu::lanzar_prueba(&mut m, &mut app, i);
        }
        // los dos que van a pelear si ya se sabe (del menú o de una prueba), y si no el primero de la lista: cargar siempre
        // antes al primero costaba más de un segundo
        let ini = [(app.personaje, app.transformacion, app.traje, app.danado),
            (app.p2.personaje, app.p2.transformacion, app.p2.traje, app.p2.danado)]
            .map(|(p, f, t, d)| (modelo::personajes()[p].formas[f].chara, t as u32 + if d { 4 } else { 0 }));
        MAPA_POR_CARGAR = Some((app.mapa, app.cielo));
        let mut cargado = con_clase(modelo::cargar(ini[0].0, ini[0].1), ini[0].0, ini[0].1);
        prever(0, ini[0].0, &app);
        prever(1, ini[1].0, &app);
        let mut anims = anim::cargar(ini[0].0);
        let mut anim_chara = ini[0].0;
        // el rival (combate espejo) tiene su modelo y sus animaciones: sigue en la forma base cuando el jugador se
        // transforma (en el juego cada luchador tiene su modelo; antes compartía la arena y se volvía SSJ con el jugador)
        let mut cargado_riv = con_clase(modelo::cargar_rival(ini[1].0, ini[1].1), ini[1].0, ini[1].1);
        let mut anims_riv = anim::cargar_rival(ini[1].0);
        montar_vivo(0, ini[0].0, cargado.as_ref());
        montar_vivo(1, ini[1].0, cargado_riv.as_ref());
        // (chara, archivo n) del modelo del rival cargado
        let mut riv_modelo = ini[1];
        let mut jug_modelo = ini[0];
        // la forma del Player 2 elegida en el menú (cada combate empieza en ella; la del oponente con IA cambia al
        // transformarse) y si la recarga pendiente del P2 la pidió su transformación y no el menú
        let (mut p2_forma_menu, mut recarga_cpu) = (0usize, false);
        let mut mov = anims.as_ref().and_then(|a| a.abrir(0));
        let mut fotograma: f32 = 0.0;
        // visor fuera de batalla: dos instancias, P1 (modelo `cargado`, búfer `mov`) y P2 (`cargado_riv`, `rmov`).
        // Muestra al P2 solo en sus menús (menu::visor_p2); cada lado guarda su animación (`app.anim_otro`) y su
        // fotograma (`fotograma_otro`) mientras se ve el otro
        let mut visor_p2 = false;
        let mut fotograma_otro: f32 = 0.0;
        let mut cam = Camara { yaw: 0.0, pitch: 0.0, yaw_obj: 0.0, pitch_obj: 0.0 };
        // test de batalla (oponente pasivo)
        let mut bat = batalla::Batalla::nuevo();
        let mut params = batalla::cargar_params(ini[0].0);
        menu_batalla_ge::cargar_lista(0, ini[0].0);
        calcular_plazos(&mut params, anims.as_ref());
        // los del Player 2 (rival), con sus animaciones
        cargar_params_riv(ini[1].0, anims_riv.as_ref());
        // lo mismo que la recarga de otra forma: sin esto el primer personaje no tenía las cámaras de sus técnicas ni
        // su bloque de cuerpo hasta cambiar de personaje
        camara_juego::cargar_camtec(ini[0].0);
        cuerpo::cargar(0, ini[0].0);
        cuerpo::cargar(1, ini[1].0);
        let mut cara = cargar_cara(ini[0].0);
        let mut cara_riv = cargar_cara_rival(ini[1].0);
        let mut mov1: Option<anim::Movimiento> = None;
        // rival (combate espejo: mismo personaje, búfer de animación 2)
        let mut riv = rival::Rival::nuevo();
        riv.cambiar_vida_max(params_riv().vida_max);
        let mut rival_ant = riv.pos;
        // oponente con IA del modo agresivo (combate/cpu.rs): mueve al rival con su propia batalla y lleva las
        // reacciones y la vida del jugador
        let mut cpu = cpu::Cpu::nuevo();
        cpu.jug.cambiar_vida_max(params.vida_max);
        let mut agresivo = false;
        // choques entre los dos del modo agresivo (combate/choque.rs: BtlHit_CheckClash + BtlClash_Update) y el último
        // aviso de botón dado en pantalla
        let mut choque = choque::Choque::nuevo();
        let mut choque_aviso: Option<choque::Aviso> = None;
        // quién está quieto en cada actualización (BtlChars_UpdateFreeze, combate/parada.rs)
        let mut parada = parada::Parada::nueva();
        // el aviso de botón (machacar ○ y choques), que se ve siempre en combate
        let mut boton = aviso_boton::AvisoBoton::nuevo();
        let mut fila = fila_botones::Fila::nueva();
        // los equipos (combate/equipo.rs), y qué lado espera a que se carguen los archivos del que entra para poner sus barras
        let mut equipos = [equipo::Equipo::NADIE; 2];
        let mut entra = [false; 2];
        // la ropa de cada uno como se vio por última vez, y a quién se le ha roto en este combate
        let (mut ropa_vista, mut ropa_nueva) = ([false; 2], [false; 2]);
        // de quién es la ropa rota que ya está leída y montada
        let mut ropa_leida: Option<usize> = None;
        let boton_tex = texpack::cargar(b"assets/hud_boton_tex.bin\0", &mut (*(&raw mut HUD_BOTON_TEX)).0);
        registro::linea(&[b"hud boton: ", if boton_tex.is_some() { b"ok" } else { b"no" }]);
        // las entradas y el final del combate (combate/asalto.rs): la cámara puesta (lado, o None en el mundo;
        // ranura; longitud), si el
        // combate que empieza es la revancha y la forma con la que el jugador empezó
        let mut asalto = asalto::Asalto::nuevo(false, false);
        let mut cam_pose: Option<(Option<usize>, usize, f32)> = None;
        // el aura de las entradas que la llevan, el fundido entre planos y los anuncios "Winner!" / "Loser"
        let mut pose_carga = [false; 2];
        let mut pose_estalla = [false; 2]; // hasta que lo recoge el sonido
        let mut fundido = fundido::Fundido::nuevo();
        let mut n_teclas = 0u32;
        let mut choque_b = choque_boton::ChoqueBoton::default();
        // lo que dice cada uno en su entrada (combate/charlas.rs)
        let mut charla = charlas::Entradas { lado: [0, 1], frase: [0; 2] };
        // el menú de pausa y el del resultado (interfaz/menu_batalla.rs): sus botones hasta la actualización, y la opción
        // elegida con las actualizaciones que lleva (BtlSeqEnd: fundido a negro de 1 s, y sale a los 1.2 s)
        let letra = letra_ge::cargar();
        registro::linea(&[b"menu de pausa: ", if letra.is_some() { b"ok" } else { b"no (falta menu_batalla.bin)" }]);
        let mut menu_bat = menu_batalla::MenuBatalla::nuevo();
        let (mut mb_dir, mut mb_nuevo) = (0u8, 0u8);
        let mut mb_repite = menu_batalla::Repite::default();
        let mut mb_sale: Option<(menu_batalla::Sale, u32)> = None;
        // Fade_Start de la ranura 0: negro, de 0 a 1 al salir y de 1 a 0 al empezar
        let mut velo = aviso_boton::Ramp::CERO;
        let mut velo_blanco = false; // Fade: la ranura 1
        // lo que enseñan los mensajes del HUD cuando aparece: el objetivo fijado y la carga llena, y si ya ha habido golpe
        let mut msj_antes = [[false; 2]; 2];
        let mut msj_primero = false;
        let mut aviso_final = aviso_final::AvisoFinal::nuevo();
        // el tiempo del combate y su dibujo (combate/reglas.rs, interfaz/reloj.rs), y quién pegó primero
        let mut cronometro = reglas::Reloj::nuevo(&reglas::Reglas::NORMAL);
        let mut reloj_hud = reloj::RelojHud::nuevo();
        let mut primero = reglas::Primero::default();
        let mut revancha = false;
        let mut forma_ini = 0usize;
        // agarre: manos del jugador (mundo) y pelvis del jugador (mundo); pies y pelvis del rival en su espacio sin girar
        // diagnóstico del contacto por volúmenes (contacto.rs) frente al golpe por ALCANCE de batalla.rs: animación de
        // ataque en curso (id, tocó por volúmenes, conectó por ALCANCE), fotograma anterior del jugador y su animación
        let mut diag_contacto: Option<(usize, bool, bool)> = None;
        let mut diag_f_ant = 0.0f32;
        let mut diag_anim_ant = usize::MAX;
        let mut pelvis_jug: Option<[f32; 3]> = None;
        let mut pelvis_riv_l: Option<[f32; 3]> = None;
        let mut rmov: Option<anim::Movimiento> = None;
        // ¿`rmov` salió del archivo del jugador (víctima de su secuencia, flag 0x20000000)? Con el mismo id en los dos
        // archivos hay que volver a abrirlo al cambiar de archivo
        let mut rmov_atacante = false;
        // la animación del jugador sale del archivo del oponente (víctima de su rush o de su agarre)
        let mut mov_ajeno = false;
        // cargadas las cámaras de técnica del oponente (la secuencia de su rush)
        let mut camtec_riv = false;
        // de quién son las cámaras de cambio de forma cargadas, y el cambio de cada lado sin repartir las barras
        let mut camtr_de: Option<u32> = None;
        // el que se fusiona y el personaje del otro, mientras su reproductor de voz es del compañero
        let mut voces_de: Option<(usize, u32)> = None;
        let mut cambio_de: [Option<batalla::Cambio>; 2] = [None; 2];
        // el jugador estaba lanzando en el paso anterior (`Batalla::lanzando`)
        let mut lanzaba = false;
        let mut lanzaba_r = false;
        // dos rayos de frente se tocaron en la última pasada de disparos contra disparos (combate/lucha.rs)
        let mut lucha_empieza = false;
        // BobjParam.height de cada uno (escala de la y de BtlObjAnim_Retarget, `batalla::leer_altura_param`)
        let mut altura_jug = batalla::leer_altura_param(ini[0].0);
        let mut altura_riv = batalla::leer_altura_param(ini[1].0);
        // el radio de cada uno en sus parámetros (BtlCharApi_GetRadius; 0 = el del modelo)
        let mut radio_param = ini.map(|x| batalla::leer_radio_param(x.0));
        // colocación de las secuencias de rush (`llenar_lugar`): forma del jugador y escenario con colisiones cargados
        let mut chara_lugar = ini[0].0;
        let mut esc_lugar: Option<usize> = None;
        // pared de mosaico del límite del escenario (EftBound): parámetros + textura del escenario cargado
        let mut pared_esc: Option<(pared::Prm, texpack::Paquete)> = None;
        let mut agua_esc: Option<texpack::Paquete> = None;
        let mut en_batalla_antes = false;
        // HUD de combate y aura con las texturas del juego (si faltan los archivos, el test sigue sin ellos)
        let luna_tex = luna::cargar();
        let hud_tex = texpack::cargar(b"assets/hud_tex.bin\0", &mut (*(&raw mut HUD_TEX)).0);
        // impactos: los 14 conjuntos de EftImpactMgr_Init del paquete común (una vez: no cambian con el personaje)
        let comun = emisor::cargar_ruta_con(b"assets/comun_eft.bin\0", &mut (*(&raw mut COMUN_BUF)).0,
            impacto::limpiar_celdas);
        let imp_ok = (*(&raw mut IMPACTOS)).cargar(comun, CONJ_IMP);
        registro::linea(&[&b"impactos (comun_eft.bin): "[..], if imp_ok { b"ok" } else { b"no" }]);
        // trazos (EftStreakMgr_Init): las entradas 0x24D..0x258 del archivo común 3
        let tz = emisor::cargar_ruta(b"assets/trazos_eft.bin\0", &mut (*(&raw mut TRAZOS_BUF)).0);
        let tz_ok = (*(&raw mut trazos::TRAZOS)).cargar(tz);
        registro::linea(&[&b"trazos (trazos_eft.bin): "[..], if tz_ok { b"ok" } else { b"no" }]);
        // estela del orbe (EftOrbTailMgr_Init): las entradas 0x259..0x267 del archivo común 3
        let ob = emisor::cargar_ruta(b"assets/orbe_eft.bin\0", &mut (*(&raw mut ORBE_BUF)).0);
        let ob_ok = (*(&raw mut orbe::ORBES)).cargar(ob, [CONJ_ORBE, CONJ_ORBE_R]);
        registro::linea(&[&b"orbe (orbe_eft.bin): "[..], if ob_ok { b"ok" } else { b"no" }]);
        // la chispa del choque de rayos (EftClashSparkMgr_Init)
        let lu = emisor::cargar_ruta(b"assets/lucha_eft.bin\0", &mut (*(&raw mut LUCHA_BUF)).0);
        let lu_ok = (*(&raw mut LUCHA)).cargar(lu, CONJ_LUCHA);
        registro::linea(&[&b"choque de rayos (lucha_eft.bin): "[..], if lu_ok { b"ok" } else { b"no" }]);
        (*(&raw mut RANURAS_R)).lado = 1;
        // transformación: los 8 conjuntos de EftTransformMgr_Init (el 0x1C0 no tiene grupos: 7 leídos)
        let tr = emisor::cargar_ruta(b"assets/tr_eft.bin\0", &mut (*(&raw mut TR_BUF)).0);
        let tr_n = (*(&raw mut TRANSF)).cargar(tr, CONJ_TR);
        let mut b_tr = [0u8; 24];
        registro::linea(&[&b"transformacion (tr_eft.bin): conjuntos "[..], registro::num(tr_n as i64, &mut b_tr)]);
        // líneas de velocidad y polvo del suelo: sin el archivo, solo el tinte del cuerpo y las chispas
        let rayos_tex = texpack::cargar(b"assets/rayos.bin\0", &mut (*(&raw mut RAYOS_BUF)).0);
        // rayos del cuerpo: la textura del rayo, la de los destellos y la tabla de nodos
        let rayos_c = emisor::cargar_ruta(b"assets/rayos_cuerpo.bin\0", &mut (*(&raw mut RAYOS_C_BUF)).0)
            .and_then(|a| Some(([a.hoja(1)?, a.hoja(2)?], ptcl::Blk(a.entrada(3)?.0))));
        registro::linea(&[&b"rayos del cuerpo (rayos_cuerpo.bin): "[..], if rayos_c.is_some() { b"ok" } else { b"no" }]);
        // resplandor del movimiento rápido: llamas, parejas, configuración y las tablas del perfil
        let resp_datos = emisor::cargar_ruta(b"assets/resplandor.bin\0", &mut (*(&raw mut RESP_BUF)).0).and_then(|a| {
            let c = resplandor::Cfg(ptcl::Blk(a.entrada(3)?.0));
            Some(([a.hoja(1)?, a.hoja(2)?], c, resplandor::Perfil::nuevo(&c)))
        });
        registro::linea(&[&b"resplandor (resplandor.bin): "[..], if resp_datos.is_some() { b"ok" } else { b"no" }]);
        // petición 4 de los dos luchadores en el último paso de 30 Hz
        let mut resp_pide: [Option<u8>; 2] = [None; 2];
        // destello blanco y desenfoque de pantalla (efectos/pantalla.rs), a 30 Hz
        let mut destello = pantalla::Destello::nuevo();
        let mut desenfoque = pantalla::Desenfoque::nuevo();
        // atributos de la animación de la víctima de una secuencia desde el último paso de 30 Hz
        let mut atr_acum_r = 0u32;
        let combate_hojas = combate_ge::cargar(&mut (*(&raw mut COMBATE_BUF)).0);
        registro::linea(&[&b"lineas y polvo (combate_fx.bin): "[..], if combate_hojas.is_some() { b"ok" } else { b"no" }]);
        let aura_tex = texpack::cargar(b"assets/aura_tex.bin\0", &mut (*(&raw mut AURA_TEX)).0);
        let aura_prm = aura::cargar_prm(&mut (*(&raw mut AURA_PRM)).0);
        registro::linea(&[b"hud: ", if hud_tex.is_some() { b"ok" } else { b"no" }, b"  aura: ",
            if aura_tex.is_some() && aura_prm.is_some() { b"ok" } else { b"no" }]);
        let mut hud = hud_tex.as_ref().map(hud::Hud::nuevo);
        // parte de combo del HUD: contador de golpes, daño del combo y mensajes; los contadores de combo del rival y el
        // modo potenciado del cuadro anterior (para el mensaje 1, BtlCtrl_IsFlag6Raised)
        let hud_combo_tex = texpack::cargar(b"assets/hud_combo_tex.bin\0", &mut (*(&raw mut HUD_COMBO_TEX)).0);
        registro::linea(&[b"hud combo: ", if hud_combo_tex.is_some() { b"ok" } else { b"no" }]);
        let mut hud_combo = hud_combo_tex.as_ref().map(hud_combo::HudCombo::nuevo);
        let mut combo_riv = hud_combo::Combo::nuevo(rival::SALUD_MAX);
        // el combo que recibe el jugador (modo agresivo)
        let mut combo_jug = hud_combo::Combo::nuevo(rival::SALUD_MAX);
        // parte de avisos del HUD: el anuncio del K.O. (BtlSeqFinish_Enter: "K.O.!", o "Perfect!" si el ganador no
        // perdió vida en el asalto); los K.O. del paso de 30 Hz anterior y si cada lado perdió vida en este asalto
        let hud_aviso_tex = texpack::cargar(b"assets/hud_aviso_tex.bin\0", &mut (*(&raw mut HUD_AVISO_TEX)).0);
        registro::linea(&[b"hud avisos: ", if hud_aviso_tex.is_some() { b"ok" } else { b"no" }]);
        let mut hud_aviso = hud_aviso_tex.as_ref().map(hud_aviso::HudAviso::nuevo);
        let (mut ko_riv_ant, mut ko_jug_ant) = (false, false);
        let (mut herido_riv, mut herido_jug) = (false, false);
        // entrada al combate (BtlSeqReady_Update / Exit): pasos de 30 Hz desde que empezó; el Ready a los 0.8 s (la
        // rampa de 24 pasos) y el Fight 2 s después (60 más); -1 = ya salieron
        let mut inicio_avisos: i32 = 0;
        // BtlSeqReady_Enter: BATTLE_FLAG_DEMO (BTL_INPUT_FLAG_BLOCK, src/battle/btl_input.c: la entrada de todos los
        // luchadores es neutra) durante la espera de 0.8 s (24 pasos de 30 Hz) hasta el Ready, que la quita
        let mut demo_t: u32 = 0;
        // técnica automática de la prueba rápida (pruebas::entrada_tecnica): técnica y paso
        let mut tec_auto: Option<(pruebas::Tecnica, u32)> = None;
        // el guion de una pelea de la historia, y START pulsado en una escena
        let mut guia: Option<guia::Guia> = None;
        let mut guia_salta = false;
        // señal de fin de los ataques de la prueba (pruebas::Fin -> fin_prueba.txt)
        let mut fin_prueba = pruebas::Fin::nuevo();
        // batería de habilidades: pasos de la habilidad en curso y el motivo si la batalla no la dejó usar
        let mut bat_pasos = 0u32;
        let mut motivo_no: Option<&'static str> = None;
        let mut potenciado_ant = false;
        // cielo del escenario (assets/e<NN>_cielo*.bin): se carga el elegido en el menú Mapa > Cielo
        let mut cielo_act: Option<cielo::Cielo> = None;
        // agua, lava y cascadas del escenario (assets/e<NN>_sup*.bin)
        let mut superficies_act: Option<superficies::Superficies> = None;
        // terreno de un escenario del juego (assets/e<NN>_mapa*.bin), si el mapa elegido es uno de ellos
        let mut escenario_act: Option<escenario::Escenario> = None;
        let mut rotos_ant = 0u64;
        // medida de rendimiento del escenario recién cargado (cuadros que faltan, nombre): la escribe en registro.txt
        // tras 360 cuadros, ya en pelea (Logic/herramientas/probar_escenarios.ps1 la recoge; RENDIMIENTO_ESCENARIOS.md)
        let mut medir_esc: (u32, &str) = (0, "");
        // sumas de los últimos MEDIR_N cuadros (Map, P, C, G): la línea da la media (con el ritmo de la pose,
        // ritmo_pose.rs, un cuadro suelto no representa: unos calculan la pose y otros no)
        let mut medir_suma = [0u64; 4];
        // lo mismo en los MEDIR_N primeros cuadros de carga de ki tras cargar el escenario (aura + partículas de la
        // carga: el caso sostenido con más efectos), con Car = µs de los efectos; una línea "rendimiento carga"
        let mut medir_carga: Option<(u32, [u64; 5])> = None;
        let mut aura_j = aura::Aura::nuevo();
        let mut aura_tipo = tipo_aura(ini[0].0);
        // parámetro +0x00 de los dos luchadores: los rayos del cuerpo
        let mut fl0 = ini.map(|x| flags0(x.0));
        let mut azar_rc = ptcl::Azar(0x5AB1_33C7);
        // aura de carga (EftCharge) con las partículas del juego
        let carga_j: &mut carga::Carga = &mut *(&raw mut CARGA_J);
        cargar_carga(carga_j, ini[0].0);
        cargar_tecnicas(ini[0].0);
        // los efectos del Player 2 (rival): aura, carga, técnicas y ki blasts propios
        let mut aura_r = aura::Aura::nuevo();
        let mut aura_tipo_r = tipo_aura(ini[1].0);
        let mut aura_pos_ant_r = [0.0f32; 3];
        cargar_carga_lado(&mut *(&raw mut CARGA_R), 1, ini[1].0);
        cargar_tecnicas_lado(1, ini[1].0);
        // la salida de la pasada de golpes de los efectos del rival para su batalla (como `efe_sal` del jugador), sus
        // atributos de animación propios (para sus técnicas) y el nivel de CPU aplicado a su IA
        let mut efe_sal_r: Option<batalla::EfeTec> = None;
        let mut atr_propio_r = 0u32;
        // los del primer paso de una actualización esperan al segundo: el paso de los efectos corre entre los dos y los
        // veía una actualización antes que en la PS2 (los de fotograma impar: t39/03)
        let mut atr_medio = [0u32; 2];
        let mut nivel_aplicado = ia::nivel_cpu();
        // a quién lleva la IA del luchador 1: personaje, sitio en el equipo y nivel (`mando_piloto`)
        let mut piloto_de = PILOTO_NADIE;
        // los sucesos de las peleas sin guion, y si ya se ha avisado de que la lección está hecha en esta acción
        let (mut sucesos, mut hecho) = (testigo::Testigo::nuevo(), false);
        let mut aviso_leccion = false;
        let mut aura_pos_ant = [0.0f32; 3];        // los efectos y el HUD del juego avanzan 30 veces por segundo: uno de cada dos pasos de la lógica
        let mut paso_juego = false;
        // brillo del sol (graficos/glare.rs): su nivel avanza a 60 Hz con la prueba "el sol en pantalla" del último
        // cuadro dibujado
        let mut glare_est = glare::Glare::nuevo();
        let mut sol_visible = false;
        // cuadros dibujados (para repetir la lista de efectos solo en el cuadro siguiente al que la grabó)
        let mut n_cuadro: u64 = 0;
        let mut ritmo_ef = ritmo_pose::Efectos::default();
        // oscurecimiento del escenario durante las técnicas (StgTint ranura 0, graficos/tinte.rs)
        let mut tinte_esc = tinte::Tinte::nuevo();
        // ritmo de la pose del jugador y del rival (opción "Animacion PJ"): una decisión por cuadro y por lado
        let mut ritmo_pose_lados = [ritmo_pose::Pose::default(), ritmo_pose::Pose::default()];
        // número de carga del modelo (sube en cada `modelo::cargar`): la pose guardada no vale para otro modelo
        let mut carga_modelo: u32 = 0;
        // partes encendidas de cada peleador (graficos/partes.rs: el arma en la mano) y el último (movimiento,
        // fotograma) del que se leyeron sus eventos
        let mut partes_lado = [partes::INICIAL; 2];
        let mut partes_ev = [(usize::MAX, 0.0f32); 2];
        // atributos de la animación del jugador desde el último paso de 30 Hz (para la línea de tiempo de las técnicas),
        // la animación y el fotograma del último cuadro, y lo que el paso de las ranuras deja para la batalla
        let mut atr_acum = 0u32;
        // peticiones de efecto de la transformación desde el último paso de 30 Hz (bits 0 / 1 / 2 de
        // Batalla::tr_fx) y el tipo de efecto de la que empieza (BtlChar_SpawnFxBits0)
        let mut tr_fx_acum = 0u8;
        // voces de la transformación pedidas desde el último paso de 30 Hz (Batalla::tr_voz), por lado
        let mut voz_forma = [0u8; 2];
        let mut tr_tipo_pend: Option<(usize, i32)> = None;
        // el lado del último efecto de transformación
        let mut tr_lado = 0usize;
        let (mut atr_anim, mut atr_f) = (usize::MAX, 0.0f32);
        // flag 0x30 de cada luchador (0 = jugador, 1 = rival): lo ponen los eventos 0x2000000 de su animación y lo
        // quitan los 0x4000000 (BtlFx_HandleFlag30Events, src/battle/btl_char_fx_c.c:186; flag retenido) y cada
        // animación nueva (BtlAnim_Play, btl_char_status_anim.c:123, BTL_ANIM_FLAG_30). Con él,
        // BtlChars_UpdateObjFlag2 (btl_char_mgr.c:639) apaga el bit 2 (visible) del objeto
        let mut oculto_anim = [false; 2];
        // rachas negras (evento 8): nodos pedidos por la animación del jugador en este paso, y la animación y el
        // fotograma del rival en el anterior
        let mut rachas_j = 0u32;
        let (mut rachas_anim_r, mut rachas_f_r) = (usize::MAX, 0.0f32);
        let mut efe_sal: Option<batalla::EfeTec> = None;
        // sceDisplayGetVcount del último paso de la lógica
        let mut vc_logica = sys::sceDisplayGetVcount();
        let mut deuda = 0u32;
        let mut omitido = false; // the previous frame wasn't sent to the GE (see `omitir`)
        let mut calidad = Calidad::default();
        let mut lentos = Lentos::default();

        // guion de prueba, si hay `guion.txt` (combate/guion.rs)
        let mut guion_act = guion::abrir();

        let mut pad = SceCtrlData::default();
        let mut prev = CtrlButtons::empty();
        let mut bloqueados = CtrlButtons::empty();
        let mut repetir = 0;
        let mut st_prev = Stats::default();
        // último coste medido de las técnicas (solo se mide en los pasos de 30 Hz)
        let mut ef_ult: u32 = 0;
        // ¿hay una lista del GE enviada (la del cuadro anterior)? y cuándo se envió (sceKernelGetSystemTimeLow)
        let mut enviada = false;
        let mut t_envio = 0u32;
        let mut lista_llena = false;
        let mut fps = 0u32;
        let mut cuadros = 0u32;
        let mut t_fps = sys::sceKernelGetSystemTimeWide();
        let mut aviso_t = 0;
        let mut cam_mala = false;
        let mut midiendo: Option<Midiendo> = None;
        // dos consolas: el mando de esta en el paso anterior, y si la forma pedida ya está leída aquí
        let (mut red_prev, mut leida_aqui) = (CtrlButtons::empty(), false);

        while !app.salir {
            // ---- lógica a paso fijo de 60 Hz: tantos pasos como vblanks desde el cuadro anterior (1 a 60 FPS, 2 a
            //      30), así el juego y las animaciones van a la misma velocidad entre 30 y 60 FPS; por debajo de 30 se
            //      ralentiza (MAX_PASOS). Un vblank sin cuadro nuevo también cuenta (triple búfer: se ve 2 vblanks)
            if omitido {
                esperar_ge(); // what this frame is about to write may be in use by the one still being drawn
            }
            let vc = sys::sceDisplayGetVcount();
            // (lo que un cuadro largo deja sin dar se guarda en `deuda` y lo pagan los siguientes que vayan sobrados: sin eso, cada
            // tirón por debajo de 30 FPS se veía a cámara lenta)
            let pasados = red::pasados(vc.wrapping_sub(vc_logica));
            // (also in the win poses, the result and the pause menu: they went slower than the fight)
            deuda = if en_batalla_antes && pasados <= TIRON_MAX { deuda } else { 0 };
            let toca = pasados + deuda;
            let mut pasos = toca.clamp(1, MAX_PASOS);
            vc_logica = vc;
            medida_cpu_marca(medida_cpu::Parte::Resto);
            if midiendo.as_ref().and_then(|m| m.cpu.as_ref()).is_some_and(|m| m.tramo() == 1) {
                // «GE parado»: la CPU sin el GE leyendo la memoria a la vez
                esperar_ge();
                medida_cpu_marca(medida_cpu::Parte::Espera);
            }
            // un cuadro de dos pasos lleva una actualización entera: si la anterior está a medias, este da solo el que le
            // falta y deja el otro para el siguiente. Si no, los efectos correrían a mitad de una actualización y las
            // técnicas pegarían antes o después según los FPS
            if pasos == 2 && bat.pelea && !app.pausa && bat.en_tick() {
                pasos = 1;
            }
            deuda = if pasados <= TIRON_MAX { toca.saturating_sub(pasos).min(DEUDA_MAX) } else { 0 };
            let t_logica = sys::sceKernelGetSystemTimeWide();
            // ¿algún paso de 30 Hz (efectos, nubes, HUD) en este cuadro? Con 2 pasos hay exactamente uno
            // BtlChange_RequestChara / BtlChange_IsLoadedFor: la forma nueva se lee mientras dura la animación de la
            // transformación, del jugador o de la CPU, con el combate parado (datos/lector.rs)
            {
                let forma_de = |pers: usize, forma: Option<usize>, traje: usize, danado: bool| {
                    let f = *modelo::personajes()[pers].formas.get(forma?)?;
                    Some((f.chara, (traje as u32).min(f.trajes.saturating_sub(1)) + if danado { 4 } else { 0 }))
                };
                let activo = matches!(app.modo, ModoTest::Pasivo | ModoTest::Agresivo);
                let pide = forma_de(app.personaje, bat.forma_pedida(), app.traje, app.danado).or_else(|| {
                    let d = cpu.b.forma_pedida().filter(|_| app.modo == ModoTest::Agresivo);
                    forma_de(app.p2.personaje, d, app.p2.traje, app.p2.danado)
                }).or_else(|| {
                    // el relevo de un equipo (0xF3 y 0xF6)
                    let l = [bat.relevo_pide(), cpu.b.relevo_pide()].iter().position(|&x| x)?;
                    let m = equipos[l].m[equipos[l].destino()];
                    forma_de(m.personaje, Some(m.forma), m.traje, m.danado)
                });
                // la ropa que se rompe (BtlAct_SetFormCurrent): el mismo personaje, con su modelo dañado
                let agr = app.modo == ModoTest::Agresivo;
                let (pj, pr) = (bat.pide_ropa(&params), cpu.b.pide_ropa(params_riv()));
                // (or already torn, with its model still to come)
                let rota = ropa_de(&bat, &cpu);
                let falta = [0, 1].map(|l| rota[l] && !ropa_vista[l]);
                let de_quien = if !activo || pide.is_some() {
                    None
                } else if (pj[1] || agr && pr[0] || falta[0]) && !app.danado {
                    Some(0)
                } else if (pj[0] || agr && pr[1] || falta[1]) && !app.p2.danado {
                    Some(1)
                } else {
                    None
                };
                let ropa = de_quien.and_then(|l| if l == 0 {
                    forma_de(app.personaje, Some(app.transformacion), app.traje, true)
                } else {
                    forma_de(app.p2.personaje, Some(app.p2.transformacion), app.p2.traje, true)
                });
                match ropa {
                    Some((c, n)) => lector::pedir_traje(c, n),
                    // (torn in the last step and not put on yet: what has been read is still needed, `ropa_por_poner`)
                    None if lector::de_traje() && !app.recargar && !app.recargar_p2 && !ropa_por_poner(&ropa_vista, &bat, &cpu) => lector::soltar(),
                    None => {}
                }
                match pide {
                    Some((c, n)) if activo => lector::pedir(c, n),
                    _ if !activo => lector::soltar_todo(),
                    _ => {}
                }
                let pide = pide.is_some() && activo;
                lector::nadie_la_recoge(pide);
                let leida = lector::paso(pide || ropa.is_some(), !(*(&raw const PARTNER)).a_la_vista());
                if activo {
                    adelantar_formas(&app, &params, en_batalla_antes && (matches!(asalto.estado, asalto::Estado::Vistas | asalto::Estado::Entrada) || app.pausa)
                        && midiendo.is_none());
                }
                // The fight doesn't wait for the torn clothes (BtlChange_IsLoadedFor), as it already didn't between two consoles: with a slow card the last
                // frame of the technique stayed on the screen, dragon and all, for seconds. They are put on when they have been read
                (bat.ropa_lista, cpu.b.ropa_lista) = (true, true);
                ropa_leida = de_quien.filter(|_| ropa.is_some() && leida);
                // con dos consolas, cuando lo han leído las dos (en el paso, más abajo)
                leida_aqui = pide && leida;
                // viendo una repetición: al grabarla ya estaba leído, y aquí todavía no
                if pide && !leida && !app.pausa && repeticion::rep().espera(pasos) {
                    pasos = 0;
                }
                if !red::jugando() {
                    (bat.tr_listo, cpu.b.tr_listo) = (leida, leida);
                    (bat.relevo.listo, cpu.b.relevo.listo) = (leida, leida);
                }
            }
            if fundido.acabado() {
                esperar_ge();
                fundido.soltar();
            }
            let mut paso30 = false;
            n_cuadro += 1;
            let mut en_batalla = false;
            let mut col_us = 0u32;
            for k in 0..pasos {
                if !paso_juego {
                    // ScrXfade_Update y HudNotice_Update (30 Hz; `paso_juego` se invierte justo debajo)
                    fundido.paso();
                    if !app.pausa {
                        aviso_final.paso();
                    }
                }
                // StgGlare_Update: un paso por cuadro del juego (60 Hz)
                // (midiendo el GE, el sol, las nubes, el agua y las texturas del escenario quietos)
                if midiendo.is_none() {
                    glare_est.paso(sol_visible);
                }
                // los efectos corren al acabar la actualización, como en el juego (EftScene_Update va detrás de los
                // luchadores): el paso en que toca es el segundo de los dos de la lógica. Según cuándo empezaba el
                // combate caía en el primero, y las técnicas salían una actualización antes o después
                // (mientras posan nadie avanza la batalla: con su cuenta quieta, la mitad de las veces no corría nunca lo
                // de 30 Hz y el fundido de la pose se quedaba tapando la pantalla)
                // (si se graba, también en el Ready: las entradas de los dos duran lo que sus voces, y la IA salía de él una
                // actualización antes o después)
                if (bat.pelea || repeticion::rep().modo != repeticion::Modo::Nada) && !app.pausa && !asalto.posando() {
                    paso_juego = !bat.en_tick();
                }
                paso_juego = !paso_juego;
                // paused, the effects don't take their step either: beams, particles, auras and dust stay where they are
                let quieto = app.pausa && en_batalla_antes;
                paso30 |= paso_juego && !quieto;
                // las nubes del cielo avanzan a 30 Hz, como EftStageScroll_Update
                if paso_juego {
                    if let Some(c) = cielo_act.as_mut().filter(|_| midiendo.is_none() && !quieto) {
                        c.paso();
                    }
                    // EftSurf_Update y BtlStage_UpdateTimers (30 Hz, sin pausa)
                    if !app.pausa && midiendo.is_none() {
                        escenario::paso();
                        destructibles::paso();
                        if let Some(s) = superficies_act.as_mut() {
                            s.paso();
                        }
                    }
                    // StgTint_Update (30 Hz) con el bit 0x12 de cualquiera de los dos peleadores (BtlFx_UpdateStageFx) o con un
                    // EftRushShot enganchado a la secuencia (EftRushShot_Update / Term, eft_k.c:2317 / 2292)
                    let pide = matches!(app.modo, ModoTest::Pasivo | ModoTest::Agresivo)
                        && (bat.oscurece_escena() || (agresivo && cpu.b.oscurece_escena())
                            || (*(&raw const RANURAS)).oscurece() || (*(&raw const RANURAS_R)).oscurece());
                    tinte_esc.paso(pide, app.pausa);
                }
                // ---- entrada (flancos + auto-repetición de arriba/abajo)
                // Peek (la última muestra, sin esperar): Read se bloquea hasta la muestra siguiente, que llega en el vblank,
                // y eso era una espera al vblank escondida en cada cuadro (y dos con dos pasos)
                sys::sceCtrlPeekBufferPositive(&mut pad, 1);
                // dos consolas (red/red.rs): el mando de aquí se envía, y la pelea sigue con los de los dos a la vez. Los menús de la
                // batalla y START los lleva cualquiera de ellos: `pad` pasa a ser la suma
                let mut red_primero = None;
                if red::jugando() {
                    let en_tick = (bat.pelea && !app.pausa && !asalto.posando()).then(|| bat.en_tick());
                    let b = pad.buttons;
                    let nuevo = b & !core::mem::replace(&mut red_prev, b);
                    let choca = if red::yo() == 0 { bat.accion_choque() } else { cpu.b.accion_choque() };
                    let e = entrada_de_mando(b, nuevo, &pad, &app.combate.reglas, choca, &mut choque_b, red::toca_primero(en_tick));
                    let voz = [0, 1].map(mezclador::voz_sonando);
                    let t = red::toma(&e, mando_menus(b, nuevo, &pad) | if leida_aqui { red::protocolo::bit::LEIDA } else { 0 }
                        | (voz[0] as u32 | (voz[1] as u32) << 1) << red::protocolo::bit::VOZ);
                    red_primero = red::paso(en_tick, t, || suma_de_la_pelea(&bat, &cpu, &riv));
                    (pad.buttons, pad.lx, pad.ly) = (CtrlButtons::empty(), 128, 128);
                    if red_primero == Some(true) && red::prueba() {
                        guion::trazar(red::n() as i32 - 1, &bat, &riv, cpu.jug.salud, None);
                    }
                    if red_primero.is_some() {
                        pad.buttons = botones_de_menus(red::de_los_dos());
                        let leida = red::leida();
                        (bat.tr_listo, cpu.b.tr_listo) = (leida, leida);
                        (bat.relevo.listo, cpu.b.relevo.listo) = (leida, leida);
                    } else {
                        // se ha ido el otro: aquí también se acaba
                        app.pausa = false;
                        app.modo = ModoTest::Ninguno;
                    }
                }
                let mut b = pad.buttons;
                if app.combate.prueba && en_batalla_antes {
                    // `tecla` de pruebas.txt
                    if let Some(t) = app.combate.tecla(n_teclas) {
                        b |= [CtrlButtons::UP, CtrlButtons::DOWN, CtrlButtons::LEFT, CtrlButtons::RIGHT, CtrlButtons::CROSS,
                            CtrlButtons::CIRCLE, CtrlButtons::SQUARE, CtrlButtons::TRIANGLE, CtrlButtons::START]
                            [t as usize - 1];
                    }
                    n_teclas += 1;
                } else {
                    n_teclas = 0;
                }
                let nuevo = b & !prev;
                let mantener = b.intersects(CtrlButtons::UP | CtrlButtons::DOWN | CtrlButtons::LEFT | CtrlButtons::RIGHT)
                    && b.bits() == prev.bits();
                repetir = if mantener { repetir + 1 } else { 0 };
                let rep = repetir > 15 && repetir % 4 == 0;
                let botones = Botones {
                    arriba: nuevo.contains(CtrlButtons::UP) || (rep && b.contains(CtrlButtons::UP)),
                    abajo: nuevo.contains(CtrlButtons::DOWN) || (rep && b.contains(CtrlButtons::DOWN)),
                    izq: nuevo.contains(CtrlButtons::LEFT) || (rep && b.contains(CtrlButtons::LEFT)),
                    der: nuevo.contains(CtrlButtons::RIGHT) || (rep && b.contains(CtrlButtons::RIGHT)),
                    aceptar: nuevo.contains(CtrlButtons::CROSS),
                    volver: nuevo.contains(CtrlButtons::CIRCLE),
                };
                prev = b;
                // prueba rápida lanzada (menu::lanzar_prueba): el combate empieza cuando ya están cargados los dos
                // lados y el mapa (el mapa se carga al final del cuadro en que cambia; los lados, más abajo en el paso)
                if app.prueba_pendiente.is_none() {
                    registro::carga(false);
                }
                let cargado_todo = app.cargar.is_none() && !app.recargar && !app.recargar_p2 && app.mapa_cargado == app.mapa
                    && app.cielo_cargado == app.cielo;
                // (con dos consolas, cuando han acabado las dos)
                let juntos = app.prueba_pendiente.is_none() || red::esperar_al_otro(cargado_todo);
                if app.prueba_pendiente.is_some() && red::perdida() && !red::jugando() {
                    red::cerrar();
                }
                if let Some((modo, guardia)) = app.prueba_pendiente.filter(|_| juntos) {
                    if app.cargar.is_none() && !app.recargar && !app.recargar_p2 && app.mapa_cargado == app.mapa
                        && app.cielo_cargado == app.cielo
                    {
                        app.prueba_pendiente = None;
                        app.modo = modo;
                        app.rival_guardia = guardia;
                        // siempre un combate nuevo (la batería encadena combates sin pasar por el menú)
                        en_batalla_antes = false;
                    }
                }
                if red::jugando() && !matches!(app.modo, ModoTest::Pasivo | ModoTest::Agresivo) {
                    red::cerrar();
                }
                en_batalla = matches!(app.modo, ModoTest::Pasivo | ModoTest::Agresivo);
                // cambiar de pasivo a agresivo (o al revés) desde el menú empieza el combate otra vez
                let agresivo_ahora = app.modo == ModoTest::Agresivo;
                if en_batalla && en_batalla_antes && agresivo_ahora != agresivo {
                    en_batalla_antes = false;
                }
                if en_batalla && !en_batalla_antes {
                    // los botones que siguen pulsados desde el menú (la X que eligió el test) no cuentan hasta soltarlos
                    bloqueados = b;
                    if red::activa() && !red::jugando() {
                        // las dos consolas empiezan igual: ni el mando de antes ni a qué mitad de la actualización se había llegado
                        red::empezar();
                        (prev, bloqueados, repetir) = (CtrlButtons::empty(), CtrlButtons::empty(), 0);
                        (paso_juego, red_prev) = (true, pad.buttons);
                    }
                    empieza_la_cola(&mut app.combate);
                    // un equipo empieza siempre con el suyo, también en la revancha
                    for (l, x) in app.combate.equipos.iter_mut().enumerate().filter(|(l, x)| x.n > 1 || *l == 1 && cola::cola().hay()) {
                        let i = x.primero as usize;
                        if !revancha {
                            x.m[i] = if l == 0 {
                                (app.personaje as u16, app.transformacion as u8, app.traje as u8, app.danado)
                            } else {
                                (app.p2.personaje as u16, app.p2.transformacion as u8, app.p2.traje as u8, app.p2.danado)
                            };
                        }
                        let (pers, forma, traje, danado) = x.m[i];
                        if l == 0 && app.personaje != pers as usize {
                            (app.personaje, app.transformacion) = (pers as usize, forma as usize);
                            (app.traje, app.danado) = (traje as usize, danado);
                            forma_ini = app.transformacion;
                            app.recargar = true;
                        } else if l == 1 && app.p2.personaje != pers as usize {
                            app.p2 = menu::Jugador2 { personaje: pers as usize, transformacion: forma as usize,
                                traje: traje as usize, danado, estado: app.p2.estado };
                            p2_forma_menu = forma as usize;
                            app.recargar_p2 = true;
                            recarga_cpu = true;
                        }
                    }
                    let con_equipos = app.modo == ModoTest::Agresivo;
                    equipos = [0, 1].map(|l| if con_equipos {
                        montar_equipo(l, &app.combate.equipos[l], &app.combate.objetos[l])
                    } else {
                        equipo::Equipo::NADIE
                    });
                    entra = [equipos[0].hay() && app.recargar, equipos[1].hay() && app.recargar_p2];
                    let obj = objetos_de(&app, &equipos);
                    for (e, o) in equipos.iter_mut().zip(&obj) {
                        if app.combate.prueba || o.tiene(0x1B) {
                            e.medidor = equipo::LLENO;
                        }
                    }
                    // PauseMenu_Reset, y Battle_Reset aclara la pantalla en 1 s
                    menu_bat.reiniciar();
                    (app.pausa, mb_sale, mb_nuevo) = (false, None, 0);
                    velo.empezar(1.0, 1.0, 0.0);
                    velo_blanco = false;
                    (msj_antes, msj_primero) = ([[true; 2]; 2], false);
                    // (la colocación de sus secuencias se llena al cargar el escenario o la forma: se conserva)
                    let lugar = bat.lugar_paso;
                    bat = batalla::Batalla::nuevo();
                    bat.lugar_paso = lugar;
                    oculto_anim = [false; 2];
                    mov1 = None;
                    riv = rival::Rival::nuevo();
                    riv.pos = bat.opp;
                    colocar_inicio(&mut bat, &mut riv, esc_lugar);
                    if let Some((centro, [j, r])) = sitios_relevo(esc_lugar)
                        .filter(|_| app.combate.historia.is_some() || equipos.iter().any(|e| e.varios()))
                    {
                        (bat.relevo.centro, bat.relevo.inicio) = (centro, [j, r]);
                    }
                    // vida, ki y Blast del principio del combate de cada personaje (BtlMember_LoadParams)
                    params.equipar(obj[0]);
                    params_riv_mut().equipar(obj[1]);
                    bat.quitar_puestas(obj[0]);
                    cpu.b.quitar_puestas(obj[1]);
                    params.escalar(bat.stats.escalas(false));
                    params_riv_mut().escalar(cpu.b.stats.escalas(false));
                    riv.empezar(params_riv());
                    bat.ki = params.ki_inicial;
                    bat.blast_max = params.stocks * 100000;
                    bat.blast = if obj[0].blast_lleno() { bat.blast_max } else { 0 };
                    rival_ant = riv.pos;
                    rmov = None;
                    agresivo = agresivo_ahora;
                    ia::del_miembro(equipos[1].activo);
                    if agresivo {
                        cpu.altura = cargado_riv.as_ref().map(|c| c.altura).unwrap_or(1.9);
                        ia::TIPO = app.combate.tipos_ia[equipos[1].activo.min(4)];
                        cpu.empezar(&mut riv, &bat, riv_modelo.0, &params, params_riv()); // la IA del personaje del rival
                        llenar_lugar(&mut cpu.b, riv_modelo.0, esc_lugar);
                        let cpu1 = app.combate.cpu1 || guion_act.as_ref().is_some_and(|g| g.piloto);
                        cpu::poner_piloto(cpu1);
                        (bat.piloto, piloto_de) = (cpu1, PILOTO_NADIE);
                        nivel_aplicado = ia::nivel_cpu();
                    }
                    // la ropa rota en el combate anterior, entera otra vez
                    remendar(&mut ropa_nueva, &mut app, &mut recarga_cpu);
                    ropa_vista = [app.danado, app.p2.danado];
                    poner_ropa(ropa_vista, &mut bat, &mut cpu);
                    choque = choque::Choque::nuevo();
                    choque_aviso = None;
                    parada = parada::Parada::nueva();
                    // cada combate empieza con el rival en la forma elegida en el menú (la recarga del P2, más abajo)
                    if app.p2.transformacion != p2_forma_menu {
                        app.p2.transformacion = p2_forma_menu;
                        app.recargar_p2 = true;
                        recarga_cpu = true;
                    }
                    combo_jug = hud_combo::Combo::nuevo(params.vida_max);
                    aura_j = aura::Aura::nuevo();
                    aura_r = aura::Aura::nuevo();
                    carga_j.reiniciar();
                    (*(&raw mut CARGA_R)).reiniciar();
                    (*(&raw mut RANURAS_R)).vaciar();
                    (*(&raw mut KIBLASTS_R)).vaciar();
                    efe_sal_r = None;
                    atr_propio_r = 0;
                    atr_medio = [0; 2];
                    aura_pos_ant_r = [riv.pos[0] * 10.0, -riv.pos[1] * 10.0, -riv.pos[2] * 10.0];
                    (*(&raw mut PARTES)).vaciar();
                    (*(&raw mut trazos::TRAZOS)).vaciar();
                    (*(&raw mut RANURAS)).vaciar();
                    (*(&raw mut KIBLASTS)).vaciar();
                    (*(&raw mut IMPACTOS)).vaciar();
                    (*(&raw mut CHISPAS)).vaciar();
                    (*(&raw mut LUCHA)).vaciar();
                    (*(&raw mut TRANSF)).vaciar();
                    (*(&raw mut RAYOS_C)).iter_mut().for_each(|r| r.vaciar());
                    (*(&raw mut RESP)).iter_mut().for_each(|r| r.vaciar());
                    resp_pide = [None; 2];
                    (*(&raw mut ONDAS)).vaciar();
                    (*(&raw mut COMBATE)).vaciar();
                    (destello, desenfoque) = (pantalla::Destello::nuevo(), pantalla::Desenfoque::nuevo());
                    atr_acum_r = 0;
                    anim::INCLINA = [0.0; 2];
                    (tr_fx_acum, voz_forma) = (0, [0; 2]);
                    tr_tipo_pend = None;
                    atr_acum = 0;
                    efe_sal = None;
                    aura_pos_ant = [bat.pos[0] * 10.0, -bat.pos[1] * 10.0, -bat.pos[2] * 10.0];
                    hud = hud_tex.as_ref().map(hud::Hud::nuevo);
                    hud_combo = hud_combo_tex.as_ref().map(hud_combo::HudCombo::nuevo);
                    hud_aviso = hud_aviso_tex.as_ref().map(hud_aviso::HudAviso::nuevo);
                    (ko_riv_ant, ko_jug_ant, herido_riv, herido_jug) = (false, false, false, false);
                    inicio_avisos = 0;
                    demo_t = 0;
                    boton = aviso_boton::AvisoBoton::nuevo();
                    fila = fila_botones::Fila::nueva();
                    // los modos 5, 6 y 7 empiezan en el Ready, sin vistas ni entradas (gBtlSeqTblMode5to7)
                    let con_asalto = agresivo && app.combate.con_asalto() && !matches!(app.combate.modo, 5..=7);
                    asalto = asalto::Asalto::nuevo(esc_lugar.is_some(), con_asalto);
                    practica::poner(app.combate.modo);
                    if app.combate.prueba && practica::activa() {
                        ia::NIVEL_EXACTO = -1; // el muñeco; desde el menú, lo que diga la pelea
                    }
                    REMATE = !matches!(app.combate.modo, 4..=7);
                    testigo::empezar();
                    (sucesos, hecho) = (testigo::Testigo::nuevo(), false);
                    // la vida con la que empieza cada uno (BtlMember_LoadParams)
                    vidas_del_principio(&mut equipos, &app.combate, [&mut cpu.jug, &mut riv]);
                    // el sitio del rival, para la primera escena de la historia (en la pelea se copia en cada paso)
                    let [j, r] = bat.relevo.inicio;
                    (cpu.b.relevo.inicio, cpu.b.relevo.centro) = ([r, j], bat.relevo.centro);
                    guia = app.combate.historia.filter(|_| agresivo).and_then(|c| guia::Guia::nueva(c));
                    if guia.is_some() {
                        asalto = asalto::Asalto::historia();
                    }
                    let reglas = app.combate.reglas;
                    cronometro = reglas::Reloj::nuevo(&reglas);
                    if let Some(q) = app.combate.queda {
                        cronometro.poner(q as i32);
                    }
                    (reloj_hud, primero) = (reloj::RelojHud::nuevo(), reglas::Primero::default());
                    (bat.cam.distancia, bat.cam.quieta) = (reglas.camara, !reglas.temblor);
                    if mezclador::opciones(reglas.locutor, reglas.mono, reglas.japones) {
                        (*(&raw mut SON_CARGA)).chara = [u32::MAX; 2];
                    }
                    // BtlSeqIntroTalk_Setup
                    let charas = [modelo::personajes()[app.personaje].formas[app.transformacion].chara, riv_modelo.0];
                    let azar = red::semilla().map_or_else(|| sys::sceKernelGetSystemTimeLow() >> 4, |s| s.wrapping_add(red::n()));
                    let azar = empieza_la_repeticion(app.combate.modo == 0 && agresivo && !app.combate.prueba && guia.is_none(),
                        guion_act.is_some(), azar, &mut bat, &mut cpu);
                    if guion_act.is_none() {
                        cpu::sembrar_ia(&mut cpu, azar);
                    }
                    if repeticion::rep().modo != repeticion::Modo::Nada {
                        paso_juego = true;
                    }
                    cpu.b.humano = red::activa();
                    if red::activa() {
                        // (la revancha, con otra suerte)
                        bat.sembrar(azar.wrapping_mul(0x9E37_79B9));
                        cpu.b.sembrar(azar.wrapping_mul(0x85EB_CA6B));
                        (cpu.b.cam.distancia, cpu.b.cam.quieta) = (reglas.camara, !reglas.temblor);
                    }
                    charla = charlas::entradas(tablas_charla(charas), azar);
                    asalto.orden = charla.lado;
                    (pose_carga, pose_estalla, aviso_final) = ([false; 2], [false; 2], aviso_final::AvisoFinal::nuevo());
                    if cam_pose.take().is_some() {
                        // las cámaras de las poses estaban en el sitio de las de sus técnicas
                        let formas = modelo::personajes()[app.personaje].formas;
                        camara_juego::cargar_camtec(formas[app.transformacion].chara);
                    }
                    if !core::mem::take(&mut revancha) {
                        forma_ini = app.transformacion;
                    } else if app.transformacion != forma_ini {
                        app.transformacion = forma_ini; // la revancha empieza con la forma del principio
                        app.recargar = true;
                    }
                    combo_riv = hud_combo::Combo::nuevo(riv.salud);
                    // prueba rápida (interfaz/pruebas.rs): sin Ready / Fight, ki y barras iniciales y técnica automática
                    if !app.combate.ready {
                        demo_t = 24 + 60;
                    }
                    // los carteles "Ready" / "Fight!" (HudNotice_Show 0 / 1) no salen: la cuenta de los avisos ya acabada
                    if app.combate.ocultar_carteles() {
                        inicio_avisos = -1;
                    }
                    fin_prueba = pruebas::Fin::nuevo();
                    if app.combate.prueba {
                        registro::borrar(b"fin_prueba.txt\0");
                    }
                    pruebas::aplicar_recursos(&app.combate.r[0], &mut bat,
                        app.combate.tecnica == Some(pruebas::Tecnica::Ranura(4)));
                    if agresivo {
                        pruebas::aplicar_recursos(&app.combate.r[1], &mut cpu.b, false);
                    }
                    tec_auto = app.combate.tecnica.map(|t| (t, 0));
                    if let Some(t) = app.combate.tecnica {
                        registro::linea(&[b"prueba: tecnica automatica ", t.nombre().as_bytes()]);
                    }
                    // batería de habilidades: estado_prueba.txt dice qué empieza (lo lee Logic/herramientas/test_habilidades.ps1)
                    if let Some((bt, _)) = app.bateria {
                        bat_pasos = 0;
                        motivo_no = None;
                        let r = bt.ranura as usize;
                        let (id, tipo) = if r >= 2 {
                            let t = params.tec[r - 2];
                            (t.id as i32, pruebas::tipo_tecnica(t.tipo))
                        } else {
                            let h = params.hab[r.min(1)];
                            (h.id as i32, pruebas::tipo_habilidad(h.secuencia))
                        };
                        let tipo = if id <= 0 { "vacia (sin habilidad en la ranura)" } else { tipo };
                        let pj = &modelo::personajes()[app.personaje];
                        let forma = pj.formas.get(app.transformacion).map(|f| f.nombre).unwrap_or("?");
                        let (mut b1, mut b2, mut b3, mut b4) = ([0u8; 24], [0u8; 24], [0u8; 24], [0u8; 12]);
                        // inicio|n|personaje (índice)|forma (índice)|personaje|forma|habilidad|id|tipo
                        registro::anadir_a(b"estado_prueba.txt\0", &[b"inicio|", registro::num(bt.n as i64, &mut b1), b"|",
                            registro::num(app.personaje as i64, &mut b2), b"|", registro::num(app.transformacion as i64, &mut b3),
                            b"|", pj.nombre.as_bytes(), b"|", forma.as_bytes(), b"|",
                            pruebas::Tecnica::Ranura(bt.ranura).nombre().as_bytes(), b"|",
                            pruebas::hex((id as u32) & 0xFFFF, &mut b4), b"|", tipo.as_bytes()]);
                    }
                    potenciado_ant = bat.potenciado;
                }
                if !en_batalla {
                    anim::fundido_por_cuadros();
                }
                if !en_batalla && en_batalla_antes {
                    remendar(&mut ropa_nueva, &mut app, &mut recarga_cpu);
                    app.anim_pedida = Some(app.anim); // vuelve la animación elegida en el menú
                }
                en_batalla_antes = en_batalla;
                let mut entrada = batalla::Entrada::default();
                bloqueados &= b; // un botón soltado deja de estar bloqueado
                let b = b - bloqueados;
                let nuevo = nuevo - bloqueados;
                if en_batalla {
                    // control del personaje; START vuelve al menú
                    let eje = |v: u8| {
                        let x = (v as f32 - 128.0) / 127.0;
                        if x.abs() < 0.25 { 0.0 } else { x }
                    };
                    // asignación PSP (Docs/controles_psp.md): L = L2, cruceta arriba/abajo = R1/R2, R = L1,
                    // SELECT = R3, botones frontales sin cambios. La cruceta izquierda/derecha no hace nada: en el
                    // juego original no hay combates por parejas (las órdenes al compañero eran de Tag Team).
                    // Los toques, mantener y dobles toques los saca batalla.rs del historial de botones mantenidos.
                    let choca = bat.accion_choque();
                    entrada = match red_primero {
                        Some(p) => {
                            cpu.prueba_entrada = Some(red::entrada(1, p));
                            red::entrada(0, p)
                        }
                        None => entrada_de_mando(b, nuevo, &pad, &app.combate.reglas, choca, &mut choque_b, paso_juego),
                    };
                    // los modos sin menú del resultado se dejan solos
                    if let Some(s) = sale_solo(app.combate.modo, &asalto, nuevo.contains(CtrlButtons::START), &cronometro).filter(|_| mb_sale.is_none()) {
                        mb_sale = Some((s, 0));
                        velo.empezar(if app.combate.modo == 7 { 2.0 } else { 1.0 }, 0.0, 1.0);
                    }
                    // START abre el menú de pausa durante el combate (BtlSeqFight_Update); mientras se posa, salta la escena
                    if nuevo.contains(CtrlButtons::START) && !asalto.posando() && app.combate.modo != 7 {
                        if letra.is_none() {
                            app.modo = ModoTest::Ninguno;
                        } else if bat.pelea && asalto.estado == asalto::Estado::Combate {
                            app.pausa = true;
                        }
                    }
                    if let Some((l, _)) = letra.as_ref().filter(|_| app.pausa || (asalto.resultado() && app.combate.modo < 2)) {
                        if asalto.resultado() {
                            repeticion::rep().cerrar();
                        }
                        menu_batalla::con_repeticion(repeticion::rep().hay(), repeticion::con_menu());
                        // las direcciones: la cruceta o el stick
                        let (sx, sy) = (eje(pad.lx), eje(pad.ly));
                        let d = (b.contains(CtrlButtons::UP) || sy < -0.5) as u8 | ((b.contains(CtrlButtons::DOWN) || sy > 0.5) as u8) << 1
                            | ((b.contains(CtrlButtons::LEFT) || sx < -0.5) as u8) << 2
                            | ((b.contains(CtrlButtons::RIGHT) || sx > 0.5) as u8) << 3;
                        mb_nuevo |= d & !core::mem::replace(&mut mb_dir, d) | (nuevo.contains(CtrlButtons::CROSS) as u8) << 4
                            | (nuevo.contains(CtrlButtons::TRIANGLE) as u8) << 5 | (nuevo.contains(CtrlButtons::START) as u8) << 6;
                        if paso_juego && mb_sale.is_none() {
                            let n = core::mem::take(&mut mb_nuevo);
                            let r = mb_repite.paso(d, n & 15);
                            let t = menu_batalla::Teclas { arriba: n & 1 != 0, abajo: n & 2 != 0, aceptar: n & 16 != 0,
                                atras: n & 32 != 0, start: n & 64 != 0, rep: [0, 1, 2, 3].map(|i| r & 1 << i != 0) };
                            let raiz = menu_batalla::raiz(app.pausa, app.combate.modo, repeticion::rep());
                            menu_bat.nivel = ia::nivel_cpu();
                            match menu_bat.paso(l, raiz, &t, menu_batalla_ge::lista(0)) {
                                menu_batalla::Paso::Cerrado => {
                                    app.pausa = false;
                                    bloqueados = b; // lo que siga pulsado no cuenta hasta soltarlo
                                }
                                menu_batalla::Paso::Elige(s) => {
                                    mb_sale = Some((s, 0));
                                    velo.empezar(1.0, 0.0, 1.0);
                                }
                                menu_batalla::Paso::Nada => {}
                            }
                            if let Some(n) = menu_bat.nivel_nuevo.take() {
                                ia::a_todos(n); // BtlAiMgr_SetLevel; la IA lo toma más abajo (`nivel_aplicado`)
                            }
                            menu_bat.sonidos().for_each(|n| {
                                mezclador::tocar(1, n);
                            });
                        }
                    }
                    if let Some((s, n)) = mb_sale.as_mut().filter(|_| paso_juego) {
                        *n += 1;
                        let largo = if app.combate.modo == 7 { 66 } else { 36 };
                        if !matches!(*s, menu_batalla::Sale::OtraVez | menu_batalla::Sale::Ver) {
                            mezclador::desvanecer(1.0 - *n as f32 / largo as f32); // the music goes with the picture
                        }
                        if *n >= largo {
                            if matches!(*s, menu_batalla::Sale::OtraVez | menu_batalla::Sale::Ver) {
                                repeticion::rep().pedir(*s == menu_batalla::Sale::Ver);
                                revancha = true;
                                en_batalla_antes = false; // el paso siguiente empieza el combate otra vez
                            } else {
                                asalto.abandona = s.motivo();
                                lentos.escribir();
                                app.modo = ModoTest::Ninguno;
                                app.pausa = false;
                            }
                        }
                    }
                    if paso_juego {
                        velo.avanzar();
                    }
                    if app.pausa {
                        entrada = batalla::Entrada::default();
                    }
                    // sin entrada ni burla por espera: el combate en reposo (o, midiendo la CPU, cargando ki)
                    let carga_medida = midiendo.as_ref().and_then(|m| m.cpu.as_ref()).is_some_and(|m| m.carga());
                    if midiendo.is_some() {
                        demo_t = if carga_medida { 24 + 60 } else { 0 };
                    }
                    if carga_medida {
                        bat.ki = 40000.0; // que no se llene durante la medida
                        entrada = batalla::Entrada { carga: true, ..batalla::Entrada::default() };
                    }
                    if let Some(g) = guia.as_mut().filter(|_| !app.pausa) {
                        if nuevo.contains(CtrlButtons::SELECT) {
                            g.pulsa();
                        }
                        // SELECT es del guion: aquí nadie cambia de forma por su cuenta
                        (entrada.transformar_p, entrada.fusion_p) = (false, false);
                        entrada.relevo_p = false; // aquí solo cambia de luchador el guion
                        guia_salta |= nuevo.contains(CtrlButtons::START) && asalto.posando();
                        if paso_juego {
                            g.paso(&mut bat, &mut cpu, &mut riv, &mut equipos, &mut asalto, core::mem::take(&mut guia_salta));
                            if let Some((aclara, s, blanco)) = g.velo.take() {
                                velo_blanco = blanco;
                                velo.empezar(s.max(0.034), if aclara { 1.0 } else { 0.0 }, if aclara { 0.0 } else { 1.0 });
                            }
                            for (l, i, o, ia) in core::mem::take(&mut g.objetos).into_iter().flatten() {
                                app.combate.objetos[l][i] = o;
                                if l == 1 {
                                    app.combate.tipos_ia[i] = ia;
                                }
                                if i == equipos[l].activo {
                                    // el que pelea, ya; los demás, cuando entren
                                    let o = objetos_de(&app, &equipos)[l];
                                    if l == 0 {
                                        params.equipar(o);
                                        bat.stats.objetos_nuevos(o);
                                    } else {
                                        params_riv_mut().equipar(o);
                                        cpu.b.stats.objetos_nuevos(o);
                                        if ia::TIPO != ia {
                                            ia::TIPO = ia;
                                            cpu.recargar_ia(riv_modelo.0, &bat, &riv, &params, params_riv());
                                        }
                                    }
                                }
                            }
                            if core::mem::take(&mut g.limpia) {
                                rival_ant = riv.pos;
                                (*(&raw mut PARTES)).vaciar();
                                (*(&raw mut trazos::TRAZOS)).vaciar();
                                vaciar_efectos_vivos();
                                (mov1, rmov_atacante) = (None, false);
                            }
                            if !asalto.posando() {
                                pose_carga = [false; 2]; // la carga de la escena acaba con ella
                            }
                            if g.fin.is_some_and(|t| t >= 36) {
                                app.modo = ModoTest::Ninguno;
                            }
                        }
                    }
                    // consola contra consola: el mando del luchador 1 es el de su IA, que piensa también en el Ready (BtlAiMgr_Update)
                    if bat.piloto && !app.pausa && !asalto.posando() {
                        let i = equipos[0].activo.min(4);
                        entrada = mando_piloto(&mut piloto_de, (jug_modelo.0, i, nivel_aplicado), app.combate.tipos_ia1[i], &mut bat, &cpu,
                            &riv, &params);
                    }
                    // la espera antes del Ready: entrada neutra para el jugador y para la IA (START sigue saliendo)
                    (bat.historia, cpu.b.historia) = (guia.is_some(), guia.is_some());
                    (son().historia, son().texto) = (guia.is_some(), guia.as_ref().is_some_and(|g| !g.subtitulo().is_empty()));
                    let demo = demo_t < 24 || asalto.sin_mando();
                    if demo {
                        entrada = batalla::Entrada::default();
                    }
                    cpu.bloqueo = demo;
                    if let Some(g) = guia.as_mut().filter(|_| !app.pausa && !demo) {
                        let m = g.mando(&bat, &cpu);
                        entrada = m[0].unwrap_or(entrada);
                        cpu.prueba_entrada = m[1];
                    }
                    if red_primero.is_some() && (demo || app.pausa) {
                        cpu.prueba_entrada = Some(batalla::Entrada::default());
                    }
                    // combate en marcha desde el "Fight!" (BtlSeqReady_Exit, 2 s después del Ready: 24 + 60 pasos de
                    // 30 Hz): el held flag 3 (BtlChar_UpdateSeqFlags); antes, el contador de la burla por espera no cuenta
                    let antes_fight = demo_t < 24 + 60;
                    cpu.ready = antes_fight;
                    if antes_fight {
                        entrada = entrada.de_ready();
                    }
                    bat.pelea = !antes_fight;
                    cpu.b.pelea = !antes_fight;
                    if paso_juego && antes_fight && !asalto.posando() {
                        demo_t += 1;
                    }
                    // la pasada de golpes de las técnicas, con lo que dejó el paso de los efectos
                    if !app.pausa {
                        (bat.tec_en_camino, cpu.b.tec_en_camino) = (false, false);
                    }
                    if !app.pausa && (efe_sal.is_some() || efe_sal_r.is_some()) {
                        golpes_de_efectos([efe_sal.take(), efe_sal_r.take()], &mut bat, &mut cpu, &mut riv, &params,
                            agresivo, [cargado.as_ref(), cargado_riv.as_ref()], [anims.as_ref(), anims_riv.as_ref()],
                            mov.as_ref(), &mut rmov);
                    }
                    if !app.pausa {
                        sonidos_tocar(&mut bat, &mut cpu, &riv, &params, guion_act.as_ref());
                    }
                    // guion de prueba (guion.txt, combate/guion.rs): sus entradas en vez del mando y la traza de los dos
                    if let Some(g) = guion_act.as_mut().filter(|_| bat.pelea) {
                        let primero = !bat.en_tick();
                        if g.t < 0 {
                            // se vuelve a leer al empezar: un savestate de la espera del "Ready" sirve para cualquier guion
                            if let Some(n) = guion::abrir() {
                                *g = n;
                            }
                            preparar_guion(g, &mut bat, &mut cpu, &mut riv, &mut params,
                                &mut rival_ant);
                        }
                        if primero || g.t >= 0 {
                            if primero {
                                g.t += 1;
                                vidas_del_guion(g, [&mut cpu.jug, &mut riv]);
                                if g.t < g.largo {
                                    let antes = if cpu.reaccionando { cpu.jug.anim_antes() } else { None };
                                    guion::trazar(g.t, &bat, &riv, if agresivo { cpu.jug.salud } else { 0 }, antes);
                                    if agresivo && !g.con_rival() {
                                        guion::trazar_ia(g.t, 1, &cpu.ia);
                                    }
                                } else if g.t == g.largo {
                                    registro::linea(&[b"guion: fin"]);
                                }
                            }
                            if !bat.piloto && g.con_jugador() {
                                entrada = g.entrada(0, primero);
                            }
                            if g.con_rival() {
                                cpu.prueba_entrada = Some(g.entrada(1, primero));
                            }
                        }
                    }
                    // prueba rápida: la técnica automática pulsa por el jugador en cuanto se puede pelear; ki y barras
                    // infinitos (p1_infinito / p2_infinito)
                    if let Some((tec, t)) = tec_auto.filter(|_| bat.pelea) {
                        match pruebas::entrada_tecnica(tec, t) {
                            Some(e) => {
                                entrada = e;
                                tec_auto = Some((tec, t + 1));
                            }
                            None => tec_auto = None,
                        }
                    }
                    mirar_la_repeticion(nuevo, app.pausa, &cpu);
                    if !app.pausa && !asalto.posando() {
                        entrada = paso_de_la_repeticion(entrada, &mut bat, &mut cpu, &riv, &mut asalto);
                    }
                    // señal de fin: tras un ataque del P1, el combate quieto 1 s (el P1 libre y sin proyectiles; el rival
                    // quieto, en guardia o derribado). La espera probar_ppsspp.ps1 -Prueba para capturar y cerrar
                    if app.combate.prueba && bat.pelea {
                        let p1_libre = matches!(bat.accion, batalla::Accion::Neutral | batalla::Accion::Andar
                            | batalla::Accion::AndarCerca | batalla::Accion::Guardia | batalla::Accion::Carga
                            | batalla::Accion::Burla); // la burla por espera no es un ataque
                        let calma = p1_libre && bat.proyectiles.iter().all(|p| p.is_none())
                            && (riv.ko() || matches!(riv.accion, rival::RAccion::Neutral | rival::RAccion::Guardia));
                        let armado = fin_prueba.armado();
                        let senal = fin_prueba.paso(tec_auto.is_some() || !p1_libre, calma);
                        if senal {
                            let mut b = [0u8; 24];
                            let n = registro::num(fin_prueba.n as i64, &mut b);
                            registro::archivo(b"fin_prueba.txt\0", &[b"fin ", n]);
                            registro::linea(&[b"prueba: fin de los ataques ", n]);
                            especial::anotar();
                            app.aviso = texto("Prueba: fin de los ataques");
                            aviso_t = 120;
                        }
                        if !armado && fin_prueba.armado() {
                            // qué empezó el ataque que espera la señal (para entender una señal inesperada)
                            registro::linea(&[b"prueba: ataque visto, accion ", bat.accion.nombre().as_bytes()]);
                        }
                        // batería: la habilidad acaba con la señal o con el tope de 20 s; estado_prueba.txt dice cómo acabó y
                        // se pasa a la siguiente (un combate nuevo) o, si no quedan, "terminado"
                        if let Some((bt, _)) = app.bateria {
                            bat_pasos += 1;
                            if senal || bat_pasos >= pruebas::PASOS_TOPE_BATERIA {
                                let mut b1 = [0u8; 24];
                                let n = registro::num(bt.n as i64, &mut b1);
                                let (r1, r2): (&[u8], &[u8]) = match (senal, motivo_no) {
                                    (false, _) => (b"tiempo agotado", b""),
                                    (true, Some(m)) => (b"no disponible: ", m.as_bytes()),
                                    (true, None) => (b"ok", b""),
                                };
                                registro::anadir_a(b"estado_prueba.txt\0", &[b"fin|", n, b"|", r1, r2]);
                                registro::linea(&[b"bateria: habilidad ", n, b" ", r1, r2]);
                                if !menu::bateria_siguiente(&mut app) {
                                    registro::anadir_a(b"estado_prueba.txt\0", &[b"terminado"]);
                                    registro::linea(&[b"bateria: terminada"]);
                                }
                            }
                        }
                    }
                    pruebas::recursos_infinitos(&app.combate.r[0], &mut bat);
                    if agresivo {
                        pruebas::recursos_infinitos(&app.combate.r[1], &mut cpu.b);
                    }
                } else {
                    let aviso_antes = app.aviso;
                    menu::entrada(&mut m, &mut app, &botones);
                    // SELECT en los menús repite la última prueba rápida (o la automática / la primera de pruebas.txt)
                    if nuevo.contains(CtrlButtons::SELECT) && app.prueba_pendiente.is_none() {
                        let lista = &*(&raw const pruebas::LISTA);
                        let i = app.ultima_prueba.or_else(|| lista.automatica(None)).unwrap_or(0);
                        if i < lista.n {
                            menu::lanzar_prueba(&mut m, &mut app, i);
                        } else {
                            app.aviso = texto("SELECT: no hay pruebas en pruebas.txt");
                        }
                    }
                    if app.aviso != aviso_antes {
                        aviso_t = 120;
                    }
                    // el visor cambia de lado: cada uno recupera su animación y su fotograma, y la vuelve a abrir en
                    // su propio búfer (el del P2 lo pudo usar calcular_plazos)
                    let p2_ahora = menu::visor_p2(&m, &app);
                    if p2_ahora != visor_p2 {
                        visor_p2 = p2_ahora;
                        core::mem::swap(&mut app.anim, &mut app.anim_otro);
                        core::mem::swap(&mut fotograma, &mut fotograma_otro);
                        app.anim_pedida = Some(app.anim);
                        app.anim_paso = 0;
                    }
                    // L: 90° horizontal, R: 90° vertical, alrededor del personaje
                    if nuevo.contains(CtrlButtons::LTRIGGER) {
                        cam.yaw_obj += PI / 2.0;
                    }
                    if nuevo.contains(CtrlButtons::RTRIGGER) {
                        cam.pitch_obj += PI / 2.0;
                    }
                }
                cam.paso();
                if let Some(i) = app.cargar.take() {
                    app.personaje = i;
                    app.recargar = true;
                }
                // BtlChange_SetReady: a quien se le acaba de romper la ropa se le pone el modelo dañado
                if en_batalla {
                    let rota = ropa_de(&bat, &cpu);
                    for l in 0..2 {
                        // (between two consoles, both in the same update, reading it then)
                        if rota[l] && !ropa_vista[l] && (ropa_leida == Some(l) || red::jugando()) {
                            ropa_vista[l] = true;
                            ropa_nueva[l] = true;
                            if l == 0 { (app.danado, app.recargar) = (true, true) } else {
                                (app.p2.danado, app.recargar_p2, recarga_cpu) = (true, true, true);
                            }
                            registro::linea(&[if l == 0 { b"ropa rota (jugador)" as &[u8] } else { b"ropa rota (rival)" }]);
                        }
                    }
                }
                cargar_las_de_luego();
                let recarga = (app.recargar || app.recargar_p2).then(|| {
                    registro::agrupar(en_batalla);
                    registro::crono_empieza();
                    sys::sceKernelGetSystemTimeWide()
                });
                let recargados = [app.recargar, app.recargar_p2];
                if app.recargar {
                    app.recargar = false;
                    esperar_ge(); // el GE puede estar dibujando el modelo y la carga de la forma anterior
                    let forma = modelo::personajes()[app.personaje].formas[app.transformacion];
                    let n = app.traje as u32 + if app.danado { 4 } else { 0 };
                    let (mut b1, mut b2) = ([0u8; 24], [0u8; 24]);
                    registro::linea(&[b"recarga: personaje c", registro::num(forma.chara as i64, &mut b1), b" archivo n",
                        registro::num(n as i64, &mut b2)]);
                    if (forma.chara, n) != jug_modelo || cargado.is_none() {
                        MAPA_POR_CARGAR = (app.mapa != app.mapa_cargado).then_some((app.mapa, app.cielo));
                        cargado = con_clase(modelo::cargar(forma.chara, n), forma.chara, n);
                        jug_modelo = (forma.chara, n);
                        bat.quitar_puestas(objetos_de(&app, &equipos)[0]); // BtlChar_BindObject
                        cpu.jug.sin_ki = false;
                    }
                    montar_vivo(0, forma.chara, cargado.as_ref());
                    partes_lado[0] = partes::INICIAL; // objeto nuevo (BtlObj_SetPartVisible(5))
                    carga_modelo = carga_modelo.wrapping_add(1);
                    registro::linea(&[b"  modelo: ", if cargado.is_some() { b"ok" } else { b"no" }]);
                    // el rival ya no sigue al jugador (combate espejo): es el Player 2, que se elige en Personaje >
                    // Cambiar personaje > Player 2 y se recarga aparte (`app.recargar_p2`, más abajo)
                    if forma.chara != anim_chara {
                        // cada forma (transformación) tiene su propio archivo de animaciones
                        registro::crono(b"model");
                        prever(0, forma.chara, &app);
                        anims = anim::cargar(forma.chara);
                        registro::crono(b"animations");
                        registro::linea(&[b"  animaciones: ", if anims.is_some() { b"ok" } else { b"no" }]);
                        params = batalla::cargar_params(forma.chara);
                        params.equipar(objetos_de(&app, &equipos)[0]);
                        menu_batalla_ge::cargar_lista(0, forma.chara);
                        cpu.jug.cambiar_vida_max(params.vida_max);
                        altura_jug = batalla::leer_altura_param(forma.chara);
                        radio_param[0] = batalla::leer_radio_param(forma.chara);
                        chara_lugar = forma.chara;
                        llenar_lugar(&mut bat, chara_lugar, esc_lugar);
                        registro::crono(b"parameters");
                        calcular_plazos(&mut params, anims.as_ref());
                        registro::crono(b"timings");
                        // calcular_plazos deja en el búfer 2 (el del rival) los ataques de la forma nueva: el rival
                        // vuelve a abrir el suyo (sin esto repetía la última patada medida y movía la cámara fijada)
                        rmov = None;
                        aura_tipo = tipo_aura(forma.chara);
                        fl0[0] = flags0(forma.chara);
                        cargar_carga(carga_j, forma.chara);
                        registro::crono(b"charge effects");
                        tecnicas_o_luego(0, forma.chara, en_batalla);
                        registro::crono(b"blast effects");
                        camara_juego::cargar_camtec(forma.chara); // animaciones de cámara de las técnicas
                        cuerpo::cargar(0, forma.chara); // volúmenes del cuerpo (golpe cuerpo a cuerpo por contacto)
                        cara = cargar_cara(forma.chara); // cara del HUD
                        registro::linea(&[b"  parametros: ", if params.con_atk { b"con registros de ataque" } else { b"ok" }]);
                        mov = None; // los búferes de movimiento eran del archivo anterior
                        bat.f = 0.0; // el fotograma era de la animación del archivo anterior (otra longitud)
                        mov1 = None;
                        anim_chara = forma.chara;
                        app.anim_pedida = Some(app.anim);
                    }
                    if cargado.is_none() {
                        app.aviso = texto("No se pudo leer assets/c");
                        anadir_num(&mut app.aviso, forma.chara as i64);
                        anadir(&mut app.aviso, "_n");
                        anadir_num(&mut app.aviso, n as i64);
                        aviso_t = 180;
                    }
                }

                // ---- Player 2 (el rival): personaje, forma, traje y variante elegidos en el menú, con su modelo, sus
                //      animaciones, sus parámetros, su IA y sus efectos propios
                if app.recargar_p2 {
                    app.recargar_p2 = false;
                    if !recarga_cpu {
                        p2_forma_menu = app.p2.transformacion;
                    }
                    recarga_cpu = false;
                    esperar_ge(); // el GE puede estar dibujando el modelo y los efectos del rival anterior
                    let forma = modelo::personajes()[app.p2.personaje].formas[app.p2.transformacion];
                    let n_riv =
                        (app.p2.traje as u32).min(forma.trajes.saturating_sub(1)) + if app.p2.danado { 4 } else { 0 };
                    let (mut b1, mut b2) = ([0u8; 24], [0u8; 24]);
                    registro::linea(&[b"recarga P2: personaje c", registro::num(forma.chara as i64, &mut b1),
                        b" archivo n", registro::num(n_riv as i64, &mut b2)]);
                    if (forma.chara, n_riv) != riv_modelo {
                        MAPA_POR_CARGAR = (app.mapa != app.mapa_cargado).then_some((app.mapa, app.cielo));
                        cargado_riv = con_clase(modelo::cargar_rival(forma.chara, n_riv), forma.chara, n_riv);
                        cpu.b.quitar_puestas(objetos_de(&app, &equipos)[1]);
                        riv.sin_ki = false;
                        if forma.chara != riv_modelo.0 {
                            cuerpo::cargar(1, forma.chara); // su propio cuerpo para los golpes que recibe
                        }
                        montar_vivo(1, forma.chara, cargado_riv.as_ref());
                        partes_lado[1] = partes::INICIAL;
                        registro::linea(&[b"  modelo del rival: ", if cargado_riv.is_some() { b"ok" } else { b"no" }]);
                        if forma.chara != riv_modelo.0 {
                            registro::crono(b"model");
                            prever(1, forma.chara, &app);
                            anims_riv = anim::cargar_rival(forma.chara);
                            registro::crono(b"animations");
                            altura_riv = batalla::leer_altura_param(forma.chara);
                            radio_param[1] = batalla::leer_radio_param(forma.chara);
                            cara_riv = cargar_cara_rival(forma.chara); // cara del rival en el HUD
                            registro::crono(b"face");
                            cargar_params_riv(forma.chara, anims_riv.as_ref());
                            registro::crono(b"parameters");
                            params_riv_mut().equipar(objetos_de(&app, &equipos)[1]);
                            riv.cambiar_vida_max(params_riv().vida_max);
                            aura_tipo_r = tipo_aura(forma.chara);
                            fl0[1] = flags0(forma.chara);
                            cargar_carga_lado(&mut *(&raw mut CARGA_R), 1, forma.chara);
                            registro::crono(b"charge effects");
                            tecnicas_o_luego(1, forma.chara, en_batalla);
                            registro::crono(b"blast effects");
                            efe_sal_r = None;
                            cpu.b.efe = batalla::EfeTec::default();
                            rmov = None; // el búfer del rival era del archivo anterior (y calcular_plazos lo usó)
                            riv.f = 0.0;
                            // el visor del P2 vuelve a abrir su animación del archivo nuevo (sin esto se quedaba sin
                            // movimiento y se dibujaba en la pose de enlace: el modelo deformado)
                            if visor_p2 {
                                app.anim_pedida = Some(app.anim);
                            } else {
                                app.anim_otro = 0;
                                fotograma_otro = 0.0;
                            }
                            if agresivo {
                                ia::TIPO = app.combate.tipos_ia[equipos[1].activo.min(4)];
                                cpu.recargar_ia(forma.chara, &bat, &riv, &params, params_riv()); // sus datos de IA
                                llenar_lugar(&mut cpu.b, forma.chara, esc_lugar);
                            }
                        }
                        riv_modelo = (forma.chara, n_riv);
                        if cargado_riv.is_none() {
                            app.aviso = texto("No se pudo leer el modelo del P2");
                            aviso_t = 180;
                        }
                    }
                }
                if let Some(c) = cambio_de[0].take() {
                    tras_cambiar(c, &params, &mut bat, &mut cpu.jug, &mut equipos[0]);
                }
                if let Some(c) = cambio_de[1].take() {
                    tras_cambiar(c, params_riv(), &mut cpu.b, &mut riv, &mut equipos[1]);
                }
                // BtlChar_OnModelLoaded, el relevo: las barras del que entra, sin Max Power ni niveles de estadística
                for l in 0..2 {
                    if !core::mem::take(&mut entra[l]) {
                        continue;
                    }
                    let m = equipos[l].m[equipos[l].activo];
                    let (b, salud) = if l == 0 { (&mut bat, &mut cpu.jug) } else { (&mut cpu.b, &mut riv) };
                    (salud.salud, salud.salud_max, salud.ki, salud.blast) = (m.salud, m.salud_max, m.ki, m.blast);
                    (b.ki, b.blast, b.max_power, b.potenciado) = (m.ki, m.blast, 0, false);
                    b.burlas = m.burlas;
                    b.blast_max = if l == 0 { params.stocks } else { params_riv().stocks } * 100000;
                    // con la habilidad 0x43, en Max Power y con el ki lleno; con la 0x61, el Blast
                    let o = objetos_de(&app, &equipos)[l];
                    salud.fusionado = m.fusion.is_some();
                    b.blast_tope = 0;
                    b.quitar_puestas(o);
                    if o.tiene(0x43) {
                        (b.potenciado, b.max_power, b.ki) = (true, 30000, batalla::KI_MAX);
                        salud.ki = b.ki;
                    }
                    if o.tiene(0x61) {
                        b.blast = b.blast_max;
                        salud.blast = b.blast;
                    }
                    if l == 1 && agresivo {
                        ia::del_miembro(equipos[1].activo);
                        nivel_aplicado = ia::nivel_cpu();
                        ia::TIPO = app.combate.tipos_ia[equipos[1].activo.min(4)];
                        cpu.recargar_ia(riv_modelo.0, &bat, &riv, &params, params_riv());
                    }
                }
                if let Some(t) = recarga {
                    let mut b = [0u8; 24];
                    let ms = (sys::sceKernelGetSystemTimeWide() - t) / 1000;
                    registro::crono(b"rest");
                    registro::crono_acaba();
                    registro::linea(&[b"  carga: ", registro::num(ms, &mut b), b" ms"]);
                    registro::agrupar(false);
                    // la memoria de lo leído por adelantado (the blasts' effects may need it for a frame more)
                    if !tecnicas_por_cargar() {
                        lector::soltar();
                    }
                    // una forma nueva puede traer la ropa entera, y el que entra en un relevo, la suya; la que se le rompió al otro y aún no se le ha
                    // puesto sigue pendiente
                    let rota = ropa_de(&bat, &cpu);
                    let falta = [0, 1].map(|l| rota[l] && !ropa_vista[l] && !recargados[l]);
                    ropa_vista = [app.danado, app.p2.danado];
                    poner_ropa([ropa_vista[0] || falta[0], ropa_vista[1] || falta[1]], &mut bat, &mut cpu);
                    // la lista grabada de los efectos (LISTAS_EF) lleva texturas de los paquetes que se acaban de
                    // cambiar: el cuadro que viene la graba en vez de repetirla
                    ritmo_ef = ritmo_pose::Efectos::default();
                }
                // la dificultad de la CPU cambiada en el menú: la IA del rival la toma (BattleMember.cpuLevel)
                if agresivo && ia::nivel_cpu() != nivel_aplicado {
                    nivel_aplicado = ia::nivel_cpu();
                    cpu.recargar_ia(riv_modelo.0, &bat, &riv, &params, params_riv());
                }

                // ---- animación: peticiones del menú y avance (1 fotograma de animación = 1/60 s, como el paso 2.0
                //      por actualización de 30 Hz del juego)
                if en_batalla && asalto.posando() {
                    // las vistas, las entradas, la pose del final y el resultado: nadie se mueve (combate/asalto.rs)
                    if asalto.resultado() && letra.is_none() {
                        // sin assets/menu_batalla.bin: pelear otra vez o salir
                        if botones.arriba || botones.abajo {
                            asalto.opcion ^= 1;
                        }
                        if botones.aceptar && asalto.opcion == 0 {
                            revancha = true;
                            en_batalla_antes = false; // el paso siguiente empieza el combate otra vez
                        } else if botones.aceptar {
                            app.modo = ModoTest::Ninguno;
                        }
                    }
                    let salta = nuevo.contains(CtrlButtons::START);
                    let antes = asalto.estado;
                    let cambio = asalto.paso([bat.largo, riv.largo], cam_pose.map_or(0.0, |c| c.2),
                        if red_primero.is_some() { red::voces() } else { [0, 1].map(mezclador::voz_sonando) }, salta);
                    if antes != asalto.estado && matches!(antes, asalto::Estado::Entrada | asalto::Estado::Pose) {
                        // BtlSeq_StopTalk
                        for l in 0..2 {
                            mezclador::callar_voz(l);
                            cara::cara(l).callar();
                        }
                    }
                    if cambio != asalto::Cambio::Nada && asalto.funde() {
                        // el cuadro que se está viendo, encima del plano nuevo durante 1 s
                        esperar_ge();
                        fundido.empezar(fb_ver[(fb_i + 1) % 3] as *const u32, 1.0);
                    }
                    let formas = modelo::personajes()[app.personaje].formas;
                    match cambio {
                        asalto::Cambio::Vista(n) => {
                            if n == 0 {
                                let e = esc_lugar.unwrap_or(0) as u32;
                                camara_juego::cargar_cam_comun(b"assets/comun_camesc.bin\0", e);
                            }
                            cam_pose = Some((None, 2 + n, camara_juego::largo_demo(2 + n)));
                        }
                        asalto::Cambio::Posa { lado, cam } => {
                            let chara = if lado == 0 { formas[app.transformacion].chara } else { riv_modelo.0 };
                            camara_juego::cargar_cam_comun(b"assets/comun_camposes.bin\0", chara);
                            cam_pose = Some((Some(lado), 2 + cam, camara_juego::largo_demo(2 + cam)));
                            bat.cam.terminar_corte();
                            (mov1, rmov_atacante) = (None, false);
                            // la frase, con sus labios (Voice_PlayChara y BtlObj_SetSubState(2, frase))
                            let charas = [formas[app.transformacion].chara, riv_modelo.0];
                            let frase = if asalto.estado == asalto::Estado::Pose {
                                charlas::final_del_combate(asalto.gana_jugador, tablas_charla(charas)[0],
                                    al_azar(n_cuadro))
                            } else {
                                charla.frase[charla.lado.iter().position(|&l| l == lado).unwrap_or(0)]
                            };
                            asalto.con_voz = decir(lado, charas, frase, app.combate.reglas.japones);
                            if asalto.estado == asalto::Estado::Pose {
                                colocar_final(&mut bat, esc_lugar);
                                aviso_final.mostrar(asalto.gana_jugador); // HudNotice_Show(6) / (7)
                            }
                        }
                        asalto::Cambio::Empieza => {
                            cam_pose = None;
                            camara_juego::cargar_camtec(formas[app.transformacion].chara);
                            let (p, y) = (bat.pos, bat.yaw);
                            bat.retomar(p, y, false);
                            bat.cam.saltar();
                            (riv.anim, riv.f) = (0, 0.0);
                            (anim::cortar(0), anim::cortar(1));
                        }
                        asalto::Cambio::Nada => {}
                    }
                    pose_carga = [false; 2];
                    // los eventos de la animación en (f - 1, f]: el cuerpo oculto, la cara y, entre el 0x200 y el 0x400
                    // (BtlAct_Action01), el aura de carga
                    let mut eventos = |lado: usize, m: &anim::Movimiento, f: f32| {
                        let f0 = if f > 0.0 { f - 1.0 } else { -2.0 };
                        oculto_anim[lado] = flag_oculto(oculto_anim[lado] && f > 0.0, anim::atributos(m, f0, f));
                        // (sin quejas ni bocas de dolor: nadie golpea a nadie)
                        eventos_cara(lado, m, f <= 0.0, f0, f, None, [false; 2], [true; 2]);
                        let (carga, estalla) = carga_posando(m, f0, f);
                        pose_carga[lado] = carga;
                        pose_estalla[lado] |= estalla;
                    };
                    // BtlAct_Action01: las entradas, sin fundido; y el bucle 0x183 de la victoria
                    for l in 0..2 {
                        if guia.is_none() && asalto.pose[l].is_some_and(|p| matches!(p.anim, 0 | 0x180 | 0x181 | 0x183)) {
                            anim::pedir_fundido_lado(l, 0.0);
                        }
                    }
                    if let (Some(p), Some(a)) = (asalto.pose[0], anims.as_ref()) {
                        if mov.as_ref().map(|x| x.id) != Some(p.anim) {
                            mov = a.abrir(p.anim);
                        }
                        (bat.anim, bat.f) = (p.anim, p.f);
                        bat.largo = mov.as_ref().map(|x| x.longitud).unwrap_or(1.0);
                        fotograma = p.f;
                        anim::paso_fundido(0, p.anim, p.n);
                        if let Some(m) = mov.as_ref() {
                            eventos(0, m, p.f);
                            if asalto.final_con_pose() {
                                mover_final(&mut asalto, &mut bat, m, p.f);
                            }
                        }
                    }
                    if let (Some(p), Some(a)) = (asalto.pose[1], anims_riv.as_ref()) {
                        if rmov.as_ref().map(|x| x.id) != Some(p.anim) {
                            rmov = a.abrir_capa(p.anim, 2);
                        }
                        (riv.anim, riv.f) = (p.anim, p.f);
                        riv.largo = rmov.as_ref().map(|x| x.longitud).unwrap_or(1.0);
                        anim::paso_fundido(1, p.anim, p.n);
                        if let Some(m) = rmov.as_ref() {
                            eventos(1, m, p.f);
                        }
                    }
                    if let Some(g) = guia.as_mut() {
                        carga_de_la_escena(g, &mut pose_carga, &mut pose_estalla);
                        if let Some((p, r)) = g.camara {
                            bat.cam.fija(p, r);
                        }
                    }
                    if let Some((lado, ranura, largo)) = cam_pose {
                        // (al llegar al final se queda en él)
                        let t = (asalto.t_cam as f32).min(largo);
                        match lado {
                            None => bat.cam.demo_mundo(ranura, t),
                            Some(0) => bat.cam.demo_tecnica(ranura, t, bat.pos, bat.yaw, centro_de(false, bat.pos, bat.radio_esfera)),
                            Some(_) => bat.cam.demo_tecnica(ranura, t, riv.pos, riv.yaw, centro_de(true, riv.pos, riv.radio_esfera)),
                        };
                    }
                } else if en_batalla && app.pausa {
                    // BATTLE_FLAG_PAUSE: nadie se mueve
                } else if en_batalla {
                    bat.altura = cargado.as_ref().map(|c| c.altura).unwrap_or(1.9);
                    cpu.altura = cargado_riv.as_ref().map(|c| c.altura).unwrap_or(1.9);
                    bat.cam.fijar_cuerpo(cargado.as_ref().map(|c| c.cuerpo_24).unwrap_or(0.0));
                    cpu.b.cam.fijar_cuerpo(cargado_riv.as_ref().map(|c| c.cuerpo_24).unwrap_or(0.0));
                    anim::poner_de_modelo(0, jug_modelo.0, jug_modelo.1);
                    anim::poner_de_modelo(1, riv_modelo.0, riv_modelo.1);
                    poner_cambios(&mut bat, &mut cpu, &params, &app, &equipos, cargado_riv.as_ref().map(|c| c.altura));
                    if equipos[0].varios() || equipos[1].varios() {
                        let salud = [cpu.jug.salud, riv.salud];
                        let [j, r] = bat.relevo.inicio;
                        (cpu.b.relevo.inicio, cpu.b.relevo.centro) = ([r, j], bat.relevo.centro);
                        let segundo = [&mut bat.segundo, &mut cpu.b.segundo].map(core::mem::take);
                        let corre = paso_juego && bat.pelea && !bat.tiempo_parado() && !(cpu.controla && cpu.b.tiempo_parado());
                        for l in 0..2 {
                            let e = &mut equipos[l];
                            if !e.varios() {
                                continue;
                            }
                            let (relevo_s, elige, en_relevo) = if l == 0 {
                                (params.relevo_s, entrada.miembro as i32, bat.en_relevo())
                            } else {
                                (params_riv().relevo_s, cpu.elige as i32, cpu.b.en_relevo())
                            };
                            let puede = paso_equipo(l, e, &mut app.combate, (!entra[l]).then_some(salud[l]), segundo[l], corre, relevo_s, elige,
                                en_relevo, guia.is_some(), hud.as_mut());
                            if l == 0 { bat.puede_relevo = puede } else { cpu.b.puede_relevo = puede }
                            if l == 1 {
                                cpu.elige = 0;
                                cpu.reserva = e.para_la_ia(puede);
                            } else if let Some(p) = cpu::piloto() {
                                p.reserva = e.para_la_ia(puede);
                            }
                        }
                        // BtlChars_CheckRoundReset: el que ha entrado por el caído ya está; los dos a su sitio
                        if bat.relevo.reinicia || cpu.b.relevo.reinicia {
                            cpu.volver_al_principio(&mut bat, &mut riv);
                            if equipos[1].cola {
                                // BtlChar_ResetRound: en el modo 3, el jugador recupera 10000 con cada rival
                                cpu.jug.salud = (cpu.jug.salud + 10000).min(cpu.jug.salud_max);
                            }
                            (anim::cortar(0), anim::cortar(1));
                            rival_ant = riv.pos;
                            (*(&raw mut PARTES)).vaciar();
                            (*(&raw mut trazos::TRAZOS)).vaciar();
                            vaciar_efectos_vivos();
                            registro::linea(&[b"equipo: todos a su sitio"]);
                        }
                    }
                    // BtlChars_UpdateFreeze al empezar cada actualización, con los flags que dejó la anterior: los que
                    // están quietos no hacen nada de ella
                    let rival_quieto_antes = riv.congelado;
                    if !bat.en_tick() {
                        let ia = agresivo && cpu.controla;
                        let nivel = [bat.nivel_parada(&params), if ia { cpu.b.nivel_parada(params_riv()) } else { 0 }];
                        let exento = [bat.exento_parada(&params), ia && cpu.b.exento_parada(params_riv())];
                        parada.actualizar(nivel, exento);
                        (bat.congelado, bat.hay_congelado) = (parada.quieto(0), parada.alguno());
                        cpu.jug.congelado = parada.quieto(0);
                        (cpu.b.congelado, cpu.b.hay_congelado) = (parada.quieto(1), parada.alguno());
                        riv.congelado = parada.quieto(1);
                    }
                    // el rival manda en su posición salvo en la secuencia de un rush (la coloca la batalla)
                    if !bat.en_secuencia() {
                        bat.opp = riv.pos;
                    }
                    // BtlColl_TryDodge: los disparos no tocan a un luchador quieto
                    let golpeable = if bat.en_cierre() { riv.golpeable_tecnica() } else { riv.golpeable() };
                    (riv.cuadro, cpu.jug.cuadro) = (bat.cuadro(), bat.cuadro());
                    riv.captor = bat.accion == batalla::Accion::Tecnica;
                    (riv.gigante, bat.rival_gigante) = (params_riv().unk2 == 4, params_riv().unk2 == 4);
                    (cpu.jug.gigante, cpu.b.rival_gigante) = (params.unk2 == 4, params.unk2 == 4);
                    bat.rival_golpeable = golpeable && !riv.sin_golpes && !riv.congelado;
                    riv.jugador_encima = bat.pasa_por_encima().then_some(bat.altura);
                    if !agresivo {
                        riv.guardia = app.rival_guardia; // en el modo agresivo la pone la IA (cpu.rs)
                    }
                    bat.rival_guardia = riv.guarda_de_frente(bat.rumbo_mov());
                    // el rival sale volando (0xD5 / 0xD6 / 0xDF) y su velocidad por cuadro (para la persecución)
                    bat.rival_volando = riv.id_juego() == 0xD5;
                    bat.rival_alto = Some(riv.altura_sobre_suelo());
                    bat.opp_altura = cargado_riv.as_ref().map(|c| c.altura);
                    riv.altura = cargado_riv.as_ref().map(|c| c.altura).unwrap_or(1.8);
                    cpu.jug.altura = bat.altura;
                    let radio_par = cuerpo::radio(0, radio_param[0][0]) + cuerpo::radio(1, radio_param[1][0]);
                    bat.radio_esfera = batalla::radio_esfera(radio_param[0][1],
                        cargado.as_ref().map(|c| c.cuerpo_24).unwrap_or(0.0));
                    cpu.jug.radio_esfera = bat.radio_esfera;
                    riv.radio_esfera = batalla::radio_esfera(radio_param[1][1],
                        cargado_riv.as_ref().map(|c| c.cuerpo_24).unwrap_or(0.0));
                    cpu.b.radio_esfera = riv.radio_esfera;
                    bat.radio_par = radio_par;
                    cpu.b.radio_par = radio_par;
                    riv.radio_par = radio_par;
                    cpu.jug.radio_par = radio_par;
                    bat.rival_ko = riv.ko();
                    bat.rival_id = riv.id_juego();
                    // flag 0xB3: el paso de desvanecimiento del oponente salió de su combo (0x24 detrás de él)
                    bat.rival_85 = agresivo && cpu.controla && cpu.b.marca_85();
                    bat.rival_yaw = riv.yaw;
                    bat.rival_agarrado = riv.accion == rival::RAccion::Agarrado;
                    bat.rival_pelvis = pelvis_riv_l.map(|l| {
                        let (s, co) = (psp::math::sinf(riv.yaw), psp::math::cosf(riv.yaw));
                        let o = riv.pos_dibujo(); // el nodo lleva la altura de la raíz (secuencia)
                        [o[0] + l[0] * co + l[2] * s, o[1] + l[1], o[2] - l[0] * s + l[2] * co]
                    });
                    bat.rival_pecho = pecho_rival(&riv);
                    bat.rival_cabeza = nodo_rival(&riv, 0x2F);
                    if !bat.en_tick() {
                        pasar_ceguera(&mut bat, &mut cpu.b);
                        // al empezar una actualización del juego: lo que se movió el rival en la anterior entera (por
                        // paso, la mitad), no en su último paso (quieto en ella, lo de antes de pararse)
                        if !rival_quieto_antes {
                            bat.rival_vel = batalla::por_paso(riv.pos, rival_ant);
                            bat.rival_propio = if agresivo && cpu.controla { cpu.b.propio() } else { riv.propio() };
                        }
                        rival_ant = riv.pos;
                        bat.opp_ini = riv.pos;
                    }
                    if agresivo {
                        cpu.preparar_jugador(&mut bat, &riv);
                    }
                    // held flag 0xAA en los dos (EftDet_ClashPass del cuadro anterior): el choque de rayos
                    if core::mem::take(&mut lucha_empieza) && agresivo && cpu.controla {
                        bat.forzar_lucha();
                        cpu.b.forzar_lucha();
                        cpu.b.igualar_tick(bat.tick());
                        app.aviso = texto("Choque de rayos!");
                        aviso_t = 60;
                    }
                    // avance de la animación y, si este paso prueba un golpe (ventana abierta), la pose del fotograma
                    // nuevo del jugador y la del rival (la del último paso, la misma que veía `ALCANCE`) y el contacto
                    // de los volúmenes de ataque con su cuerpo (BtlObjBody_UpdateParts + BtlObjHit_BuildVolumes +
                    // BtlBodyHit_Test): el juego posa en la fase 4 y prueba después en el mismo cuadro. Sin cuerpo
                    // cargado, `paso` usa ALCANCE
                    girar_mirada(&mut bat, mov.as_ref(), &mut cpu.b, rmov.as_ref());
                    bat.avanzar_anim(&params);
                    if bat.quiere_contacto() {
                        contacto_jugador(&mut bat, &cpu, &riv, [cargado.as_ref(), cargado_riv.as_ref()],
                            [mov.as_ref(), mov1.as_ref(), rmov.as_ref()], &params);
                    }
                    // lo que el Sonic Sway y la esquiva miran del otro luchador: vida (ventana +0x1068), su flag
                    // 0x90 / acción 0x45 (BtlOpp_GetSeenAction) y sus ataques de esquiva pagada (+0xD88)
                    cpu.jug.flags2 = params.flags2;
                    cpu.jug.coste_recuperar = params.coste_recuperar as f32;
                    cpu.jug.no_vuela = params.flags & 0x1000 != 0;
                    cpu.jug.fijado = bat.fijado;
                    riv.coste_recuperar = params_riv().coste_recuperar as f32;
                    riv.no_vuela = params_riv().flags & 0x1000 != 0;
                    riv.flags2 = params_riv().flags2;
                    if agresivo {
                        bat.salud_ratio = cpu.jug.salud.max(0) as f32 / cpu.jug.salud_max as f32;
                        cpu.b.salud_ratio = riv.salud.max(0) as f32 / riv.salud_max as f32;
                        bat.rival_90 = cpu.b.bandera_90;
                        bat.rival_en_45 = cpu.controla && cpu.b.en_rush_auto();
                        bat.rival_evasiones = cpu.b.evasiones;
                        cpu.b.rival_90 = bat.bandera_90;
                        cpu.b.rival_en_45 = bat.en_rush_auto();
                        cpu.b.rival_evasiones = bat.evasiones;
                        cpu.defensa_sin_control(&bat, &mut riv, &params, params_riv());
                    }
                    // un disparo cerca: las esferas del cuerpo del rival en su pose (EftDet_FighterPass)
                    bat.rival_esferas.1 = 0;
                    if bat.quiere_cuerpo() {
                        if let (Some(cr), Some(m)) = (cargado_riv.as_ref(), rmov.as_ref()) {
                            cr.posar(Some(m), riv.f.min(riv.largo), None, true);
                            let col = contacto::Colocacion { pos: riv.pos_dibujo(), yaw: riv.yaw,
                                inclinacion: riv.inclinacion };
                            bat.rival_esferas.1 = contacto::esferas_cuerpo(true, &col, &mut bat.rival_esferas.0);
                        }
                    }
                    if agresivo {
                        // sus propios ki blasts, desviados o devueltos por el rival: el cuerpo de cada uno
                        cpu.poner_propios(&mut bat, &riv);
                        esferas_propias(&mut bat, &mut cpu, &riv, [cargado.as_ref(), cargado_riv.as_ref()],
                            [mov.as_ref(), rmov.as_ref()]);
                        cpu.onda_en_reaccion(&mut bat, &entrada);
                    }
                    bat.paso(&entrada, &params);
                    if bat.accion == batalla::Accion::Tecnica {
                        traer_especial(0, bat.ranura_tec() as u8, &mut ritmo_ef);
                    }
                    if let Some(r) = cpu.ultima_esquiva.take() {
                        app.aviso = texto(match r {
                            batalla::Esquiva::Paso { .. } | batalla::Esquiva::Sola { .. } => "Esquiva (desvanecimiento)",
                            batalla::Esquiva::Pagada => "Esquiva con contraataque",
                            batalla::Esquiva::Vaiven => "Sonic Sway",
                            batalla::Esquiva::ZCounter => "Z Counter",
                            batalla::Esquiva::AgarreRoto => "Rompes el agarre",
                            batalla::Esquiva::AgarreFallido => "Agarre sin efecto",
                        });
                        suena_esquiva(r, 1);
                    }
                    if bat.tr_fx & 1 != 0 {
                        tr_tipo_pend = transformacion::tipo_efecto(bat.cambio_pedido().tipo).map(|k| (0, k));
                    }
                    tr_fx_acum |= bat.tr_fx;
                    voz_forma[0] |= bat.tr_voz;
                    if bat.fx_brillo {
                        (*(&raw mut COMBATE)).brillo(0);
                    }
                    // modo agresivo: el oponente con IA en este paso, antes de aplicar los golpes (BtlColl_Update
                    // prueba los golpes de los dos luchadores ya movidos y resuelve los que se cruzan antes de
                    // aplicarlos): su batalla (entrada virtual, animación, decisión y movimiento con el empuje contra
                    // el jugador dentro), su animación abierta como la del jugador (largo, eventos y ventanas de golpe,
                    // raíz), el escenario y el rival copiado de ella
                    let riv_ia = agresivo && cpu.controla;
                    // BtlParam_GetDamageTakenScale del defensor (BtlMember_Damage, btl_char_member.c:378): también
                    // mientras lo mueve la IA (`barras` solo corre en sus reacciones) y en la copia del jugador
                    // los niveles de las estadísticas de cada uno en sus parámetros (`estadisticas::Escalas`)
                    let mapa = escenario_del_juego(app.mapa).unwrap_or(0);
                    bat.stats.situar(cpu.jug.salud_max - cpu.jug.salud, mapa);
                    cpu.b.stats.situar(riv.salud_max - riv.salud, mapa);
                    params.escalar(bat.stats.escalas(bat.potenciado));
                    params_riv_mut().escalar(cpu.b.stats.escalas(cpu.b.potenciado));
                    riv.escala_dano = params_riv().dano_recibido;
                    riv.escala_defensa = params_riv().escalas.recibido;
                    riv.escala_reaccion = params_riv().escala_reaccion;
                    cpu.escala_dano_jugador(params.dano_recibido, params.escalas.recibido, params.escala_reaccion);
                    cpu.poner_durezas(&mut bat, &mut riv, &params, params_riv());
                    // el rival se funde entre movimientos solo mientras lo mueve la IA (anim::rival_funde)
                    anim::rival_funde(riv_ia);
                    let mut ev_cpu = None;
                    cpu.b.rival_esferas.1 = 0;
                    // un disparo suyo cerca: las esferas del cuerpo del jugador en su pose
                    let cuerpo_jug = |b: &mut batalla::Batalla| {
                        if b.quiere_cuerpo() {
                            if let (Some(c), Some(mj)) = (cargado.as_ref(), mov.as_ref().filter(|m| m.id == bat.anim)) {
                                c.posar(Some(mj), bat.f.min(bat.largo), None, false);
                                let col = contacto::Colocacion { pos: bat.pos, yaw: bat.yaw, inclinacion: 0.0 };
                                b.rival_esferas.1 = contacto::esferas_cuerpo(false, &col, &mut b.rival_esferas.0);
                            }
                        }
                    };
                    if agresivo && !riv_ia {
                        ev_cpu = cpu.disparos_sueltos(&bat, &mut |b| cuerpo_jug(b));
                    }
                    if riv_ia {
                        // el contacto de los volúmenes de su golpe con el cuerpo del jugador, como el del jugador
                        ev_cpu = cpu.paso(&bat, &riv, &params, params_riv(), &mut |b| {
                            cuerpo_jug(b);
                            contacto_rival(b, &bat, [cargado_riv.as_ref(), cargado.as_ref()],
                                [rmov.as_ref(), mov.as_ref()], &params);
                        });
                        if cpu.b.accion == batalla::Accion::Tecnica {
                            traer_especial(1, cpu.b.ranura_tec() as u8, &mut ritmo_ef);
                        }
                        voz_forma[1] |= cpu.b.tr_voz;
                        if cpu.b.tr_fx & 1 != 0 {
                            tr_tipo_pend = transformacion::tipo_efecto(cpu.b.cambio_pedido().tipo).map(|k| (1, k));
                        }
                        tr_fx_acum |= cpu.b.tr_fx;
                        if cpu.b.fx_brillo {
                            (*(&raw mut COMBATE)).brillo(1);
                        }
                        if let Some(a) = anims_riv.as_ref() {
                            if rmov.as_ref().map(|x| x.id) != Some(cpu.b.anim) || rmov_atacante {
                                carga_kb(a, &mut cpu.b, 2, params_riv());
                                rmov = a.abrir_capa(cpu.b.anim, 2).or_else(|| anim::sigue(rmov.take(), cpu.b.anim));
                                rmov_atacante = false;
                            }
                            cpu.b.largo = rmov.as_ref().map(|x| x.longitud).unwrap_or(1.0);
                            // evento de disparo de su animación (4 de ki blast), como el del jugador
                            cpu.b.disparo =
                                rmov.as_ref().and_then(|m| anim::evento(m, 0x404).map(|(f, n)| (m.id, f, n)));
                            if cpu.b.es_kiblast() {
                                // una animación con varios disparos: cada uno en su evento, con su parte del daño
                                let f = cpu.b.f;
                                let d = rmov.as_ref().and_then(|m| Some((m.id, anim::evento_disparo(m, f)?)));
                                if let Some((id, (f, n, q))) = d {
                                    (cpu.b.disparo, cpu.b.n_disparos) = (Some((id, f, n)), q);
                                }
                            }
                            cpu.b.golpe = rmov.as_ref().and_then(|m| anim::evento(m, 1).map(|(f, _)| (m.id, f)));
                            cpu.b.ventanas = rmov.as_ref().map(|m| {
                                let mut w = [(0.0f32, 0.0f32); 8];
                                let n = anim::ventanas_golpe(m, &mut w);
                                (m.id, w, n)
                            });
                            let fc = cpu.b.f;
                            if let (true, Some(n), Some(m), Some(c)) = (cpu.b.humano, cpu.b.cam.nodos_corte(), rmov.as_ref(), cargado_riv.as_ref()) {
                                if anim::entra_sin_mezcla(m.id) {
                                    let f = fc.max(2.0).min(m.longitud);
                                    cpu.b.cam.dar_nodos(n.map(|id| anim::nodo_en(&c.nodos[..c.nnodos], m, f, id as u32)));
                                }
                            }
                            cpu.b.aplicar_raiz(rmov.as_ref().map(|m| (m.id, anim::raiz(m, fc))),
                                rmov.as_ref().and_then(|m| anim::raiz_tabla(m, fc)));
                        } else {
                            cpu.b.aplicar_raiz(None, None);
                        }
                        cpu.b.atraviesa = params_riv().flags & 0x800 != 0;
                        // etapa 7, BtlMove_PushOut del oponente: con el jugador al empezar y ya movido (sin separar),
                        // como el del jugador más abajo. En su paso solo tenía al jugador ya separado y se quedaba
                        // quieto en el choque de dos dashes (t12/07: los dos avanzan lo mismo)
                        // (en una reacción la posición del jugador la lleva `cpu.jug`: se queda la del paso)
                        if !cpu.reaccionando {
                            // (al jugador le falta la raíz de su animación, que se le pone más abajo)
                            let raiz = mov.as_ref().map(|m| bat.raiz_pendiente(m.id, anim::raiz_tabla(m, bat.f))).unwrap_or([0.0; 2]);
                            let j = bat.sin_separar();
                            cpu.b.separar(bat.empuje_info().0, [j[0] + raiz[0], j[1], j[2] + raiz[1]]);
                            cpu.b.rehacer_orbita(bat.donde_separado(cpu.b.empuje_info().0, cpu.b.sin_separar(), raiz));
                        }
                        cpu.b.colisionar();
                        cpu.b.camara_tras_escenario();
                        cpu.volcar(&mut riv);
                        // en su secuencia la altura de la raíz ya está en su posición (el dibujo la resta)
                        riv.poner_raiz_y(if cpu.b.en_secuencia() {
                            rmov.as_ref().and_then(|m| anim::raiz(m, cpu.b.f)).map(|r| -r[1] * 0.1).unwrap_or(0.0)
                        } else {
                            0.0
                        });
                        bat.opp = riv.pos;
                        // BtlHit_CheckClash (antes que el resto de la prueba de golpes): los dos con el flag 0x47 y
                        // topando -> 0xFA / 0xFB en su paso siguiente; los golpes cuerpo a cuerpo de este paso se tiran
                        if let Some(g) = guion_act.as_mut() {
                            if let Some((_, m)) = g.choque.filter(|c| c.0 == g.t) {
                                g.choque = None;
                                bat.forzar_choque(m);
                                cpu.b.forzar_choque(m);
                            }
                        }
                        if let Some(su) = choque.probar(&mut bat, &mut cpu, &params, params_riv()) {
                            if matches!(bat.evento, Some(batalla::Evento::Golpe(_))) {
                                bat.evento = None;
                            }
                            if matches!(ev_cpu, Some(batalla::Evento::Golpe(_))) {
                                ev_cpu = None;
                            }
                            let c = su == choque::Suceso::Empieza(true);
                            son().topan();
                            if c {
                                // bit 0x2C: el destello pequeño, donde topan
                                let alto = |p: [f32; 3], h: f32| [p[0], p[1] + h * 0.7, p[2]];
                                destello_de_choque([alto(bat.pos, bat.altura), alto(riv.pos, riv.altura)], bat.yaw, 3.0);
                            }
                            parada.golpe(0, parada::de_choque(c));
                            app.aviso = texto(if c { "Choque!" } else { "Choque de golpes!" });
                            aviso_t = 120;
                        }
                        // BtlHit_ResolveTrades: los dos se golpean en el mismo paso
                        if let (Some(batalla::Evento::Golpe(gj)), Some(batalla::Evento::Golpe(gc))) =
                            (bat.evento, ev_cpu)
                        {
                            let (vale_j, vale_c) = cpu::intercambio(&gj, &params, &gc, params_riv());
                            let iguales = !vale_j && !vale_c;
                            if !vale_j {
                                bat.evento = None;
                                bat.golpe_cruzado(iguales);
                            }
                            if !vale_c {
                                ev_cpu = None;
                                cpu.b.golpe_cruzado(iguales);
                            }
                            if iguales {
                                chispas_cruzadas([&gj, &gc], &bat, &cpu.b, &riv, &params, mov.as_ref(), rmov.as_ref());
                                bat.cam.temblor(2.0, 0.3); // ChrCam_AddShake(2.0, 0.3) en los dos
                                cpu.b.cam.temblor(2.0, 0.3);
                                app.aviso = texto("Golpes cruzados");
                                aviso_t = 120;
                            }
                        }
                    }
                    // BtlClash_Update: la secuencia de choque de la pareja, el daño y el 0xD5 del perdedor y la
                    // colocación del choque C (antes de `Cpu::vigilar`, que suelta al oponente que sale volando). El
                    // aviso de botón (flags 0xE6 / 0xE9..0xEC) va como texto hasta que el HUD dibuje el icono
                    // (`Choque::aviso`)
                    if agresivo {
                        // los nodos de los dos dibujados, en el mundo: las cámaras del choque de rayos
                        let (yaw_dibujo, bat_dibujo) = (bat.yaw, bat.pos);
                        let nodo_j = |n: i32| -> Option<[f32; 3]> {
                            let q = (n >= 0).then(|| anim::nodo_pos(n as u32)).flatten()?;
                            Some(a_mundo(q, 0.0, yaw_dibujo, bat_dibujo))
                        };
                        let (pr_n, yr_n, ir_n) = (riv.pos_dibujo(), riv.yaw, riv.inclinacion);
                        let nodo_r = |n: i32| -> Option<[f32; 3]> {
                            let q = (n >= 0).then(|| anim::nodo_pos_rival(n as u32)).flatten()?;
                            Some(a_mundo(q, ir_n, yr_n, pr_n))
                        };
                        let esc = choque::Escena { nodo: [&nodo_j, &nodo_r], poder: (*(&raw const LUCHA)).poder };
                        // cada cruce del choque C: solo lo pide el jugador 1
                        cpu.b.choque.destello = false;
                        if core::mem::take(&mut bat.choque.destello) {
                            if let (Some(a), Some(b)) = (nodo_j(3), nodo_r(3)) {
                                let p = destello_de_choque([a, b], bat.yaw, 6.0);
                                bat.sacude = Some(camara_juego::Cerca { pos: p, cerca: 200.0, lejos: 1500.0, fuerza: 6.0, segundos: 0.2 });
                            }
                        }
                        match choque.paso(&mut bat, &mut cpu, &mut riv, &params, params_riv(), &esc) {
                            Some(choque::Suceso::Rayos { gana_jugador, dano, agarra }) => {
                                son().acaba_choque(!gana_jugador as usize, true);
                                testigo::suceso(!gana_jugador as usize, 0x46);
                                // EftStruggle_End: se acaban los dos rayos, o solo el del perdedor si el ganador agarra
                                (*(&raw mut LUCHA)).acabar();
                                if !(agarra && gana_jugador) {
                                    (*(&raw mut RANURAS)).matar();
                                }
                                if !(agarra && !gana_jugador) {
                                    (*(&raw mut RANURAS_R)).matar();
                                }
                                app.aviso = texto(if gana_jugador {
                                    "Ganas el choque de rayos"
                                } else {
                                    "Pierdes el choque de rayos"
                                });
                                if dano > 0 {
                                    anadir(&mut app.aviso, ": -");
                                    anadir_num(&mut app.aviso, dano as i64);
                                }
                                aviso_t = 120;
                            }
                            Some(choque::Suceso::Decidido(gana, c0, c1)) => {
                                if choque.fase().0 == 8 {
                                    son().acaba_choque(!gana as usize, false); // el de golpes; el de cruces no dice nada
                                }
                                app.aviso = texto(if gana { "Ganas el choque " } else { "Pierdes el choque " });
                                anadir_num(&mut app.aviso, c0 as i64);
                                anadir(&mut app.aviso, " - ");
                                anadir_num(&mut app.aviso, c1 as i64);
                                aviso_t = 120;
                            }
                            Some(choque::Suceso::Dano(jugador, d)) => {
                                app.aviso = texto(if jugador { "Choque perdido: -" } else { "Choque ganado: rival -" });
                                anadir_num(&mut app.aviso, d as i64);
                                aviso_t = 120;
                            }
                            _ => {}
                        }
                        // flag 0xBF: gana el choque de golpes, o se queda solo en él (BtlClash_EndActionFA)
                        for (l, b) in [&bat, &cpu.b].into_iter().enumerate() {
                            if b.choque.orden & batalla::CH_GANA_B != 0 {
                                testigo::suceso(l, 0x47);
                            }
                        }
                        if let Some((ojo, mira, objetivo)) = choque.vista {
                            bat.cam.corte_directo(ojo, mira, objetivo);
                        }
                        let a = choque.aviso(&bat);
                        if a != choque_aviso {
                            if let Some(a) = a {
                                app.aviso = texto(a.texto());
                                aviso_t = 60;
                            }
                            choque_aviso = a;
                        }
                    }
                    // un ki blast que volvió contra quien lo disparó: el golpe es el del ki blast de su rival
                    if let Some(d) = cpu.b.devuelto.take() {
                        if cpu.devuelto_al_oponente(d, &mut riv, &params) {
                            (*(&raw mut COMBATE)).destello(1);
                        }
                    }
                    if let Some(d) = bat.devuelto.take() {
                        cpu.devuelto_al_jugador(d, &mut bat, params_riv());
                        if !cpu.jug.bloqueado {
                            (*(&raw mut COMBATE)).destello(0);
                        }
                    }
                    if let Some(ev) = bat.evento.take() {
                        match ev {
                            batalla::Evento::Transformar(_) => registro::linea(&[b"evento: transformar"]),
                            _ => {}
                        }
                        let formas = modelo::personajes()[app.personaje].formas;
                        match ev {
                            batalla::Evento::Relevo => {
                                let e = &mut equipos[0];
                                let i = e.destino();
                                let m = e.releva(i, (app.transformacion, app.traje, app.danado), (cpu.jug.salud, cpu.jug.salud_max),
                                    (bat.ki, bat.blast, bat.burlas));
                                (app.personaje, app.transformacion) = (m.personaje, m.forma);
                                (app.traje, app.danado) = (m.traje, m.danado);
                                (app.recargar, entra[0]) = (true, true);
                                registro::linea(&[b"equipo: entra otro (jugador)"]);
                            }
                            batalla::Evento::Tecnica(r) => {
                                // EftShot_Start de la ranura (BtlChar_SpawnFxBits3C)
                                let ranuras = &mut *(&raw mut RANURAS);
                                if let Some(d) = ranuras.def(r) {
                                    ranuras.empezar(r, &d);
                                }
                                app.aviso = texto(match r {
                                    0 => "L+O: habilidad 1",
                                    1 => "L+arriba+O: habilidad 2",
                                    2 => "L+/\\: Blast 2 (1)",
                                    3 => "L+arriba+/\\: Blast 2 (2)",
                                    _ => "L+abajo+/\\: Ultimate",
                                });
                                if r < 2 {
                                    anadir(&mut app.aviso, " (pendiente)");
                                } else {
                                    let t = params.tec[r as usize - 2];
                                    anadir(&mut app.aviso, " id ");
                                    anadir_num(&mut app.aviso, t.id as i64);
                                    anadir(&mut app.aviso, " ki -");
                                    anadir_num(&mut app.aviso, t.ki as i64);
                                }
                            }
                            batalla::Evento::TecnicaNo(_, motivo) => {
                                app.aviso = texto("Tecnica no disponible: ");
                                anadir(&mut app.aviso, motivo);
                                motivo_no = Some(motivo);
                                registro::linea(&[b"tecnica no disponible: ", motivo.as_bytes()]);
                            }
                            batalla::Evento::Impacto(d, yaw, k) => {
                                impacto_kb_a_rival((d, yaw, k), &mut cpu, &mut riv, &params, agresivo);
                            }
                            batalla::Evento::Transformar(None) => app.aviso = texto("Sin otra transformacion"),
                            batalla::Evento::Transformar(_) => {
                                let c = bat.cambio_pedido();
                                app.aviso = texto("Transformacion: ");
                                let nombre = cambiar_forma(0, c, params.stocks, &mut app, &mut bat, &mut cpu.jug, &mut equipos[0]);
                                anadir(&mut app.aviso, nombre);
                                (app.recargar, cambio_de[0]) = (true, Some(c));
                            }
                            batalla::Evento::Golpe(g) => {
                                if DIAG_CONTACTO {
                                    match diag_contacto.as_mut() {
                                        Some(d) if d.0 == bat.anim => d.2 = true,
                                        _ => {
                                            diag_volcar(diag_contacto);
                                            diag_contacto = Some((bat.anim, false, true));
                                        }
                                    }
                                }
                                app.aviso = golpe_del_jugador(&g, &mut bat, &mut cpu, &mut riv, &params, agresivo,
                                    &mut parada, mov.as_ref());
                            }
                            batalla::Evento::Secuencia(r, d) => {
                                let t = params.tec[(r as usize).clamp(2, 4) - 2];
                                riv.empezar_victima(&t, d, (r as usize).clamp(2, 4));
                                let (golpes, v) = golpes_secuencia(anims.as_ref(), (r as usize).clamp(2, 4), t.pasos);
                                rmov = None;
                                riv.preparar_cola_rush(golpes);
                                let drena = if params_riv().unk0 & 0x80 != 0 { 0 } else { t.drenaje };
                                riv.preparar_drenaje(drena, 0, v.0, v.1);
                                app.aviso = aviso_de("Secuencia: ", "", "", d, " de dano");
                            }
                            batalla::Evento::ImpactoTec(r, d, dg, yaw, veces, fuerte) => {
                                let (aplicado, veces) = impacto_tec_a_rival((r, d, dg, yaw, veces, fuerte), &mut bat,
                                    &mut cpu, &mut riv, &params, agresivo, anims.as_ref(), &mut rmov);
                                let _ = veces;
                                app.aviso = aviso_de(
                                    if riv.bloqueado { "Tecnica parada: " } else { "Impacto de tecnica: " }, "", "",
                                    aplicado, " de dano");
                            }
                            batalla::Evento::TecEsquivada(r) => tecnica_esquivada(1, r, None, &mut bat, &mut cpu, &mut riv),
                            batalla::Evento::RushFallado(f) => tecnica_esquivada(1, 2, Some(f), &mut bat, &mut cpu, &mut riv),
                            batalla::Evento::RushParado => {
                                riv.guardia_aplastada();
                                son().rush_parado(0);
                                pedir_guardia_rota(&contacto::Colocacion { pos: riv.pos_dibujo(), yaw: riv.yaw,
                                    inclinacion: riv.inclinacion }, true, riv_altura(&bat));
                                app.aviso = texto("Rush parado por la guardia");
                            }
                            batalla::Evento::Susto(yaw) => {
                                susto(&mut bat, &mut cpu, &mut riv, 1, yaw);
                            }
                            batalla::Evento::Habilidad(r, id) => {
                                // EftShot_Start de la ranura, como en las técnicas
                                let ranuras = &mut *(&raw mut RANURAS);
                                if let Some(d) = ranuras.def(r) {
                                    ranuras.empezar(r, &d);
                                }
                                app.aviso = aviso_de(
                                    if r == 0 { "L+O: habilidad 1, id " } else { "L+arriba+O: habilidad 2, id " }, "", "",
                                    id as i32, "");
                            }
                        }
                        aviso_t = 120;
                    }
                    // modo agresivo: los golpes del oponente al jugador (BtlHit_ApplyHit / ApplyGuard con el jugador de
                    // defensor) y la reacción del jugador (rival::Rival en cpu.rs), antes de abrir su animación
                    match ev_cpu {
                        Some(batalla::Evento::Golpe(g)) => {
                            let d = cpu.golpear_jugador(&g, &mut bat, &params, params_riv());
                            if let Some(q) = cpu.jug.pide_parada.take() {
                                parada.golpe(1, q);
                            }
                            // chispa del golpe del rival (BtlChar_SpawnHitFx con el rival de atacante)
                            if let (Some(r), Some(res)) = (params_riv().registro(g.id), cpu.jug.efecto_golpe) {
                                if res == chispa::Resultado::Golpe {
                                    testigo::golpe(1, g.id);
                                }
                                let col = contacto::Colocacion { pos: riv.pos_dibujo(), yaw: riv.yaw,
                                    inclinacion: riv.inclinacion };
                                pedir_chispa(&r, res, rmov.as_ref(), cpu.b.f, riv.pos, &col, true, cpu.b.altura, bat.pos);
                                suena_golpe(1, &r, &cpu.jug);
                                if res == chispa::Resultado::Guardia(5) {
                                    pedir_guardia_rota(&contacto::Colocacion { pos: bat.pos, yaw: bat.yaw,
                                        inclinacion: 0.0 }, false, bat.altura);
                                }
                                if res == chispa::Resultado::Golpe && r.chispa != 0 {
                                    (*(&raw mut COMBATE)).destello(0);
                                }
                            }
                            app.aviso = aviso_de(
                                if cpu.jug.bloqueado { "Rival, guardia: " } else { "Rival, golpe: " }, g.nombre, " -", d, "");
                            aviso_t = 120;
                        }
                        Some(batalla::Evento::TecEsquivada(r)) => tecnica_esquivada(0, r, None, &mut bat, &mut cpu, &mut riv),
                        Some(batalla::Evento::RushFallado(f)) => {
                            tecnica_esquivada(0, 2, Some(f), &mut bat, &mut cpu, &mut riv)
                        }
                        Some(batalla::Evento::RushParado) => {
                            cpu.rush_parado(&mut bat);
                            son().rush_parado(1);
                            pedir_guardia_rota(&contacto::Colocacion { pos: bat.pos, yaw: bat.yaw, inclinacion: 0.0 }, false, bat.altura);
                            app.aviso = texto("Rush del rival parado por la guardia");
                            aviso_t = 120;
                        }
                        Some(batalla::Evento::ImpactoTec(r, d, dg, yaw, veces, fuerte)) => {
                            let aplicado = impacto_tec_a_jugador((r, d, dg, yaw, veces, fuerte), &mut bat, &mut cpu,
                                anims_riv.as_ref(), &mut rmov);
                            app.aviso = aviso_de(
                                if cpu.jug.bloqueado { "Tecnica del rival parada: " } else { "Tecnica del rival: " }, "", "",
                                aplicado, " de dano");
                            aviso_t = 120;
                        }
                        Some(batalla::Evento::Habilidad(r, _)) => {
                            let ranuras_r = &mut *(&raw mut RANURAS_R);
                            if let Some(d) = ranuras_r.def(r) {
                                ranuras_r.empezar(r, &d);
                            }
                        }
                        Some(batalla::Evento::Susto(yaw)) => susto(&mut bat, &mut cpu, &mut riv, 0, yaw),
                        // su rush conecta: el jugador, víctima de la secuencia (BtlAct_SuperRushSequenceHandler), con
                        // la cámara de la técnica de su personaje mientras dure
                        Some(batalla::Evento::Secuencia(r, d)) => {
                            let ranura = (r as usize).clamp(2, 4);
                            let mut t = params_riv().tec[ranura - 2];
                            if params.unk0 & 0x80 != 0 {
                                t.drenaje = 0;
                            }
                            let (golpes, v) = golpes_secuencia(anims_riv.as_ref(), ranura, t.pasos);
                            rmov = None; // golpes_secuencia usa su búfer
                            cpu.empezar_secuencia(&mut bat, &t, d, ranura, golpes, v);
                            let f = modelo::personajes()[app.p2.personaje].formas[app.p2.transformacion];
                            camara_juego::cargar_camtec(f.chara);
                            camtec_riv = true;
                            app.aviso = texto("Rival, secuencia: ");
                            anadir_num(&mut app.aviso, d as i64);
                            anadir(&mut app.aviso, " de dano");
                            aviso_t = 120;
                        }
                        Some(batalla::Evento::Tecnica(r)) => {
                            // (la colocación de los pasos de su secuencia ya está: se llena con su personaje. Aquí no llegaba a
                            // tiempo y las secuencias del rival se quedaban donde había dado el golpe)
                            // EftShot_Start de su ranura, como la del jugador (sin esto sus rayos no salían: con el
                            // efecto cargado, el disparo espera el registro de golpe del efecto)
                            let ranuras_r = &mut *(&raw mut RANURAS_R);
                            if let Some(d) = ranuras_r.def(r) {
                                ranuras_r.empezar(r, &d);
                            }
                            app.aviso = texto(match r {
                                0 | 1 => "Rival: habilidad",
                                2 | 3 => "Rival: Blast 2",
                                _ => "Rival: Ultimate",
                            });
                            aviso_t = 120;
                        }
                        // el cambio de forma del oponente (acciones 0x58 y 0x59 de la IA, o el mando de la otra consola): se carga al
                        // principio del paso siguiente (la recarga del P2)
                        Some(batalla::Evento::Transformar(Some(_))) => {
                            let c = cpu.b.cambio_pedido();
                            app.aviso = texto("Rival: transformacion ");
                            let nombre = cambiar_forma(1, c, params_riv().stocks, &mut app, &mut cpu.b, &mut riv, &mut equipos[1]);
                            anadir(&mut app.aviso, nombre);
                            (app.recargar_p2, recarga_cpu, cambio_de[1]) = (true, true, Some(c));
                            aviso_t = 120;
                        }
                        Some(batalla::Evento::Relevo) => {
                            let e = &mut equipos[1];
                            let i = e.destino();
                            let m = e.releva(i, (app.p2.transformacion, app.p2.traje, app.p2.danado), (riv.salud, riv.salud_max),
                                (cpu.b.ki, cpu.b.blast, cpu.b.burlas));
                            app.p2 = menu::Jugador2 { personaje: m.personaje, transformacion: m.forma, traje: m.traje,
                                danado: m.danado, estado: app.p2.estado };
                            (app.recargar_p2, recarga_cpu, entra[1]) = (true, true, true);
                            registro::linea(&[b"equipo: entra otro (rival)"]);
                        }
                        Some(batalla::Evento::Impacto(d, yaw, k)) => {
                            cpu.impacto_jugador(d, yaw, k, &mut bat, params_riv());
                            suena_ki_blast_jugador(&mut cpu, k, bat.pos);
                            if !cpu.jug.bloqueado {
                                (*(&raw mut COMBATE)).destello(0);
                            }
                            let parado = cpu.jug.bloqueado;
                            app.aviso =
                                texto(if parado { "Ki blast del rival parado" } else { "Ki blast del rival" });
                            aviso_t = 120;
                        }
                        _ => {}
                    }
                    if agresivo {
                        cpu.paso_reaccion(&mut bat, &entrada, &params);
                    }
                    // HudPrompt_SetButton (hud_a.c:469): los choques y, si no, el flag 0xE7 de machacar ○
                    if !bat.en_tick() {
                        use aviso_boton::Pide;
                        let pide = if !agresivo || !bat.pelea || bat.piloto {
                            None
                        } else {
                            match choque.aviso(&bat) {
                                Some(choque::Aviso::GirarStick) if app.combate.reglas.choque_boton => Some(Pide::MachacarCon(3)),
                                Some(choque::Aviso::GirarStick) => Some(Pide::Girar),
                                Some(choque::Aviso::Boton(b)) => Some(Pide::Boton(b)),
                                None if cpu.reaccionando && cpu.jug.pide_machacar() => Some(Pide::Machacar),
                                None => None,
                            }
                        };
                        // HudPrompt_SetButton no hace nada con la fila a la vista, ni HudPrompt_SetCommand con el botón
                        boton.paso(if fila.visible() { None } else { pide });
                        let acepta = core::mem::take(&mut bat.acepta_aviso);
                        fila.paso(bat.aviso_tecnica(&params).filter(|_| !boton.visible() && !bat.piloto), acepta);
                    }
                    if let Some(a) = anims.as_ref() {
                        // como el rival (BtlAnim_Play con el flag 0x20000000): las de la víctima salen del archivo del
                        // atacante, adaptadas a este esqueleto
                        let ajena = cpu.reaccionando && anim::flags_anim(bat.anim) & 0x2000_0000 != 0;
                        if mov.as_ref().map(|x| x.id) != Some(bat.anim) || mov_ajeno != ajena {
                            let archivo = if ajena { anims_riv.as_ref().unwrap_or(a) } else { a };
                            carga_kb(archivo, &mut bat, 0, &params);
                            let nuevo = archivo.abrir(bat.anim);
                            let vacio = nuevo.is_none();
                            mov = nuevo.or_else(|| anim::sigue(mov.take(), bat.anim));
                            mov_ajeno = ajena;
                            if let (true, Some(m), Some(cr), Some(cj)) =
                                (ajena && !vacio && anims_riv.is_some(), mov.as_ref(), cargado_riv.as_ref(),
                                    cargado.as_ref())
                            {
                                let tabla = cpu.b.seq_tabla && cpu.jugador_victima();
                                let (origen, escala) =
                                    retarget::origen_y_escala(tabla, &cr.reposos(), altura_jug, altura_riv);
                                anim::adaptar_capa(m, &origen, &cj.reposos(), escala);
                            }
                        }
                        bat.largo = mov.as_ref().map(|x| x.longitud).unwrap_or(1.0);
                        // evento de disparo de la animación: 0x400 FIRE de técnica, 4 de ki blast
                        bat.disparo = mov.as_ref().and_then(|m| anim::evento(m, 0x404).map(|(f, n)| (m.id, f, n)));
                        if bat.es_kiblast() {
                            let d = mov.as_ref().and_then(|m| Some((m.id, anim::evento_disparo(m, bat.f)?)));
                            if let Some((id, (f, n, q))) = d {
                                (bat.disparo, bat.n_disparos) = (Some((id, f, n)), q);
                            }
                        }
                        // atributos entre el cuadro anterior y este (animación nueva: desde antes del fotograma 0) y, la
                        // primera vez que sale cada evento de la técnica, su nodo (EftShot_GetAttrKind)
                        if let Some(m) = mov.as_ref() {
                            let f0 = if m.id == atr_anim { atr_f } else { -2.0 };
                            let a = anim::atributos(m, f0, bat.f);
                            if bat.en_tick() {
                                atr_medio[0] |= a;
                            } else {
                                atr_acum |= a | core::mem::take(&mut atr_medio[0]);
                            }
                            oculto_anim[0] = flag_oculto(oculto_anim[0] && f0 > -2.0, a);
                            let tec = (bat.accion == batalla::Accion::Tecnica).then(|| bat.ranura_tec());
                            eventos_cara(0, m, m.id != atr_anim, f0, bat.f, tec, [agresivo_vivo(agresivo, &cpu), !riv.ko()],
                                f13b(&bat, &params, &cpu, params_riv(), &riv));
                            // secuencia de un rush: cada evento de golpe del atacante es un golpe en la víctima
                            if a & 1 != 0 && bat.en_secuencia() {
                                (*(&raw mut COMBATE)).destello(1);
                            }
                            // impactos de la animación del jugador y la sacudida de su cámara
                            let tec = bat.accion == batalla::Accion::Tecnica;
                            if let Some((f, t)) = (*(&raw mut COMBATE)).evento(0, a, tec, con_arma(0) && !bat.en_secuencia(),
                                &|b| anim::argumentos(m, b, f0, bat.f)) {
                                bat.cam.temblor(f, t);
                            }
                            // BtlFx_ShakeCamOnEvent (btl_char_fx_c.c:306): el evento 46 de la animación
                            if anim::atributos_alto(m, f0, bat.f) & 0x4000 != 0 {
                                bat.cam.temblor(3.0, 0.3);
                            }
                            if a & 0x400 != 0 {
                                bat.evento_disparo_tec();
                            }
                            // retroceso del disparo en el pelo (BtlAct_SuperRushSequenceHandler, btl_act_f.c:314)
                            if a & 0x400 != 0 && bat.en_secuencia() {
                                let v = vivo::vivo(0);
                                let d = v.frente();
                                v.empujar([-d[0], 0.0, -d[2]], 5.0);
                                v.agitar(0.2, 2.0);
                            }
                            rachas_j = if a & 8 != 0 { anim::argumentos(m, 8, f0, bat.f) } else { 0 };
                            // cola de daño del lanzamiento: al abrir 0x96 / 0x188 sus eventos 0x200000000
                            // (BtlActThrow_SetupDamage) y cada uno de ellos en este paso, una parte para el lanzado
                            // (BtlAnim_TestAttr: con la animación quieta no hay eventos, f0 == f)
                            if let (Some(picado), rival::RAccion::Agarrado) = (bat.lanzando(), riv.accion) {
                                if m.id != atr_anim && matches!(m.id, 0x96 | 0x188) {
                                    riv.preparar_cola_lanz(anim::contar_eventos_alto(m, 2) as i32 + picado as i32);
                                    drenaje_del_lanzamiento(m, params.registro(bat.id_ataque()),
                                        params_riv().unk0 & 0x80 != 0, &mut riv);
                                }
                                if bat.f > f0 && anim::atributos_alto(m, f0, bat.f) & 2 != 0 {
                                    riv.evento_lanz();
                                }
                            }
                            // los golpes de la secuencia de un rush, igual
                            if (bat.en_secuencia() || bat.en_cierre()) && bat.f > f0
                                && anim::atributos_alto(m, f0, bat.f) & 2 != 0 {
                                riv.evento_lanz();
                            }
                            if !bat.en_tick() {
                                let max = cpu.jug.salud_max;
                                drenar(0, &mut bat, &params, &mut cpu.jug.salud, max, &mut riv);
                            }
                            // al acabar el lanzamiento (fase 3, flag 0x8C) lo que queda en la cola
                            if lanzaba && bat.lanzando().is_none() && !bat.en_cierre() {
                                riv.soltar_dano();
                            }
                            lanzaba = bat.lanzando().is_some() || bat.en_cierre();
                            (atr_anim, atr_f) = (m.id, bat.f);
                            if bat.accion == batalla::Accion::Tecnica {
                                let ranuras = &mut *(&raw mut RANURAS);
                                for (h, bit) in [0x200u32, 0x400, 0x800, 0x1000, 0x2000, 0x4000].into_iter().enumerate() {
                                    if a & bit != 0 {
                                        if let Some(arg) = anim::evento_arg(m, bit, bat.f) {
                                            let r = bat.ranura_tec() as u8;
                                            let n = ranuras.nodo_evento(r, arg);
                                            ranuras.poner_nodo(r, h, n);
                                        }
                                    }
                                }
                            }
                        }
                        // primer evento de golpe de la animación: atributo 1 (BOBJ_EV_HIT_BEGIN)
                        bat.golpe = mov.as_ref().and_then(|m| anim::evento(m, 1).map(|(f, _)| (m.id, f)));
                        // ventanas de golpe (HIT_BEGIN / HIT_END emparejados): el contacto se prueba en cada paso
                        // dentro de una (BtlObjAnim_UpdateEvents / BtlHit_TestHit)
                        bat.ventanas = mov.as_ref().map(|m| {
                            let mut w = [(0.0f32, 0.0f32); 8];
                            let n = anim::ventanas_golpe(m, &mut w);
                            (m.id, w, n)
                        });
                        // movimiento de raíz de la secuencia de un rush (y la cámara de ese cuadro): con la animación abierta
                        // y movimiento de raíz de todas las animaciones (con las flags de la tabla)
                        // un corte de cámara que empieza con una animación nueva sin mezcla lee sus nodos en la primera
                        // pose de esa animación, la del fotograma 2 (BtlAnim_Update avanza 2 antes de muestrear)
                        if let (Some(n), Some(m), Some(c)) = (bat.cam.nodos_corte(), mov.as_ref(), cargado.as_ref()) {
                            if anim::entra_sin_mezcla(m.id) {
                                let f = bat.f.max(2.0).min(m.longitud);
                                bat.cam.dar_nodos(n.map(|id| anim::nodo_en(&c.nodos[..c.nnodos], m, f, id as u32)));
                            }
                        }
                        bat.aplicar_raiz(mov.as_ref().map(|m| (m.id, anim::raiz(m, bat.f))),
                            mov.as_ref().and_then(|m| anim::raiz_tabla(m, bat.f)));
                        // la raíz de la animación de la reacción (la batalla no la aplica en Accion::Reaccion)
                        if agresivo {
                            let (largo, raiz) = (bat.largo, mov.as_ref().map(|m| (m.id, anim::raiz_tabla(m, bat.f))));
                            let lim = batalla::radio_limite(bat.radio_esfera);
                            cpu.raiz_reaccion(&mut bat, largo, raiz, lim);
                            giro_de_la_reaccion(&mut cpu.jug, mov.as_ref());
                            // BtlChars_UpdateHold con el jugador de víctima: su nodo de sujeción en el 0x34 del
                            // oponente
                            let agarrado = cpu.jugador_agarrado();
                            if let (true, Some(m)) = (agarrado, mov.as_ref()) {
                                cpu.jug.girar_por_raiz(anim::yaw_raiz_inicial(m));
                                cpu.jug.giro_raiz = anim::yaw_raiz(m, bat.f);
                            }
                            if agarrado || cpu.jugador_victima() && cpu.controla && cpu.b.en_secuencia() {
                                if let (Some(ma), Some(cr), Some(mv), Some(cj)) =
                                    (rmov.as_ref(), cargado_riv.as_ref(), mov.as_ref(), cargado.as_ref())
                                {
                                    sujetar_jugador(&mut cpu, &mut bat, (ma, cr), (mv, cj));
                                }
                            }
                        }
                        match bat.capa {
                            Some(id) => {
                                if mov1.as_ref().map(|x| x.id) != Some(id) {
                                    mov1 = a.abrir_capa(id, 1);
                                }
                            }
                            None => mov1 = None,
                        }
                    }
                    if anims.is_none() {
                        bat.aplicar_raiz(None, None);
                    }
                    fotograma = bat.f;
                    if !bat.congelado {
                        // el fundido va con la lógica, no con el dibujo
                        anim::paso_fundido(0, bat.anim, bat.cuenta_anim());
                    }
                    anim::INCLINA[0] = bat.inclinacion();
                    // rival: reacciones y víctima de la secuencia de los rush (colocado donde lo pone la batalla)
                    // (la víctima se coloca sola con la colocación común y su raíz: `riv.paso` + `riv.mover_raiz`)
                    let victima = bat.victima();
                    riv.yaw_jugador = bat.yaw;
                    // agarrado: BtlChars_UpdateHold más abajo (`Rival::sujetar`) mientras el jugador lo sostiene
                    riv.sostenido = bat.sostiene();

                    // modo agresivo: un golpe, ki blast, técnica o agarre del jugador de este paso saca al rival del
                    // control de la IA hasta que su máquina de reacciones lo deja libre (cpu.rs). Si la IA ya lo movió
                    // en este paso (arriba, antes de los golpes), su máquina de reacciones empieza en el siguiente
                    if agresivo {
                        cpu.vigilar(&mut riv);
                    }
                    // flag 0x7F (el golpe del jugador dio la reacción 49): el jugador pasa a 0xBE y arrastra al rival
                    if riv.arrastre {
                        riv.arrastre = false;
                        bat.empezar_arrastre();
                    }
                    riv.arrastrador_sigue = bat.accion == batalla::Accion::Arrastre;
                    // lanzamiento en picado 0xBB: sigue en él y lo sostiene (flag 0x8B)
                    let estampa = bat.estampa();
                    riv.estampa_sigue = estampa.is_some();
                    riv.estampa_sostiene = estampa == Some(true);
                    if !riv_ia {
                        let riv_ini = riv.pos;
                        riv.poner_fase(bat.tick());
                        riv.paso(bat.pos, victima.as_ref());
                        // la sacudida de las cámaras cercanas del final del arrastre (BtlCharApi_ShakeCamsNear)
                        if let Some((f, t)) = riv.temblor.take() {
                            if riv.temblor_dos {
                                bat.cam.temblor(f, t);
                            }
                            cpu.b.cam.temblor(f, t);
                        }
                        if riv.medidores_corren() {
                            cpu.b.ki = riv.ki;
                            cpu.b.medidores(params_riv(), false, true, riv.anim, riv.sin_ki);
                            riv.ki = cpu.b.ki;
                        }
                        riv.barras(params_riv()); // BtlAct_UpdateGauges del rival: ki, recuperación sin ki (0xBE) y blast
                        // BtlAnim_Play (btl_char_status_anim.c:96): una animación con el flag 0x20000000 (las de la víctima
                        // de una secuencia, 0x121.., en el archivo del atacante) se reproduce desde el objeto del rival
                        // (BtlOpp_GetObj -> BtlObjAnim_PlayFrom, bobj_a.c:769) y se adapta a este esqueleto
                        // (BtlObjAnim_Retarget, bobj_a.c:109, rama useTable = 0)
                        // (solo el flag decide, en cualquier acción: también el lanzado 0x97 / 0x189 del agarre, que
                        // dura lo que la del que lanza)
                        let de_atacante = anim::flags_anim(riv.anim) & 0x2000_0000 != 0;
                        let fuente = if de_atacante { anims.as_ref() } else { anims_riv.as_ref() };
                        if let Some(a) = fuente {
                            if rmov.as_ref().map(|x| x.id) != Some(riv.anim) || rmov_atacante != de_atacante {
                                let nuevo = a.abrir_capa(riv.anim, 2);
                                let vacio = nuevo.is_none();
                                rmov = nuevo.or_else(|| anim::sigue(rmov.take(), riv.anim));
                                rmov_atacante = de_atacante;
                                // BtlAct_Thrown fase 0: BtlActThrow_TurnByRootYaw con la animación del lanzado
                                if let (true, Some(m)) = (matches!(riv.anim, 0x97 | 0x189), rmov.as_ref()) {
                                    riv.girar_por_raiz(anim::yaw_raiz_inicial(m));
                                }
                                if let (true, Some(m), Some(cj), Some(cr)) =
                                    (de_atacante && !vacio, rmov.as_ref(), cargado.as_ref(), cargado_riv.as_ref())
                                {
                                    // useTable = chr->unkEE4 = thr.unk54 (bit 0x10000 de la técnica): origen = tabla de
                                    // referencia D_002F2420 y escala = altura de la víctima; sin él, el esqueleto del atacante
                                    let tabla = bat.seq_tabla && riv.accion == rival::RAccion::Victima;
                                    let (origen, escala) = retarget::origen_y_escala(tabla, &cj.reposos(),
                                        altura_riv, altura_jug);
                                    anim::adaptar_capa(m, &origen, &cr.reposos(), escala);
                                }
                            }
                            riv.largo = rmov.as_ref().map(|x| x.longitud).unwrap_or(1.0);
                            // movimiento de raíz de su animación (BtlChar_UpdateMotion, como el del jugador)
                            riv.mover_raiz(rmov.as_ref().map(|m| (m.id, anim::raiz_tabla(m, riv.f))), bat.pos,
                                batalla::radio_limite(riv.radio_esfera));
                            // BtlChars_UpdateHold (btl_char_mgr.c:1462, antes del contacto con el escenario): el nodo de
                            // sujeción de la víctima va al nodo 0x34 del atacante (`Rival::sujetar`). Los dos nodos en el
                            // fotograma de este paso (`anim::nodo_en`), no los del último dibujo: la pose dibujada va a
                            // 30 Hz y es la de la animación anterior en el paso en que cambia, y la víctima se recolocaba
                            // un cuadro después (BtlChars_UpdateHold lee las matrices recién calculadas en la etapa 6)
                            let m_l = |p: [f32; 3]| [p[0] * 0.1, -p[1] * 0.1, -p[2] * 0.1];
                            let mz = riv.mezcla_sujecion();
                            let sujeta_jug_l = match (mov.as_ref(), cargado.as_ref()) {
                                (Some(m), Some(cj)) => anim::nodo_mezclado(&cj.nodos[..cj.nnodos], m, bat.f, 0x34, mz.map(|x| (0, x))).map(m_l),
                                _ => None,
                            };
                            let sujeto_riv_l = match (rmov.as_ref(), cargado_riv.as_ref()) {
                                (Some(m), Some(cr)) => {
                                    anim::nodo_mezclado(&cr.nodos[..cr.nnodos], m, riv.f, anim::nodo_sujecion(m, riv.f), mz.map(|x| (1, x)))
                                        .map(m_l)
                                }
                                _ => None,
                            };
                            let agarrado = riv.accion == rival::RAccion::Agarrado;
                            giro_de_la_reaccion(&mut riv, rmov.as_ref());
                            if let (true, Some(m)) = (agarrado, rmov.as_ref()) {
                                riv.giro_raiz = anim::yaw_raiz(m, riv.f);
                            }
                            if bat.en_secuencia() && riv.accion == rival::RAccion::Victima || agarrado {
                                if let (Some(l34), Some(lv)) = (sujeta_jug_l, sujeto_riv_l) {
                                    let raiz_y = mov.as_ref().filter(|_| !agarrado).and_then(|m| anim::raiz(m, bat.f))
                                        .map(|r| -r[1] * 0.1).unwrap_or(0.0);
                                    let (s, co) = (psp::math::sinf(bat.yaw), psp::math::cosf(bat.yaw));
                                    let p = [bat.pos[0] + l34[0] * co + l34[2] * s, bat.pos[1] - raiz_y + l34[1],
                                        bat.pos[2] - l34[0] * s + l34[2] * co];
                                    riv.sujetar(p, lv, !agarrado || bat.sujeta_ya());
                                }
                            }
                            bat.opp = riv.pos;
                        } else {
                            riv.mover_raiz(None, bat.pos, batalla::radio_limite(riv.radio_esfera));
                        }
                        // etapa 7, BtlMove_PushOut de los dos: cada uno con las posiciones del otro al empezar y ya movido
                        let (jug_ini, jug_sin) = bat.empuje_info();
                        riv.empujar_fuera(riv_ini, bat.sin_separar(), jug_ini, jug_sin);
                        bat.separar(riv_ini, riv.sin_separar());
                        bat.opp = riv.pos;
                    } else {
                        bat.separar(cpu.b.empuje_info().0, cpu.b.sin_separar());
                        bat.rehacer_orbita(cpu.b.sin_separar());
                    }
                    // contacto con el escenario tras moverse (StgCol_UpdateFighter, StgGround_UpdateFighter y
                    // BtlColl_UpdateGround, btl_char_mgr.c:1169-1180): esfera del cuerpo y suelo de los dos
                    let t_col = sys::sceKernelGetSystemTimeLow();
                    // BtlCharApi_TestStageBreakA / B: gigante, y despedido en la máquina de reacciones del jugador
                    bat.atraviesa = params.flags & 0x800 != 0;
                    bat.despedido = bat.accion == batalla::Accion::Reaccion && cpu.jug.despedido();
                    destructibles::olvidar_roto();
                    if agresivo {
                        cpu.colisionar_jugador(&mut bat); // (en una reacción, el daño del objeto lo quita `cpu.jug`)
                    } else {
                        bat.colisionar();
                    }
                    if busca_bola(guion_act.as_ref().is_some_and(|g| g.bola)) {
                        reloj_hud.bola = true;
                    }
                    let d = core::mem::take(&mut bat.dano_objeto);
                    if d > 0 && agresivo {
                        cpu.jug.dano_choque(d);
                    }
                    if !riv_ia {
                        riv.colisionar(); // (el oponente con IA ya chocó con su batalla, `cpu.b.colisionar`)
                    }
                    if !bat.tick() {
                        // sin el flag 0x30 del sujeto (BtlChar_PostScene)
                        bat.empujon = if oculto_anim[1] { [0.0; 3] } else { core::mem::take(&mut riv.empuje_sosten) };
                        cpu.b.empujon = if oculto_anim[0] { [0.0; 3] } else { core::mem::take(&mut cpu.jug.empuje_sosten) };
                    }
                    bat.opp = riv.pos;
                    // las cámaras, con los dos ya en su sitio (BtlChar_UpdateCamera va después del contacto con el escenario)
                    bat.camara_tras_escenario();
                    // cámara de la técnica de rush (EftRushShot_StartCam -> cámara de demostración, trabajo del amigo):
                    // relativa al objeto del atacante; después de `aplicar_raiz`, que ya ha calculado la cámara del luchador
                    if let Some((ranura, t)) = bat.tiempo_camara_rush() {
                        let (base, yaw) = bat.base_camara_rush();
                        bat.cam.demo_tecnica(ranura, t, base, yaw, centro_de(false, bat.pos, bat.radio_esfera));
                    }
                    // y la del rush del oponente, con las animaciones de cámara de su personaje (`cargar_camtec` al
                    // conectar); al acabar vuelven las del jugador
                    if camtec_riv {
                        match cpu.b.tiempo_camara_rush().filter(|_| cpu.controla) {
                            Some((ranura, t)) => {
                                let (base, yaw) = cpu.b.base_camara_rush();
                                bat.cam.demo_tecnica(ranura, t, base, yaw, centro_de(true, riv.pos, riv.radio_esfera));
                            }
                            None => {
                                camtec_riv = false;
                                let f = modelo::personajes()[app.personaje].formas[app.transformacion];
                                camara_juego::cargar_camtec(f.chara);
                            }
                        }
                    }
                    camara_de_cambio(&mut bat, &cpu, riv.pos, [jug_modelo.0, riv_modelo.0], &mut camtr_de);
                    la_camara_que_se_ve(agresivo, choque.vista.is_some(), &mut bat, &mut cpu, &riv);
                    // BtlScene_IsCharInView para los efectos FRONT: en los choques, ninguno de los dos
                    {
                        let c = [bat.accion_choque(), if agresivo { cpu.b.accion_choque() } else { 0 }];
                        ptcl::poner_vista(c.iter().any(|a| matches!(a, 0x130..=0x132)), c.iter().any(|a| matches!(a, 0xFA | 0xFC)),
                            bat.cam.modo == camara_juego::MODO_DEMO,
                            [bat.cam.con_prioridad(), agresivo && cpu.controla && cpu.b.cam.con_prioridad()]);
                    }
                    // BtlStage_BreakObj: temblor según la distancia a la cámara (BtlCharApi_ShakeCamsNear) y polvo de los trozos
                    if app.combate.rompe && n_cuadro % 120 == 0 {
                        if let Some(i) = destructibles::cercano(bat.opp) {
                            destructibles::golpear(i, destructibles::DANO_TECNICA, [20.0, 0.0, 10.0]);
                        }
                    }
                    if app.combate.prueba && destructibles::rotos() != rotos_ant {
                        let nuevos = destructibles::rotos() & !rotos_ant;
                        registro::linea(&[b"rotos: objeto ", registro::num(nuevos.trailing_zeros() as i64, &mut [0u8; 24]), b", en total ",
                            registro::num(destructibles::rotos().count_ones() as i64, &mut [0u8; 24]), b", accion del jugador ",
                            bat.accion.nombre().as_bytes(), b", del rival ", riv.accion.nombre().as_bytes()]);
                        rotos_ant = destructibles::rotos();
                    }
                    destellos_de_accion(&bat, &cpu, &riv);
                    // what the rival took while its AI was moving it (a ki blast that doesn't stop it)
                    if let Some((f, t)) = riv.temblor.take() {
                        cpu.b.cam.temblor(f, t);
                    }
                    // BtlCharApi_ShakeCamsNear
                    for c in [riv.temblor_cerca.take(), cpu.jug.temblor_cerca.take(), bat.sacude.take(), cpu.b.sacude.take()]
                        .into_iter()
                        .flatten()
                    {
                        bat.cam.temblor_cerca(&c);
                        cpu.b.cam.temblor_cerca(&c);
                    }
                    destructibles::tomar_sucesos(|s| match s {
                        destructibles::Suceso::Temblor { p, cerca, lejos, fuerza, tiempo } => {
                            let o = bat.cam.ojo;
                            let d = sqrt((o[0] - p[0]) * (o[0] - p[0]) + (o[1] - p[1]) * (o[1] - p[1]) + (o[2] - p[2]) * (o[2] - p[2]));
                            if d < lejos {
                                let k = (1.0 - (d - cerca) / (lejos - cerca)).clamp(0.0, 1.0);
                                bat.cam.temblor(fuerza * k, tiempo * k);
                                cpu.b.cam.temblor(fuerza * k, tiempo * k);
                            }
                        }
                        destructibles::Suceso::Sonido { p, cerca, lejos } => {
                            // BtlCharApi_PlaySoundAt: va en la misma lista que los de los luchadores (4 por
                            // actualización, el más cercano gana)
                            son().pedir(sonidos::Peticion { fase: sonidos::Fase::Efectos, dueno: -1, clase: sonidos::ESCENARIO,
                                id: posicional::ROTURA, pos: p, cerca: cerca * 10.0, lejos: lejos * 10.0 });
                        }
                        destructibles::Suceso::Polvo { p, brillo } => {
                            (*(&raw mut COMBATE)).polvo.escombro([p[0] * 10.0, -p[1] * 10.0, -p[2] * 10.0], brillo)
                        }
                    });
                    if !riv.congelado {
                        // BtlAct_Thrown: 0x97 con un fundido de 0.3 s (0 con react.unk10), aunque no lo mueva la IA
                        if riv.accion == rival::RAccion::Agarrado && matches!(riv.anim, 0x97 | 0x189) {
                            anim::rival_funde(true);
                            anim::pedir_fundido_lado(1, if riv.mezcla_sujecion().is_some() { 0.3 } else { 0.0 });
                        }
                        anim::paso_fundido(1, riv.anim, riv.cuenta_anim());
                    }
                    col_us += sys::sceKernelGetSystemTimeLow().wrapping_sub(t_col);
                    if agresivo && !riv_ia {
                        cpu.recuperar(&mut riv); // libre otra vez: la IA lo mueve desde el paso siguiente
                    }
                    // BtlSeq_CheckBattleEnd (btl_seq.c:1246): no mira con el flag 0x128 de nadie (secuencias, choques y
                    // transformaciones)
                    // (en la historia acaba cuando lo dice el guion: BtlSeq_CheckBattleEnd, modo 1)
                    if agresivo && guia.is_some() {
                        if asalto.recien_acabado() && asalto.motivo == asalto::RING {
                            aviso_final.mostrar_ring();
                            mezclador::locutor(4);
                        }
                        asalto.paso_ko();
                    } else if agresivo && app.combate.con_asalto() {
                        let ocupado = bat.en_secuencia() || bat.accion_choque() != 0 || bat.tiempo_parado()
                            || (cpu.controla && (cpu.b.en_secuencia() || cpu.b.tiempo_parado()));
                        primero.paso([cpu.jug.salud, riv.salud]);
                        if !ocupado {
                            // quién gana a igualdad, y el azar solo si nadie ha pegado (BtlSeq_JudgeByHealth)
                            // (BtlMember_GetTeamHealthRatio: la de todo el equipo)
                            let vidas = [0, 1].map(|l| if equipos[l].varios() {
                                equipos[l].vida()
                            } else if l == 0 {
                                cpu.jug.vida()
                            } else {
                                riv.vida()
                            });
                            let gana = |empate| reglas::juzgar(vidas, primero.lado, empate,
                                al_azar(n_cuadro) % 2 == 0);
                            // BtlSeq_TickClocks: el tiempo, antes que nada
                            if paso_juego && bat.pelea && asalto.estado == asalto::Estado::Combate && cronometro.paso() {
                                asalto.acaba(gana(true), asalto::TIEMPO);
                                aviso_final.mostrar_tiempo(); // BtlSeqFinish_Enter: HudNotice_Show(5)
                                mezclador::locutor(5);
                            }
                            // flag 7 antes que la vida: fuera del ring del Torneo se pierde (con los dos fuera, por la
                            // vida: BtlSeq_JudgeByHealth)
                            let fuera = [bat.ring.fuera || cpu.jug.ring.fuera, cpu.b.ring.fuera || riv.ring.fuera];
                            if fuera[0] && fuera[1] {
                                asalto.acaba(gana(false), asalto::RING);
                            } else if fuera[0] || fuera[1] {
                                asalto.acaba(Some(fuera[0] as usize), asalto::RING);
                            }
                            if (fuera[0] || fuera[1]) && asalto.recien_acabado() && asalto.motivo == asalto::RING {
                                aviso_final.mostrar_ring(); // BtlSeqFinish_Enter: HudNotice_Show(4)
                                mezclador::locutor(4);
                            }
                            // BtlCtrl_IsTeamDead; y BtlActB_TickMemberChange: con alguien más, a las 30 actualizaciones de
                            // caer entra el siguiente
                            let queda = [0, 1].map(|l| equipos[l].varios() && equipos[l].vivos() > 0);
                            asalto.ko(cpu.jug.ko() && !queda[0], riv.ko() && !queda[1], gana(false) == Some(0));
                            if asalto.estado == asalto::Estado::Combate && bat.pelea && !bat.en_tick() {
                                if queda[0] && cpu.reaccionando && cpu.jug.lleva_ko() > 30 && !bat.en_relevo() {
                                    cpu.relevar_jugador(&mut bat);
                                } else if queda[1] && riv.lleva_ko() > 30 && !cpu.b.en_relevo() {
                                    cpu.relevar(&mut riv);
                                }
                            }
                        }
                        if asalto.recien_acabado() {
                            // el golpe que la acaba también cuenta
                            if agresivo && guia.is_none() {
                                sucesos.paso(&bat, &cpu, &riv, primero.lado);
                            }
                            apuntar_fin(&asalto);
                        }
                        asalto.paso_ko();
                    }
                    // los sucesos de las peleas sin guion (los de la historia los mira guia.rs), y la acción de la lección
                    if agresivo && guia.is_none() && paso_juego && bat.pelea && asalto.estado == asalto::Estado::Combate {
                        sucesos.paso(&bat, &cpu, &riv, primero.lado);
                        if app.combate.modo == 5 {
                            let mut h = if cpu.reaccionando { practica::Hecho::default() } else { bat.hecho() };
                            h.golpe = testigo::ultimo_golpe();
                            h.rayos = testigo::todos()[0] >> 0x46 & 1 != 0;
                            let ahora = practica::cumple(app.combate.leccion, &h);
                            if ahora && !core::mem::replace(&mut hecho, ahora) {
                                aviso_leccion = true;
                            }
                            hecho = ahora;
                        }
                    }
                    // peticiones de efectos de este paso (efectos/combate_fx.rs). El jugador en una reacción la lleva en
                    // `cpu.jug`; el rival, en su batalla si la IA lo controla y si no en su máquina de reacciones
                    {
                        let fx = &mut *(&raw mut COMBATE);
                        let pj = if bat.accion == batalla::Accion::Reaccion {
                            combate_fx::Pide { kaioken: bat.fx(&params).kaioken, ..cpu.jug.fx() }
                        } else {
                            bat.fx(&params)
                        };
                        // todos los nodos con evento 8 de una animación (casi siempre ninguno)
                        let todos = |m: &Option<anim::Movimiento>| {
                            m.as_ref().map(|m| anim::argumentos(m, 8, -2.0, f32::MAX)).unwrap_or(0)
                        };
                        if !bat.congelado {
                            fx.observar(0, &pj, [core::mem::take(&mut rachas_j), todos(&mov)]);
                        }
                        fx.desv.pedir(0, bat.tomar_desv(&params));
                        fx.desv.pedir(1, cpu.b.tomar_desv(params_riv()));
                        for (l, (b, p)) in [(&mut bat, &params), (&mut cpu.b, params_riv())].into_iter().enumerate() {
                            let que = b.tomar_remate();
                            if que != 0 {
                                let dir = p.registro(0x86).map_or([0.0; 3], |r| chispa::direccion(&r, b.yaw));
                                (*(&raw mut REMATES))[l].pedir(que, dir, p.ataques.nodo_66);
                            }
                        }
                        let ia = riv.accion == rival::RAccion::Luchando;
                        let rachas = rmov.as_ref().map(|m| {
                            let f0 = if m.id == rachas_anim_r && rachas_f_r <= riv.f { rachas_f_r } else { -2.0 };
                            let nueva = m.id != rachas_anim_r;
                            (rachas_anim_r, rachas_f_r) = (m.id, riv.f);
                            let a = anim::atributos(m, f0, riv.f);
                            oculto_anim[1] = flag_oculto(oculto_anim[1] && f0 > -2.0, a);
                            if bat.en_tick() {
                                atr_medio[1] |= a;
                            } else {
                                let a = a | core::mem::take(&mut atr_medio[1]);
                                atr_acum_r |= a;
                                atr_propio_r |= a;
                            }
                            if ia && a & 0x400 != 0 {
                                cpu.b.evento_disparo_tec();
                            }
                            // nodos de los eventos de su técnica para sus ranuras (como los del jugador)
                            if ia && cpu.b.accion == batalla::Accion::Tecnica {
                                let ranuras_r = &mut *(&raw mut RANURAS_R);
                                for (h, bit) in [0x200u32, 0x400, 0x800, 0x1000, 0x2000, 0x4000].into_iter().enumerate() {
                                    if a & bit != 0 {
                                        if let Some(arg) = anim::evento_arg(m, bit, riv.f) {
                                            let r = cpu.b.ranura_tec() as u8;
                                            let n = ranuras_r.nodo_evento(r, arg);
                                            ranuras_r.poner_nodo(r, h, n);
                                        }
                                    }
                                }
                            }
                            // el lanzamiento del oponente: su daño por partes, como el del jugador
                            if ia {
                                if let (Some(picado), rival::RAccion::Agarrado) = (cpu.b.lanzando(), cpu.jug.accion) {
                                    if nueva && matches!(m.id, 0x96 | 0x188) {
                                        let n = anim::contar_eventos_alto(m, 2) as i32 + picado as i32;
                                        cpu.jug.preparar_cola_lanz(n);
                                        drenaje_del_lanzamiento(m, params_riv().registro(cpu.b.id_ataque()),
                                            params.unk0 & 0x80 != 0, &mut cpu.jug);
                                    }
                                    if riv.f > f0 && anim::atributos_alto(m, f0, riv.f) & 2 != 0 {
                                        cpu.jug.evento_lanz();
                                    }
                                }
                            }
                            // los golpes de la secuencia de su rush: una parte del daño cada uno
                            if ia && (cpu.b.en_secuencia() || cpu.b.en_cierre()) {
                                if riv.f > f0 && anim::atributos_alto(m, f0, riv.f) & 2 != 0 {
                                    cpu.jug.evento_lanz();
                                }
                                if a & 1 != 0 {
                                    (*(&raw mut COMBATE)).destello(0);
                                }
                            }
                            if ia && !bat.en_tick() {
                                let max = riv.salud_max;
                                drenar(1, &mut cpu.b, params_riv(), &mut riv.salud, max, &mut cpu.jug);
                            }
                            if lanzaba_r && cpu.b.lanzando().is_none() && !cpu.b.en_cierre() {
                                cpu.jug.soltar_dano();
                            }
                            lanzaba_r = ia && (cpu.b.lanzando().is_some() || cpu.b.en_cierre());
                            let ranura = (ia && cpu.b.accion == batalla::Accion::Tecnica).then(|| cpu.b.ranura_tec());
                            eventos_cara(1, m, nueva, f0, riv.f, ranura, [agresivo_vivo(agresivo, &cpu), !riv.ko()],
                                f13b(&bat, &params, &cpu, params_riv(), &riv));
                            // the shake is for its own camera: it's the one seen during its attacks (`la_camara_que_se_ve`)
                            let tec = ia && cpu.b.accion == batalla::Accion::Tecnica;
                            let t = fx.evento(1, a, tec, con_arma(1) && !cpu.b.en_secuencia(), &|b| anim::argumentos(m, b, f0, riv.f));
                            cpu.b.cam.temblor_de_animacion(t, anim::atributos_alto(m, f0, riv.f));
                            anim::argumentos(m, 8, f0, riv.f)
                        });
                        if !riv.congelado {
                            fx.observar(1, &if ia { cpu.b.fx(params_riv()) } else { riv.fx() },
                                [rachas.unwrap_or(0), todos(&rmov)]);
                        }
                        anim::INCLINA[1] = if ia { cpu.b.inclinacion() } else { 0.0 };
                    }
                } else if let Some(a) = if visor_p2 { anims_riv.as_ref() } else { anims.as_ref() } {
                    // visor: P2 en sus menús (su modelo y su búfer de animación), P1 en los demás
                    if app.anim_paso != 0 {
                        app.anim_pedida = Some(a.otra(app.anim, app.anim_paso));
                        app.anim_paso = 0;
                    }
                    if let Some(id) = app.anim_pedida.take() {
                        let id = if a.presentes.get(id).copied().unwrap_or(false) { id } else { 0 };
                        if visor_p2 {
                            rmov = a.abrir_capa(id, 2);
                            rmov_atacante = false;
                        } else {
                            mov = a.abrir(id);
                        }
                        app.anim = id;
                        fotograma = 0.0;
                    }
                } else {
                    app.anim_pedida = None;
                    app.anim_paso = 0;
                }
                mezclador::pausa(en_batalla && app.pausa);
                // los sonidos del combate, al acabar cada actualización (el segundo de sus dos pasos)
                if en_batalla && !app.pausa && sonidos::toca_mirar(asalto.posando(), paso_juego, bat.en_tick()) {
                    if !(*(&raw const SON_CARGA)).en_combate {
                        musica_combate(app.cancion, app.canciones);
                    }
                    let e = |p: usize, t: usize| modelo::personajes()[p].formas[t].chara;
                    let charas = [e(app.personaje, app.transformacion), e(app.p2.personaje, app.p2.transformacion)];
                    sonidos_combate(&mut bat, &mut cpu, &riv, &params, [mov.as_ref(), rmov.as_ref()], choque.fase(),
                        charas, esc_lugar.unwrap_or(0) as u32, [pose_carga, core::mem::take(&mut pose_estalla)]);
                } else if !en_batalla {
                    sonidos_fuera();
                }
                // pelo y cabeza (animacion/vivo.rs): la posición y el rumbo de cada luchador en esta actualización de
                // 30 Hz (BtlObj_SetMoveVec) y si la acción deja que la cabeza siga al oponente (BtlChar_SetLookEnabled:
                // neutral 0xB, andar 0xD / 0xE y guardia 0x38)
                if paso_juego {
                    // boca de dolor (flag 0x96, BtlFx_UpdateSubStateFlag96) antes de la actualización de la cara
                    // y los ojos cerrados (flag 0x137). El que reacciona lo lleva `Rival`; el que actúa, su `Batalla`
                    let (mut dolor, mut ojos) = ([false; 2], [false; 2]);
                    if en_batalla {
                        // las quejas de los golpes recibidos (BtlChar_PlayVoice, tipos 0..4)
                        for (l, v) in [(0, core::mem::take(&mut cpu.jug.voces)), (1, core::mem::take(&mut riv.voces))] {
                            for k in (0..cara::QUEJAS).filter(|k| v >> k & 1 != 0) {
                                cara::cara(l).queja(k);
                            }
                        }
                        let pr = params_riv();
                        let salud = if agresivo { cpu.jug.salud } else { rival::SALUD_MAX };
                        let baja = params.poca_vida(salud, bat.potenciado || cpu.jug.aguanta);
                        (dolor[0], ojos[0]) = if bat.accion == batalla::Accion::Reaccion {
                            (cpu.jug.flag_dolor(baja) || bat.cegado, cpu.jug.flag_ojos(baja, &params) || bat.cegado)
                        } else {
                            (bat.flag_dolor(baja), bat.flag_ojos(baja, &params))
                        };
                        let ia = agresivo && cpu.controla;
                        let baja = pr.poca_vida(riv.salud, ia && cpu.b.potenciado || riv.aguanta);
                        (dolor[1], ojos[1]) = if ia {
                            (cpu.b.flag_dolor(baja), cpu.b.flag_ojos(baja, pr))
                        } else {
                            (riv.flag_dolor(baja) || cpu.b.cegado, riv.flag_ojos(baja, pr) || cpu.b.cegado)
                        };
                    }
                    // voces de la transformación (BtlAct_TransformA / B): el grito del principio y la frase del cierre, que
                    // sigue la pista de labios de la forma nueva
                    for (l, v) in core::mem::take(&mut voz_forma).into_iter().enumerate() {
                        if v & 1 != 0 {
                            cara::cara(l).grito();
                        }
                        if v & 2 != 0 {
                            cara::cara(l).frase(cara::FRASE_FORMA);
                        }
                    }
                    let parado = [cpu.controla && cpu.b.en_secuencia(), bat.en_secuencia()];
                    for l in 0..2 {
                        cara::cara(l).ojos_cerrados(ojos[l]);
                        cara::cara(l).dolor(dolor[l], en_batalla && parado[l]);
                    }
                    for l in 0..2 {
                        cara::cara(l).suena = mezclador::voz_en_marcha(l);
                    }
                    cara::cara(0).paso(&|n, i| labio(0, cargado.as_ref(), n, i));
                    cara::cara(1).paso(&|n, i| labio(1, cargado_riv.as_ref(), n, i));
                    // la cara del partner (la 2, graficos/partner.rs): BtlPartner_PlayAnim suelta su boca fija, sus eventos
                    // 56..60 (BtlFxObj_HandleSubStateEvents, BtlPartner_Update) y las frases de la técnica del dueño en sus
                    // eventos 0x8000 / 0x8000000000 (BtlPartner_HandleEvents: líneas 0x57 / 0x59 / 0x5B (+1) por la clase 2..4);
                    // en la 0x2E8 BtlPartner_LinkToOwner le copia las pistas de labios del dueño
                    {
                        let pr = &mut *(&raw mut PARTNER);
                        let (nueva, bajo, alto) = pr.tomar_eventos();
                        let c2 = cara::cara(2);
                        if nueva {
                            c2.soltar_boca();
                        }
                        c2.eventos(alto);
                        if bajo | alto != 0 {
                            // BtlFxObj_PlayEventSounds de BtlPartner_Update: sus pisadas y golpes (t68, t68b/02)
                            let p = if partner_lado(&bat) == 0 { bat.pos } else { cpu.b.pos };
                            son().eventos_de_objeto([p[0], p[1] + 1.0, p[2]], bajo as u64 | (alto as u64) << 32, 0);
                        }
                        voz_de_companero([&bat, &cpu.b], bajo, alto, &mut voces_de);
                        let dueno = if bat.partner_anim().is_some() {
                            Some((0, bat.ranura_tec()))
                        } else if cpu.b.partner_anim().is_some() {
                            Some((1, cpu.b.ranura_tec()))
                        } else {
                            None
                        };
                        c2.suena = dueno.is_none_or(|(d, _)| mezclador::voz_en_marcha(d));
                        // sus impactos hacen quejarse al rival de su dueño (BtlPartner_HandleEvents)
                        if let Some((d, _)) = dueno.filter(|_| bajo & 0x180 != 0) {
                            if [agresivo_vivo(agresivo, &cpu), !riv.ko()][1 - d] {
                                cara::cara(1 - d).queja(1);
                            }
                        }
                        let mut del_dueno = None;
                        if let Some((d, r)) = dueno.filter(|x| (2..5).contains(&x.1)) {
                            for (n, dice) in [bajo & 0x8000 != 0, alto & 0x80 != 0].into_iter().enumerate() {
                                if dice {
                                    c2.frase(r * 2 + n);
                                    son().frase_de_companero(d, (0x53 + r * 2 + n) as i32);
                                }
                            }
                            let id = if d == 0 { params.tec[r - 2].id } else { params_riv().tec[r - 2].id };
                            if id == 0x2E8 {
                                del_dueno = if d == 0 { cargado.as_ref() } else { cargado_riv.as_ref() }.map(|c| (d, c));
                            }
                        }
                        match del_dueno {
                            _ if !pr.activo() => {}
                            Some((d, c)) => c2.paso(&|n, i| labio(d, Some(c), n, i)),
                            None => c2.paso(&|n, i| pr.labio(n, i)),
                        }
                    }
                    if en_batalla {
                        use batalla::Accion as A;
                        const ENTRADA_ANIM: usize = asalto::ENTRADA[0]; // en las poses la cabeza no sigue a nadie
                        let mira = |a: A| matches!(a, A::Neutral | A::Andar | A::AndarCerca | A::Guardia);
                        vivo::vivo(0).poner(bat.pos, bat.yaw, bat.fijado, mira(bat.accion) && bat.anim < ENTRADA_ANIM);
                        let (fijado, mirar) = match riv.accion {
                            rival::RAccion::Luchando => (cpu.b.fijado, mira(cpu.b.accion)),
                            a => (true, matches!(a, rival::RAccion::Neutral | rival::RAccion::Guardia)),
                        };
                        vivo::vivo(1).poner(riv.pos, riv.yaw, fijado, mirar && riv.anim < ENTRADA_ANIM);
                        // BtlActChange_PushBack: el arranque y el bucle de 0xEC empujan el pelo y la ropa hacia atrás
                        for (l, si) in [(0, bat.tr_empuja()), (1, agresivo && cpu.controla && cpu.b.tr_empuja())] {
                            if si {
                                let v = vivo::vivo(l);
                                let d = v.frente();
                                v.empujar([-d[0] * 0.4, 0.0, -d[2] * 0.4], 3.0);
                            }
                        }
                    } else {
                        vivo::vivo(0).poner([0.0; 3], 0.0, false, false);
                        vivo::vivo(1).poner([0.0; 3], 0.0, false, false);
                    }
                }
                let mov_visor = if !en_batalla && visor_p2 { rmov.as_ref() } else { mov.as_ref() };
                app.anim_largo = mov_visor.map(|m| m.longitud as u16).unwrap_or(0);
                if let Some(m) = mov_visor.filter(|_| !en_batalla) {
                    if !app.pausa {
                        fotograma += RITMO_JUEGO * menu::VELOCIDADES[app.velocidad].1;
                        if fotograma > m.longitud {
                            fotograma = if m.longitud > 0.0 { fotograma % m.longitud } else { 0.0 };
                        }
                    }
                }
                if en_batalla && k + 1 < pasos {
                    pose_entre_pasos([cargado_riv.as_ref(), cargado.as_ref()], [rmov.as_ref(), mov.as_ref()], (fotograma, mov1.as_ref()), &bat,
                        &mut cpu, &riv, (&mut pelvis_riv_l, &mut pelvis_jug));
                }
            }
            let logica_us = (sys::sceKernelGetSystemTimeWide() - t_logica) as u32;

            medida_cpu_marca(medida_cpu::Parte::Logica);
            // ---- escenario: terreno del juego (Mapa > Mapa), su colisión y el cielo (Mapa > Cielo). Comparten un
            // solo bloque de memoria pedido al cambiar (graficos/reserva_esc.rs, EXPORTAR_TODO_DISENO.md §6.4b): al
            // cambiar el mapa o el cielo se suelta y se vuelve a pedir a la medida de los archivos, y se cargan los tres
            let cambia_mapa = app.mapa_cargado != app.mapa;
            // también al poner o quitar las capas mezcladas ("Transparentes"): solo ocupan memoria si se dibujan
            if cambia_mapa || app.cielo_cargado != app.cielo || escenario::MEZCLADOS != app.diag.mezclados {
                app.mapa_cargado = app.mapa;
                app.cielo_cargado = app.cielo;
                // Primero se quita todo lo del mapa actual (terreno, árboles, cielo, colisiones y pared) y se suelta su
                // memoria; solo cuando el sistema confirma que la recuperó se pide y se carga el mapa nuevo.
                // El GE puede estar dibujando el terreno o el cielo anteriores (mallas, texturas y listas del bloque)
                esperar_ge();
                lector_esc::cerrar();
                soltar_sonido_combate();
                escenario_act = None;
                cielo_act = None;
                superficies_act = None;
                escenario::vaciar();
                superficies::vaciar();
                cielo::vaciar();
                escena::vaciar();
                colision::quitar();
                destructibles::quitar();
                mezclador::descargar_banco(posicional::BANCO_ESCENARIO);
                medir_esc = (0, "");
                medir_carga = None;
                ia::camino::quitar();
                cpu.escenario = None;
                esc_lugar = None;
                cargar_caminos(None);
                agua::poner(None);
                torneo::poner(None);
                llenar_lugar(&mut bat, chara_lugar, esc_lugar);
                pared_esc = cargar_pared(None);
                agua_esc = cargar_agua(None);
                let libre_antes = sys::sceKernelTotalFreeMemSize() as usize;
                let liberado = reserva_esc::liberar_y_confirmar(60);
                anotar_memoria(libre_antes, liberado);
                if cambia_mapa {
                    bat.cuerpo.reiniciar();
                    riv.cuerpo.reiniciar();
                }
                // terreno del juego (los mapas propios no tienen, ni colisiones) y cielo elegidos
                let terreno = app.mapa.checked_sub(escena::MAPAS.len()).and_then(|i| escenario::escenarios().get(i));
                let cielo_sel = cielo::cielos().get(app.cielo);
                escenario::LECTURA = escenario::PEDIDA;
                escenario::MEZCLADOS = app.diag.mezclados;
                let suelo = app.mapa < escena::MAPAS.len();
                // el bloque fijo se pide primero; el soltable, lo que se dibuja del mapa
                let pedir = || bytes_soltable(app.mapa);
                let fijo = bytes_fijo(app.mapa, app.cielo);
                let reservar = |soltable: usize| (fijo == 0 || reserva_esc::reservar(reserva_esc::Parte::Fijo, fijo))
                    && (soltable == 0 || reserva_esc::reservar(reserva_esc::Parte::Soltable, soltable));
                let mut soltable = pedir();
                let mut reservado = liberado && fijo + soltable > 0 && reservar(soltable);
                if liberado && fijo + soltable > 0 && !reservado && escenario::LECTURA != terreno_seguido::Lectura::Seguido {
                    registro::linea(&[b"terreno: sin memoria para los 16 bits, con 24 bytes"]);
                    escenario::LECTURA = terreno_seguido::Lectura::Seguido;
                    soltable = pedir();
                    reservado = reservar(soltable);
                }
                let bytes = fijo + soltable;
                let mut b = [0u8; 24];
                if !liberado {
                    // no se carga nada encima de una memoria que no consta como devuelta
                    app.aviso = texto("Mapa: no se libero el anterior, elige otra vez");
                    aviso_t = 180;
                } else if bytes > 0 && !reservado {
                    lector_esc::cerrar();
                    // un bloque pudo caber y el otro no
                    reserva_esc::liberar_y_confirmar(60);
                    registro::linea(&[b"escenario: reserva de ", registro::num(bytes as i64, &mut b), b" bytes: no"]);
                    app.aviso = texto("Mapa: sin memoria para el escenario");
                    aviso_t = 180;
                } else if bytes > 0 {
                    registro::linea(&[b"escenario: reserva de ", registro::num(bytes as i64, &mut b), b" bytes"]);
                    let t_mapa = sys::sceKernelGetSystemTimeWide();
                    if let Some(&(nombre, esc)) = terreno {
                        escenario_act = escenario::cargar(esc);
                        if escenario_act.is_some() {
                            medir_esc = (360, nombre);
                            medir_suma = [0; 4];
                            medir_carga = Some((0, [0; 5]));
                        }
                        superficies_act = superficies::cargar(esc);
                        lector_esc::cerrar();
                    }
                    // después de cerrar los 7 archivos del mapa (lector_esc): con ellos abiertos y los del sonido, en plena pelea se
                    // llegaba al tope de 10 de la PSP y el combate seguía sin cielo
                    if let Some(&(nombre, esc)) = cielo_sel {
                        cielo_act = cielo::cargar(esc);
                        registro::linea(&[b"cielo ", nombre.as_bytes(), b": ",
                            if cielo_act.is_some() { b"ok" } else { b"no" }]);
                        if cielo_act.is_none() {
                            app.aviso = texto("Cielo: faltan assets/e00_cielo*.bin");
                            aviso_t = 180;
                        }
                    }
                    if suelo {
                        escena::cargar_suelo();
                    }
                    if let Some(&(nombre, esc)) = terreno {
                        let col = colision::cargar(esc);
                        let rompibles = destructibles::cargar(esc);
                        // Snd_LoadBank(8, sndStage): los objetos rompibles, los truenos y las voces del escenario
                        let mut rs = *b"assets/snd_e00.bin\0";
                        (rs[12], rs[13]) = (b'0' + esc / 10, b'0' + esc % 10);
                        let banco = mezclador::cargar_banco(posicional::BANCO_ESCENARIO, &rs);
                        registro::linea(&[b"sonido del escenario: ", if banco { b"si" as &[u8] } else { b"no" }]);
                        registro::linea(&[b"objetos rompibles: ", registro::num(if rompibles { destructibles::defs().len() as i64 } else { 0 }, &mut b)]);
                        esc_lugar = if col { Some(esc as usize) } else { None };
                        cargar_caminos(esc_lugar);
                        agua::poner(col.then_some(esc as u32));
                        torneo::poner(col.then_some(esc as u32));
                        // StgNav_Init / StgNav_Bind: el grafo de caminos de la IA (sin colisiones no sirve)
                        let nav = col && ia::camino::cargar(esc);
                        if !nav {
                            ia::camino::quitar();
                        }
                        cpu.escenario = Some(esc);
                        registro::linea(&[b"los hilos abren archivos: ", if carpeta::hay() { b"si" as &[u8] } else { b"no" }]);
                        registro::linea(&[b"caminos de la IA: ", if nav { b"ok" } else { b"no" }]);
                        llenar_lugar(&mut bat, chara_lugar, esc_lugar);
                        registro::linea(&[b"colisiones: ", if col { b"ok" } else { b"no" }]);
                        registro::linea(&[b"mapa cargado en ", registro::num((sys::sceKernelGetSystemTimeWide() - t_mapa) / 1000, &mut b), b" ms"]);
                        // viento del escenario (BtlStage_GetLightDir) para el pelo
                        let mut v = [0u8; 16];
                        let hay = leer_trozo(b"assets/cadenas.bin\0", vivo::despl_viento(esc as usize), &mut v);
                        let viento: [f32; 4] = if hay {
                            core::array::from_fn(|i| f32::from_le_bytes([v[i * 4], v[i * 4 + 1], v[i * 4 + 2], v[i * 4 + 3]]))
                        } else {
                            [0.0; 4]
                        };
                        vivo::vivo(0).viento = viento;
                        vivo::vivo(1).viento = viento;
                        // el mapa cambió con el combate en marcha: los dos a sus posiciones iniciales
                        if cambia_mapa && en_batalla {
                            colocar_inicio(&mut bat, &mut riv, esc_lugar);
                            rival_ant = riv.pos;
                            if agresivo {
                                cpu.empezar(&mut riv, &bat, riv_modelo.0, &params, params_riv());
                                llenar_lugar(&mut cpu.b, riv_modelo.0, esc_lugar);
                            }
                            aura_pos_ant = [bat.pos[0] * 10.0, -bat.pos[1] * 10.0, -bat.pos[2] * 10.0];
                        }
                        pared_esc = cargar_pared(esc_lugar);
                        agua_esc = cargar_agua(esc_lugar);
                        if let Some(h) = combate_hojas.as_ref() {
                            (*(&raw mut COMBATE)).polvo.poner_luz(h.luz(esc_lugar));
                        }
                        registro::linea(&[b"pared del limite: ", if pared_esc.is_some() { b"ok" } else { b"no" }]);
                        registro::linea(&[b"escenario ", nombre.as_bytes(), b": ",
                            if escenario_act.is_some() { b"ok" } else { b"no" }, b", memoria libre ",
                            registro::num(sys::sceKernelTotalFreeMemSize() as i64 / 1024, &mut b), b" KB"]);
                        // los 16 bits elegidos no caben aquí: se dice, y la elección sigue para los demás escenarios
                        if escenario_act.as_ref().is_some_and(|e| e.lectura() != escenario::PEDIDA) {
                            app.aviso = texto("Terreno: aqui no caben los 16 bits");
                            aviso_t = 240;
                        }
                        if escenario_act.is_none() {
                            app.aviso = texto("Mapa: e00_mapa*.bin viejo o falta");
                            aviso_t = 180;
                        }
                    }
                }
            }

            // cielo recortado en la CPU ("Dibujo del cielo: CPU"): su memoria se pide al elegirlo y se devuelve al quitarlo
            let cielo_cpu = app.cielo_cpu || cielo_act.as_ref().is_some_and(|c| c.pide_cpu());
            if cielo::cambia_cpu(cielo_cpu) {
                esperar_ge(); // el GE puede estar leyendo el cielo del cuadro anterior
                if !cielo::pedir_cpu(cielo_cpu) {
                    registro::linea(&[b"cielo por la CPU: sin memoria, lo dibuja el GE"]);
                    app.aviso = texto("Cielo: sin memoria para la CPU");
                    aviso_t = 180;
                }
            }

            if let Some(c) = midiendo.as_ref().and_then(|m| m.cam) {
                (bat.cam.ojo, bat.cam.mira, bat.cam.arriba) = c;
            }
            medida_cpu_marca(medida_cpu::Parte::Resto);
            // ---- 3D
            let t_cuadro = sys::sceKernelGetSystemTimeWide();
            let mut st = Stats::default();
            st.logica_us = logica_us;
            st.col_us = col_us;
            st.ef_us = ef_ult;
            // la lista de este cuadro se arma sin que el GE la toque (Send); el GE sigue con la del anterior
            let lista = (*(&raw mut LISTAS_GE)).0[PAR].as_mut_ptr();
            sys::sceGuStart(GuContextType::Send, lista as *mut _);
            abrir_senales();
            sys::sceGuDrawBufferList(DisplayPixelFormat::Psm8888, fb[fb_i] as *mut _, BUF_WIDTH as i32);
            sys::sceGuClearColor(0xffd8_a060);
            sys::sceGuClearDepth(0);
            // el alfa (stencil) del cuadro = ALFA_NADA (0) en la misma limpieza: el contorno (graficos/celshading_ge.rs)
            // lo usa y el HUD lo espera a 0
            sys::sceGuClearStencil(celshading::ALFA_NADA as u32);
            sys::sceGuClear(ClearBuffer::COLOR_BUFFER_BIT | ClearBuffer::DEPTH_BUFFER_BIT | ClearBuffer::STENCIL_BUFFER_BIT);
            // la sombra en el suelo (modelo::SUELO) también necesita el alfa del escenario a 0: es su stencil
            // el brillo de los peleadores (graficos/brillo.rs) usa el mismo alfa, con contorno o sin él
            let mascara_sombra = en_batalla && app.sombra != medida_ge::Sombra::No && !(app.contorno || modelo::CERCA != [false; 2]);
            modelo::BRILLO = en_batalla;
            colores_del_cuerpo(en_batalla, [resp_pide[0].is_some(), resp_pide[1].is_some()], [aura_tipo, aura_tipo_r], &params);
            modelo::NIVELES = [brillo::Niveles::nuevo(); 2];
            if modelo::BRILLO || app.contorno || modelo::CERCA != [false; 2] || mascara_sombra {
                // hasta la pasada del contorno solo los peleadores escriben alfa
                sys::sceGuPixelMask(0xff00_0000);
            }
            sys::sceGuEnable(GuState::DepthTest);
            sys::sceGuDisable(GuState::Blend);

            sys::sceGumMatrixMode(sys::MatrixMode::Projection);
            sys::sceGumLoadIdentity();
            // desplazamiento en pantalla (después de la proyección): mueve el personaje sin cambiar el pivote de la cámara
            if !en_batalla {
                sys::sceGumTranslate(&ScePspFVector3 { x: ENCUADRE_X, y: 0.0, z: 0.0 });
            }
            // el plano cercano, lo más lejos que se puede (graficos/profundidad.rs): sin eso lo lejano parpadea
            let cercano = if en_batalla && escenario_act.is_some() {
                let (o, m) = (bat.cam.ojo, bat.cam.mira);
                let d = [m[0] - o[0], m[1] - o[1], m[2] - o[2]];
                let l = sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).max(1e-3);
                let c = profundidad::paso(o, d.map(|x| x / l), if asalto.posando() { profundidad::TOPE_VISTA } else { profundidad::TOPE_PELEA });
                // las cámaras del guion a ras de suelo: con 0,2 m se cortaba el suelo de delante y se veía el cielo por debajo
                let rasa = guia.as_ref().is_some_and(|g| g.camara.is_some())
                    && colision::suelo(o[0], o[2], o[1] + 1.0).is_some_and(|s| o[1] - s.0 < 0.4);
                if rasa { profundidad::rasante() } else { c }
            } else {
                profundidad::fijo()
            };
            // plano lejano: 200 m con los mapas propios; con un escenario del juego, hasta su borde (~1000 m)
            sys::sceGumPerspective(55.0, 16.0 / 9.0, cercano, if escenario_act.is_some() { escenario::LEJOS } else { 200.0 });

            let altura = cargado.as_ref().map(|c| c.altura).unwrap_or(1.8);
            let pivote = [0.0, altura * 0.5, 0.0];
            sys::sceGumMatrixMode(sys::MatrixMode::View);
            let vista = if en_batalla {
                // una cámara con valores no finitos, el ojo encima del punto mirado o la vista vertical dan una matriz
                // con NaN o infinitos (look_at normaliza vectores nulos): en ese caso, una vista segura detrás del
                // personaje
                let (mut ojo, mut mira) = (bat.cam.ojo, bat.cam.mira);
                if app.combate.vuelta {
                    let a = n_cuadro as f32 * 0.006;
                    (ojo, mira) = ([65.0 * batalla::sin(a), 45.0, 65.0 * batalla::cos(a)], [0.0, 4.0, 0.0]);
                }
                let d = [mira[0] - ojo[0], mira[1] - ojo[1], mira[2] - ojo[2]];
                let horiz = d[0] * d[0] + d[2] * d[2];
                let ok = ojo.iter().chain(mira.iter()).all(|v| v.is_finite()) && horiz > 1e-6;
                if ok {
                    look_at(ojo, mira, bat.cam.arriba)
                } else {
                    if !cam_mala {
                        registro::linea(&[b"camara no valida (", bat.cam.modo.as_bytes(), b"): vista de reserva"]);
                        cam_mala = true;
                    }
                    let p = bat.pos;
                    look_at([p[0], p[1] + 2.5, p[2] + 5.0], [p[0], p[1] + 1.0, p[2]], [0.0, 1.0, 0.0])
                }
            } else {
                cam.vista(pivote, altura * 1.7 + 1.0)
            };
            sys::sceGumLoadMatrix(&vista);
            // StgGlare_Update: ¿el punto de la luz del escenario cae en pantalla? (para los pasos del cuadro siguiente)
            sol_visible = en_batalla && escenario_act.is_some() && {
                let c = |v: &ScePspFVector4| [v.x, v.y, v.z, v.w];
                let m = [c(&vista.x), c(&vista.y), c(&vista.z), c(&vista.w)];
                glare::en_pantalla(&m, glare::SOL_E00, glare::TAN_27_5, 16.0 / 9.0)
            };
            sys::sceGumMatrixMode(sys::MatrixMode::Model);
            sys::sceGumLoadIdentity();

            medida_cpu_marca(medida_cpu::Parte::Inicio);
            // cielo del juego (antes que nada: no escribe profundidad, como el grupo 0 de StgModel_Draw)
            // "Diag GE" (interfaz/menu.rs DIAG_GE): partes que no se dibujan este cuadro
            let (sin_pj, sin_cielo, sin_hud, sin_ef) =
                (app.diag_ge == 1, matches!(app.diag_ge, 2 | 5), matches!(app.diag_ge, 3 | 5), matches!(app.diag_ge, 4 | 5));
            // "Peleadores recortados": recorte del GE en 1 píxel mientras se dibujan (vértices sí, relleno casi no)
            let sin_avisos = sin_hud;
            // la demostración solo enseña el rótulo (HudCaption, Hud_Draw)
            let demostracion = en_batalla && app.combate.modo == 7;
            // viendo una repetición el HUD se ve entero en uno de sus tres modos (Hud_SetReplayMode)
            let sin_hud = sin_hud || (en_batalla && (asalto.sin_hud() || repeticion::rep().sin_hud())) || demostracion;
            let recortar_pj = app.diag_ge == 6;
            if recortar_pj {
                // rust-psp guarda el recorte por contexto: en esta lista (Send) no estaba activado y sceGuScissor no
                // mandaba nada al GE
                sys::sceGuEnable(GuState::ScissorTest);
            }
            if let Some(c) = cielo_act.as_ref().filter(|_| app.cielo < cielo::cielos().len() && !sin_cielo) {
                let t0 = sys::sceKernelGetSystemTimeLow();
                let tri0 = st.triangulos;
                c.dibujar(&vista, if en_batalla { 0.0 } else { ENCUADRE_X }, app.montanas, app.cielo_cpu, &mut st);
                st.cielo_us = sys::sceKernelGetSystemTimeLow().wrapping_sub(t0);
                st.cielo_tris = st.triangulos - tri0;
            }
            medida_cpu_marca(medida_cpu::Parte::Cielo);
            escenario::olvidar_sombras();
            if let Some(e) = escenario_act.as_ref() {
                let t0 = sys::sceKernelGetSystemTimeLow();
                e.dibujar(&vista, if en_batalla { 0.0 } else { ENCUADRE_X }, &app.diag, &mut st);
                // StgFx_Draw: las superficies van tras el escenario (graficos/superficies.rs)
                if let Some(s) = superficies_act.as_ref().filter(|_| app.diag.terreno) {
                    s.dibujar(&vista, if en_batalla { 0.0 } else { ENCUADRE_X }, &mut st);
                }
                st.mapa_us = sys::sceKernelGetSystemTimeLow().wrapping_sub(t0);
            } else if app.mapa < escena::MAPAS.len() {
                escena::dibujar_mapa(app.mapa, &mut st);
            }
            // el desenfoque de lo lejano (graficos/lejania_ge.rs): antes de los peleadores, que quedan nítidos. La página es la del aura
            // a baja resolución, libre a estas alturas del cuadro
            if let Some(pag) = pagina_aura.filter(|_| en_batalla && app.lejania && calidad.nivel < 1 && lejania_ge::pedido() && escenario_act.is_some()) {
                let mascara = if modelo::BRILLO || app.contorno || modelo::CERCA != [false; 2] || mascara_sombra { 0xff00_0000 } else { 0 };
                lejania_ge::dibujar(fb[fb_i] as _, fb_ver[fb_i] as _, pag, cercano, escenario::LEJOS, mascara);
            }
            // StgTint_DrawBack (StgFx_DrawPre, tras el escenario y antes de los peleadores): rectángulo negro de toda la
            // pantalla con mezcla normal, sin escribir profundidad (GfxPost_DrawTintRect)
            medida_cpu_marca(medida_cpu::Parte::Terreno);
            // StgGlare_Draw (StgFx_DrawPre, tras el escenario y antes de los peleadores): graficos/glare_ge.rs
            if en_batalla && app.glare && calidad.nivel < 1 && escenario_act.is_some() && !sin_cielo {
                let mascara = if modelo::BRILLO || app.contorno || modelo::CERCA != [false; 2] || mascara_sombra { 0xff00_0000 } else { 0 };
                glare_ge::dibujar(fb[fb_i] as _, fb_ver[fb_i] as _, &paginas_glare, glare_est.nivel, glare::ALFA, mascara);
            }
            medida_cpu_marca(medida_cpu::Parte::Sol);
            let c_tinte = tinte_esc.color();
            // tinte 1 de la transformación (StgTint_DrawBack después del 0: blanco con alfa 128 = opaco) y el
            // luchador negro mientras dura (EftTransform, BtlCharApi_ObjSetMaskBit3 = BTL_OBJ_FLAG_COLOR_BLACK)
            let tr_blanco = en_batalla && (*(&raw const TRANSF)).blanco();
            let tr_negro = en_batalla && (*(&raw const TRANSF)).negro();
            if c_tinte != 0 || tr_blanco {
                sys::sceGuDisable(GuState::DepthTest);
                sys::sceGuDisable(GuState::Texture2D);
                sys::sceGuEnable(GuState::Blend);
                sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::SrcAlpha, sys::BlendFactor::OneMinusSrcAlpha, 0, 0);
                if c_tinte != 0 {
                    rect(0, 0, SCREEN_WIDTH as i32, SCREEN_HEIGHT as i32, c_tinte, &mut st);
                }
                if tr_blanco {
                    rect(0, 0, SCREEN_WIDTH as i32, SCREEN_HEIGHT as i32, 0xffff_ffff, &mut st);
                }
                sys::sceGuDisable(GuState::Blend);
                sys::sceGuEnable(GuState::DepthTest);
            }
            if let (Some(t), Some(p)) = (luna_tex.as_ref(), (*(&raw const TRANSF)).luna().filter(|_| en_batalla && !tr_blanco)) {
                luna::dibujar(t, [p[0] * 0.1, -p[1] * 0.1, -p[2] * 0.1], bat.cam.ojo, bat.cam.mira, bat.cam.arriba);
            }
            // ritmo de la pose (graficos/ritmo_pose.rs): en batalla, al de la actualización de 30 Hz (el rival lejano
            // cada 3 pasos); fuera, cada cuadro, y al entrar en batalla el primer cuadro calcula
            if en_batalla {
                let ritmos = ritmo_pose::ritmos_pj(app.anim_pj, distancia(bat.cam.ojo, riv.pos));
                modelo::RECALCULAR = [ritmo_pose_lados[0].decidir(pasos, paso30, ritmos.0, carga_modelo, true),
                                      ritmo_pose_lados[1].decidir(pasos, paso30, ritmos.1, carga_modelo, true)];
            } else {
                ritmo_pose_lados.iter_mut().for_each(|p| p.olvidar());
                modelo::RECALCULAR = [true; 2];
            }
            modelo::CEL = app.cel;
            modelo::CONTORNO = app.contorno;
            modelo::CONTORNO_COMPLETO = app.contorno_completo && calidad.nivel < 2;
            modelo::DIBUJAR = !sin_pj;
            modelo::NEGRO = [tr_negro && tr_lado == 0, tr_negro && tr_lado == 1];
            if !en_batalla {
                anim::INCLINA = [0.0; 2];
            }
            // BtlFxObj_HandleFlagEvents: los eventos 0x20 / 0x40 y los bits 43 / 44 de la animación de cada peleador
            // entre el cuadro anterior y este (animación nueva: desde antes del fotograma 0) sacan y guardan el arma
            for (k, (m, f)) in [(mov.as_ref(), bat.f), (rmov.as_ref(), riv.f)].into_iter().enumerate() {
                if !en_batalla {
                    // fuera de la batalla (visor del menú): el objeto recién creado
                    partes_lado[k] = partes::INICIAL;
                    partes_ev[k] = (usize::MAX, 0.0);
                } else if let Some(m) = m {
                    let f0 = if m.id == partes_ev[k].0 { partes_ev[k].1 } else { -2.0 };
                    // BtlAnim_Play / BtlAnim_SubToMain (btl_char_status_anim.c:114 / 162): cada animación nueva
                    // apaga las partes 2 y 3 (obj->flags &= ~0x20, ~0x40) antes de sus propios eventos
                    if m.id != partes_ev[k].0 {
                        partes_lado[k] &= !(partes::PARTE2 | partes::PARTE3);
                    }
                    if f != f0 {
                        partes_lado[k] = partes::eventos(partes_lado[k], anim::atributos(m, f0, f),
                            anim::atributos_alto(m, f0, f));
                    }
                    partes_ev[k] = (m.id, f);
                }
            }
            // la mano que lanza la 0x19A (BtlCharApi_ObjSetFlag100) y su vuelta (BtlCharApi_ObjHasFlags42)
            for (k, r) in [&mut *(&raw mut RANURAS), &mut *(&raw mut RANURAS_R)].into_iter().enumerate() {
                partes_lado[k] &= !partes::HIDE_A;
                if en_batalla && r.esconde_mano() {
                    partes_lado[k] |= partes::HIDE_A;
                }
                r.parte3 = partes_lado[k] & partes::PARTE3 != 0;
            }
            if en_batalla {
                let dueno = if bat.cambio_objeto_anim().is_some() || bat.partner_anim().is_some() {
                    Some(0)
                } else {
                    (cpu.b.cambio_objeto_anim().is_some() || cpu.b.partner_anim().is_some()).then_some(1)
                };
                aureolas([&bat, &cpu.b], [&params, params_riv()], dueno, &app, &equipos, &mut partes_lado);
            }
            modelo::PARTES = partes_lado;
            modelo::RECT = [None; 2];
            modelo::LINEAS = [modelo::Lineas::nuevas(); 2];
            // BtlChars_UpdateObjFlag2 (btl_char_mgr.c:639): con el flag 0x12A de uno (el principio de una técnica, una
            // transformación, el golpe cargado a tope) solo se dibuja él
            let solo_j = en_batalla && bat.oculta_al_otro(&params);
            let solo_r = en_batalla && !solo_j && agresivo && cpu.controla && cpu.b.oculta_al_otro(params_riv());
            // el flag 0xB de cada uno (desvanecerse)
            let desv_r = agresivo && cpu.controla && cpu.b.oculto && riv.accion == rival::RAccion::Luchando;
            modelo::OCULTO =
                if en_batalla { [oculto_anim[0] || solo_r || bat.oculto, oculto_anim[1] || solo_j || desv_r] } else { [false; 2] };
            if !en_batalla {
                modelo::CERCA = [false; 2];
            }
            // sombra en el suelo (graficos/sombra_suelo.rs): el suelo bajo cada peleador (su última sonda) y la fuerza
            // por la altura de los pies sobre él (StgShadow_CalcAlpha)
            modelo::PAGINA = Some(modelo::Pagina {
                dib: paginas_glare.a_dib,
                tex: paginas_glare.a_tex,
                cuadro: fb[fb_i] as *mut _,
            });
            modelo::SOMBRA_LIGERA = app.sombra == medida_ge::Sombra::Ligera;
            modelo::SOMBRA_DIR = sombra_suelo::direccion(esc_lugar);
            modelo::SUELO = if en_batalla && app.sombra != medida_ge::Sombra::No && !recortar_pj {
                let s = |pos: [f32; 3], suelo: f32| Some((suelo, sombra_suelo::fuerza(pos[1] - suelo)));
                [s(bat.pos, bat.cuerpo.suelo).filter(|_| !solo_r), s(riv.pos, riv.cuerpo.suelo).filter(|_| !solo_j)]
            } else {
                [None; 2]
            };
            // cel shading (graficos/celshading.rs): la luz de cada peleador (ObjDraw_SetLight). En batalla, desde su
            // pelvis (nodo 3, la del cuadro anterior: se calcula al dibujarlo) hacia la cámara, desviada 0.7 por el eje
            // x de la vista del juego (world2view2 columna 0), que en el port es la IZQUIERDA de la pantalla: con la
            // derecha la sombra salía en el lado contrario al de la captura de PS2 (ps2_celshading/02); fuera, la luz
            // fija del juego llevada al mundo del port (x, -y, -z). Los modelos con el flag 0x1000000 (los SSJ) usan
            // en batalla la luz de la cámara: hacia donde mira (celshading::luz_camara, ObjDraw_SetLight)
            // cada uno según su propio modelo
            modelo::LUZ = if en_batalla {
                let (o, m, a) = (bat.cam.ojo, bat.cam.mira, bat.cam.arriba);
                let f = [m[0] - o[0], m[1] - o[1], m[2] - o[2]];
                // arriba x adelante = izquierda de la pantalla
                let der = [a[1] * f[2] - a[2] * f[1], a[2] * f[0] - a[0] * f[2], a[0] * f[1] - a[1] * f[0]];
                let l = sqrt(der[0] * der[0] + der[1] * der[1] + der[2] * der[2]).max(1e-6);
                let der = [der[0] / l, der[1] / l, der[2] / l];
                let pj = pelvis_jug.unwrap_or([bat.pos[0], bat.pos[1] + 1.0, bat.pos[2]]);
                let pr = bat.rival_pelvis.unwrap_or([riv.pos[0], riv.pos[1] + 1.0, riv.pos[2]]);
                let luz = |c: &Option<modelo::Cargado>, pelvis: [f32; 3]| {
                    if c.as_ref().is_some_and(|c| c.luz_camara()) {
                        celshading::luz_camara(o, m)
                    } else {
                        celshading::luz_batalla(o, pelvis, der)
                    }
                };
                [luz(&cargado, pj), luz(&cargado_riv, pr)]
            } else {
                let l = celshading::luz_fija();
                [[l[0], -l[1], -l[2]]; 2]
            };
            // partner de las técnicas (graficos/partner.rs): la carga que pide la secuencia del rush (BtlChange_RequestObject;
            // la secuencia espera en el paso thr.unk18 hasta `partner_cargado`) y la animación de este cuadro; un solo
            // partner para los dos luchadores, del que lo pidió
            let mut partner_dueno: Option<usize> = None;
            if en_batalla {
                let pide = [bat.partner_pide().map(|r| (r, params.tec[r.clamp(2, 4) - 2], anim_chara, app.traje as u8, app.danado)),
                    cpu.b.partner_pide().map(|r| (r, params_riv().tec[r.clamp(2, 4) - 2], riv_modelo.0,
                        (riv_modelo.1 % 4) as u8, riv_modelo.1 >= 4))];
                for (lado, p) in pide.into_iter().enumerate() {
                    let Some((_, t, chara, traje, rota)) = p else { continue };
                    if let Some((id, tr)) = partner::resolver(&t, chara, traje, rota) {
                        esperar_ge(); // la arena del partner puede estar en la lista anterior del GE
                        (*(&raw mut PARTNER)).cargar(id, tr);
                    }
                    if lado == 0 { bat.partner_cargado() } else { cpu.b.partner_cargado() }
                }
                // el que acompaña a una fusión, o el que absorbe Cell
                for (lado, b) in [(0, &mut bat), (1, &mut cpu.b)] {
                    if let Some((id, tr)) = b.cambio_objeto() {
                        esperar_ge();
                        (*(&raw mut PARTNER)).cargar(id as i32, tr);
                        b.cambio_objeto_listo();
                        // su frase de los pendientes sale por el reproductor de voz del otro, que en la escena calla
                        if b.accion_cambio() == Some(batalla::formas::PENDIENTES) {
                            mezclador::abrir_voces(1 - lado, id as u32);
                            voces_de = Some((lado, [jug_modelo.0, riv_modelo.0][1 - lado]));
                        }
                    }
                    if b.cambio_objeto_anim().is_some() {
                        partner_dueno = Some(lado);
                    }
                }
                let anim_p = if let Some(a) = bat.cambio_objeto_anim().or(cpu.b.cambio_objeto_anim()) {
                    Some(a)
                } else if let Some(a) = bat.partner_anim() {
                    partner_dueno = Some(0);
                    Some(a)
                } else if let Some(a) = cpu.b.partner_anim() {
                    partner_dueno = Some(1);
                    Some(a)
                } else {
                    None
                };
                (*(&raw mut PARTNER)).paso(anim_p.map(|a| a.0), anim_p.map_or(0.0, |a| a.1));
                // el modelo de la técnica en marcha (graficos/objetos_tec.rs), si en la arena hay otro
                let ob = &mut *(&raw mut OBJETOS);
                for (lado, b, traje) in [(0, &bat, app.traje as u8), (1, &cpu.b, (riv_modelo.1 % 4) as u8)] {
                    let r = b.ranura_tec() as u8;
                    if b.accion == batalla::Accion::Tecnica && ob.falta(lado, r, traje) {
                        esperar_ge();
                        ob.poner(lado, r, traje);
                    }
                }
            } else {
                (*(&raw mut PARTNER)).soltar();
            }
            let mut contorno_hecho = false;
            let mut alfa_pendiente = false;
            // el rival se dibuja antes que el jugador: los efectos (rayo, resplandor, aura, partículas) van en el
            // bloque del jugador, tras su modelo, y así quedan encima de los dos peleadores, como en el juego (los
            // efectos se dibujan después de los objetos; el resplandor no escribe profundidad y el rival dibujado
            // después lo tapaba: Errores actuales/2.png, punto 4)
            if matches!(app.modo, ModoTest::Pasivo | ModoTest::Agresivo) {
                sys::sceGumPushMatrix();
                // en la secuencia la altura de la raíz de la víctima ya está en riv.pos y el dibujo conserva la
                // traslación vertical del nodo 0: `pos_dibujo` la quita (como el jugador)
                let o = if en_batalla { riv.pos_dibujo() } else { [1.4, 0.0, -4.0] };
                sys::sceGumTranslate(&ScePspFVector3 { x: o[0], y: o[1], z: o[2] });
                match cargado_riv.as_ref() {
                    // el rival es el mismo personaje en su forma base (su propia arena), con su propia pose
                    Some(c) if en_batalla => {
                        sys::sceGumRotateY(riv.yaw);
                        // inclinación del modelo (BtlMove_SetLeanX: 0xCC se echa hacia atrás); negativo = cabeza atrás
                        if riv.inclinacion != 0.0 {
                            sys::sceGumRotateX(riv.inclinacion);
                        }
                        if recortar_pj {
                            sys::sceGuScissor(0, 0, 1, 1);
                        }
                        vivo::vivo(1).empezar(distancia(bat.cam.ojo, riv.pos));
                        c.dibujar(rmov.as_ref(), riv.f.min(riv.largo), None, &mut st, true);
                        vivo::vivo(1).terminar(vivo::vivo(0).mirado());
                        if recortar_pj {
                            sys::sceGuScissor(0, 0, SCREEN_WIDTH as i32, SCREEN_HEIGHT as i32);
                        }
                        // pelvis (3) del rival en su espacio, sin girar
                        pelvis_riv_l = medio_nodos(3, 3, true);
                    }
                    _ => escena::dibujar_muneco(&mut st),
                }
                sys::sceGumPopMatrix();
            }
            // el bloque también avanza los efectos del jugador (nodos de su pose): con el luchador oculto por la
            // transformación o al desvanecerse se entra igual y el modelo solo pone la pose al día (modelo::OCULTO). Antes, con él
            // desvanecido se saltaba todo: los rayos y los ki blasts de los dos se paraban en el aire y no se dibujaba ningún efecto
            if let Some(c) = cargado.as_ref() {
                sys::sceGumPushMatrix();
                if en_batalla {
                    // en la secuencia la altura de la raíz ya está en bat.pos y el dibujo conserva la traslación
                    // vertical del nodo 0: se resta para no contarla dos veces
                    let raiz_y = if bat.en_secuencia() {
                        mov.as_ref().and_then(|m| anim::raiz(m, fotograma)).map(|r| -r[1] * 0.1).unwrap_or(0.0)
                    } else {
                        cpu.raiz_victima()
                    };
                    sys::sceGumTranslate(&ScePspFVector3 { x: bat.pos[0], y: bat.pos[1] - raiz_y, z: bat.pos[2] });
                    sys::sceGumRotateY(bat.yaw);
                }
                let capa1 = if en_batalla { mov1.as_ref().map(|x| (x, bat.mix)) } else { None };
                if recortar_pj {
                    sys::sceGuScissor(0, 0, 1, 1);
                }
                if let Some(c2) = cargado_riv.as_ref().filter(|_| !en_batalla && visor_p2) {
                    // visor del Player 2 (menú Opciones P2): su modelo con su animación en el centro
                    vivo::vivo(1).empezar(0.0);
                    c2.dibujar(rmov.as_ref(), fotograma, None, &mut st, true);
                    vivo::vivo(1).terminar(None);
                } else {
                    vivo::vivo(0).empezar(if en_batalla { distancia(bat.cam.ojo, bat.pos) } else { 0.0 });
                    c.dibujar(mov.as_ref(), fotograma, capa1, &mut st, false);
                    vivo::vivo(0).terminar(if en_batalla { vivo::vivo(1).mirado() } else { None });
                }
                if recortar_pj {
                    sys::sceGuScissor(0, 0, SCREEN_WIDTH as i32, SCREEN_HEIGHT as i32);
                }
                sys::sceGumPopMatrix();
                // partner de la técnica (BtlPartner_Update: en la posición y el giro del objeto del luchador, sin la
                // traslación de la raíz de su animación, que la del partner ya lleva), antes del contorno
                if let Some(d) = partner_dueno {
                    let (b, y) = if d == 0 { (&bat, bat.pos[1]) } else { (&cpu.b, riv.pos[1]) };
                    let (pos, yaw) = if b.cambio_objeto_anim().is_some() {
                        let (p, yaw) = b.cambio_base();
                        ([p[0], y, p[2]], yaw)
                    } else if d == 0 {
                        let raiz_y =
                            mov.as_ref().and_then(|m| anim::raiz(m, fotograma)).map(|r| -r[1] * 0.1).unwrap_or(0.0);
                        let (b, _) = bat.base_camara_rush();
                        ([b[0], bat.pos[1] - raiz_y, b[2]], bat.yaw)
                    } else {
                        let (b, _) = cpu.b.base_camara_rush();
                        ([b[0], riv.pos_dibujo()[1], b[2]], riv.yaw)
                    };
                    // su propia luz (ObjDraw_SetLight con su modelo): la de la cámara si su sombra lo pide (los SSJ); si no,
                    // la del dueño (en el juego, hacia su propia pelvis: está en la posición del dueño)
                    modelo::LUZ_PARTNER = if (*(&raw const PARTNER)).luz_camara() {
                        celshading::luz_camara(bat.cam.ojo, bat.cam.mira)
                    } else {
                        modelo::LUZ[d]
                    };
                    (*(&raw const PARTNER)).dibujar(pos, yaw, d, &mut st);
                }
                // los objetos de las técnicas (EftObj_*: con la luz de su luchador)
                if en_batalla {
                    for (lado, r) in [&*(&raw const RANURAS), &*(&raw const RANURAS_R)].into_iter().enumerate() {
                        r.dibujos(&mut |d| {
                            if d.que == clases::Que::Modelo {
                                modelo::LUZ_PARTNER = modelo::LUZ[lado];
                                (*(&raw const OBJETOS)).dibujar_modelo(lado, d, &mut st);
                            }
                        });
                    }
                    dibujar_kb_modelos(&mut st);
                }
                medida_cpu_marca(medida_cpu::Parte::Preparar);
                // contorno y brillo de los dos peleadores (el rival ya está dibujado) antes de los efectos, como en el
                // juego: BtlObjDraw_Draw (sys/gfxm_d_b.c) dibuja los modelos y BtlObj_BeginDraw (battle/btl_obj.c:1041)
                // hace las dos pasadas; los efectos van después, en Battle_Draw
                contorno_y_brillo(app.contorno, (fb[fb_i] as _, fb_ver[fb_i] as _), pagina_o, pagina_d);
                if modelo::BRILLO || app.contorno || modelo::CERCA != [false; 2] {
                    if app.aura_rapida && en_batalla {
                        // sus números tapan el aura a baja resolución: se borran tras los efectos, que hasta entonces no
                        // escriben alfa
                        sys::sceGuPixelMask(0xff00_0000);
                        alfa_pendiente = true;
                    } else {
                        celshading_ge::borrar_alfa(modelo::RECT);
                    }
                    contorno_hecho = true;
                }
                medida_cpu_marca(medida_cpu::Parte::Contorno);
                if en_batalla {
                    // pelvis (3) del jugador en el mundo
                    let raiz_y = if bat.en_secuencia() {
                        mov.as_ref().and_then(|m| anim::raiz(m, fotograma)).map(|r| -r[1] * 0.1).unwrap_or(0.0)
                    } else {
                        cpu.raiz_victima()
                    };
                    let (s, co) = (psp::math::sinf(bat.yaw), psp::math::cosf(bat.yaw));
                    let mundo = |l: [f32; 3]| [bat.pos[0] + l[0] * co + l[2] * s, bat.pos[1] - raiz_y + l[1], bat.pos[2] - l[0] * s + l[2] * co];
                    pelvis_jug = pelvis_en_el_mundo(&bat, &cpu, mov.as_ref(), fotograma);
                    cpu.pelvis_jug = pelvis_jug;
                    humo_del_escenario(&bat, tinte_esc.valor(), paso30 && !app.pausa, !sin_ef, &mut st);
                    // pared de mosaico del límite (EftBound_Update / EftBound_Draw, también antes que las auras; graficos/pared.rs y pared_ge.rs): una
                    // malla por luchador sobre el cilindro del escenario, que solo se ve cerca del borde. El estado
                    // avanza a 30 Hz (`paso30`), como los demás efectos; en coordenadas del juego G = (10x, -10y, -10z)
                    if let (Some((pp, pt)), Some((radio, _))) = (pared_esc.as_ref(), colision::limites()) {
                        let g = |w: [f32; 3]| [w[0] * 10.0, -w[1] * 10.0, -w[2] * 10.0];
                        let mallas = &mut *(&raw mut PAREDES);
                        let rush = bat.en_secuencia();
                        if paso30 {
                            // BtlStage_GetInnerRadius (radio − 10 m); BtlCharApi_GetRadius; nodo 3 de cada luchador
                            let interior = (radio - 10.0) * 10.0;
                            let rl = colision::RADIO_CUERPO * 10.0;
                            let pj = pelvis_jug.unwrap_or([bat.pos[0], bat.pos[1] + 1.0, bat.pos[2]]);
                            let pr = bat.rival_pelvis.unwrap_or([riv.pos[0], riv.pos[1] + 1.0, riv.pos[2]]);
                            mallas[0].construir(pp, g(pj), interior, rl, bat.accion == batalla::Accion::Tecnica || rush,
                                false);
                            mallas[1].construir(pp, g(pr), interior, rl, rush, false);
                        }
                        // EftBound_Draw: no con el luchador oculto ni, fijado, con un rush conectado de cualquiera
                        if !sin_ef && !(bat.fijado && rush) {
                            let vis: [&pared::Malla; 2] = [&mallas[0], &mallas[1]];
                            let n = if bat.oculto { &vis[1..] } else { &vis[..] };
                            pared_ge::dibujar(n, pp, pt, g(bat.cam.ojo), &vista, &mut st);
                        }
                    }
                    // aura (BtlFx_UpdateAura + EftAura*, graficos/aura.rs) en coordenadas del juego: G = (10x, -10y, -10z)
                    if let (Some(p), Some(t)) = (aura_prm.as_ref(), aura_tex.as_ref()) {
                        let g = |w: [f32; 3]| [w[0] * 10.0, -w[1] * 10.0, -w[2] * 10.0];
                        let nodo = |n: i32| -> Option<[f32; 3]> {
                            if n < 0 {
                                return None;
                            }
                            anim::nodo_pos(n as u32).map(|q| g(mundo([q[0] * 0.1, -q[1] * 0.1, -q[2] * 0.1])))
                        };
                        let kaioken = (*(&raw const COMBATE)).cuerpo(0).kaioken() > 0.0;
                        // nodos del rival dibujado en coordenadas del juego (como `nodo_r` de las técnicas): su aura
                        let (pr_v, yr_v, ir_v) = (riv.pos_dibujo(), riv.yaw, riv.inclinacion);
                        let (srv, crv) = (psp::math::sinf(yr_v), psp::math::cosf(yr_v));
                        let (siv, civ) = (psp::math::sinf(ir_v), psp::math::cosf(ir_v));
                        let nodo_rv = |n: i32| -> Option<[f32; 3]> {
                            let q = (n >= 0).then(|| anim::nodo_pos_rival(n as u32)).flatten()?;
                            let l = [q[0] * 0.1, -q[1] * 0.1, -q[2] * 0.1];
                            let l = [l[0], civ * l[1] - siv * l[2], siv * l[1] + civ * l[2]];
                            Some(g([pr_v[0] + l[0] * crv + l[2] * srv, pr_v[1] + l[1], pr_v[2] - l[0] * srv + l[2] * crv]))
                        };
                        let kaioken_r = (*(&raw const COMBATE)).cuerpo(1).kaioken() > 0.0;
                        // el rival con IA (modo agresivo) usa su batalla como el jugador: carga, Max Power, técnicas
                        let ia_r = agresivo && cpu.controla;
                        if paso30 {
                            resp_pide = [bat.resplandor(&params), if ia_r { cpu.b.resplandor((*(&raw const PARAMS_RIV)).assume_init_ref()) } else { None }];
                        }
                        if paso30 && agresivo {
                            // aura del rival (BtlFx_UpdateAura de su luchador), con su tipo
                            let pg = g(riv.pos);
                            let vel = [pg[0] - aura_pos_ant_r[0], pg[1] - aura_pos_ant_r[1], pg[2] - aura_pos_ant_r[2]];
                            aura_pos_ant_r = pg;
                            let l = aura::Luchador { nodo: &nodo_rv, vel, dir: [srv, 0.0, -crv], altura: cpu.b.altura * 10.0,
                                tipo: if kaioken_r { AURA_KAIOKEN } else { params_riv().objetos.aura(aura_tipo_r) } };
                            let ki = if kaioken_r { 100000.0 } else { riv.ki };
                            if ia_r && cpu.b.aura_apagada() || guia.as_ref().is_some_and(|g| g.aura[1] == Some(false)) {
                                aura_r = aura::Aura::nuevo(); // petición 0x14: EftAura_Kill
                            } else {
                                // BtlFx_UpdateAura (btl_char_fx.c:621, :642): the flag 0x10 of the parameters, without an aura of their own and without its bursts
                                let suya = params_riv().flags & 0x10 == 0;
                                let ki = if suya || params_riv().objetos.da_aura() { ki } else { 0.0 };
                                let ki = if guia.as_ref().is_some_and(|g| g.aura[1] == Some(true)) { 100000.0 } else { ki };
                                aura_r.paso(p, &l, ki, 100000.0, suya && ((ia_r && cpu.b.pide_carga()) || pose_carga[1]), suya && ia_r && cpu.b.estallido_mp,
                                    resp_pide[1].is_some() && !kaioken_r);
                            }
                            if let Some((_, c, pf)) = resp_datos.as_ref().filter(|_| !app.pausa) {
                                // EftShotTech_UpdateAuraBall enciende el resplandor (EftGlow_Request) con la estela, clase 5
                                let con_orbe = (*(&raw const orbe::ORBES)).de[1].vivo;
                                (*(&raw mut orbe::ORBES)).tipo[1] = l.tipo;
                                (*(&raw mut RESP))[1].paso(c, pf, &resplandor::Ctx { nodo: &nodo_rv, vel, frente: [srv, 0.0, -crv],
                                    altura: cpu.b.altura * 10.0, tipo: l.tipo }, if con_orbe { Some(5) } else { resp_pide[1] },
                                    cpu.b.sin_resplandor() && !con_orbe, &mut azar_rc);
                            }
                        }
                        if paso30 {
                            let pg = g(bat.pos);
                            let vel = [pg[0] - aura_pos_ant[0], pg[1] - aura_pos_ant[1], pg[2] - aura_pos_ant[2]];
                            aura_pos_ant = pg;
                            let l = aura::Luchador { nodo: &nodo, vel, dir: [s, 0.0, -co], altura: bat.altura * 10.0,
                                tipo: if kaioken { AURA_KAIOKEN } else { params.objetos.aura(aura_tipo) } };
                            // con el Kaioken, el aura entera aunque el ki esté bajo
                            let ki = if kaioken { 100000.0 } else { bat.ki };
                            if bat.aura_apagada() || guia.as_ref().is_some_and(|g| g.aura[0] == Some(false)) {
                                aura_j = aura::Aura::nuevo(); // petición 0x14: EftAura_Kill
                            } else {
                                let suya = params.flags & 0x10 == 0;
                                let ki = if suya || params.objetos.da_aura() { ki } else { 0.0 };
                                let ki = if guia.as_ref().is_some_and(|g| g.aura[0] == Some(true)) { 100000.0 } else { ki };
                                aura_j.paso(p, &l, ki, 100000.0, suya && (bat.pide_carga() || pose_carga[0]), suya && bat.estallido_mp,
                                    resp_pide[0].is_some() && !kaioken);
                            }
                            if let Some((_, c, pf)) = resp_datos.as_ref().filter(|_| !app.pausa) {
                                let con_orbe = (*(&raw const orbe::ORBES)).de[0].vivo;
                                (*(&raw mut orbe::ORBES)).tipo[0] = l.tipo;
                                (*(&raw mut RESP))[0].paso(c, pf, &resplandor::Ctx { nodo: &nodo, vel, frente: [s, 0.0, -co],
                                    altura: bat.altura * 10.0, tipo: l.tipo }, if con_orbe { Some(5) } else { resp_pide[0] },
                                    bat.sin_resplandor() && !con_orbe, &mut azar_rc);
                            }
                        }
                        // rayos del cuerpo (EftBolt), con las dos auras ya al día
                        if let Some((_, pares)) = rayos_c.as_ref().filter(|_| paso30 && !app.pausa) {
                            let rc = &mut *(&raw mut RAYOS_C);
                            let mut paso = |l: usize, nodo: &dyn Fn(i32) -> Option<[f32; 3]>, altura: f32, a: &aura::Aura, resp: bool| {
                                rc[l].paso(*pares, &rayos_cuerpo::Ctx { nodo, activo: rayos_cuerpo::con_rayos(fl0[l]),
                                    altura: altura * 10.0, aura: a.visible(), rafaga: a.rafaga_sube(), resplandor: resp,
                                    mas: fl0[l] & 8 != 0 }, &mut azar_rc);
                            };
                            paso(0, &nodo, bat.altura, &aura_j, (*(&raw const RESP))[0].activo());
                            paso(1, &nodo_rv, cpu.b.altura, &aura_r, (*(&raw const RESP))[1].activo());
                        }
                        // aura de carga (EftCharge, petición 7 = acción de carga 0x37) y sus partículas
                        let t_carga = sys::sceKernelGetSystemTimeWide();
                        if paso30 {
                            let partes = &mut *(&raw mut PARTES);
                            let mut onda_carga = [None; 2];
                            let pide = bat.pide_carga() || pose_carga[0];
                            if core::mem::take(&mut bat.estallido_mp) {
                                carga_j.rafaga(); // BtlFx_UpdateChargeFx: petición 8
                            }
                            carga_j.paso(partes, pide, &nodo, bat.altura * 10.0);
                            onda_carga[0] = carga_j.tomar_onda();
                            (*(&raw mut REMATES))[0].paso(partes, &nodo);
                            // técnicas (EftShot / EftBlast): línea de tiempo, rayo y sus emisores; la batalla recibe
                            // 0xA7 / 0xA8 y el registro de golpe en el cuadro siguiente (efe_sal)
                            let t_ef = sys::sceKernelGetSystemTimeWide();
                            let ranuras = &mut *(&raw mut RANURAS);
                            let a = bat.apunte();
                            let fijado = bat.fijado;
                            let rpos = riv.pos;
                            let (pr, yr, ir) = (riv.pos_dibujo(), riv.yaw, riv.inclinacion);
                            let (sr, cr) = (psp::math::sinf(yr), psp::math::cosf(yr));
                            let (si, ci) = (psp::math::sinf(ir), psp::math::cosf(ir));
                            // como contacto::matriz: inclinación (x) y luego rumbo (y)
                            let nodo_r = |n: i32| -> Option<[f32; 3]> {
                                let q = (n >= 0).then(|| anim::nodo_pos_rival(n as u32)).flatten()?;
                                let l = [q[0] * 0.1, -q[1] * 0.1, -q[2] * 0.1];
                                let l = [l[0], ci * l[1] - si * l[2], si * l[1] + ci * l[2]];
                                Some(g([pr[0] + l[0] * cr + l[2] * sr, pr[1] + l[1], pr[2] - l[0] * sr + l[2] * cr]))
                            };
                            let secuencia = bat.en_secuencia();
                            let vr = bat.rival_vel.map(|x| x * 2.0);
                            let rival_n = |n: i32| -> Option<[f32; 3]> {
                                if n > 0 && n & clases::RIVAL != 0 { // (MOV_RIVAL es negativo y también lleva ese bit)
                                    return nodo_r(n & !clases::RIVAL); // efectos/clases.rs: siempre
                                }
                                if secuencia {
                                    return nodo_r(n); // efectos/rush.rs usa los nodos de la víctima
                                }
                                // nodo 0x11 del rival (persecución): su pecho; y lo que se mueve por cuadro
                                if n == emisor::MOV_RIVAL {
                                    return Some(g(vr));
                                }
                                if !fijado || !matches!(n, 3 | 0x11 | 0x1F) {
                                    return None;
                                }
                                nodo_r(n).or_else(|| Some(g([rpos[0], rpos[1] + 0.9, rpos[2]])))
                            };
                            // BtlScene_GetCharScale: altura / 19.35
                            let esc_cuerpo = [bat.altura * 10.0 / 19.35, cpu.altura * 10.0 / 19.35];
                            let ctx = emisor::Ctx { nodo: &nodo, nodo_rival: &rival_n, escala: 1.0, cuerpo: esc_cuerpo, rival_sin_ki: fl0[1] & 0x80 != 0,
                                dir: [a[0], -a[1], -a[2]], pos: g(bat.pos) };
                            let mut efe = bat.efe;
                            (ranuras.conectado, ranuras.atr_victima) = (secuencia, core::mem::take(&mut atr_acum_r));
                            // BtlCharApi_GetAltitude (unidades del juego) para el abanico de la ráfaga (efectos/volea.rs)
                            ranuras.rafagas.altitud = (bat.pos[1] - bat.cuerpo.suelo) * 10.0;
                            (ranuras.clases.escala, ranuras.clases.escala_rival) = (esc_cuerpo[0], esc_cuerpo[1]);
                            // EftStruggle: las cabezas de los dos rayos en el punto donde se tocan
                            let lucha = &mut *(&raw mut LUCHA);
                            if !app.pausa {
                                lucha.paso(choque.reparto, choque.en_rayos(&bat, &cpu),
                                    [&mut *ranuras, &mut *(&raw mut RANURAS_R)]);
                            }
                            // BtlScene_IsCharStopped: los efectos de una técnica se paran con su dueño
                            ranuras.golpeado = anim::flags_anim(bat.anim) & 0x10 != 0;
                            ranuras.paso_con_batalla(&mut efe, bat.ranura_fx() as u8, atr_acum,
                                !bat.en_accion_fx(), app.pausa || bat.congelado, &ctx, partes);
                            // BtlScene_IsAnyCharStopped: los ki blasts, si alguien está quieto o en la secuencia de
                            // un rush
                            let kb_parado = app.pausa || bat.hay_congelado || secuencia || cpu.b.en_secuencia();
                            // ki blasts (EftKiBlast): los disparos del cuadro, su vuelo y sus registros de golpe
                            (*(&raw mut KIBLASTS)).fuego = atr_acum & 0x400 != 0;
                            (*(&raw mut KIBLASTS)).paso_con_batalla(&mut efe, kb_parado, &ctx, partes);
                            if !app.pausa {
                                mover_propulsor(0, &bat, true, agresivo && cpu.b.oculta_al_otro(params_riv()), (0.0, bat.yaw), &ctx, partes);
                            }
                            // impactos (EftImpact): los que pidió la pasada de golpes (EftHit_SpawnImpacts) y su paso
                            let imp = &mut *(&raw mut IMPACTOS);
                            while let Some(q) = ranuras.tomar_impacto() {
                                imp.lanzar(&q);
                            }
                            while let Some(q) = (*(&raw mut KIBLASTS)).tomar_impacto() {
                                imp.lanzar(&q);
                            }
                            // el rival (Player 2) con sus propios efectos, como el jugador: aura de carga, técnicas
                            // (línea de tiempo, rayo y emisores) y ki blasts; su batalla recibe la pasada de golpes en
                            // el paso siguiente (efe_sal_r). Antes sus ki blasts salían con el sustituto y sus técnicas
                            // y su carga no tenían efecto
                            if agresivo {
                                let carga_r = &mut *(&raw mut CARGA_R);
                                let pide = (ia_r && cpu.b.pide_carga()) || pose_carga[1];
                                if core::mem::take(&mut cpu.b.estallido_mp) && ia_r {
                                    carga_r.rafaga();
                                }
                                carga_r.paso(partes, pide, &nodo_r, cpu.b.altura * 10.0);
                                onda_carga[1] = carga_r.tomar_onda();
                                (*(&raw mut REMATES))[1].paso(partes, &nodo_r);
                                let secuencia_r = cpu.b.en_secuencia();
                                let fijado_r = cpu.b.fijado;
                                let bpos = bat.pos;
                                let vj = cpu.b.rival_vel.map(|x| x * 2.0);
                                let jugador_n = |n: i32| -> Option<[f32; 3]> {
                                    if n > 0 && n & clases::RIVAL != 0 {
                                        return nodo(n & !clases::RIVAL);
                                    }
                                    if secuencia_r {
                                        return nodo(n); // la víctima de su rush es el jugador
                                    }
                                    if n == emisor::MOV_RIVAL {
                                        return Some(g(vj));
                                    }
                                    if !fijado_r || !matches!(n, 3 | 0x11 | 0x1F) {
                                        return None;
                                    }
                                    nodo(n).or_else(|| Some(g([bpos[0], bpos[1] + 0.9, bpos[2]])))
                                };
                                let ar = cpu.b.apunte();
                                let ctx_r = emisor::Ctx { nodo: &nodo_r, nodo_rival: &jugador_n, escala: 1.0,
                                    cuerpo: [esc_cuerpo[1], esc_cuerpo[0]], rival_sin_ki: fl0[0] & 0x80 != 0,
                                    dir: [ar[0], -ar[1], -ar[2]], pos: g(riv.pos) };
                                let ranuras_r = &mut *(&raw mut RANURAS_R);
                                let mut efe_r = cpu.b.efe;
                                (ranuras_r.conectado, ranuras_r.atr_victima) = (secuencia_r, atr_acum);
                                ranuras_r.rafagas.altitud = (cpu.b.pos[1] - cpu.b.cuerpo.suelo) * 10.0;
                                (ranuras_r.clases.escala, ranuras_r.clases.escala_rival) = (esc_cuerpo[1], esc_cuerpo[0]);
                                let tecnica_r = ia_r && cpu.b.en_accion_fx();
                                (*(&raw mut KIBLASTS_R)).fuego = atr_propio_r & 0x400 != 0;
                                ranuras_r.golpeado = anim::flags_anim(riv.anim) & 0x10 != 0;
                                ranuras_r.paso_con_batalla(&mut efe_r, cpu.b.ranura_fx() as u8,
                                    core::mem::take(&mut atr_propio_r), !tecnica_r, app.pausa || cpu.b.congelado,
                                    &ctx_r, partes);
                                (*(&raw mut KIBLASTS_R)).paso_con_batalla(&mut efe_r, kb_parado, &ctx_r, partes);
                                if !app.pausa {
                                    mover_propulsor(1, &cpu.b, ia_r, bat.oculta_al_otro(&params), (ir, yr), &ctx_r, partes);
                                }
                                // disparos contra disparos (EftDet_ClashPass), antes de la prueba contra los luchadores
                                if !app.pausa {
                                    let pj = [bat.pos[0], bat.pos[1] + bat.altura * 0.7, bat.pos[2]];
                                    let pc = [riv.pos[0], riv.pos[1] + cpu.altura * 0.7, riv.pos[2]];
                                    let tapada = || colision::activa()
                                        && colision::barrer_esfera(pj, pc, 0.01, false).is_some();
                                    let acabado = cpu.jug.ko() || riv.ko();
                                    let que = lucha.pasada([&mut *ranuras, &mut *ranuras_r],
                                        [&mut *(&raw mut KIBLASTS), &mut *(&raw mut KIBLASTS_R)],
                                        [&mut efe, &mut efe_r], &tapada, acabado);
                                    lucha_empieza |= que == lucha::Pasada::Rayos;
                                }
                                while let Some(q) = ranuras_r.tomar_impacto() {
                                    imp.lanzar(&q);
                                }
                                while let Some(q) = (*(&raw mut KIBLASTS_R)).tomar_impacto() {
                                    imp.lanzar(&q);
                                }
                                if !app.pausa && ranuras_r.tomar_destello() {
                                    destello.empezar(0.5, 1.0);
                                }
                                efe_sal_r = Some(efe_r);
                            }
                            // líneas, polvo, destellos, tinte y chispas de las animaciones de los dos peleadores
                            if !app.pausa {
                                let pj = combate_fx::Peleador { nodo: &nodo, pos: g(bat.pos), yaw: bat.yaw,
                                    altura: bat.altura * 10.0, suelo: -bat.cuerpo.suelo * 10.0 };
                                let pv = combate_fx::Peleador { nodo: &nodo_r, pos: g(riv.pos), yaw: yr,
                                    altura: bat.opp_altura.unwrap_or(bat.altura) * 10.0, suelo: -riv.cuerpo.suelo * 10.0 };
                                (*(&raw mut COMBATE)).paso([&pj, &pv], &mut |q| {
                                    imp.lanzar(q);
                                });
                                for q in [ranuras.polvo.take(), (*(&raw mut RANURAS_R)).polvo.take()].into_iter().flatten() {
                                    (*(&raw mut COMBATE)).polvo.aterrizaje_de(q.0, q.1);
                                }
                                // destello blanco y desenfoque (efectos/pantalla.rs)
                                if ranuras.tomar_destello() {
                                    destello.empezar(0.5, 1.0);
                                }
                                destello.paso();
                                desenfoque.filtro((*(&raw const COMBATE)).rapido(0));
                                desenfoque.rush(secuencia, ranuras.eventos_desenfoque(), ctx.dir);
                            }
                            // chispas de los golpes cuerpo a cuerpo (BtlChar_SpawnHitFx → EftImpact_SpawnHit)
                            while let Some(q) = (*(&raw mut CHISPAS)).tomar() {
                                imp.lanzar(&q);
                            }
                            avisos_kb(imp);
                            imp.paso(app.pausa, &ctx, partes);
                            lucha.paso_chispa(app.pausa, &ctx, partes);
                            // transformación (EftTransform): las peticiones de BtlChar_SpawnFxBits0 y su paso
                            let tr = &mut *(&raw mut TRANSF);
                            if tr_fx_acum & 1 != 0 {
                                if let Some((l, k)) = tr_tipo_pend.take() {
                                    tr_lado = l;
                                    let (alto, sitio) = if l == 0 {
                                        (bat.altura, nodo(3).unwrap_or(g(bat.pos)))
                                    } else {
                                        (cpu.b.altura, nodo_r(3).unwrap_or(g(riv.pos)))
                                    };
                                    tr.iniciar(k, alto * 10.0, sitio);
                                }
                            }
                            if tr_fx_acum & 2 != 0 {
                                tr.destello();
                            }
                            if tr_fx_acum & 4 != 0 {
                                tr.terminar();
                            }
                            tr_fx_acum = 0;
                            let at = atributos_de_cambio(tr_lado, if tr_lado == 0 { &bat } else { &cpu.b },
                                if tr_lado == 0 { mov.as_ref() } else { rmov.as_ref() }, if tr_lado == 0 { bat.pos[1] } else { riv.pos[1] });
                            // (los nodos, del que cambia)
                            let ctx_tr = if tr_lado == 0 { emisor::Ctx { nodo: &nodo, nodo_rival: &nodo_r, ..ctx } } else {
                                emisor::Ctx { nodo: &nodo_r, nodo_rival: &nodo, ..ctx } };
                            tr.paso(app.pausa, &ctx_tr, &at, partes);
                            // sus ondas de pantalla (ScrWarp_Spawn en el nodo 3) y el paso de todas (ScrWarp_Update)
                            let ondas = &mut *(&raw mut ONDAS);
                            let centro = if tr_lado == 0 { nodo(3).unwrap_or(g(bat.pos)) } else { nodo_r(3).unwrap_or(g(riv.pos)) };
                            for _ in 0..core::mem::take(&mut tr.ondas) {
                                ondas.lanzar([centro[0] * 0.1, -centro[1] * 0.1, -centro[2] * 0.1], 0.6, 10.0, 50.0, 10.0, 0.4);
                            }
                            // la del estallido de Max Power (EftCharge_Update: ScrWarp_Spawn 0.8, 10, 50, 10, 0.5)
                            for c in onda_carga.into_iter().flatten() {
                                ondas.lanzar([c[0] * 0.1, -c[1] * 0.1, -c[2] * 0.1], 0.8, 10.0, 50.0, 10.0, 0.5);
                            }
                            if !app.pausa {
                                let (o, m) = (bat.cam.ojo, bat.cam.mira);
                                let e = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
                                let frente = ptcl::norm([m[0] - o[0], m[1] - o[1], m[2] - o[2]]);
                                let lado = ptcl::norm(ptcl::cruz(frente, bat.cam.arriba));
                                let alto = ptcl::cruz(lado, frente);
                                ondas.paso(&|p| {
                                    let d = [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
                                    let z = e(d, frente);
                                    // la proyección del cuadro: 55 grados de alto, 16:9 (tan 27,5 = 0,5206)
                                    let k = 136.0 / (z * 0.520_567);
                                    (z > 0.2).then(|| [240.0 + e(d, lado) * k, 136.0 - e(d, alto) * k])
                                });
                            }
                            // EftDelaySe_Update: Snd_PlaySeEx(4, 0x47, 0x7F, 0x40, 0), con el pan recortado a la derecha
                            for r in [&raw mut RANURAS, &raw mut RANURAS_R] {
                                for _ in 0..core::mem::take(&mut (*r).suenan) {
                                    mezclador::tocar_ex(4, 0x47, 0x7F, 0x3F, 0);
                                }
                            }
                            // trazos (EftStreak_Update): el fin del tipo 1 mira si alguno de los dos está en una técnica
                            (*(&raw mut trazos::TRAZOS)).paso([bat.accion == batalla::Accion::Tecnica,
                                cpu.b.accion == batalla::Accion::Tecnica], app.pausa);
                            efe_sal = Some(efe);
                            atr_acum = 0;
                            ef_ult = (sys::sceKernelGetSystemTimeWide() - t_ef) as u32;
                            st.ef_us = ef_ult;
                            partes.paso();
                        }
                        // opción "Animacion efectos: 30 FPS": el cuadro sin paso de 30 Hz repite la lista grabada en
                        // el anterior en vez de volver a generar los vértices (mismo estado de los efectos)
                        ritmo_ef.camara(bat.cam.ojo, bat.cam.mira);
                        let accion = ritmo_ef.decidir(app.anim_efectos, paso30, n_cuadro);
                        let lista_ef = |b: usize| (*(&raw mut LISTAS_EF)).0[b].as_mut_ptr() as *mut c_void;
                        // el aura de carga a baja resolución (graficos/aura_media.rs), antes de empezar la lista de los efectos
                        let aura_baja = app.aura_rapida && alfa_pendiente && pagina_aura.is_some() && !sin_ef;
                        if !aura_baja {
                            aura_media::quitar();
                        } else if matches!(accion, ritmo_pose::Accion::Repetir(_)) {
                            aura_media::repetir();
                        } else {
                            grabar_aura([carga_j.activa(), agresivo && (*(&raw const CARGA_R)).activa()], &bat, &riv,
                                [pelvis_jug, bat.rival_pelvis], &mut st);
                        }
                        if let ritmo_pose::Accion::Grabar(b) = accion {
                            // las matrices pendientes (vista, proyección) van a la lista del cuadro, no a la grabada
                            sys::sceGumUpdateMatrix();
                            sys::sceGuStart(GuContextType::Call, lista_ef(b));
                        }
                        let repetir = matches!(accion, ritmo_pose::Accion::Repetir(_));
                        if !repetir && !sin_ef {
                            (*(&raw const PARTES)).dibujar(&hoja_efecto, g(bat.cam.ojo), &mut st);
                            // discos y anillos (EftMesh_Draw)
                            for (lado, r) in [&*(&raw const RANURAS), &*(&raw const RANURAS_R)].into_iter().enumerate() {
                                r.dibujos(&mut |d| (*(&raw const OBJETOS)).dibujar_malla(lado, d, &mut st));
                            }
                            dibujar_kb_mallas(bat.cam.ojo, bat.cam.mira, bat.cam.arriba, &mut st);
                            // trazos (EftStreak_Draw): nodo 3 y altura de cada luchador
                            (*(&raw const trazos::TRAZOS)).dibujar(bat.cam.ojo, bat.cam.mira, bat.cam.arriba,
                                [pelvis_jug, bat.rival_pelvis], [bat.altura, cpu.altura], &mut st);
                            (*(&raw const orbe::ORBES)).dibujar(bat.cam.ojo, bat.cam.mira, bat.cam.arriba, &mut st);
                            if let Some(h) = combate_hojas.as_ref() {
                                let a = bat.cam.arriba;
                                combate_ge::dibujar(&*(&raw const COMBATE), h, g(bat.cam.ojo), g(bat.cam.mira),
                                    [a[0], -a[1], -a[2]], &mut st);
                            }
                            if let Some(t) = rayos_tex.as_ref() {
                                let a = bat.cam.arriba;
                                (*(&raw const PARTES)).rafaga.dibujar(t, g(bat.cam.ojo), g(bat.cam.mira),
                                    [a[0], -a[1], -a[2]], g([riv.pos[0], riv.pos[1] + 0.9, riv.pos[2]]), &mut st);
                            }
                        }
                        st.carga_us = (sys::sceKernelGetSystemTimeWide() - t_carga) as u32;
                        // EftAuraTask_Draw: no en técnicas ni secuencias de rush, ni con el resplandor del movimiento
                        // rápido, que la sustituye. El aura roja del Kaioken se ve también en su técnica
                        // (BtlCharApi_IsHidden: ni con el luchador desaparecido, como en los choques)
                        let oculta = modelo::OCULTO[0] || bat.oculto || (*(&raw const RESP))[0].activo() || !kaioken
                            && (bat.en_secuencia() || bat.accion == batalla::Accion::Tecnica);
                        if !oculta && !repetir && !sin_ef {
                            let (o, m) = (bat.cam.ojo, bat.cam.mira);
                            let fwd = [m[0] - o[0], m[1] - o[1], m[2] - o[2]];
                            aura_j.dibujar(p, t, &nodo, g(fwd), g(o), &mut st);
                        }
                        // aura del rival: las mismas reglas con su batalla (solo con la IA en el modo agresivo)
                        let oculta_r = modelo::OCULTO[1] || (*(&raw const RESP))[1].activo() || !kaioken_r
                            && ia_r && (cpu.b.en_secuencia() || cpu.b.accion == batalla::Accion::Tecnica);
                        if agresivo && !oculta_r && !repetir && !sin_ef {
                            let (o, m) = (bat.cam.ojo, bat.cam.mira);
                            let fwd = [m[0] - o[0], m[1] - o[1], m[2] - o[2]];
                            aura_r.dibujar(p, t, &nodo_rv, g(fwd), g(o), &mut st);
                        }
                        // EftGlowTask_Draw: igual que los rayos, también en las técnicas; no con el luchador oculto
                        if let Some((hojas, c, _)) = resp_datos.as_ref().filter(|_| !repetir && !sin_ef) {
                            let (o, m) = (bat.cam.ojo, bat.cam.mira);
                            for (l, r) in (*(&raw const RESP)).iter().enumerate() {
                                if !(modelo::OCULTO[l] || l == 0 && bat.oculto) {
                                    let circular = [bat.accion, cpu.b.accion][l] == batalla::Accion::DashCircular;
                                    r.dibujar(c, hojas, g([m[0] - o[0], m[1] - o[1], m[2] - o[2]]), g(o),
                                        if modelo::CERCA[l] { 0.3 } else { 1.0 }, circular, &mut st);
                                }
                            }
                        }
                        // EftBoltTask_Draw: también en las técnicas; no con el luchador oculto
                        if let Some((hojas, _)) = rayos_c.as_ref().filter(|_| !repetir && !sin_ef) {
                            let a = bat.cam.arriba;
                            for (l, r) in (*(&raw const RAYOS_C)).iter().enumerate() {
                                if !(modelo::OCULTO[l] || l == 0 && bat.oculto) {
                                    r.dibujar(hojas, g(bat.cam.ojo), g(bat.cam.mira), [a[0], -a[1], -a[2]],
                                        if modelo::CERCA[l] { 0.3 } else { 1.0 }, &mut st);
                                }
                            }
                        }
                        match accion {
                            ritmo_pose::Accion::Grabar(b) => {
                                let usada = sys::sceGuFinish() as usize;
                                avisar_lista_ef(usada, b);
                                sys::sceGuCallList(lista_ef(b));
                            }
                            ritmo_pose::Accion::Repetir(b) => {
                                sys::sceGuCallList(lista_ef(b));
                                // la lista deja la matriz de modelo en la identidad (los efectos la cargan): que Gum
                                // lo sepa, como tras dibujarlos
                                sys::sceGumMatrixMode(sys::MatrixMode::Model);
                                sys::sceGumLoadIdentity();
                                sys::sceGumUpdateMatrix();
                            }
                            ritmo_pose::Accion::Directo => {}
                        }
                        if let Some(pag) = pagina_aura.filter(|_| aura_baja) {
                            aura_media::componer(fb[fb_i] as _, pag, modelo::RECT, &mut st);
                        }
                    }
                    aire_del_escenario(&bat, &cpu, &riv, tinte_esc.valor(), paso30 && !app.pausa, !sin_ef, &mut st);
                    // efectos del agua (EftWater_Update a 30 Hz y EftWater_Draw)
                    if let (Some(t), Some(n)) = (agua_esc.as_ref(), agua::del_escenario()) {
                        let fx = &mut *(&raw mut AGUA_FX);
                        if paso30 {
                            let g = |w: [f32; 3]| [w[0] * 10.0, -w[1] * 10.0, -w[2] * 10.0];
                            let de = |pos, alto: f32, a: agua::Agua, r| agua_fx::Luchador { pos: g(pos), h: alto * 0.5, hundido: a.hundido,
                                superficie: a.superficie, recolocado: r };
                            let a_r = if riv.accion == rival::RAccion::Luchando { cpu.b.agua } else { riv.agua };
                            let a_j = if bat.accion == batalla::Accion::Reaccion { cpu.jug.agua } else { bat.agua };
                            fx.en_tecnica([&bat, &cpu.b].map(|b| b.accion == batalla::Accion::Tecnica));
                            fx.paso(n * -10.0, [de(bat.pos, bat.altura, a_j, bat.recolocado()),
                                de(riv.pos, cpu.b.altura, a_r, cpu.b.recolocado())]);
                            let _ = fx.ki_blasts(n * -10.0, [&bat, &cpu.b].map(|b| b.kis().map(|k| k.map(|(p, r)| (g(p), r * 10.0)))));
                        }
                        if !sin_ef {
                            agua_fx_ge::dibujar(fx, t, &mut st);
                        }
                    }
                }
            }
            if en_batalla && cargado.is_some() && matches!(app.modo, ModoTest::Pasivo | ModoTest::Agresivo) {
                // silueta (BtlObj_UpdateView, battle/btl_obj.c:818): la cámara dentro de la caja del cuerpo
                // × 2.2 de un peleador lo dibuja translúcido con su contorno (modelo::CERCA). Con las poses de
                // este cuadro, para el siguiente (un cuadro de retraso)
                {
                    let raiz_j = if bat.en_secuencia() {
                        mov.as_ref().and_then(|m| anim::raiz(m, fotograma)).map(|r| -r[1] * 0.1).unwrap_or(0.0)
                    } else {
                        cpu.raiz_victima()
                    };
                    let ojo = [bat.cam.ojo[0] * 10.0, bat.cam.ojo[1] * 10.0, bat.cam.ojo[2] * 10.0];
                    let col_j = contacto::Colocacion { pos: [bat.pos[0], bat.pos[1] - raiz_j, bat.pos[2]],
                        yaw: bat.yaw, inclinacion: 0.0 };
                    let col_r =
                        contacto::Colocacion { pos: riv.pos_dibujo(), yaw: riv.yaw, inclinacion: riv.inclinacion };
                    // BTL_OBJ_FLAG_CHECK_NEAR solo con la cámara del luchador chocando con el escenario y sin la
                    // bandera 0x12D (transformación, secuencia del rush): celshading::silueta. La cámara del rival
                    // no se calcula en el port: los dos usan el choque de la cámara del jugador
                    let doce_d = |b: &batalla::Batalla| b.accion == batalla::Accion::Transformacion || b.en_relevo() || b.en_secuencia();
                    let b12d = [doce_d(&bat), cpu.controla && doce_d(&cpu.b)]; // de cada luchador
                    let choca = bat.cam.choque;
                    // sin la cámara chocando no hay silueta: no hace falta colocar los dos cuerpos (~1,5 ms en la PSP)
                    let puede = !asalto.posando() && choca;
                    modelo::CERCA = [
                        puede && !b12d[0] && !bat.oculto && !modelo::OCULTO[0] && celshading::silueta(
                            contacto::camara_dentro(false, &col_j, ojo), choca, b12d[0]),
                        puede && !b12d[1] && !modelo::OCULTO[1] && celshading::silueta(
                            contacto::camara_dentro(true, &col_r, ojo), choca, b12d[1]),
                    ];
                }
                // las dos poses del cuadro ya están calculadas: volúmenes de ataque del jugador contra el
                // cuerpo del rival (BtlObjBody_UpdateParts + BtlObjHit_BuildVolumes + BtlBodyHit_Test), solo
                // para el registro (el combate prueba el contacto antes de `paso`, en el bucle de pasos)
                if DIAG_CONTACTO {
                    let raiz_j = if bat.en_secuencia() {
                        mov.as_ref().and_then(|m| anim::raiz(m, fotograma)).map(|r| -r[1] * 0.1).unwrap_or(0.0)
                    } else {
                        cpu.raiz_victima()
                    };
                    let col_j = contacto::Colocacion { pos: [bat.pos[0], bat.pos[1] - raiz_j, bat.pos[2]],
                        yaw: bat.yaw, inclinacion: 0.0 };
                    let col_r =
                        contacto::Colocacion { pos: riv.pos_dibujo(), yaw: riv.yaw, inclinacion: riv.inclinacion };
                    // al empezar un movimiento no hay fotograma anterior en él: el mismo (volumenes_ataque
                    // resta 1)
                    let f_ant = if diag_anim_ant == bat.anim { diag_f_ant } else { fotograma };
                    if let Some(a) = mov.as_ref().and_then(|m| contacto::ataques(m, fotograma, f_ant, &col_j, false, 1.0)) {
                        let toca = contacto::cuerpo_de(true, &col_r).is_some_and(|c| contacto::toca(&a, &c));
                        match diag_contacto.as_mut() {
                            Some(d) if d.0 == bat.anim => d.1 |= toca,
                            _ => {
                                diag_volcar(diag_contacto);
                                diag_contacto = Some((bat.anim, toca, false));
                            }
                        }
                    }
                }
            }
            medida_cpu_marca(medida_cpu::Parte::Efectos);
            if alfa_pendiente {
                celshading_ge::borrar_alfa(modelo::RECT);
            }
            modelo::borrar_marcas(); // si el jugador no se dibujó, las de la sombra del rival siguen puestas
            if !contorno_hecho && (modelo::BRILLO || app.contorno || modelo::CERCA != [false; 2]) {
                // sin el jugador dibujado (oculto o fuera de batalla sin modelo): contorno de los peleadores (ObjOutline_Draw), tras los dos y antes del HUD, solo en su trozo de
                // pantalla (modelo::RECT); deja el alfa a 0
                contorno_y_brillo(app.contorno, (fb[fb_i] as _, fb_ver[fb_i] as _), pagina_o, pagina_d);
                celshading_ge::borrar_alfa(modelo::RECT);
            }
            if mascara_sombra {
                // sin contorno, la máscara solo era para la sombra: el resto del cuadro escribe alfa como antes
                sys::sceGuPixelMask(0);
            }
            if en_batalla {
                if DIAG_CONTACTO && diag_contacto.is_some_and(|d| d.0 != bat.anim) {
                    diag_volcar(diag_contacto.take());
                }
                diag_f_ant = fotograma;
                diag_anim_ant = bat.anim;
                for p in bat.proyectiles.iter() {
                    if let Some(p) = p.as_ref().filter(|p| bat.dibujar_sustituto(p)) {
                        escena::dibujar_disparo(p.cola, p.cabeza, p.radio, p.rayo, &mut st);
                    }
                }
                // los ki blasts del oponente con IA: sin efectos propios, siempre con el sustituto
                if agresivo {
                    for p in cpu.b.proyectiles.iter() {
                        if let Some(p) = p.as_ref().filter(|p| cpu.b.dibujar_sustituto(p)) {
                            escena::dibujar_disparo(p.cola, p.cabeza, p.radio, p.rayo, &mut st);
                        }
                    }
                }
            }

            if medir_esc.0 > 0 && midiendo.is_none() {
                medir_esc.0 -= 1;
                if medir_esc.0 < MEDIR_N {
                    for (s, v) in medir_suma.iter_mut().zip([st_prev.mapa_us, st_prev.pose_us, st_prev.cpu_us, st_prev.ge_us]) {
                        *s += v as u64;
                    }
                }
                if medir_esc.0 == 0 {
                    anotar_rendimiento(medir_esc.1, fps, &medir_suma, &st_prev);
                }
            }
            if let Some((n, suma)) = medir_carga.as_mut().filter(|_| en_batalla && bat.accion == batalla::Accion::Carga) {
                for (s, v) in suma.iter_mut().zip([st_prev.mapa_us, st_prev.pose_us, st_prev.cpu_us, st_prev.ge_us,
                                                   st_prev.carga_us]) {
                    *s += v as u64;
                }
                *n += 1;
                if *n == MEDIR_N {
                    anotar_rendimiento_carga(medir_esc.1, fps, suma);
                    medir_carga = None;
                }
            }
            medida_cpu_marca(medida_cpu::Parte::Resto);
            // ---- 2D: debug, menú, avisos
            sys::sceGuDisable(GuState::DepthTest);
            sys::sceGuDisable(GuState::Lighting);
            sys::sceGuDisable(GuState::Texture2D);
            sys::sceGuEnable(GuState::Blend);
            if app.debug {
                rect(0, 0, SCREEN_WIDTH as i32, 32, 0xa0000000, &mut st);
                // tres cifras siempre (interfaz/barra_depuracion.rs): los tiempos en ms, la memoria en MB, Tm en miles de triángulos y Lis en KB
                use barra_depuracion::{tres, Fila};
                let u = |x: i64| x.clamp(0, u32::MAX as i64) as u32;
                let ram = RAM_MAX_1000.saturating_sub(sys::sceKernelTotalFreeMemSize());
                // Heap: dos arenas de modelo y dos de animaciones (jugador y rival). Car, los efectos (Ef, su paso de 30 Hz); Lis, lo usado de la
                // lista del GE (de 256); Col, las colisiones con el escenario (los dos luchadores, todos los pasos)
                let mut l1 = Fila::nueva();
                l1.mb(b"RAM", u((ram / 1024) as i64))
                    .mb(b" Heap", u(((modelo::ARENA_USADA + modelo::ARENA_USADA_RIVAL + anim::ANIM_USADA + anim::ANIM_USADA_RIVAL
                        + anim::BUFERES_BYTES) / 1024) as i64))
                    .mb(b"/", u(((2 * modelo::ARENA_SIZE + anim::reservado() + anim::BUFERES_BYTES) / 1024) as i64))
                    .ms(b"MB Car", u(st_prev.carga_us as i64)).ms(b" Ef", u(st_prev.ef_us as i64)).ms(b" Col", u(st_prev.col_us as i64))
                    .cuenta(b"ms Lis", u(st_prev.lista_kb as i64)).mas(b"KB");
                let mut l2 = Fila::nueva();
                l2.cuenta(b"FPS ", u(fps as i64));
                if escenario_act.is_none() {
                    l2.mas(b" Tris").mas(&tres(u(st_prev.triangulos as i64))).cuenta(b"k Llam", u(st_prev.llamadas as i64));
                } else {
                    // terreno: triángulos, lotes dibujados, cambios de textura, teselas por el GE / por la CPU, triángulos
                    // recortados y tiempo del recorrido y del camino de la CPU
                    l2.mas(b" Tm").mas(&tres(u(st_prev.mapa_tris as i64))).cuenta(b"k Lm", u(st_prev.mapa_llam as i64))
                        .cuenta(b" X", u(st_prev.mapa_tex as i64)).cuenta(b" G", u(st_prev.mapa_ge as i64))
                        .cuenta(b" C", u(st_prev.mapa_cpu as i64)).cuenta(b" R", u(st_prev.mapa_rec as i64))
                        .ms(b" Mr", u(st_prev.mapa_rec_us as i64)).ms(b" Mc", u(st_prev.mapa_cpu_us as i64));
                }
                // C = CPU armando la lista, G = GE dibujando el cuadro anterior, E = CPU esperando al GE (0 = el GE va sobrado; el cuadro
                // dura lo que la CPU), D = pico de apertura de movimientos, L = CPU de la lógica (sus pasos de 60 Hz)
                let mut l3 = Fila::nueva();
                l3.ms(b"Map", u(st_prev.mapa_us as i64)).ms(b" S", u(st_prev.cielo_us as i64)).cuenta(b"/", u(st_prev.cielo_tris as i64))
                    .ms(b" P", u(st_prev.pose_us as i64)).ms(b" C", u(st_prev.cpu_us as i64)).ms(b" G", u(st_prev.ge_us as i64))
                    .ms(b" E", u(st_prev.espera_us as i64)).ms(b" D", u(st_prev.desc_pico as i64)).ms(b" L", u(st_prev.logica_us as i64)).mas(b"ms");
                for (k, l) in [&l1, &l2, &l3].into_iter().enumerate() {
                    texto::dibujar(4, 2 + 10 * k as i32, 0xff80ff80, &l.letras, &mut st);
                }
            }
            medida_cpu_marca(medida_cpu::Parte::Texto);
            if en_batalla && !sin_ef {
                // GfxWater_Draw: la cámara bajo el agua
                if let Some(n) = agua::del_escenario() {
                    let mascara = if modelo::BRILLO || app.contorno || modelo::CERCA != [false; 2] || mascara_sombra { 0xff00_0000 } else { 0 };
                    agua_ge::dibujar(&mut *(&raw mut ONDA_AGUA), agua::escenario(), n - bat.cam.ojo[1], paso30 && !app.pausa, fb[fb_i] as _,
                        fb_ver[fb_i] as _, pagina_z, mascara);
                }
                // StgBlur_Draw y EftFlash_Draw: sobre toda la escena y bajo el HUD
                let (fuerza, d) = desenfoque.valor();
                if fuerza > 0.0 {
                    // la dirección en los ejes de la vista (Mtx_MulVec4 sin traslación): x a la derecha, y hacia abajo
                    let d = [d[0], -d[1], -d[2]];
                    let e = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
                    let x = |a: [f32; 3], b: [f32; 3]| ptcl::norm(ptcl::cruz(a, b));
                    let (o, m) = (bat.cam.ojo, bat.cam.mira);
                    let lado = x([m[0] - o[0], m[1] - o[1], m[2] - o[2]], bat.cam.arriba);
                    let alto = x(lado, [m[0] - o[0], m[1] - o[1], m[2] - o[2]]);
                    let mascara = if modelo::BRILLO || app.contorno || modelo::CERCA != [false; 2] || mascara_sombra { 0xff00_0000 } else { 0 };
                    desenfoque_ge::dibujar(fb[fb_i] as _, fb_ver[fb_i] as _,
                        (paginas_glare.a_dib, paginas_glare.a_tex), pagina_d, fuerza, [e(d, lado), -e(d, alto)], mascara);
                }
                let mascara = if modelo::BRILLO || app.contorno || modelo::CERCA != [false; 2] || mascara_sombra { 0xff00_0000 } else { 0 };
                onda_ge::dibujar(&*(&raw const ONDAS), fb[fb_i] as _, fb_ver[fb_i] as _, pagina_o, mascara);
                let c = destello.color();
                if c != 0 {
                    cubrir(c, false, &mut st);
                }
            }
            fundido.dibujar(&mut st); // ScrXfade_Draw
            if en_batalla {
                // EftBlind_DrawOverlay: el luchador de esta consola, cegado, lo ve todo en blanco menos el HUD. Suma luz: medido en la PS2 con la
                // cuenta puesta a mano (t71.py)
                let blanco = (if red::yo() == 0 { &bat } else { &cpu.b }).deslumbrado();
                if blanco > 0.0 {
                    cubrir(0xFF00_0000 | (blanco * 255.0) as u32 * 0x01_0101, true, &mut st);
                }
                medida_cpu_marca(medida_cpu::Parte::Pantalla);
                // HUD del juego (interfaz/hud.rs): lado 0 el jugador, lado 1 el rival. La vida del jugador solo baja en
                // el modo agresivo (los golpes del oponente con IA, cpu.rs); en el pasivo va llena (como la del rival
                // de prueba, 50000).
                let dy = if app.debug { 34.0 } else { 0.0 };
                // en pausa se quedan como están el medidor, el reloj y los combos (HUDG_PAUSED); los avisos, no
                let p30 = paso30 && !app.pausa;
                // el luchador de esta consola, siempre a la izquierda (red/red.rs)
                let v = red::yo();
                if let (Some(h), Some(t)) = (hud.as_mut(), hud_tex.as_ref()) {
                    let (hp_jug, vivo_jug) =
                        if agresivo { (cpu.jug.salud.max(0), !cpu.jug.ko()) } else { (params.vida_max, true) };
                    // iconos de estado (Hud_PreUpdate: BtlCtrl_GetStatMod0..3 -> HudGauge_SetStatIcons); el rival solo
                    // tiene habilidades con la IA del modo agresivo
                    let iconos_jug = bat.stats.iconos(bat.potenciado);
                    let iconos_riv = if agresivo && cpu.controla { cpu.b.stats.iconos(cpu.b.potenciado) } else { (0, 0) };
                    poner_medidores(h, v, (hp_jug, vivo_jug, iconos_jug), &bat, agresivo.then_some(&cpu.b), &riv, iconos_riv);
                    for (l, en_relevo) in [(0, bat.en_relevo()), (1, cpu.b.en_relevo())] {
                        h.equipo[l ^ v].poner(&mut equipos[l]);
                        h.poner_relevo(l ^ v, en_relevo);
                    }
                    if !sin_hud {
                        let caras = [cara.as_ref(), cara_riv.as_ref()];
                        h.dibujar(t, [caras[v], caras[1 ^ v]],
                            [0, 1].map(|l| (*(&raw const COMBATE)).cuerpo(l ^ v).kaioken() > 0.0), p30, dy, &mut st);
                    }
                    sys::sceGuEnable(GuState::Blend);
                    // el reloj (HudTimer_SetTime: una vez por actualización del juego)
                    if let Some(t) = hud_tex.as_ref() {
                        if p30 {
                            if equipos[1].cola {
                                reloj_hud.contar(cola::cola().cuenta(equipos[1].vivos() > 0));
                            } else {
                                reloj_hud.paso(cronometro.queda());
                            }
                        }
                        if !sin_hud {
                            reloj_hud.dibujar(t, dy, &mut st);
                        }
                        sys::sceGuEnable(GuState::Blend);
                    }
                    if let (Some(hc), Some(tc)) = (hud_combo.as_mut(), hud_combo_tex.as_ref()) {
                        // Hud_PreUpdate (una vez por actualización del juego, `paso30`): el lado 0 muestra el combo
                        // que recibe el rival; el lado 1, el que recibe el jugador (solo el modo agresivo le hace
                        // daño; en el pasivo, siempre fuera)
                        if p30 {
                            let choca = agresivo && matches!(bat.accion_choque(), 0xFA | 0xFC) && cpu.controla
                                && matches!(cpu.b.accion_choque(), 0xFA | 0xFC);
                            if choca {
                                combo_riv.choque(bat.choque.cuenta);
                                combo_jug.choque(cpu.b.choque.cuenta);
                            } else {
                                combo_riv.paso(riv.combo, riv.salud);
                                combo_jug.paso(cpu.jug.combo, cpu.jug.salud);
                            }
                            hc.alimentar(v, &combo_riv);
                            if agresivo {
                                hc.alimentar(1 ^ v, &combo_jug);
                            } else {
                                hc.alimentar(1, &hud_combo::Combo::default());
                            }
                            if bat.potenciado && !potenciado_ant {
                                hc.mensaje(v, 1);
                            }
                            potenciado_ant = bat.potenciado;
                            // los otros mensajes y el nombre de la técnica, en el orden de Hud_PreUpdate
                            let ia = agresivo && cpu.controla;
                            let contra = [core::mem::take(&mut riv.contragolpe), core::mem::take(&mut cpu.jug.contragolpe)];
                            let primer_golpe = if msj_primero { None } else { primero.lado };
                            msj_primero = primero.lado.is_some();
                            for l in 0..2 {
                                let y = if l == 0 { &mut bat } else { &mut cpu.b };
                                if let Some(n) = y.nombre.take().filter(|_| l == 0 || ia) {
                                    hc.poner_texto(l ^ v, n);
                                }
                                let ahora = [y.fijado, y.tec_9c];
                                let sube = [0, 1].map(|i| ahora[i] && !msj_antes[l][i] && (l == 0 || ia));
                                msj_antes[l] = ahora;
                                let fijado = sube[0] && asalto.estado == asalto::Estado::Combate && bat.pelea;
                                for (m, si) in [(0, contra[l]), (2, fijado), (3, primer_golpe == Some(l)), (4, sube[1])] {
                                    if si {
                                        hc.mensaje(l ^ v, m);
                                    }
                                }
                            }
                        }
                        if !sin_hud {
                            hc.dibujar(tc, p30, dy, &mut st);
                        }
                        if !sin_hud {
                            if let Some((l, t)) = letra.as_ref() {
                                for lado in 0..2 {
                                    if let Some((n, x, y, a)) = hc.texto(lado) {
                                        menu_batalla_ge::nombre(l, t, lado, (n, x, y + (dy / letra::SY) as i32, a), &mut st);
                                    }
                                }
                            }
                        }
                        sys::sceGuEnable(GuState::Blend);
                    }
                    if let (Some(ha), Some(ta)) = (hud_aviso.as_mut(), hud_aviso_tex.as_ref()) {
                        // BtlSeqFinish_Enter (una vez por actualización del juego, `paso30`): al caer uno de los dos,
                        // HudNotice_Show(3) ("Perfect!") si el ganador no perdió vida en el asalto (el evento 0x59 de
                        // BtlMember_Damage, BattleResult_IsWinnerEvent59Clear) y si no HudNotice_Show(2) ("K.O.!"). El
                        // port no cierra el asalto: cuando los dos vuelven a estar en pie empieza otro
                        if paso30 && inicio_avisos >= 0 && !asalto.posando() {
                            inicio_avisos += 1;
                            if inicio_avisos == 24 {
                                ha.mostrar_listo(); // HudNotice_Show(0)
                                mezclador::locutor(0);
                            } else if inicio_avisos == 24 + 60 {
                                ha.mostrar_pelea(); // BtlSeqReady_Exit: HudNotice_Show(1)
                                mezclador::locutor(1);
                                inicio_avisos = -1;
                            }
                        }
                        if core::mem::take(&mut aviso_leccion) {
                            // HudNotice_Show(8): su banda se mueve como la del «Perfect!», y el locutor dice una de las dos al azar
                            ha.mostrar(true);
                            mezclador::locutor(2 + (n_cuadro % 2) as usize);
                        }
                        if paso30 {
                            // con alguien más en el equipo, la caída de uno no acaba el asalto (BtlCtrl_IsTeamDead)
                            let queda = [0, 1].map(|l| equipos[l].varios() && equipos[l].vivos() > 0);
                            let (ko_r, ko_j) = (riv.ko() && !queda[1], agresivo && cpu.jug.ko() && !queda[0]);
                            herido_riv |= riv.salud < riv.salud_max;
                            herido_jug |= agresivo && cpu.jug.salud < cpu.jug.salud_max;
                            if (ko_r && !ko_riv_ant) || (ko_j && !ko_jug_ant) {
                                let ganador_herido = if ko_r { herido_jug } else { herido_riv };
                                ha.mostrar(!ganador_herido);
                                mezclador::locutor(if ganador_herido { 2 } else { 3 });
                            }
                            if !ko_r && !ko_j && (ko_riv_ant || ko_jug_ant) {
                                (herido_riv, herido_jug) = (false, false);
                            }
                            (ko_riv_ant, ko_jug_ant) = (ko_r, ko_j);
                        }
                        if !sin_hud {
                            if repeticion::viendo() {
                                ha.marca_de_repeticion(ta, dy, &mut st); // HudNotice_ShowReplayMark
                            }
                            ha.dibujar(ta, paso30, dy, &mut st);
                        }
                        sys::sceGuEnable(GuState::Blend);
                    }
                } else {
                    // sin assets/hud_tex.bin: barras simples
                    rect(8, 40, 162, 10, 0xa0000000, &mut st);
                    rect(9, 41, (bat.ki / 100000.0 * 160.0) as i32, 8, 0xff30d0ff, &mut st);
                }
                let base_y = dy as i32 + 48;
                if app.debug {
                    let mut k = texto("Ki ");
                    anadir_num(&mut k, bat.ki as i64);
                    anadir(&mut k, if bat.potenciado { "  MAX " } else { "  MP " });
                    anadir_num(&mut k, bat.max_power as i64);
                    anadir(&mut k, "  Blast ");
                    anadir_num(&mut k, (bat.blast / 100000) as i64);
                    anadir(&mut k, "/");
                    anadir_num(&mut k, (bat.blast_max / 100000) as i64);
                    texto_en(8, base_y + 20, 0xffc0c0c0, &k, &mut st);
                }
                // textos de prueba (no son del juego: el K.O. y los golpes tienen su HUD propio): solo con Debug = Si
                if app.debug {
                    let mut r = texto("Rival ");
                    anadir_num(&mut r, riv.salud as i64);
                    anadir(&mut r, " ");
                    anadir(&mut r, riv.accion.nombre());
                    texto_en(300, base_y, 0xffffffff, &r, &mut st);
                    // sin vida (BtlChar_IsDead): el juego cierra el asalto; el test lo marca y el rival vuelve a los 5 s
                    if riv.ko() {
                        rect(212, 96, 56, 14, 0xc0000000, &mut st);
                        texto_en(224, 99, 0xff4040ff, &texto("K.O."), &mut st);
                    }
                    if riv.combo > 1 {
                        let mut c = texto("");
                        anadir_num(&mut c, riv.combo as i64);
                        anadir(&mut c, " golpes");
                        texto_en(400, base_y + 12, 0xff40ffff, &c, &mut st);
                    }
                    let mut a = texto("Accion: ");
                    anadir(&mut a, bat.accion.nombre());
                    if bat.kb_ultima != 0 {
                        anadir(&mut a, if bat.kb_ultima == 0x71 { "  ultimo ki: 0x71 (D)" } else { "  ultimo ki: 0x72 (I)" });
                    }
                    texto_en(8, base_y, 0xffffffff, &a, &mut st);
                    let mut o = texto(if bat.fijado { "Objetivo: fijado (R)" } else { "Objetivo: libre (R)" });
                    anadir(&mut o, "  Camara: ");
                    anadir(&mut o, bat.cam.modo);
                    texto_en(8, base_y + 10, 0xffc0c0c0, &o, &mut st);
                }
            } else {
                dibujar_menu(&m, &app, &mut st);
            }
            medida_cpu_marca(medida_cpu::Parte::Hud);
            // barra inferior: estado actual y ayuda
            // el lado que muestra el visor (P2 solo en sus menús)
            let p2_info = !en_batalla && visor_p2;
            let (i_pers, i_tr, i_traje, i_dan, i_est) = if p2_info {
                (app.p2.personaje, app.p2.transformacion, app.p2.traje, app.p2.danado, app.p2.estado)
            } else {
                (app.personaje, app.transformacion, app.traje, app.danado, app.estado)
            };
            let mut info = texto(if p2_info { "P2 " } else { "" });
            anadir(&mut info, modelo::personajes()[i_pers].nombre);
            if i_tr > 0 {
                anadir(&mut info, " SSJ");
                if i_tr > 1 {
                    anadir_num(&mut info, i_tr as i64);
                }
            }
            anadir(&mut info, " T");
            anadir_num(&mut info, i_traje as i64 + 1);
            if i_dan {
                anadir(&mut info, " danado");
            }
            anadir(&mut info, " | ");
            if en_batalla {
                anadir(&mut info, bat.accion.nombre());
            } else {
                anadir(&mut info, menu::ESTADOS[i_est]);
            }
            anadir(&mut info, " | mov ");
            anadir_num(&mut info, if en_batalla { bat.anim as i64 } else { app.anim as i64 });
            anadir(&mut info, " f");
            anadir_num(&mut info, fotograma as i64);
            anadir(&mut info, "/");
            anadir_num(&mut info, app.anim_largo as i64);
            match app.modo {
                ModoTest::Pasivo => anadir(&mut info, " | Test pasivo"),
                ModoTest::Agresivo => anadir(&mut info, " | Test agresivo"),
                ModoTest::CamaraLibre => anadir(&mut info, " | Camara libre"),
                ModoTest::Ninguno => {}
            }
            // barra inferior de prueba: en combate solo con Debug = Si (en los menús es su ayuda)
            if !en_batalla || app.debug {
                rect(0, SCREEN_HEIGHT as i32 - 22, SCREEN_WIDTH as i32, 22, 0xa0000000, &mut st);
                texto_en(4, SCREEN_HEIGHT as i32 - 20, 0xffffffff, &info, &mut st);
                if en_batalla {
                    texto_en(4, SCREEN_HEIGHT as i32 - 10, 0xffa0a0a0,
                             &texto("L ki/tec R fijar SEL transf ^ salto/vuelo v bajar"), &mut st);
                } else {
                texto_en(4, SCREEN_HEIGHT as i32 - 10, 0xffa0a0a0,
                         &texto("X acepta O vuelve L/R: camara 90 h/v"), &mut st);
                }
            }
            if !sin_avisos {
                rotulo_del_hud(demostracion, en_batalla && repeticion::rep().con_rotulo(), paso30, &mut st);
            }
            if en_batalla && !demostracion && !asalto.sin_hud() && !repeticion::rep().sin_hud() {
                match boton_tex.as_ref() {
                    Some(t) => {
                        boton.dibujar(t, &mut st);
                        fila.dibujar(t, &mut st);
                    }
                    // sin assets/hud_boton_tex.bin
                    None if boton.visible() => texto_en(32, 230, 0xff3c8cff, &texto("O! O! O!"), &mut st),
                    None => {}
                }
            }
            if en_batalla && !asalto.sin_hud() && !repeticion::rep().sin_hud() && !sin_avisos && !demostracion && aviso_final.en_ring() {
                if let Some(t) = hud_aviso_tex.as_ref() {
                    aviso_final.dibujar(t, &mut st);
                }
            }
            if en_batalla && !demostracion && (asalto.sin_hud() || asalto.resultado()) && !sin_avisos {
                if let Some(t) = hud_aviso_tex.as_ref().filter(|_| asalto.sin_hud()) {
                    aviso_final.dibujar(t, &mut st);
                }
                if asalto.resultado() && letra.is_none() {
                    // sin assets/menu_batalla.bin, el menú del resultado en texto
                    rect(164, 226, 152, 34, 0xb0000000, &mut st);
                    for (i, t) in ["Pelear otra vez", "Volver al menu"].into_iter().enumerate() {
                        let y = 230 + i as i32 * 14;
                        if asalto.opcion == i {
                            rect(166, y - 2, 148, 13, 0xc000a0ff, &mut st);
                        }
                        texto_en(180, y, if asalto.opcion == i { 0xff000000 } else { 0xffe0e0e0 }, &texto(t), &mut st);
                    }
                }
            }
            if en_batalla {
                if let Some((l, t)) = letra.as_ref().filter(|_| app.pausa || asalto.resultado()) {
                    menu_batalla_ge::dibujar(&menu_bat, l, t, menu_batalla_ge::lista(0), &mut st);
                }
                if let (Some(g), Some((l, t))) = (guia.as_ref().filter(|_| !app.pausa), letra.as_ref()) {
                    let aviso = g.aviso(&bat, &cpu, &riv, &equipos, &asalto).filter(|_| !asalto.posando());
                    guia::dibujar(l, t, boton_tex.as_ref(), (g.ventana(), g.subtitulo()), aviso, n_cuadro as u32, &mut st);
                }
                // Fade_DrawScreen
                if velo.valor > 0.0 {
                    rect(0, 0, SCREEN_WIDTH as i32, SCREEN_HEIGHT as i32, ((velo.valor * 255.0) as u32) << 24 | if velo_blanco { 0xFF_FFFF } else { 0 }, &mut st);
                }
            }
            if aviso_t > 0 {
                aviso_t -= 1;
                // los avisos de prueba (p. ej. "Transformacion: ...") en combate solo con Debug = Si
                if !en_batalla || app.debug {
                    rect(220, 120, 256, 14, 0xc0000000, &mut st);
                    texto_en(224, 123, 0xff00ffff, &app.aviso, &mut st);
                }
            }
            filtro::dibujar(fb_ver[fb_i] as _);
            dibujar_barra(fps, st_prev.cpu_us.max(st_prev.ge_us), &mut st);
            medida_cpu_marca(medida_cpu::Parte::Texto);
            let usada = sys::sceGuFinish();
            medida_cpu_marca(medida_cpu::Parte::Fin);
            let t_fin = sys::sceKernelGetSystemTimeWide();
            st.cpu_us = (t_fin - t_cuadro) as u32;
            st.lista_kb = (usada.max(0) as u32).div_ceil(1024);
            // rust-psp no comprueba que la lista quepa: aviso (una vez) si pasa de 3/4 del búfer
            if usada as usize > LISTA_PALABRAS * 3 && !lista_llena {
                lista_llena = true;
                let mut b = [0u8; 24];
                registro::linea(&[b"AVISO: lista del GE con ", registro::num(usada as i64, &mut b),
                    b" bytes (mas de 3/4 de LISTA_PALABRAS)"]);
            }
            // el cuadro anterior: que el GE lo acabe (sceGuSync Send = la última lista enviada) y pedir que se muestre en
            // el próximo vblank sin esperarlo (triple búfer); luego mandar al GE este cuadro, que se dibuja mientras la
            // CPU prepara el siguiente. Su búfer es el de hace tres cuadros: sigue en pantalla hasta que pase un vblank
            // desde el último cambio, así que solo se espera si aún no ha pasado (lo que además limita a 60 FPS). Con el
            // doble búfer de antes se esperaba siempre al vblank siguiente: un GE de 17 ms bajaba a 30 FPS.
            // Behind by a whole update and the GE still busy: this frame isn't sent, and the fight goes on instead of waiting. It used to slow down
            // whenever a frame took more than 33 ms (Z-Counters, auras, giants). Never two in a row, nor with something being captured
            let omitir = ge_atrasado(deuda, !enviada || omitido || !en_batalla || midiendo.is_some());
            omitido = omitir;
            if omitir {
                ritmo_ef.olvidar();
                st.ge_us = st_prev.ge_us;
            }
            if enviada && !omitir {
                sys::sceGuSync(GuSyncMode::Send, GuSyncBehavior::Wait);
                especial::tras_ge();
                recoger_especiales();
                st.ge_us = core::ptr::read_volatile(&raw const GE_FIN_T).wrapping_sub(t_envio);
            }
            // lo que tardó el GE en cada parte de la lista que acaba de terminar (la otra paridad)
            let partes_ge = if enviada && !omitir {
                let n = core::ptr::read_volatile(&raw const HORAS_N).min(caida::MARCAS);
                let h: [u32; caida::MARCAS] = core::ptr::read_volatile(&raw const HORAS);
                (*(&raw const SENALES))[PAR ^ 1].partes(&h[..n], t_envio, t_envio.wrapping_add(st.ge_us), medida_cpu::Parte::Texto as usize)
            } else {
                None
            };
            st.espera_us = (sys::sceKernelGetSystemTimeWide() - t_fin) as u32;
            A_30 = en_batalla && midiendo.is_none() && (lector::activo() || bat.en_secuencia() || cpu.b.en_secuencia());
            if en_batalla && !omitir && midiendo.is_none() {
                calidad.cuadro(st.ge_us);
            }
            if enviada && !omitir {
                // con «Frame Rate: 30» (menú), uno de cada dos vblanks: siempre dos pasos por cuadro
                let dura = if red::en_linea() { vblanks_cuadro() + red::frenar() } else if deuda > 0 { 1 } else { vblanks_cuadro() };
                while sys::sceDisplayGetVcount().wrapping_sub(vc_cambio) < dura {
                    sys::sceDisplayWaitVblankStart();
                }
                sys::sceDisplaySetFrameBuf(fb_ver[(fb_i + 2) % 3], BUF_WIDTH as usize, DisplayPixelFormat::Psm8888,
                    sys::DisplaySetBufSync::NextFrame);
                vc_cambio = sys::sceDisplayGetVcount();
            }
            if !omitir {
                core::ptr::write_volatile(&raw mut HORAS_N, 0);
                t_envio = sys::sceKernelGetSystemTimeLow();
                core::ptr::write_volatile(&raw mut GE_OCUPADO, true);
                sys::sceGuSendList(sys::GuQueueMode::Tail, lista as *const c_void, core::ptr::null_mut());
            }
            medida_cpu_marca(medida_cpu::Parte::Espera);
            enviada = true;
            if omitir {
                fb_i = (fb_i + 2) % 3; // with the next line, the same one again
            } else {
                PAR ^= 1;
            }
            fb_i = (fb_i + 1) % 3;
            if guion_act.as_mut().is_some_and(|g| g.duerme.take_if(|n| *n <= g.t).is_some()) {
                dormir::simular();
            }
            if dormir::quieto() {
                esperar_ge();
                dormir::atender();
                t_fps = sys::sceKernelGetSystemTimeWide();
                fps = 0;
                vc_logica = sys::sceDisplayGetVcount();
            }

            if en_batalla {
                lentos.cuadro(&st, omitir);
            }
            st.desc_us = anim::tomar_desc();
            // máximo de la apertura de movimientos en el último segundo (se reinicia cada 60 cuadros)
            st.desc_pico = if cuadros % 60 == 0 { st.desc_us } else { st_prev.desc_pico.max(st.desc_us) };
            // qué pesa cuando la pelea va lenta (graficos/caida.rs)
            {
                let us = t_envio.wrapping_sub(core::mem::replace(&mut t_caida, t_envio));
                let pelea = BARRA && en_batalla && midiendo.is_none() && !app.pausa && asalto.estado == asalto::Estado::Combate;
                if pelea {
                    mirar_caida(us, &st, partes_ge, &|t| {
                        let r = *(&raw const celshading_ge::REPASO);
                        let alto = |l: usize| (*(&raw const modelo::RECT))[l].map_or(0, |r| (r[3] - r[1]) as i64);
                        t.poner(b" pasos ").num(pasos as i64).poner(b" | ").poner(bat.accion.nombre().as_bytes()).poner(b" / ").poner(riv.accion.nombre().as_bytes())
                            .poner(b" | mapa ").num(escenario_del_juego(app.mapa).map_or(-1, |e| e as i64))
                            .poner(b" | alto ").num(alto(0)).poner(b" ").num(alto(1))
                            .poner(b" | contorno px ").num(r[0].0 as i64).poner(b" paso ").num(r[0].1 as i64).poner(b", ").num(r[1].0 as i64).poner(b" paso ").num(r[1].1 as i64)
                            .poner(b" | desenfoque ").num((app.lejania && lejania_ge::pedido()) as i64);
                    });
                } else if midiendo.is_none() && (*(&raw const CAIDA)).midiendo() {
                    CAIDA = caida::Caida::nueva();
                    MIDE_CPU = false;
                }
                (*(&raw mut caida_texto::PENDIENTE)).escribir(!pelea);
            }
            // medida automática del GE
            if en_batalla && midiendo.is_none() && (app.combate.medir_ge || app.combate.medir_cpu) {
                midiendo = Some(Midiendo::empezar(&mut app));
                // el brillo del sol, en su nivel estable: así su coste se ve en todos los escenarios
                (0..1000).for_each(|_| glare_est.paso(true));
            }
            if let Some(md) = midiendo.as_mut() {
                // minutos sin tocar un botón: que la consola no se apague ni se duerma
                sys::scePowerTick(sys::PowerTick::All);
                let sigue = en_batalla && md.cuadro(&mut app, &bat, &st, escenario_act.as_ref().map(|e| e.lectura()));
                if !sigue {
                    md.acabar(&mut app, en_batalla);
                    aviso_t = 600;
                    midiendo = None;
                }
            }
            // medida temporal de la lectura de un mapa (datos/medida_lectura.rs)
            if en_batalla && app.combate.medir_lectura {
                sys::scePowerTick(sys::PowerTick::All);
                app.aviso = match medida_lectura::paso() {
                    Some(v) => {
                        let mut t = texto("Midiendo lectura ");
                        anadir_num(&mut t, v as i64);
                        anadir(&mut t, " de ");
                        anadir_num(&mut t, medida_lectura::TOTAL as i64);
                        t
                    }
                    None => texto("Medida terminada: pulsa HOME"),
                };
                aviso_t = 60;
            }
            st_prev = st;
            registro::cuadro(en_batalla && bat.pelea && !app.pausa && !asalto.posando());
            cuadros += 1;
            let ahora = sys::sceKernelGetSystemTimeWide();
            if ahora - t_fps >= 1_000_000 {
                fps = cuadros;
                cuadros = 0;
                if en_batalla && bat.pelea && !app.pausa {
                    lentos.segundo(fps, calidad.nivel, &bat, &cpu.b, riv.anim);
                }
                t_fps = ahora;
            }
            let _ = Id::Principal;
        }
        sys::sceKernelExitGame();
    }
}
