//! La pelea de la historia dentro del combate: abre `assets/historia_<n>.bin`, lleva el guion (combate/historia.rs) a 30 Hz y hace lo
//! que manda. Escrito por Claude a petición del usuario (27-12-2026).
//!

use crate::batalla::{Accion, Batalla, Entrada};
use crate::cpu::Cpu;
use crate::equipo::Equipo;
use crate::historia::{Cambio, Historia, Montaje, Mundo, Orden};
use crate::rival::{RAccion, Rival};
use crate::{asalto, asalto::Asalto, cara, mezclador, registro};
use psp::sys;

/// Del menú: (número de historia, dificultad 0..2).
pub type Cual = (u8, u8);

static mut ARCHIVO: Option<(u8, &'static [u8])> = None;

/// SaveData.flags & 1 == 0: las voces en japonés, con sus labios (BtlScript_GetVoiceFile y BtlScriptCmd_LoadFile8). Se pone antes de abrir
/// nada; sin los archivos japoneses, los ingleses.
pub static JAPONES: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

fn japones() -> bool {
    JAPONES.load(core::sync::atomic::Ordering::Relaxed)
}

/// El archivo de la historia `n`, que se queda en memoria. Tope de 256 KB.
unsafe fn abrir(n: u8) -> Option<&'static [u8]> {
    unsafe {
        if let Some((_, b)) = *(&raw const ARCHIVO) {
            return Some(b).filter(|_| (*(&raw const ARCHIVO)).is_some_and(|a| a.0 == n));
        }
        let mut c = [0u8; 32];
        let mut ruta = ruta(if japones() { b"assets/historiaj_" } else { b"assets/historia_" }, n);
        let mut esta = crate::leer_trozo(&ruta, 0, &mut c);
        if !esta && japones() {
            ruta = self::ruta(b"assets/historia_", n);
            esta = crate::leer_trozo(&ruta, 0, &mut c);
        }
        if !esta {
            registro::linea(&[b"historia: falta el archivo"]);
            return None;
        }
        let tam = u32::from_le_bytes([c[20], c[21], c[22], c[23]]) as usize;
        if !(32..256 * 1024).contains(&tam) {
            return None;
        }
        let uid = sys::sceKernelAllocPartitionMemory(sys::SceSysMemPartitionId::SceKernelPrimaryUserPartition, b"historia\0".as_ptr(),
            sys::SceSysMemBlockTypes::High, tam as u32, core::ptr::null_mut());
        if uid.0 < 0 {
            registro::linea(&[b"historia: sin memoria"]);
            return None;
        }
        let b = core::slice::from_raw_parts_mut(sys::sceKernelGetBlockHeadAddr(uid) as *mut u8, tam);
        if !crate::leer_trozo(&ruta, 0, b) {
            sys::sceKernelFreePartitionMemory(uid);
            return None;
        }
        crate::letra_ge::cargar_extra(1, &self::ruta(b"assets/letra_historia_", n));
        ARCHIVO = Some((n, b));
        Some(b)
    }
}

/// `base` + número + ".bin", con un 0 detrás.
fn ruta(base: &[u8], n: u8) -> [u8; 32] {
    let mut r = [0u8; 32];
    r[..base.len()].copy_from_slice(base);
    let mut k = base.len();
    if n >= 10 {
        r[k] = b'0' + n / 10 % 10;
        k += 1;
    }
    r[k] = b'0' + n % 10;
    r[k + 1..k + 5].copy_from_slice(b".bin");
    r
}

/// La pelea que monta el guion.
pub unsafe fn montaje(c: Cual) -> Option<Montaje> {
    unsafe { Historia::nueva(abrir(c.0)?, c.1 as i32).map(|x| x.1) }
}

use crate::testigo::{Testigo, suceso};

pub struct Guia {
    h: Historia,
    /// La cámara fija del guion.
    pub camara: Option<([f32; 3], [f32; 3])>,
    /// The shake that goes on until the script stops it (gBtlScript.shakeTime, btl_script.c:188).
    tiembla: f32,
    pub carga: [bool; 2],
    /// 810: el estallido, hasta que lo recoge el sonido.
    pub estalla: [bool; 2],
    /// El fundido que pide: si aclara, los segundos y si es en blanco.
    pub velo: Option<(bool, f32, bool)>,
    /// Objetos nuevos de un miembro: lado, cuál, lo que suman y su tipo de IA. Un guion los cambia a los dos lados en la misma actualización.
    pub objetos: [Option<(usize, usize, crate::objetos::Objetos, i32)>; 4],
    /// 806 y 807: el aura puesta entera, o apagada.
    pub aura: [Option<bool>; 2],
    /// BtlCtrl_UseTechnique: la ranura que lanza cada uno, y los pasos de 60 Hz que lleva pidiéndola.
    fuerza: [Option<(u8, u16)>; 2],
    /// BtlFacade_ForceActions: las dos salen en la misma actualización (actualizaciones que lleva esperando a que los dos puedan). Si una
    /// empezara antes, su parada del tiempo (flag 0x125) dejaría al otro quieto sin lanzar la suya y no habría choque de rayos.
    a_la_vez: Option<u16>,
    /// BtlCtrl_ForceReaction (acción 7): pasos que se queda de pie, mirando al que ataca.
    quieto: [u16; 2],
    /// Actualizaciones que les quedan para topar (acciones 5 y 6), y qué choque es.
    embiste: Option<(u16, bool)>,
    /// La forma que tiene que tomar cada uno (órdenes 21 a 23), y si está en ello.
    forma: [Option<i32>; 2],
    transforma: [bool; 2],
    testigo: Testigo,
    /// Hay que vaciar los disparos: los dos han vuelto a su sitio.
    pub limpia: bool,
    /// Relevo pedido: a quién.
    relevo: [Option<usize>; 2],
    cambia: [bool; 2],
    boton: bool,
    /// Actualizaciones desde el resultado: a las 36, en negro, se vuelve al menú.
    pub fin: Option<u32>,
    /// 200 letras como mucho (`Historia::linea`), hasta tres bytes cada una.
    subtitulo: [u8; 600],
    largo: usize,
    linea: Option<usize>,
    escena: Option<usize>,
}

impl Guia {
    pub unsafe fn nueva(c: Cual) -> Option<Guia> {
        let mut h = unsafe { Historia::nueva(abrir(c.0)?, c.1 as i32)?.0 };
        h.empezar();
        if !(japones() && mezclador::abrir_historia(&ruta(b"assets/vocesj_h", c.0))) && !mezclador::abrir_historia(&ruta(b"assets/voces_h", c.0)) {
            registro::linea(&[b"historia: sin voces"]);
        }
        unsafe {
            crate::choque::NIVEL = c.1.min(2);
        }
        crate::testigo::empezar();
        registro::linea(&[b"historia: empieza"]);
        Some(Guia { h, camara: None, tiembla: 0.0, carga: [false; 2], estalla: [false; 2], velo: None, objetos: [None; 4], aura: [None; 2], fuerza: [None; 2], a_la_vez: None, quieto: [0; 2], embiste: None, forma: [None; 2],
            transforma: [false; 2], testigo: Testigo::nuevo(), limpia: false, relevo: [None; 2],
            cambia: [false; 2], boton: false, fin: None,
            subtitulo: [0; 600], largo: 0, linea: None, escena: None })
    }

    /// El jugador ha pulsado SELECT (R3).
    pub fn pulsa(&mut self) {
        self.boton = true;
    }

    /// El aviso de «pulsa SELECT»: hay algo que pedir.
    fn mundo(&self, bat: &Batalla, cpu: &Cpu, riv: &Rival, eq: &[Equipo; 2], a: &Asalto) -> Mundo {
        let libre = |b: &Batalla| matches!(b.accion, Accion::Neutral | Accion::Andar | Accion::AndarCerca | Accion::Buscar);
        let entero = |b: &Batalla| !b.en_tecnica() && !b.en_secuencia() && !b.en_relevo() && b.accion != Accion::Transformacion;
        let agarrado = |r: &Rival| (0xB7..=0xBF).contains(&r.id_juego()) && r.id_juego() != 0xBD;
        let caido = |r: &Rival| r.accion == RAccion::Tumbado;
        let muerto = [cpu.jug.ko(), riv.ko()];
        let calla = !mezclador::historia_sonando();
        Mundo {
            sucesos: [0; 2],
            calla: [calla; 2],
            acabada: a.acabada,
            activo: [0, 1].map(|l| if eq[l].hay() { eq[l].activo } else { 0 }),
            muerto,
            puede: [
                if cpu.reaccionando { muerto[0] && caido(&cpu.jug) } else { libre(bat) && !bat.congelado },
                if cpu.controla { libre(&cpu.b) && !cpu.b.congelado } else { muerto[1] && caido(riv) },
            ],
            interrumpible: [
                if cpu.reaccionando { !agarrado(&cpu.jug) } else { entero(bat) },
                if cpu.controla { entero(&cpu.b) } else { !agarrado(riv) },
            ],
            peleando: a.estado == asalto::Estado::Combate && bat.pelea,
            sin_final: a.estado != asalto::Estado::Ko,
        }
    }

    /// BtlChar_RaiseEvents, y los del guion.
    fn sucesos(&mut self, bat: &Batalla, cpu: &Cpu, riv: &Rival, m: &mut Mundo) {
        self.testigo.mirar(bat, cpu, riv);
        for l in 0..2 {
            let b = if l == 0 { bat } else { &cpu.b };
            if self.cambia[l] && !b.en_relevo() {
                self.cambia[l] = false;
                suceso(l, 0x4E);
            }
            if self.transforma[l] && b.accion != Accion::Transformacion {
                self.transforma[l] = false;
                suceso(l, 0x4D);
            }
        }
        if core::mem::take(&mut self.boton) && m.puede[0] {
            suceso(0, 0x50);
        }
        m.sucesos = crate::testigo::recoger();
    }

    /// Una actualización de 30 Hz. `salta`: START en una escena.
    #[inline(never)]
    pub fn paso(&mut self, bat: &mut Batalla, cpu: &mut Cpu, riv: &mut Rival, eq: &mut [Equipo; 2], a: &mut Asalto, salta: bool) {
        if let Some(t) = self.fin.as_mut() {
            *t += 1;
            return;
        }
        bat.cam.temblor_demo(self.tiembla);
        let mut m = self.mundo(bat, cpu, riv, eq, a);
        if m.peleando {
            self.sucesos(bat, cpu, riv, &mut m);
        }
        if salta && a.estado == asalto::Estado::Guion {
            self.h.saltar(&m);
            mezclador::callar_historia();
        } else {
            self.h.paso(&m);
        }
        if self.h.suceso() != self.escena {
            self.escena = self.h.suceso();
            let mut b = [0u8; 24];
            registro::linea(&[b"historia: suceso ", registro::num(self.escena.unwrap_or(0) as i64, &mut b)]);
        }
        for o in self.h.tomar().into_iter().flatten() {
            self.hacer(o, bat, cpu, riv, eq, a);
        }
        if let (Some(t), [Some((a, _)), Some((b, _))]) = (self.a_la_vez, self.fuerza) {
            if m.peleando && m.puede[0] && m.puede[1] {
                llenar(bat, a);
                llenar(&mut cpu.b, b);
                bat.forzar_tecnica(a as usize);
                cpu.b.forzar_tecnica(b as usize);
                (self.fuerza, self.a_la_vez) = ([None; 2], None);
            } else {
                // (20 s: solo por si uno nunca pudiera; entonces, cada uno con su mando)
                self.a_la_vez = (t < 600).then_some(t + 1);
            }
        }
        for l in 0..2 {
            // hasta que la lanza, con lo que cuesta (BtlCtrl_UseTechnique, flag 0x11F)
            if let Some((r, _)) = self.fuerza[l] {
                llenar(if l == 0 { &mut *bat } else { &mut cpu.b }, r);
            }
            self.relevar(l, bat, cpu, riv, eq, m.puede[l]);
            self.transformar(l, bat, cpu);
        }
        if let Some((t, mixto)) = self.embiste.as_mut() {
            let (t0, mixto) = (*t, *mixto);
            *t = t0.saturating_sub(1);
            let topan = bat.accion_choque() != 0 || cpu.b.accion_choque() != 0;
            if topan || t0 == 0 {
                if !topan {
                    // no se han encontrado
                    bat.forzar_choque(mixto);
                    cpu.b.forzar_choque(mixto);
                }
                (bat.embiste, cpu.b.embiste, self.embiste) = (None, None, None);
            }
        }
        self.escribir();
    }

    fn hacer(&mut self, o: Orden, bat: &mut Batalla, cpu: &mut Cpu, riv: &mut Rival, eq: &mut [Equipo; 2], a: &mut Asalto) {
        // (x, -y, -z) × 0.1, y el rumbo 180 - el del juego
        match o {
            Orden::Escena(true) => {
                a.guiar();
                bat.cam.terminar_corte();
            }
            Orden::Escena(false) if a.motivo == 0 => {
                a.soltar();
                (self.camara, self.aura) = (None, [None; 2]);
                let (p, y) = (bat.pos, bat.yaw);
                cpu.colocar(0, p, y, bat, riv);
                let (p, y) = (riv.pos, riv.yaw);
                cpu.colocar(1, p, y, bat, riv);
                bat.cam.saltar();
                (riv.anim, riv.f) = (0, 0.0);
                (crate::anim::cortar(0), crate::anim::cortar(1));
            }
            Orden::Escena(false) => {}
            Orden::Principio => {
                cpu.volver_al_principio(bat, riv);
                self.limpia = true;
                for l in 0..2 {
                    crate::anim::pedir_fundido_lado(l, 0.0);
                    a.posar(l, 0, true);
                }
            }
            Orden::Sitio(l, p, y) => {
                let yaw = (180.0 - y) * core::f32::consts::PI / 180.0;
                let mut p = [p[0] * 0.1, -p[1] * 0.1, -p[2] * 0.1];
                // por debajo del suelo no se queda (en el ring del Torneo, a 1,2 m, el guion lo pone a 0)
                if let Some((suelo, _)) = crate::colision::suelo(p[0], p[2], p[1] + 2.0) {
                    p[1] = p[1].max(suelo);
                }
                cpu.colocar(l, p, yaw, bat, riv);
            }
            Orden::Movimiento(l, n, bucle, mezcla) => {
                crate::anim::pedir_fundido_lado(l & 1, mezcla);
                a.posar(l, n, bucle);
            }
            Orden::Sueltos => {}
            Orden::Aura(l, si) => self.aura[l & 1] = Some(si),
            Orden::Estallido(l) => {
                (self.carga[l & 1], self.estalla[l & 1]) = (false, true);
                (if l == 0 { bat } else { &mut cpu.b }).estallido_mp = true;
            }
            Orden::Carga(l, si) => self.carga[l & 1] = si,
            Orden::Camara(p, r) => self.camara = Some((p, r)),
            Orden::SinCamara => self.camara = None,
            Orden::Temblor(s, sigue) => {
                bat.cam.temblor_demo(s);
                if sigue {
                    self.tiembla = s;
                }
            }
            Orden::Fundido(aclara, s, blanco) => self.velo = Some((aclara, s, blanco)),
            Orden::Musica(n) => {
                mezclador::musica_pista(n.max(0) as usize);
            }
            Orden::MusicaFuera => mezclador::parar_musica(),
            Orden::Sonido(_) => {}
            Orden::Voz(_, n) => {
                mezclador::tocar_historia(n);
            }
            Orden::CallaVoces => {
                mezclador::callar_historia();
                for l in 0..2 {
                    cara::cara(l).callar();
                }
            }
            Orden::Labios(l, Some(n)) => {
                unsafe { (*(&raw mut cara::CHARLAS))[l & 1] = self.h.pista(n) };
                cara::cara(l & 1).frase(cara::FRASE_CHARLA);
            }
            Orden::Labios(l, None) => cara::cara(l & 1).callar(),
            // BtlSeq_CallExtra: con la pelea acabada, 1 y 2 hacen lo mismo
            Orden::Pelea(q @ 1..=2, ..) if q == 2 || a.motivo != 0 => {
                a.cerrar();
                self.fin = Some(0);
                self.velo = Some((false, 1.0, false));
                registro::linea(&[b"historia: fin"]);
            }
            Orden::Pelea(q @ 16..=20, l, _) => {
                let i = (q - 16) as usize;
                self.relevo[l] = None;
                if eq[l].hay() && eq[l].activo != i && eq[l].elegir(i) {
                    self.relevo[l] = Some(i);
                } else {
                    self.h.espera = false;
                }
            }
            // BtlFacade_ForceAction01, 23 y 4: uno la lanza y el otro la espera
            Orden::Pelea(q @ 25..=29, l, _) => {
                self.forzar(l, (q - 25) as u8, bat, cpu);
                // hasta que la técnica impacta o acaba (`mando`); el minuto es solo por si nunca acabara
                self.quieto[1 - l] = 3600;
            }
            // BtlFacade_ForceActions: los dos a la vez
            Orden::Pelea(q @ 8..=12, ..) => {
                let (a, b) = [(2, 2), (2, 3), (3, 2), (3, 3), (4, 4)][(q - 8) as usize];
                self.forzar(0, a, bat, cpu);
                self.forzar(1, b, bat, cpu);
                self.a_la_vez = Some(0);
            }
            Orden::Pelea(21..=23, l, chara) => {
                self.forma[l & 1] = Some(chara);
            }
            Orden::Pelea(24, l, _) => {
                let b = if l == 0 { bat } else { &mut cpu.b };
                (b.ki, b.max_power, b.potenciado) = (crate::batalla::KI_MAX, 30000, true);
            }
            // BtlFacade_ForceBoth110 / 111: se embisten y, al topar, el choque de golpes o el de golpes seguidos
            Orden::Pelea(q @ 4..=7, ..) => {
                bat.embestir(q > 4);
                cpu.b.embestir(q > 4);
                self.embiste = Some((90, q > 4));
                registro::linea(&[b"historia: choque"]);
            }
            Orden::Pelea(..) => {}
            Orden::Resultado(n) => a.acaba(Some((n & 1 == 0) as usize), if n < 2 { asalto::KO } else { asalto::RING }),
            // BtlFacade_LowerHp con 0: lo mata, y levanta los sucesos del K.O. ya
            Orden::Vida(l, i, Cambio::Baja(0)) => {
                if !eq[l].hay() || eq[l].activo == i {
                    (if l == 0 { &mut cpu.jug } else { riv }).salud = 0;
                    self.testigo.muerto[l & 1] = true;
                } else {
                    eq[l].m[i].salud = 0;
                }
                suceso(l, 0x4A);
                suceso(1 - l, 0x48);
            }
            Orden::Vida(l, i, c) => {
                let r = if l == 0 { &mut cpu.jug } else { &mut *riv };
                if !eq[l].hay() || eq[l].activo == i {
                    r.salud = cambiar(c, r.salud, r.salud_max / 100, r.salud_max).max(1);
                } else {
                    let x = &mut eq[l].m[i];
                    x.salud = cambiar(c, x.salud, x.salud_max / 100, x.salud_max);
                }
            }
            Orden::Ki(l, i, c) if !eq[l].hay() || eq[l].activo == i => {
                let cpu_controla = cpu.controla;
                let b = if l == 0 { bat } else { &mut cpu.b };
                // encajando un golpe manda el del rival, que al volver pisa el de la batalla
                let encaja = l == 1 && !cpu_controla;
                let ki = if encaja { riv.ki } else { b.ki };
                b.ki = cambiar(c, ki as i32, 20000, crate::batalla::KI_MAX as i32) as f32;
                if encaja {
                    riv.ki = b.ki;
                }
            }
            Orden::Blast(l, i, c) if !eq[l].hay() || eq[l].activo == i => {
                let b = if l == 0 { bat } else { &mut cpu.b };
                b.blast = cambiar(c, b.blast, 100000, b.blast_max);
            }
            Orden::Ki(..) | Orden::Blast(..) => {}
            Orden::Objetos(l, i, o, ia) => {
                if let Some(x) = self.objetos.iter_mut().find(|x| x.is_none_or(|x| (x.0, x.1) == (l, i))) {
                    *x = Some((l, i, o, ia));
                }
                registro::linea(&[b"historia: objetos nuevos"]);
            }
            Orden::NivelCpu(n) => crate::ia::a_todos(n.clamp(0, 29)),
        }
    }

    /// BtlCtrl_ChangeMember: el caído, cuando lleva un rato en el suelo; el que pelea, en cuanto puede.
    fn relevar(&mut self, l: usize, bat: &mut Batalla, cpu: &mut Cpu, riv: &mut Rival, eq: &mut [Equipo; 2], puede: bool) {
        let Some(i) = self.relevo[l] else { return };
        eq[l].elegir(i);
        let hecho = match l {
            // (tras una escena el caído está de pie: entra el otro sin esperar, flag 0x10E)
            0 if cpu.jug.ko() => (!cpu.reaccionando || cpu.jug.lleva_ko() > 30) && {
                if !cpu.reaccionando {
                    (cpu.jug.pos, cpu.jug.yaw) = (bat.pos, bat.yaw);
                }
                cpu.relevar_jugador(bat);
                true
            },
            0 => puede && { bat.empezar_relevo(); true },
            _ if riv.ko() => (cpu.controla || riv.lleva_ko() > 30) && { cpu.relevar(riv); true },
            _ => puede && { cpu.b.empezar_relevo(); true },
        };
        if hecho {
            (self.relevo[l], self.cambia[l]) = (None, true);
        }
    }

    /// BtlCtrl_UseTechnique: con el ki o el Blast que cuesta; la definitiva, en Max Power.
    fn forzar(&mut self, l: usize, r: u8, bat: &mut Batalla, cpu: &mut Cpu) {
        llenar(if l == 0 { bat } else { &mut cpu.b }, r);
        self.fuerza[l & 1] = Some((r, 0));
        registro::linea(&[b"historia: tecnica forzada"]);
    }

    /// BtlCtrl_Transform y BtlCtrl_Fuse, en cuanto se puede.
    fn transformar(&mut self, l: usize, bat: &mut Batalla, cpu: &mut Cpu) {
        let Some(chara) = self.forma[l] else { return };
        let fuera = if l == 0 { cpu.reaccionando } else { !cpu.controla };
        let b = if l == 0 { bat } else { &mut cpu.b };
        if fuera || b.en_tecnica() || b.en_secuencia() || b.en_relevo() || b.accion_choque() != 0 {
            return;
        }
        self.forma[l] = None;
        match b.cambios.hacia(chara) {
            Some(c) => {
                b.blast = b.blast.max(c.coste);
                b.empezar_cambio(c);
                self.transforma[l] = true;
                suceso(l, 0x20);
            }
            None => {
                registro::linea(&[b"historia: esa forma no la tiene"]);
                self.h.espera = false;
            }
        }
    }

    /// En cada paso de 60 Hz, lo que pulsa cada lado (BtlInput: el mando puesto por el guion y el quieto, flag 0x11E).
    pub fn mando(&mut self, bat: &Batalla, cpu: &Cpu) -> [Option<Entrada>; 2] {
        let mut r = [None; 2];
        for l in 0..2 {
            let (b, otro) = if l == 0 { (bat, &cpu.b) } else { (&cpu.b, bat) };
            if self.a_la_vez.is_some() {
                r[l] = Some(Entrada::default());
            } else if let Some((ranura, t)) = self.fuerza[l] {
                // se repite hasta que sale, 5 s como mucho
                let sale = if ranura < 2 { b.accion == Accion::Habilidad } else { b.en_tecnica() };
                self.fuerza[l] = (!sale && t < 300).then_some((ranura, t + 1));
                r[l] = crate::pruebas::entrada_tecnica(crate::pruebas::Tecnica::Ranura(ranura), t as u32 % 12)
                    .or(Some(Entrada::default())).filter(|_| !sale);
            } else if self.embiste.is_some() {
                r[l] = Some(Entrada::default());
            }
            if self.quieto[l] > 0 {
                let sigue = self.fuerza[1 - l].is_some() || otro.en_tecnica() || otro.tec_en_camino || otro.tecnica_en_vuelo();
                self.quieto[l] = if sigue { self.quieto[l] - 1 } else { 0 };
                r[l] = Some(Entrada::default());
            }
        }
        r
    }

    /// Lo que se lee, en UTF-8.
    fn escribir(&mut self) {
        let n = self.h.texto.map(|x| x.1);
        if n == self.linea {
            return;
        }
        (self.linea, self.largo) = (n, 0);
        let Some(n) = n else { return };
        for c in self.h.linea(n) {
            let mut t = [0u8; 4];
            let t = c.encode_utf8(&mut t).as_bytes();
            if self.largo + t.len() > self.subtitulo.len() {
                break;
            }
            self.subtitulo[self.largo..self.largo + t.len()].copy_from_slice(t);
            self.largo += t.len();
        }
    }

    pub fn subtitulo(&self) -> &str {
        core::str::from_utf8(&self.subtitulo[..self.largo]).unwrap_or("")
    }

    /// La ventana del guion: 0 si habla el que pelea, 1 si es otro.
    pub fn ventana(&self) -> usize {
        self.h.texto.map_or(0, |x| x.0)
    }

    /// Hay algo que el jugador puede pedir con SELECT, y si puede ya.
    pub fn aviso(&self, bat: &Batalla, cpu: &Cpu, riv: &Rival, eq: &[Equipo; 2], a: &Asalto) -> Option<bool> {
        self.h.aviso(&self.mundo(bat, cpu, riv, eq, a)).filter(|_| self.fin.is_none())
    }
}

/// El ki o el Blast de la técnica `r`; la definitiva, en Max Power.
fn llenar(b: &mut Batalla, r: u8) {
    match r {
        0 | 1 => b.blast = b.blast_max,
        _ => b.ki = crate::batalla::KI_MAX,
    }
    if r == 4 {
        (b.max_power, b.potenciado) = (30000, true);
    }
}

/// `uno`: lo que vale una unidad del guion.
fn cambiar(c: Cambio, v: i32, uno: i32, tope: i32) -> i32 {
    match c {
        Cambio::Suma(n) => v + n * uno,
        Cambio::Sube(n) => v.max(n * uno),
        Cambio::Baja(n) => v.min(n * uno),
    }
    .clamp(0, tope)
}

/// «Subtitles» en PSP Settings (Ajustes_Bits). 0: los de la PS2; 1: más grandes, los de por defecto; 2: ninguno.
static mut SUBTITULOS: u8 = 1;

pub fn elegir_subtitulos(como: u8) {
    unsafe { SUBTITULOS = como };
}

/// Los de la PS2: BtlScript_UpdateView (src/battle/btl_script.c) con la ventana de la orden 1302, que es la misma en los 48 guiones:
/// `-d 256 428 -a 0.85 0.85 -p 2 5 -w 1 -T 2 -O 1 2 -C 0 0 0 64`, y `-c` blanco, o gris (140) en la ventana 1, la de quien habla sin estar
/// peleando. Las líneas, las del guion.
unsafe fn como_en_la_ps2(l: &crate::letra::Letra, t: &crate::texpack::Paquete, texto: &str, ventana: usize, st: &mut crate::Stats) {
    use crate::letra::{Estilo, Pegado};
    const ESC: f32 = 0.85;
    const SEP: (i32, i32) = (2, 5);
    let c = if ventana == 0 { 0xFF } else { 140 };
    let e = Estilo { esc: (ESC, ESC), sep: SEP.0, color: [c, c, c, 0x80], sombra: [0, 0, 0, 0x40] };
    // Font_GetHeight, Font_AlignLine y el salto de línea de Font_DrawChar
    let n = texto.split('\n').count() as i32;
    let mut y = 428 - (n * ((l.alto as f32 * ESC) as i32 + SEP.1) - SEP.1);
    for s in texto.split('\n') {
        let ancho = l.ancho(s, ESC) + SEP.0 * s.chars().filter(|&c| l.glifo(c).is_some()).count() as i32;
        unsafe { l.escribir(t, Pegado::Centro, 256 - ancho / 2, y, &e, s, 0, st) };
        y += ((l.alto + SEP.1) as f32 * ESC) as i32;
    }
}

/// El subtítulo grande, partido en líneas para la pantalla de la PSP: principio y fin de cada una, y su escala.
struct Partido {
    clave: u32,
    n: usize,
    l: [(u16, u16); LINEAS],
    esc: f32,
}
const LINEAS: usize = 4;
/// Lo que cabe a lo ancho, en unidades de la pantalla de 512 × 448 (la PSP enseña 678).
const ANCHO: i32 = 640;
/// Letra × 1.45 y, si no cabe en tres líneas, más pequeña. El juego usa 0.85, para un televisor.
const ESCALAS: [f32; 3] = [1.45, 1.25, 1.1];
static mut PARTIDO: Partido = Partido { clave: 0, n: 0, l: [(0, 0); LINEAS], esc: 1.45 };

/// Kana, kanji y su puntuación: se parte entre dos, sin espacios.
fn japonesa(c: char) -> bool {
    matches!(c, '\u{3000}'..='\u{9FFF}' | '\u{FF00}'..='\u{FF60}' | '…')
}

/// Las palabras de `t`, y si llevan un espacio delante. Las japonesas, letra a letra, salvo donde no se puede partir (idiomas_textos.py, NO_EMPIEZAN y NO_ACABAN).
fn trozos(t: &str) -> impl Iterator<Item = (&str, bool)> {
    let (mut i, mut antes) = (0, None::<char>);
    core::iter::from_fn(move || {
        let resto = &t[i..];
        let ini = i + resto.len() - resto.trim_start_matches([' ', '\n']).len();
        let mut fin = ini;
        let mut previa = None;
        for c in t[ini..].chars() {
            let parte = |a: char| (japonesa(a) || japonesa(c)) && !"、。，．・：；？！゛゜ー～〜…」』）】〕］｝〉》ぁぃぅぇぉっゃゅょゎァィゥェォッャュョヮヵヶ々".contains(c)
                && !"「『（【〔［｛〈《".contains(a);
            if c == ' ' || c == '\n' || previa.is_some_and(parte) {
                break;
            }
            fin += c.len_utf8();
            previa = Some(c);
        }
        if fin == ini {
            return None;
        }
        let pal = &t[ini..fin];
        let junto = antes.is_none() || ini == i || antes.is_some_and(japonesa) && pal.starts_with(japonesa);
        (i, antes) = (fin, previa);
        Some((pal, !junto))
    })
}

impl Partido {
    /// Parte `t` por palabras, sin mirar los saltos del guion. Solo al cambiar el texto.
    fn partir(&mut self, letra: &crate::letra::Letra, t: &str) {
        let clave = t.bytes().fold(1u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
        if clave == self.clave {
            return;
        }
        self.clave = clave;
        for (k, &esc) in ESCALAS.iter().enumerate() {
            self.esc = esc;
            let cabe = self.llenar(letra, t, ANCHO);
            if cabe && self.n <= 3 || k + 1 == ESCALAS.len() {
                break;
            }
        }
        // las mismas líneas, lo más parejas que se pueda: sin una palabra suelta al final
        let n = self.n;
        if n > 1 {
            let mut w = t.split(['\n']).map(|x| letra.ancho(x, self.esc)).sum::<i32>() / n as i32;
            while w < ANCHO && !(self.llenar(letra, t, w) && self.n == n) {
                w += 16;
            }
            if w >= ANCHO {
                self.llenar(letra, t, ANCHO);
            }
        }
    }

    /// Llena líneas de `ancho` como mucho; false si no cabe todo en LINEAS.
    fn llenar(&mut self, letra: &crate::letra::Letra, t: &str, ancho: i32) -> bool {
        self.n = 0;
        let hueco = letra.ancho(" ", self.esc);
        let (mut ini, mut fin, mut x) = (0usize, 0usize, 0i32);
        let mut cabe = true;
        for (pal, separado) in trozos(t) {
            let a = pal.as_ptr() as usize - t.as_ptr() as usize;
            let w = letra.ancho(pal, self.esc);
            let hueco = if separado { hueco } else { 0 };
            if x > 0 && x + hueco + w > ancho {
                if self.n + 1 >= LINEAS {
                    cabe = false;
                    break;
                }
                self.l[self.n] = (ini as u16, fin as u16);
                self.n += 1;
                (ini, x) = (a, w);
            } else {
                if x == 0 {
                    ini = a;
                }
                x += w + if x > 0 { hueco } else { 0 };
            }
            fin = a + pal.len();
        }
        self.l[self.n] = (ini as u16, fin as u16);
        self.n += 1;
        cabe
    }
}

/// Los subtítulos, y el botón SELECT con el que se pide lo que sigue (HudPrompt_DrawCue: en el juego, en (256, 384); aquí, por encima de los subtítulos).
/// `boton`: assets/hud_boton_tex.bin. `cuadro`: el contador de cuadros, para el latido.
pub unsafe fn dibujar(l: &crate::letra::Letra, t: &crate::texpack::Paquete, boton: Option<&crate::texpack::Paquete>, (ventana, texto): (usize, &str), aviso: Option<bool>,
    cuadro: u32, st: &mut crate::Stats) {
    use crate::aviso_boton::{Spr, pintar, preparar};
    use crate::letra::{Estilo, Pegado};
    let como = unsafe { SUBTITULOS };
    if como == 0 && !texto.is_empty() {
        unsafe {
            preparar();
            como_en_la_ps2(l, t, texto, ventana, st);
        }
    }
    if como == 1 && !texto.is_empty() {
        unsafe { preparar() };
        let p = unsafe { &mut *(&raw mut PARTIDO) };
        p.partir(l, texto);
        let e = Estilo { esc: (p.esc, p.esc), sep: 0, color: [0xFF, 0xFF, 0xFF, 0x80], sombra: [0, 0, 0, 0x80] };
        let alto = (26.0 * p.esc) as i32;
        for (k, &(a, b)) in p.l[..p.n].iter().enumerate() {
            // las palabras de dos líneas del guion quedan separadas por su salto: se escriben una a una
            let s = &texto[a as usize..b as usize];
            let hueco = l.ancho(" ", p.esc);
            let palabras = || s.split([' ', '\n']).filter(|x| !x.is_empty()).scan(None, |antes: &mut Option<char>, x| {
                let junto = x.chars().next().zip(*antes).is_none_or(|(b, a)| japonesa(a) && japonesa(b));
                *antes = x.chars().next_back();
                Some((x, if junto { 0 } else { hueco }))
            });
            let largo: i32 = palabras().map(|(x, h)| h + l.ancho(x, p.esc)).sum();
            let mut x = 256 - largo / 2;
            for (pal, h) in palabras() {
                x = unsafe { l.escribir(t, Pegado::Centro, x + h, 436 - alto * (p.n - k) as i32, &e, pal, 0, st) };
            }
        }
    }
    if let Some(si) = aviso {
        const NODO: (i32, i32) = (256, 296);
        // (el juego lo pone a 1.2; aquí, más grande)
        const ESC: f32 = 1.9;
        let alfa = if si { 0x80 } else { 0x40 };
        unsafe { preparar() };
        if let Some(b) = boton {
            // Ramp de 0.1 s, de 1 a 0 y vuelta
            let q = cuadro % 12;
            let late = if q < 6 { 1.0 - q as f32 / 6.0 } else { (q - 6) as f32 / 6.0 };
            if let Some(tam) = b.entrada(8) {
                let mut s = Spr::nuevo(8, 0, 0, tam.w, tam.h).escalar(ESC * if si { 1.0 + late / 3.0 } else { 1.0 });
                s.alfa = alfa;
                unsafe { pintar(b, &s, NODO, true, st) };
            }
        }
        // «Ｒ３» es SELECT en el paquete de la letra (export_psp_menu_batalla.py)
        if let Some(b) = l.boton("Ｒ３") {
            let (w, h) = ((b.avance as f32 * ESC) as i32, (b.celda as f32 * ESC) as i32);
            let (x, y) = (NODO.0 - w / 2, NODO.1 - h / 2);
            unsafe {
                crate::letra_ge::sprite(t, b.tex, b.tex, Pegado::Centro, [x, y, x + w, y + h], [0, 0, b.avance, b.celda], 0xFF_FFFF | (alfa as u32 * 2).min(255) << 24, st);
                // el dibujo es solo el botón, sin letras
                let e = Estilo { esc: (1.0, 1.0), sep: 0, color: [0xFF, 0xFF, 0xFF, alfa], sombra: [0, 0, 0, alfa] };
                l.escribir(t, Pegado::Centro, NODO.0 - l.ancho("SELECT", 1.0) / 2, NODO.1 + 28, &e, "SELECT", 0, st);
            }
        }
    }
}
