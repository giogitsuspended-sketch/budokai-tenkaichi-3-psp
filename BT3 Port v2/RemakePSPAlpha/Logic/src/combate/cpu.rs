//! Oponente con IA del modo agresivo del test de batalla («Oponente agresivo»).
//!
//! Combate espejo como el resto del test: el oponente es el mismo personaje y lucha con la misma `Batalla` que el
//! jugador (mismas acciones, tablas de ataque, registros y ventanas de golpe de sus animaciones), movida por una
//! entrada virtual. Así es como lo hace el juego: la IA no mueve al luchador, escribe la entrada de su mando virtual
//! (BtlAi_SendInput, chr + 0x1278, src/battle/btl_ai_*.c) y el luchador la lee como la de un jugador.
//!
//! La IA es la del juego (`ia/ia.rs`, portada de src/battle/btl_ai_*.c): cada actualización de 30 Hz, sentido ->
//! reglas -> acciones -> mando virtual, con los datos de `assets/comun_ia.bin` y `assets/c<pers>_ia.bin`. Aquí se le
//! da la foto de los dos luchadores (`ia::Mundo`, en unidades del juego) y su mando se convierte en la `Entrada` de
//! la batalla del oponente. También corre mientras el oponente reacciona a un golpe (como en el juego): su mando va
//! entonces a la máquina de reacciones del rival (`Rival::mando`: machacar para recuperarse) y a sus ventanas de
//! defensa (`Batalla::solo_defensa`).
//!
//! Golpes que recibe cada uno: los del jugador al oponente van al rival (`rival::Rival::recibir`, como en el modo
//! pasivo) y lo sacan del control de la IA hasta que su máquina de reacciones vuelve a neutral; los del oponente al
//! jugador van a otra máquina de reacciones de `rival::Rival` (`jug`, con la vida del jugador) y el jugador queda en
//! `Accion::Reaccion` copiando su posición y su animación hasta que vuelve a neutral.
//!
//! Transformación (`_46`): el oponente tiene las formas de su personaje (`poner_formas`) y se transforma con la
//! `Batalla` como el jugador cuando su IA lo decide (bit de situación 56 -> acción 0x58: R3 + la dirección de la
//! ranura); el bucle principal recarga entonces el modelo, las animaciones, los parámetros y la IA del rival.

use crate::batalla::{Accion, AvisoTec, Batalla, Entrada, Esquiva, Evento, Golpe, Params, atan2};
use crate::batalla::Tec;
use crate::ia::{Disparo, Formas, Ia, Kit, KitHab, KitTec, Luchador, Mundo, Tecnica};
use crate::rival::{MANDO_ABAJO, MANDO_ARRIBA, MANDO_DER, MANDO_IZQ, MandoVictima, RAccion, Rival};

/// Bytes de `c<pers>_param.bin` que lee la IA: los parámetros (+0x000), las técnicas (+0x600) y las habilidades
/// (+0x880) (export_psp_params.py).
pub(crate) const KIT: usize = 0x980;

/// BtlHit_ResolveTrades (src/battle/btl_char_hit.c): el jugador (`gj`) y el oponente (`gc`) se golpean en el mismo
/// paso. Gana la prioridad mayor del registro de ataque (+0x26, BtlAtk_GetPriority) y el otro golpe se pierde; con la
/// misma, se pierden los dos (el juego añade la chispa 0x22, sin portar, la sacudida de cámara 2 / 0.3 s, que pone el
/// bucle principal, la vibración y el held flag 0x5D en los dos, sin portar). Los choques (BtlHit_CheckClash, que va
/// antes) los lleva `choque::Choque`. Devuelve si vale cada golpe (jugador, oponente). Cada registro sale de los
/// parámetros de su atacante (`pj` del jugador, `pc` del oponente: pueden ser personajes distintos).
pub fn intercambio(gj: &Golpe, pj: &Params, gc: &Golpe, pc: &Params) -> (bool, bool) {
    let pr = |g: &Golpe, p: &Params| p.registro(g.id).map(|r| r.prioridad).unwrap_or(0);
    let (a, b) = (pr(gj, pj), pr(gc, pc));
    (a > b, b > a)
}

pub struct Cpu {
    /// La batalla del oponente (con `cpu` puesto).
    pub b: Batalla,
    /// Battle_GetStage: el escenario cargado (el número de e<NN>_*.bin), None sin escenario. Para
    /// BtlChar_IsStage4Or27 (los dos escenarios con el grafo de 17 nodos).
    pub escenario: Option<u8>,
    /// La batalla mueve al rival en este paso; si no, lo mueve su máquina de reacciones (`Rival::paso`).
    pub controla: bool,
    /// Reacciones del jugador a los golpes del oponente y su vida.
    pub jug: Rival,
    /// El jugador está en una reacción (`Accion::Reaccion`).
    pub reaccionando: bool,
    /// Desvió un ki blast a tiempo mientras reaccionaba (flag 0x6B): sale a la 0x3B.
    desvio_a_tiempo: bool,
    /// Lo mismo, del jugador.
    desvio_jugador: bool,
    /// El jugador acaba de absorber el disparo que le llegaba (BtlColl_TryAbsorb, para su sonido).
    pub absorbido: bool,
    /// La última esquiva del jugador (para el aviso en main.rs).
    pub ultima_esquiva: Option<Esquiva>,
    mando_cara_p: bool,
    mando_cara_ant: bool,
    mando_dir_p: u8,
    mando_dir_ant: u8,
    /// Pasos desde la última pulsación de LOCKON del jugador (doble toque, entrada 46).
    fijar_t: u8,
    /// Estado del rival tal como lo dejó `volcar`: si cambia, algo (un golpe, un ki blast, una técnica) lo ha sacado
    /// del control de la IA.
    acc_riv: RAccion,
    n_riv: u32,
    n_b: u32,
    jug_ant: [f32; 3],
    /// El jugador estuvo quieto (BtlChar_IsFrozen) en la actualización anterior.
    jug_quieto: bool,
    /// La IA del juego (BtlAiWork del lado del oponente) y su último mando (botones del juego, stick x, y).
    pub ia: Ia,
    salida: (u32, f32, f32),
    botones_ant: u32,
    /// Posiciones (unidades del juego) del cuadro de IA anterior: GetVelocity / GetSpeed.
    pos_ant: [[f32; 3]; 2],
    /// Parámetros del personaje (los dos luchadores son el mismo en el combate espejo).
    kit: [u8; KIT],
    /// Sus habilidades y técnicas como las lee la IA (`kit_ia`, leído una vez de `kit`).
    kit_ia: Kit,
    /// El mando de la IA para la máquina de reacciones del rival, juntado por actualización.
    riv_cara_p: bool,
    riv_cara_ant: bool,
    riv_dir_p: u8,
    riv_dir_ant: u8,
    /// BATTLE_FLAG_DEMO (BTL_INPUT_FLAG_BLOCK): su entrada es neutra (lo pone el bucle principal en la espera de
    /// 0.8 s de BtlSeqReady antes del Ready).
    pub bloqueo: bool,
    /// El «Ready»: su mando filtrado (`Entrada::de_ready`).
    pub ready: bool,
    /// Pelvis del jugador dibujado en el mundo (`Batalla::rival_pelvis` de la batalla del oponente).
    pub pelvis_jug: Option<[f32; 3]>,
    /// Altura del modelo del oponente (la pone el bucle principal: el Player 2 puede ser otro personaje) y la del
    /// jugador del último paso (BtlChar_GetSpacing suma las dos).
    pub altura: f32,
    alt_jug: f32,
    /// Pruebas del simulador: entrada fija en vez de la de la IA.
    pub prueba_entrada: Option<Entrada>,
    /// Las formas del personaje del rival (`chara` de cada una, en el orden del plantel), cuántas y en cuál está: lo
    /// que hace falta para sus cambios de forma (`formas::cambios_de`; lo pone el bucle principal con `poner_formas`), la luna del
    /// escenario y los demás de su equipo.
    charas: [u32; 8],
    n_formas: usize,
    forma: usize,
    pub luna: bool,
    pub socios: [crate::batalla::Socio; 5],
    /// Su equipo, para la IA, y lo que pulsa para elegir a quién llama (botones 25 y 26: −1 y 1).
    pub reserva: crate::ia::Reserva,
    pub elige: i8,
    /// Pasos que lleva R3 pulsado en el mando de la IA.
    r3: u32,
}

/// La vida que le da a un luchador una habilidad o un objeto (BtlMember_AddHealth).
fn curar(b: &mut Batalla, r: &mut Rival) {
    let v = core::mem::take(&mut b.cura);
    if v > 0 && !r.ko() {
        r.salud = (r.salud + v).min(r.salud_max);
    }
}

/// Lo que `atk` ve de las defensas de `def` ante sus técnicas; `r`: el cuerpo de `def`.
fn mirar_defensa(atk: &mut Batalla, def: &Batalla, r: &Rival) {
    let (fl, libre) = (r.st(), r.libre());
    atk.rival_libra = libre && fl & 0xB1 != 0 && (def.defensa.t106c > 0 || def.le_queda_esquiva(fl));
    atk.rival_carrera = def.ante_carrera(fl, libre, !r.golpeable() || r.sin_golpes, atk.rival_gigante, !r.por_la_espalda(atk.yaw));
}

/// Lo que hace falta de un personaje para describírselo a la IA: su kit, el radio de su cuerpo y las alturas de los dos modelos.
struct Ficha<'a> {
    kit: &'a [u8; KIT],
    kit_ia: Kit,
    radio: f32,
    alturas: [f32; 2],
}

impl Ficha<'_> {
    /// Un luchador para la IA (unidades del juego: posición × 10 y +Y hacia abajo) desde su batalla.
    fn luchador_batalla(&self, b: &Batalla, vida: i32, p: &Params) -> Luchador {
        let v = b.vista_ia(p);
        let mut l = self.luchador_base(b.pos, b.yaw, b.anim, b.altura_sobre_suelo(), b.altura);
        // (pose +0xE0, los flags del suelo que tiene debajo: encima del ring del Torneo)
        l.pose80 = b.cuerpo.suelo_flags & crate::torneo::RING != 0;
        l.accion = v.accion;
        // BtlCharApi_GetSpeed (btl_capi_a.c:480) es pose->speed, la velocidad que lleva (BtlMove_Advance), y no lo que se ha movido:
        // empujando al rival vale lo mismo aunque no avance. Con lo andado, BtlAiMove_IsNear no daba nunca por alcanzado un sitio al otro
        // lado del rival, y la CPU se quedaba delante de él repitiendo el paso adelante 0x1E sin fin
        l.rapidez = b.estado_traza().1 * 10.0;
        l.cerca = v.cerca;
        l.en_suelo = v.en_suelo;
        l.fijado = b.fijado;
        l.potenciado = b.potenciado;
        l.f98 = v.f98;
        l.ki = b.ki as i32;
        l.blast = b.blast;
        l.vida = vida;
        l.vida_max = p.vida_max;
        l.max_power = b.max_power;
        l.carga = v.carga;
        l.ataque_vivo = v.ataque_vivo;
        l.ataque_hecho = !v.ataque_vivo;
        l.marcas = v.marcas;
        l.kb_serie = v.kb_serie;
        l.kb_sitio = v.kb_sitio;
        l.kb_sitio_b = v.kb_sitio_b;
        l.t106c = b.defensa.t106c;
        l.t1070 = b.defensa.t1070;
        l.bloqueado = v.bloqueado;
        l.cambia_forma = v.cambia_forma;
        l.choques_b = b.choque.cuenta;
        l.choques_a = b.choque.poder;
        l.en_rayos = (0x130..=0x132).contains(&b.accion_choque());
        l.aviso = match b.aviso_abierto(p) {
            Some(AvisoTec::Direccion(d)) => 0x10 << d,
            Some(AvisoTec::Blast) => 4,
            _ => 0,
        };
        l.kb_limite = p.kb_limite;
        // BtlCharApi_IsMoveSlotActive y la carga de la técnica cargable (+0xE44, BtlCharApi_GetUnkE44B)
        l.hab_activa = [0, 1].map(|r| b.stats.ranura_activa(r) || b.puestas.activa(r));
        l.e44 = b.tec_carga;
        if let Some((r, prog)) = v.tecnica {
            // BtlSuper_* de la ranura (técnicas: +0x600 de c<pers>_param.bin, tablas de 3)
            let c = r.clamp(2, 4) - 2;
            let t = 0x600;
            let k = self.kit;
            l.tecnica = Some(Tecnica {
                clase: c as i32,
                tipo: k[t + 0x165 + c] as i8 as i32,
                flags: u32::from_le_bytes([k[t + 0xC + 4 * c], k[t + 0xD + 4 * c], k[t + 0xE + 4 * c],
                    k[t + 0xF + 4 * c]]),
                tipo_13e: k[t + 0x13E + c] as i8 as i32,
                progreso: prog,
            });
        }
        if let Some(r) = v.habilidad {
            // BtlSkill_GetUnk9E (habilidades: +0x880, tablas de 2)
            l.habilidad_tipo = self.kit[0x880 + 0x9E + r.min(1)] as i8 as i32;
        }
        l
    }

    /// Un luchador para la IA desde una máquina de reacciones (el oponente o el jugador mientras reaccionan).
    fn luchador_rival(&self, r: &Rival, p: &Params, altura: f32) -> Luchador {
        let mut l = self.luchador_base(r.pos, r.yaw, r.anim, r.altura_sobre_suelo(), altura);
        l.pose80 = r.cuerpo.suelo_flags & crate::torneo::RING != 0;
        l.rapidez = r.velocidad_traza().0 * 10.0;
        l.en_suelo = r.cuerpo.en_suelo || r.altura_sobre_suelo() <= 0.0;
        l.ki = r.ki as i32;
        l.blast = r.blast;
        l.vida = r.salud;
        l.vida_max = r.salud_max;
        l.fbe = r.accion == RAccion::SinKi;
        l.marcas = r.marcas_ia();
        l.ataque_hecho = true;
        l.kb_limite = p.kb_limite;
        l
    }

    /// Lo común a los dos: posición, rumbo, tamaños, flags de la animación y parámetros del personaje.
    fn luchador_base(&self, pos: [f32; 3], yaw: f32, anim: usize, alt: f32, altura: f32) -> Luchador {
        let k = self.kit;
        let u32_ = |o: usize| u32::from_le_bytes([k[o], k[o + 1], k[o + 2], k[o + 3]]);
        let pj = [pos[0] * 10.0, -pos[1] * 10.0, pos[2] * 10.0];
        let mut p84 = [0u8; 5];
        p84.copy_from_slice(&k[0x84..0x89]);
        let mut p8a = [0u8; 5];
        p8a.copy_from_slice(&k[0x8A..0x8F]);
        let mut p8f = [0u8; 9];
        p8f.copy_from_slice(&k[0x8F..0x98]);
        Luchador {
            anim,
            pos: pj,
            yaw,
            altura: altura * 10.0,
            radio: self.radio * 10.0,
            suelo_y: pj[1] + alt * 10.0,
            vida_max: crate::rival::SALUD_MAX,
            flags_anim: crate::anim::flags_anim(anim),
            habilidad_tipo: -1,
            param0: u16::from_le_bytes([k[0], k[1]]) as u32,
            param2: k[2] as i8 as i32,
            param_flags: u32_(0x10),
            param14: u32_(0x14),
            param18: u32_(0x18),
            param84: p84,
            param8a: p8a,
            param8f: p8f,
            kit: self.kit_ia,
            // BtlChar_GetSpacing(chr, 0): altura propia + la del rival + 30
            espacio_cerca: (self.alturas[0] + self.alturas[1] + 3.0) * 10.0,
            ..Luchador::default()
        }
    }
}

/// La marca 0x24 tambaleándose (BtlDecide_Main(0x840000), btl_act_h_b.c:2261): lo de `Cpu::detras_desde_tambaleo` menos el
/// botón. `b` y `r`: la batalla y las reacciones del que piensa; `otro`: la batalla del de enfrente.
#[inline(never)]
fn marca_detras(b: &Batalla, r: &Rival, otro: &Batalla, a: [f32; 3], c: [f32; 3], p: &Params) -> u64 {
    let v = [a[0] - c[0], a[1] - c[1], a[2] - c[2]];
    let cerca = crate::sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]) < b.altura + otro.altura + 3.0;
    let puede = r.accion == RAccion::Tambaleo && !r.ko() && p.flags2 & 8 != 0 && b.fijado && b.defensa.t1080 > 0
        && r.ki >= 20000.0 && otro.marca_85() && cerca;
    if puede { 0x2000_0000_0000 } else { 0 }
}

/// Las ranuras de transformación de la forma cargada para la IA (BtlCharApi_CanTransform / GetTransformCost /
/// PickTransformSlot): +0x98 destino, +0x9C coste y +0xAC ranura por defecto de `c<pers>_param.bin`
/// (BtlParam_GetSlotId / GetSlotCost / GetUnkAC, src/battle/btl_tech_a.c:1349..1393). Un destino es posible
/// (BattleSide_IsCharaUsable, src/battle/battle_load.c:2022) si es una de las formas del personaje.
fn formas_ia(b: &Batalla, pc: &Params) -> Formas {
    let c = &b.cambios;
    let mut f = Formas { defecto: c.defecto as i32, n: c.ranuras as i32, ..Formas::default() };
    for i in 0..4 {
        f.coste[i] = pc.tr_coste[i] as i32 * 100000;
        f.posible[i] = c.tr[i].is_some() && !b.historia;
    }
    for i in 0..3 {
        f.fu_coste[i] = pc.fu_coste[i] as i32 * 100000;
        f.fu_posible[i] = c.fu[i].is_some() && !b.historia;
    }
    f
}

/// El mando de la IA como `Entrada` de la batalla (BtlInput_BuildRecord con la entrada inyectada,
/// src/battle/btl_input.c:367): el stick se cuantiza a un byte y los bits de dirección lo llevan al extremo de su
/// eje (BtlInput_MergeStick); los botones pulsados salen del cambio respecto al cuadro anterior.
fn entrada_ia((b, x, y): (u32, f32, f32), antes: &mut u32, sel: &mut u32) -> Entrada {
    let byte = |v: f32| {
        let n = ((v * 0.5 + 0.5) * 254.0) as i32;
        n.clamp(0, 254) as f32 * (1.0 / 254.0) * 2.0 - 1.0
    };
    let (mut sx, mut sy) = (byte(x), byte(y));
    if b & 0xF0 != 0 {
        if b & 0x40 != 0 {
            sx = -1.0;
        }
        if b & 0x80 != 0 {
            sx = 1.0;
        }
        if b & 0x10 != 0 {
            sy = -1.0;
        }
        if b & 0x20 != 0 {
            sy = 1.0;
        }
    }
    // el stick suavizado se queda en el círculo unidad
    let l = crate::sqrt(sx * sx + sy * sy);
    if l > 1.0 {
        sx /= l;
        sy /= l;
    }
    let (p, soltado) = (b & !*antes, *antes & !b);
    *antes = b;
    // R3 soltado antes de 13 actualizaciones: transformarse; mantenido 12, fusionarse (BtlInput_TestAction 99..106)
    let r3 = *sel;
    *sel = if b & 0x2000 != 0 { r3 + 1 } else { 0 };
    Entrada {
        sx,
        sy,
        guardia: b & 1 != 0,
        dash: b & 2 != 0,
        blast: b & 4 != 0,
        blast_p: p & 4 != 0,
        rush: b & 8 != 0,
        carga: b & 0x200 != 0,
        subir: b & 0x800 != 0,
        bajar: b & 0x1000 != 0,
        transformar_p: soltado & 0x2000 != 0 && r3 < 26,
        fusion_p: *sel == 25,
        camara_p: false,
        relevo_p: p & 0x8000 != 0, // BTLB_L3R3
        // BTLB_RS_UP2 y RS_DOWN2 (0x2000000 y 0x4000000) son, en la entrada inyectada, copias de RS_UP y RS_DOWN, que es lo que
        // pone la IA (BtlAiPad_Set, especiales 1 y 2); sin copiarlos se quedaba eligiendo compañero sin poder llegar a él
        miembro: (p & 0x402_0000 != 0) as i8 - (p & 0x201_0000 != 0) as i8,
        fijar_p: p & 0x4000 != 0,
    }
}

/// La foto del combate para la IA de cualquiera de los dos (`ia::Mundo`): `b` es la batalla del que piensa, `otro` la de enfrente y `cuerpo`
/// dónde está él.
fn montar_mundo(mut yo: Luchador, mut rival: Luchador, b: &Batalla, otro: &Batalla, ant: [[f32; 3]; 2], cuerpo: [f32; 3],
    escenario: Option<u8>) -> Mundo {
    // BtlChar_GetSpacing(chr, 0): altura propia + la del rival + 30, cada uno con su modelo (en el combate espejo
    // eran la misma)
    yo.espacio_cerca = (b.altura + otro.altura + 3.0) * 10.0;
    rival.espacio_cerca = yo.espacio_cerca;
    rival.altura = otro.altura * 10.0; // GetHeight del otro (`luchador_base` pone la suya)
    for (l, a) in [(&mut yo, ant[0]), (&mut rival, ant[1])] {
        l.vel = [l.pos[0] - a[0], l.pos[1] - a[1], l.pos[2] - a[2]];
    }
    let mut disparos = [Disparo::default(); 4];
    for (d, q) in disparos.iter_mut().zip(otro.disparos_ia(cuerpo).iter()) {
        *d = Disparo { vivo: q.0, tecnica: q.1, normal: q.2, llega5: q.3, llega19: q.4, pasa: q.5 };
    }
    Mundo {
        yo,
        rival,
        estado: if b.pelea { 3 } else { 2 },
        tiempo_parado: b.tiempo_parado() || otro.tiempo_parado(),
        escenario_4_27: matches!(escenario, Some(4) | Some(27)),
        vista: 0,
        disparos,
        // BtlStage_GetRadius = radio interior + 100 (stg_a.c:269); el port lleva el radio interior menos el cuerpo
        radio_esc: (crate::batalla::radio_limite(b.radio_cuerpo()) + b.radio_cuerpo()) * 10.0 + 100.0,
        techo: -1.0e9,
        cam_yaw: b.cam.yaw(),
    }
}

/// The Z-Counter is a guard (BtlHit_ApplyGuard, result 8, btl_char_hit.c:296): it shakes like the others, with the second shake of the attack; the
/// defender's camera always, and the attacker's with the attack's flag 0x800.
#[inline(never)]
pub fn sacudida_del_z_counter(g: &Golpe, p: &Params, defiende: &mut crate::camara_juego::CamaraJuego, ataca: &mut crate::camara_juego::CamaraJuego) {
    if let Some(r) = p.registro(g.id) {
        let (f, t) = (r.sacudida_b as f32, r.sacudida_b_t as f32 * 0.1);
        defiende.temblor(f, t);
        if r.flags & 0x800 != 0 {
            ataca.temblor(f, t);
        }
    }
}

/// Los bytes del kit de `assets/c<chara>_param.bin` (sin el archivo, a cero).
fn leer_kit(chara: u32, kit: &mut [u8; KIT]) {
    use core::ffi::c_void;
    use psp::sys::{self, IoOpenFlags};
    let mut ruta = [0u8; 32];
    crate::modelo::ruta_txt(&mut ruta, chara, b"_param.bin");
    unsafe {
        let fd = crate::lector::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 >= 0 {
            crate::lector::leer(fd, kit.as_mut_ptr() as *mut c_void, KIT as u32);
            crate::lector::cerrar(fd);
        }
    }
}

/// Lo de «CPU Level» Hard y Extreme de `Cpu::defensor_cpu`, para cualquiera de los dos.
fn a_tiempo(mut d: crate::batalla::Defensor, ia: &mut Ia, g: &Golpe, p: &Params) -> crate::batalla::Defensor {
    let n = crate::ia::de_mas(crate::ia::nivel_cpu());
    if n > 0 && g.n_golpe == 0 && ia.tirada(crate::ia::A_TIEMPO[n]) {
        if p.registro(g.id).is_some_and(|r| r.flags & 1 != 0) {
            d.t1068 = d.t1068.max(2);
        } else {
            d.t1070 = d.t1070.max(1);
        }
    }
    d
}

/// La IA que lleva al luchador 1 (BTL_CONTROL_CPU en el lado 0): el duelo de consola contra consola y la demostración del título. La
/// batalla y las reacciones de ese lado son las del jugador de siempre (`Batalla` y `Cpu::jug`): esto solo pone su mando, como hace
/// BtlAiMgr_Update con cualquiera de los dos lados. El del lado 1 sigue en `Cpu`.
pub struct Piloto {
    ia: Ia,
    kit: [u8; KIT],
    kit_ia: Kit,
    pos_ant: [[f32; 3]; 2],
    salida: (u32, f32, f32),
    botones_ant: u32,
    r3: u32,
    /// Su equipo (lo pone el bucle principal en cada paso, como `Cpu::reserva`).
    pub reserva: crate::ia::Reserva,
}

/// Fuera de la pila de `psp_main_inner`.
static mut PILOTO: Option<Piloto> = None;

pub fn piloto() -> Option<&'static mut Piloto> {
    unsafe { (*(&raw mut PILOTO)).as_mut() }
}

/// Al luchador 1 lo lleva la IA (`si`) o el mando. Antes de `Piloto::empezar`.
#[inline(never)]
pub fn poner_piloto(si: bool) {
    unsafe {
        *(&raw mut PILOTO) = si.then(|| Piloto { ia: Ia::nueva(), kit: [0; KIT], kit_ia: Kit::default(), pos_ant: [[0.0; 3]; 2],
            salida: (0, 0.0, 0.0), botones_ant: 0, r3: 0, reserva: Default::default() })
    }
}

/// El azar de las dos IA, al empezar cada pelea: distinto en cada una y el mismo al ver su repetición.
#[inline(never)]
pub fn sembrar_ia(rival: &mut Cpu, s: u32) {
    rival.ia.sembrar(s.wrapping_mul(0xA24B_AED5));
    if let Some(p) = piloto() {
        p.ia.sembrar(s.wrapping_mul(0x9FB2_1C65));
    }
}

impl Piloto {
    /// AiThink_ResetSide del lado 0: al empezar y cada vez que cambia de personaje o de forma. `tipo`: su objeto de IA
    /// (BattleMember.aiType); `chara` y `pj`, los suyos; `cpu`, `riv` y `pc`, los de enfrente.
    #[inline(never)]
    pub fn empezar(&mut self, chara: u32, tipo: i32, jug: &Batalla, cpu: &Cpu, riv: &Rival, pj: &Params, pc: &Params) {
        leer_kit(chara, &mut self.kit);
        self.kit_ia = kit_de(&self.kit);
        let m = self.mundo(jug, cpu, riv, pj, pc);
        self.pos_ant = [m.yo.pos, m.rival.pos];
        // el tipo se lee de un sitio común a los dos lados (ia::TIPO)
        unsafe {
            let suyo = core::mem::replace(&mut *(&raw mut crate::ia::TIPO), tipo);
            self.ia.reiniciar(chara, &m);
            *(&raw mut crate::ia::TIPO) = suyo;
        }
        if !self.ia.lista() {
            crate::registro::linea(&[b"IA del luchador 1: sin assets/comun_ia.bin o c<pers>_ia.bin, se queda quieto"]);
        }
    }

    /// `Cpu::mundo` desde el otro lado.
    fn mundo(&self, jug: &Batalla, cpu: &Cpu, riv: &Rival, pj: &Params, pc: &Params) -> Mundo {
        let ficha = Ficha { kit: &self.kit, kit_ia: self.kit_ia, radio: jug.radio_cuerpo(), alturas: [jug.altura, cpu.b.altura] };
        let mut yo = if cpu.reaccionando {
            ficha.luchador_rival(&cpu.jug, pj, jug.altura)
        } else {
            ficha.luchador_batalla(jug, cpu.jug.salud, pj)
        };
        if cpu.reaccionando && cpu.controla {
            yo.marcas |= marca_detras(jug, &cpu.jug, &cpu.b, cpu.jug.pos, jug.pos, pj);
        }
        yo.formas = formas_ia(jug, pj);
        yo.reserva = self.reserva;
        let suya = cpu.ficha();
        let rival = if cpu.controla { suya.luchador_batalla(&cpu.b, riv.salud, pc) } else { suya.luchador_rival(riv, pc, cpu.altura) };
        montar_mundo(yo, rival, jug, &cpu.b, self.pos_ant, jug.pos, cpu.escenario)
    }

    /// Un paso de 60 Hz, antes de la batalla del luchador 1: piensa en los que empiezan una actualización de 30 Hz y, entre medias,
    /// mantiene el mando (`Cpu::pensar`). También en sus reacciones: de ahí sale lo que machaca para recuperarse.
    #[inline(never)]
    pub fn paso(&mut self, jug: &mut Batalla, cpu: &Cpu, riv: &Rival, pj: &Params, pc: &Params) -> Entrada {
        // como el oponente (`Cpu::preparar`): lo tiene fijado siempre, salvo cuando se lo quita el juego
        if !jug.perdido {
            jug.fijado = true;
        }
        if !jug.en_tick() {
            let m = self.mundo(jug, cpu, riv, pj, pc);
            self.pos_ant = [m.yo.pos, m.rival.pos];
            self.salida = self.ia.cuadro(&m);
        }
        entrada_ia(self.salida, &mut self.botones_ant, &mut self.r3)
    }

    fn defensor(&mut self, d: crate::batalla::Defensor, g: &Golpe, p: &Params) -> crate::batalla::Defensor {
        a_tiempo(d, &mut self.ia, g, p)
    }
}

impl Cpu {
    #[inline(never)]
    pub fn nuevo() -> Self {
        let mut b = Batalla::nuevo();
        b.cpu = true;
        Cpu {
            escenario: None,
            b,
            controla: true,
            jug: Rival::del_jugador(),
            reaccionando: false,
            desvio_a_tiempo: false,
            desvio_jugador: false, absorbido: false,
            ultima_esquiva: None,
            mando_cara_p: false,
            mando_cara_ant: false,
            mando_dir_p: 0,
            mando_dir_ant: 0,
            fijar_t: 255,
            acc_riv: RAccion::Neutral,
            n_riv: 0,
            n_b: 0,
            jug_ant: [0.0; 3],
            jug_quieto: false,
            ia: Ia::nueva(),
            salida: (0, 0.0, 0.0),
            botones_ant: 0,
            pos_ant: [[0.0; 3]; 2],
            kit: [0; KIT],
            kit_ia: Kit::default(),
            riv_cara_p: false,
            riv_cara_ant: false,
            riv_dir_p: 0,
            riv_dir_ant: 0,
            bloqueo: false,
            ready: false,
            pelvis_jug: None,
            altura: 1.9,
            alt_jug: 1.9,
            prueba_entrada: None,
            charas: [u32::MAX; 8],
            n_formas: 1,
            forma: 0,
            luna: false,
            socios: [None; 5],
            reserva: Default::default(),
            elige: 0,
            r3: 0,
        }
    }

    /// Las formas del personaje del rival (sus `chara` en el orden del plantel), la forma en que está y la altura de
    /// su modelo cargado (None: la deja). Sin llamarla, el oponente tiene una sola forma (no se transforma).
    pub fn poner_formas(&mut self, charas: &[u32], forma: usize, altura: Option<f32>) {
        self.charas = [u32::MAX; 8];
        for (c, &x) in self.charas.iter_mut().zip(charas) {
            *c = x;
        }
        self.n_formas = charas.len().clamp(1, 8);
        self.forma = forma.min(self.n_formas - 1);
        if let Some(a) = altura {
            self.altura = a;
            self.b.altura = a;
        }
    }

    /// Empieza el combate: la batalla del oponente donde está el rival y mirando al jugador, y la IA del personaje
    /// `chara` (AiThink_ResetSide). `pj` / `pc`: los parámetros del jugador y los del oponente (su forma).
    pub fn empezar(&mut self, riv: &mut Rival, jug: &Batalla, chara: u32, pj: &Params, pc: &Params) {
        // las formas del rival y la altura de su modelo siguen (las pone el bucle principal al cargarlo)
        let (altura, charas, n, forma) = (self.altura, self.charas, self.n_formas, self.forma);
        let (objetos, escenario) = (self.b.stats.objetos, self.escenario);
        *self = Cpu::nuevo();
        // el mapa se carga antes: sin esto la IA no sabía que peleaba en el Torneo
        self.escenario = escenario;
        // sus objetos Z (los acaba de poner el bucle principal): se perdían aquí y la CPU peleaba sin habilidades ni niveles
        self.b.quitar_puestas(objetos);
        self.altura = altura;
        self.alt_jug = jug.altura;
        self.poner_formas(&charas[..n], forma, None);
        let yaw = atan2(jug.pos[0] - riv.pos[0], jug.pos[2] - riv.pos[2]);
        self.b.retomar(riv.pos, yaw, false);
        self.b.ki = riv.ki;
        self.b.blast = riv.blast;
        (self.jug.salud, self.jug.salud_max) = (pj.vida_max, pj.vida_max);
        self.jug_ant = jug.pos;
        self.volcar(riv);
        self.leer_kit(chara);
        self.b.altura = altura;
        let m = self.mundo(jug, riv, pj, pc);
        self.pos_ant = [m.yo.pos, m.rival.pos];
        self.ia.reiniciar(chara, &m);
        if !self.ia.lista() {
            crate::registro::linea(&[b"IA del oponente: sin assets/comun_ia.bin o c<pers>_ia.bin, se queda quieto"]);
        }
    }

    /// El rival pasa a ser otro personaje (u otra forma: su transformación) a mitad de combate: los datos de IA y el
    /// kit del nuevo. Tras cargar el modelo de una forma nueva el juego reinicia la IA del lado (BtlAiMgr_ResetSide,
    /// src/battle/battle_load.c:471 -> AiThink_ResetSide, btl_ai_cond.c:2301, que borra todo su trabajo).
    pub fn recargar_ia(&mut self, chara: u32, jug: &Batalla, riv: &Rival, pj: &Params, pc: &Params) {
        self.leer_kit(chara);
        let m = self.mundo(jug, riv, pj, pc);
        self.ia.reiniciar(chara, &m);
    }

    fn leer_kit(&mut self, chara: u32) {
        leer_kit(chara, &mut self.kit);
        self.kit_ia = kit_de(&self.kit);
    }

    /// El jugador puede recibir golpes del oponente: no en la secuencia de una técnica de rush ni transformándose, ni
    /// con el flag 0x42 (`Batalla::intocable`, copiado en `jug`), ni en las reacciones que no son golpeables (víctima,
    /// agarrado).
    fn jugador_golpeable(&self, jug: &Batalla) -> bool {
        let golpeable = if self.b.en_cierre() { self.jug.golpeable_tecnica() } else { self.jug.golpeable() };
        !jug.en_secuencia() && !matches!(jug.accion, Accion::Transformacion | Accion::Relevo) && golpeable
            && !self.jug.sin_golpes
    }

    /// Copia del jugador libre en `jug` (posición, animación, guardia, vuelo y barras) para la prueba de la guardia y
    /// para que un golpe parta de su estado.
    fn copiar_jugador(&mut self, jug: &Batalla) {
        self.jug.luchar(jug.pos, jug.yaw, jug.anim, jug.f, jug.bucle, false, jug.accion == Accion::Guardia, jug.ki,
            jug.blast);
        if jug.accion == Accion::Guardia {
            self.jug.fijar_rumbo_guardia(jug.rumbo);
        }
        self.jug.flag_40 = jug.flag_40();
        self.jug.en_tecnica = jug.en_tecnica();
        self.jug.vuelo = jug.vuelo;
        self.jug.cuerpo = jug.cuerpo;
        self.jug.intocable = jug.intocable();
        self.jug.sin_golpes = jug.sin_golpes();
        // la longitud de su animación, como la del rival (el bucle principal la pone tras abrirla): la que mira el
        // primer paso de una reacción hasta que se abra la suya
        self.jug.largo = jug.largo;
    }

    /// Antes del paso de los luchadores: si el rival ya no está como lo dejó `volcar` (le ha dado un golpe, un ki
    /// blast o una técnica del jugador), la IA deja de moverlo.
    #[inline(never)]
    pub fn vigilar(&mut self, riv: &mut Rival) {
        // lo que la técnica del oponente le hace a él mismo: BtlMember_Damage (flags 0x42B: no mata) y 0xD9 al acabar
        let d = core::mem::take(&mut self.b.dano_propio);
        if d > 0 && self.controla {
            riv.salud = riv.salud.saturating_sub(d).max(1);
        }
        if core::mem::take(&mut self.b.cae) && self.controla && !riv.ko() {
            riv.caer_choque();
        }
        if core::mem::take(&mut self.b.rebota) && self.controla && !riv.ko() {
            riv.rebota_en_gigante();
        }
        curar(&mut self.b, riv);
        if !self.controla {
            return;
        }
        let sin_cambio = riv.accion == self.acc_riv && riv.cuenta_anim() == self.n_riv;
        if sin_cambio && riv.bloqueado && riv.accion == RAccion::Luchando && riv.anim == 0xF7 {
            // la guardia de la postura 0x67..0x69 (resultados 0, 6 y 7): BtlAct_Action67to69 no mira los flags 0x66 /
            // 0x67 de la guardia y sigue; con el 7, el flag 0x70 (su contraataque); con el 6, el blast que ganó
            if riv.contra {
                self.b.contra_70 = true;
            }
            self.b.blast = riv.blast;
            riv.bloqueado = false;
            return;
        }
        if let Some(v) = riv.parado_combo.take() {
            if sin_cambio {
                self.b.empujar_combo(v); // flag 0x40: el combo sigue
                riv.bloqueado = false;
                return;
            }
        }
        if !sin_cambio || riv.bloqueado {
            self.controla = false;
            riv.ajustar_agarre();
            riv.intocable = false;
            riv.sin_golpes = false;
        }
    }

    /// BtlParam_GetDamageTakenScale del jugador como defensor (su copia `jug` recibe los golpes del oponente).
    pub fn escala_dano_jugador(&mut self, e: f32, defensa: f32, r: f32) {
        self.jug.escala_dano = e;
        self.jug.escala_defensa = defensa;
        self.jug.escala_reaccion = r;
    }

    /// La dureza de los dos luchadores en este paso (`rival::dureza`) y la habilidad de Max Power 0x80 (los ki blasts
    /// les rebotan, BtlColl_TryDeflect). `pj`: los parámetros del jugador, `p`: los del oponente.
    #[inline(never)]
    pub fn poner_durezas(&mut self, jug: &mut Batalla, riv: &mut Rival, pj: &Params, p: &Params) {
        let (mj, mr) = (jug.potenciado, self.b.potenciado);
        for (r, b, d, a, md, ma) in [(&mut self.jug, &*jug, pj, p, mj, mr), (&mut *riv, &self.b, p, pj, mr, mj)] {
            let dura = b.puestas.dura > 0;
            r.dureza = crate::rival::dureza(d, md, dura, a, ma, false);
            r.dureza_kb = crate::rival::dureza(d, md, dura, a, ma, true);
            r.max_power = md; // en Max Power no paga ki (también al parar o aguantar un golpe sin reaccionar)
            r.firme = b.puestas.firme > 0;
            r.aguanta = r.firme || dura;
            r.drenando_ki = b.gasta_ki();
            (r.objetos, r.atacante) = (d.objetos, a.objetos);
        }
        (jug.rival_objetos, self.b.rival_objetos) = (p.objetos, pj.objetos);
        let mal = |p: &Params| p.objetos.maldad(p.maldad as f32 * 0.01);
        (jug.rival_maldad, self.b.rival_maldad) = (mal(p), mal(pj));
        (self.jug.sin_maldad, riv.sin_maldad) = (mal(pj) < 0.001, mal(p) < 0.001);
        self.jug.cuerpo_duro = pj.flags & 4 != 0;
        riv.cuerpo_duro = p.flags & 4 != 0;
        jug.rival_rebota = mr && p.flags3 & 0x80 != 0 && riv.libre();
        self.b.rival_rebota = mj && pj.flags3 & 0x80 != 0 && (!self.reaccionando || self.jug.libre());
    }

    /// Tras el paso de la máquina de reacciones del rival: libre otra vez (neutral, o quieto en la guardia 0xEF tras
    /// el retroceso) y con vida, la IA vuelve a moverlo desde donde está (desde el paso siguiente).
    pub fn recuperar(&mut self, riv: &mut Rival) {
        if self.controla || riv.ko() {
            return;
        }
        if riv.accion == RAccion::Neutral || riv.guardia_quieta() {
            // sigue la animación del rival, no la que tenía la batalla antes de la reacción
            self.b.conservar_pose(riv.anim, riv.f, riv.largo);
            self.b.retomar(riv.pos, riv.yaw, riv.accion == RAccion::Guardia);
            if riv.accion == RAccion::Guardia {
                self.b.rumbo = riv.rumbo_guardia();
            }
            self.b.seguir(riv.tomar_sigue());
            self.b.ki = riv.ki;
            self.b.blast = riv.blast;
            self.controla = true;
            self.volcar(riv);
        }
    }

    /// BtlAct_Request(0xF6): ha caído el del jugador y le queda alguien.
    pub fn relevar_jugador(&mut self, jug: &mut Batalla) {
        self.reaccionando = false;
        jug.empezar_relevo_ko(self.jug.pos, self.jug.yaw, self.jug.agua.hundido);
    }

    /// Lo mismo con el del oponente: su batalla vuelve a llevarlo.
    pub fn relevar(&mut self, riv: &mut Rival) {
        self.controla = true;
        self.b.empezar_relevo_ko(riv.pos, riv.yaw, riv.agua.hundido);
        self.volcar(riv);
    }

    /// BtlCtrl_SetPos y SetRot del guion: uno, de pie en ese sitio.
    pub fn colocar(&mut self, lado: usize, pos: [f32; 3], yaw: f32, jug: &mut Batalla, riv: &mut Rival) {
        if lado == 0 {
            self.reaccionando = false;
            jug.de_pie(pos, yaw);
        } else {
            self.controla = true;
            self.b.de_pie(pos, yaw);
            jug.opp = pos;
            self.volcar(riv);
        }
    }

    /// BtlChars_CheckRoundReset: los dos, libres y en su sitio del principio.
    pub fn volver_al_principio(&mut self, jug: &mut Batalla, riv: &mut Rival) {
        (self.reaccionando, self.controla) = (false, true);
        jug.volver_al_principio();
        self.b.volver_al_principio();
        jug.opp = self.b.pos;
        self.volcar(riv);
    }

    /// Lo que la batalla del oponente sabe del jugador (como `bat.opp` y `bat.rival_*` en main.rs).
    fn preparar(&mut self, jug: &Batalla, p: &Params) {
        if !self.reaccionando {
            self.copiar_jugador(jug);
        }
        self.alt_jug = jug.altura;
        // BtlColl_TryDodge: los disparos no tocan a un luchador quieto (BtlChar_IsFrozen)
        let golpeable = self.jugador_golpeable(jug) && !jug.congelado;
        let guarda = !self.reaccionando && self.jug.guarda_de_frente(self.b.rumbo_mov());
        let b = &mut self.b;
        // el objetivo fijado de la IA: siempre, salvo cuando lo quitó el juego (Batalla::perdido)
        if !b.perdido {
            b.fijado = true;
        }
        b.rival_oculto = !self.reaccionando && jug.se_pierde_de_vista();
        if !b.en_secuencia() {
            b.opp = jug.pos;
        }
        b.rival_golpeable = golpeable;
        b.rival_guardia = guarda;
        // el desvío 0x3C del jugador (flag 0x52) y los ki blasts cargados del jugador que le llegan
        b.rival_refleja = !self.reaccionando && jug.refleja();
        b.blast_cargado_llega = jug.blast_llega(b.pos, false, true, 5.0, false)
            || b.blast_llega(b.pos, false, true, 5.0, true);
        b.blast_llega_90 = jug.blast_llega(b.pos, true, true, 90.0, false)
            || b.blast_llega(b.pos, true, true, 90.0, true);
        b.tec_llega_90 = jug.tec_en_camino;
        b.rival_desvia = if self.reaccionando {
            jug.ventana_desvio() && self.jug.desvio_a_tiempo()
        } else {
            jug.desvia()
        };
        mirar_defensa(b, jug, &self.jug);
        b.cobrar_desvios(jug.desviados);
        b.rival_volando = self.reaccionando && self.jug.id_juego() == 0xD5;
        b.rival_alto = Some(jug.altura_sobre_suelo());
        b.opp_altura = Some(jug.altura);
        b.rival_evasiones = jug.evasiones; // BtlOpp_GetUnkD88
        b.rival_por_encima = jug.pasa_por_encima();
        b.rival_ko = self.jug.ko();
        b.rival_id = if self.reaccionando { self.jug.id_juego() } else { 0xB };
        // flag 0xB3: el paso de desvanecimiento del jugador salió de su combo (0x24 detrás de él)
        b.rival_85 = !self.reaccionando && jug.marca_85();
        b.rival_yaw = jug.yaw;
        b.rival_anim = jug.anim;
        // el jugador agarrado por el oponente (0xB8 / 0xBA / 0xBC): como `bat.rival_agarrado` en main.rs, el que lanza
        // pasa de 0x94 / 0x95 al lanzamiento 0x96 (BtlAct_Throw) al ver al rival con el flag 0x3F. Antes iba siempre a
        // false y el oponente nunca lanzaba (el jugador quedaba dentro de su cuerpo)
        b.rival_agarrado = self.reaccionando && self.jug.accion == RAccion::Agarrado;
        b.rival_pelvis = self.pelvis_jug;
        b.rival_pecho = Some(jug.nodo_mundo(0x11));
        b.rival_cabeza = Some(jug.nodo_mundo(0x2F));
        if !b.en_tick() {
            // (quieto en la anterior, su pose +0x30 / +0x40 es la de antes de pararse)
            // (el jugador ya ha dado el primer paso de esta: vale dónde la empezó, BtlChar_EndFrame)
            let ahora = if self.reaccionando { jug.pos } else { jug.al_empezar() };
            if !self.jug_quieto {
                b.rival_vel = crate::batalla::por_paso(ahora, self.jug_ant);
                // (la reacción del jugador no lleva aparte lo que mueve su acción)
                b.rival_propio = if self.reaccionando { b.rival_vel.map(|x| x * 2.0) } else { jug.propio() };
            }
            self.jug_ant = ahora;
            b.opp_ini = ahora;
            self.jug_quieto = jug.congelado;
        }
        // la altura de su propio modelo (la pone el bucle principal)
        b.altura = self.altura;
        // a dónde puede cambiar desde la forma actual, con SUS parámetros: sus transformaciones y fusiones son las de `Batalla`
        // con la entrada de la IA (acciones 0x58 y 0x59)
        b.rival_tecnica = jug.en_tecnica();
        b.cambios = crate::batalla::cambios_de(p, &self.charas[..self.n_formas], self.luna, &self.socios);
        // sus stocks de Blast (los de su forma, como `bat.blast_max` del jugador en el bucle principal)
        b.blast_max = if b.blast_tope > 0 { b.blast_tope } else { p.stocks * 100000 };
        b.blast = b.blast.min(b.blast_max);
        // (el evento de disparo de su animación, `b.disparo`, lo pone el bucle principal al abrirla, como el del
        // jugador; sin efectos propios sus ki blasts vuelan sin efecto y se dibujan con el sustituto)
    }

    fn ficha(&self) -> Ficha<'_> {
        Ficha { kit: &self.kit, kit_ia: self.kit_ia, radio: self.b.radio_cuerpo(), alturas: [self.altura, self.alt_jug] }
    }

    /// La foto del combate para la IA del oponente (`ia::Mundo`).
    fn mundo(&self, jug: &Batalla, riv: &Rival, pj: &Params, pc: &Params) -> Mundo {
        let ficha = self.ficha();
        let mut yo = if self.controla { ficha.luchador_batalla(&self.b, riv.salud, pc) } else { ficha.luchador_rival(riv, pc, self.altura) };
        if !self.controla && !self.reaccionando {
            yo.marcas |= marca_detras(&self.b, riv, jug, riv.pos, jug.pos, pc);
        }
        yo.formas = formas_ia(&self.b, pc);
        yo.reserva = self.reserva;
        let rival = if self.reaccionando {
            ficha.luchador_rival(&self.jug, pj, self.alt_jug)
        } else {
            ficha.luchador_batalla(jug, self.jug.salud, pj)
        };
        montar_mundo(yo, rival, &self.b, jug, self.pos_ant, if self.controla { self.b.pos } else { riv.pos }, self.escenario)
    }

    /// Un cuadro de la IA (BtlAiMgr_Update) en los pasos de 60 Hz en que la batalla del oponente hace su actualización
    /// de 30 Hz (el cuadro del juego); entre medias se mantiene el mando del anterior.
    fn pensar(&mut self, jug: &Batalla, riv: &Rival, pj: &Params, pc: &Params) {
        if self.b.tick() {
            return; // este paso no es una actualización (`tick` cambia al avanzar)
        }
        let m = self.mundo(jug, riv, pj, pc);
        self.pos_ant = [m.yo.pos, m.rival.pos];
        self.salida = self.ia.cuadro(&m);
    }

    /// Paso de 60 Hz del oponente mientras la IA lo controla: entrada, animación y `Batalla::paso`. Después el bucle
    /// principal abre su animación (largo, eventos de golpe, raíz, como las del jugador), lo choca con el escenario y
    /// llama a `volcar`. Devuelve el evento de este paso (sus golpes al jugador).
    /// `contacto`: la prueba de los volúmenes de su golpe con el cuerpo del jugador (main.rs), tras avanzar la animación.
    pub fn paso(&mut self, jug: &Batalla, riv: &Rival, pj: &Params, p: &Params, contacto: &mut dyn FnMut(&mut Batalla))
                -> Option<Evento> {
        self.b.poner_fase(jug.tick());
        self.preparar(jug, p);
        self.pensar(jug, riv, pj, p);
        let e = entrada_ia(self.salida, &mut self.botones_ant, &mut self.r3);
        self.elige = e.miembro;
        // BATTLE_FLAG_DEMO (la espera antes del Ready): la IA corre (estado Ready) pero la entrada llega neutra
        let e = if self.bloqueo { Entrada::default() } else if self.ready { e.de_ready() } else { e };
        let e = self.prueba_entrada.unwrap_or(e);
        self.b.avanzar_anim(p);
        contacto(&mut self.b);
        self.b.paso(&e, p);
        self.b.evento.take()
    }

    /// El jugador pierde un choque (0x176 acabada -> 0xD5, btl_act_e.c:1430 / 1610): sale volando con la máquina de
    /// reacciones del jugador (`jug`), como tras un golpe.
    pub fn jugador_pierde_choque(&mut self, jug: &mut Batalla) {
        self.copiar_jugador(jug);
        self.jug.salir_volando_choque(jug.rumbo);
        self.empezar_reaccion(jug);
    }

    /// El jugador perdió un choque de rayos (0x104 acabada -> 0xD9, btl_act_f.c:3127).
    pub fn jugador_pierde_rayos(&mut self, jug: &mut Batalla) {
        self.copiar_jugador(jug);
        self.jug.caer_choque();
        self.empezar_reaccion(jug);
    }

    /// Copia el oponente al rival (lo que se dibuja y lo que golpea el jugador).
    pub fn volcar(&mut self, riv: &mut Rival) {
        let n = self.b.cuenta_anim();
        let guardia = self.b.accion == Accion::Guardia;
        riv.poner_fase(self.b.tick());
        riv.luchar(self.b.pos, self.b.yaw, self.b.anim, self.b.f, self.b.bucle, n != self.n_b, guardia, self.b.ki,
            self.b.blast);
        if guardia {
            riv.fijar_rumbo_guardia(self.b.rumbo);
        }
        riv.flag_40 = self.b.flag_40();
        riv.en_tecnica = self.b.en_tecnica();
        riv.vuelo = self.b.vuelo;
        riv.largo = self.b.largo;
        // BtlActChange_SetFlags (src/battle/btl_act_h_b.c:516): la transformación levanta los flags 0x42..0x46 en
        // cada cuadro (no se le puede golpear), como la del jugador (`jugador_golpeable`)
        riv.intocable = self.b.intocable() || matches!(self.b.accion, Accion::Transformacion | Accion::Relevo);
        riv.sin_golpes = self.b.sin_golpes();
        self.n_b = n;
        self.acc_riv = riv.accion;
        self.n_riv = riv.cuenta_anim();
    }

    /// Un golpe del oponente al jugador (BtlHit_ApplyHit / BtlHit_ApplyGuard con el jugador de defensor): la reacción
    /// o la guardia de `rival::Rival::recibir` sobre la copia del jugador; lo que gana el atacante, como el jugador en
    /// main.rs. Devuelve el daño.
    /// `pj`: los parámetros del jugador (defensor), `p`: los del oponente (sus registros de ataque).
    #[inline(never)]
    pub fn golpear_jugador(&mut self, g: &Golpe, jug: &mut Batalla, pj: &Params, p: &Params) -> i32 {
        // BtlHit_TestHit con el jugador de defensor: la esquiva (BtlHit_CheckDodge, con sus ventanas y su mando) y la
        // armadura (BtlHit_CheckArmor) antes de la guardia; las dos dejan el golpe sin efecto (held flag 0x5C)
        let d = jug.defensor(jug.cuadro());
        let d = if jug.piloto { piloto().map_or(d, |x| x.defensor(d, g, p)) } else { d };
        if let Some(r) = self.jug.esquiva(g, p, pj, &d) {
            if r != Esquiva::AgarreFallido {
                self.sacar_de_la_reaccion(jug);
            }
            jug.esquivar(r);
            self.b.golpe_esquivado(r, g.n_golpe);
            self.ultima_esquiva = Some(r);
            self.jug.anotar_esquiva(r);
            if r == Esquiva::ZCounter {
                self.jug.pide_parada = Some(crate::parada::GUARDIA_A_TIEMPO); // resultado 8
                sacudida_del_z_counter(g, p, &mut jug.cam, &mut self.b.cam);
            }
            return 0;
        }
        if self.jug.armadura(g, p) {
            self.jug.efecto_golpe = None;
            self.b.golpe_sin_efecto();
            return 0;
        }
        let (a, n) = (self.jug.accion, self.jug.cuenta_anim());
        let postura = !self.reaccionando && jug.accion == Accion::Postura67 && self.jug.anim == 0xF7;
        self.jug.yaw_jugador = self.b.yaw;
        let d = self.jug.recibir(g, p);
        if !self.jug.bloqueado {
            if let Some(r) = p.registro(g.id) {
                self.b.ganar_por_golpe(&r);
            }
        } else if self.jug.resultado_guardia == 5 {
            self.b.medidor = (self.b.medidor + 50000).min(100000);
        }
        self.sacudir_jugador(jug);
        // flag 0x7F: la reacción 49 (arrastrado 0xBF) fuerza al oponente a 0xBE
        if self.jug.arrastre {
            self.jug.arrastre = false;
            self.b.empezar_arrastre();
        }
        if self.jug.repele {
            self.b.repelido();
        }
        if self.jug.bloqueado {
            self.b.golpe_parado();
        }
        if !self.jug.bloqueado {
            jug.golpeado = true; // unkFB0 != 1: la reacción cierra su ventana de esquiva
        }
        let sin_cambio = self.jug.accion == a && self.jug.cuenta_anim() == n;
        if let Some(v) = self.jug.parado_combo.take() {
            jug.empujar_combo(v); // flag 0x40: el combo del jugador sigue
            return d;
        }
        if postura && sin_cambio && self.jug.bloqueado {
            // la guardia de la postura del jugador (resultados 0, 6 y 7): la postura sigue; con el 7, su contraataque
            // (flag 0x70); con el 6, el blast que ganó
            if self.jug.contra {
                jug.contra_70 = true;
            }
            jug.blast = self.jug.blast;
        } else if !sin_cambio || self.jug.bloqueado {
            self.empezar_reaccion(jug);
        }
        d
    }

    /// El oponente con IA esquivó un golpe del jugador (BtlHit_CheckDodge en main.rs): si reaccionaba (la esquiva sale
    /// también de una reacción), la IA lo vuelve a mover desde donde está; la acción forzada entra en su siguiente
    /// paso.
    pub fn esquivar(&mut self, r: Esquiva, riv: &mut Rival) {
        if r == Esquiva::AgarreFallido {
            return; // solo afecta al que agarra
        }
        self.volver_a_mover(riv);
        self.b.esquivar(r);
    }

    /// El oponente se libra del golpe de una técnica (`Batalla::librarse`), también desde una reacción.
    #[inline(never)]
    pub fn librar_oponente(&mut self, a_tiempo: Option<bool>, carrera: bool, ranura: usize, riv: &mut Rival) {
        self.volver_a_mover(riv);
        let a_tiempo = a_tiempo.unwrap_or(self.b.defensa.t106c > 0);
        self.b.librarse(a_tiempo, carrera, ranura);
    }

    /// Lo mismo, el jugador.
    #[inline(never)]
    pub fn librar_jugador(&mut self, a_tiempo: Option<bool>, carrera: bool, ranura: usize, jug: &mut Batalla) {
        self.sacar_de_la_reaccion(jug);
        let a_tiempo = a_tiempo.unwrap_or(jug.defensa.t106c > 0);
        jug.librarse(a_tiempo, carrera, ranura);
    }

    /// El jugador vuelve a su batalla desde una reacción (flags de animación 0x10).
    fn sacar_de_la_reaccion(&mut self, jug: &mut Batalla) {
        if self.reaccionando {
            self.reaccionando = false;
            jug.retomar(self.jug.pos, self.jug.rumbo_al_salir(), false);
            jug.conservar_pose(self.jug.anim, self.jug.f, self.jug.largo);
        }
    }

    /// La Ultimate que acaba de darle lo remata (`Tec::remata`): sale de la reacción a la 0x104.
    pub fn rematar_jugador(&mut self, jug: &mut Batalla) {
        self.sacar_de_la_reaccion(jug);
        jug.rematar();
    }

    /// Lo mismo, el oponente.
    pub fn rematar_oponente(&mut self, riv: &mut Rival) {
        self.controla = false;
        self.volver_a_mover(riv);
        self.b.rematar();
    }

    /// El que atrapaba al jugador con una carrera, y al revés: se sueltan (flags 0x79 y 0x7A de BtlHit_CheckRush).
    pub fn suelta_jugador(&mut self, jug: &mut Batalla) {
        self.sacar_de_la_reaccion(jug);
        jug.esquivar(Esquiva::AgarreRoto);
    }

    fn volver_a_mover(&mut self, riv: &mut Rival) {
        if !self.controla {
            self.b.retomar(riv.pos, riv.rumbo_al_salir(), false);
            self.b.conservar_pose(riv.anim, riv.f, riv.largo);
            self.b.ki = riv.ki;
            self.b.blast = riv.blast;
            self.controla = true;
            riv.intocable = false;
            riv.sin_golpes = false;
            // the reaction ends here: without this, the next step still saw the rival in it (`sin_cambio`), gave it back the control, and the counter
            // or the vanish only came out when the whole stagger had been played (from 8 to 11 updates late)
            self.volcar(riv);
        }
    }

    /// Con la IA sin controlar al oponente (reacciona), su batalla no da pasos, pero la IA sigue corriendo como en el
    /// juego (BtlAiMgr_Update no mira el estado del luchador): su mando va a las ventanas de defensa
    /// (`Batalla::solo_defensa`) y a la máquina de reacciones del rival (machacar botones para recuperarse). Antes de
    /// `Rival::paso`.
    #[inline(never)]
    pub fn defensa_sin_control(&mut self, jug: &Batalla, riv: &mut Rival, pj: &Params, p: &Params) {
        if self.controla {
            return;
        }
        self.b.poner_fase(jug.fase_de_este_paso());
        riv.poner_fase(jug.fase_de_este_paso());
        self.desvio_a_tiempo |= self.b.cobrar_desvios(jug.desviados);
        self.pensar(jug, riv, pj, p);
        let e = entrada_ia(self.salida, &mut self.botones_ant, &mut self.r3);
        let e = if self.bloqueo { Entrada::default() } else if self.ready { e.de_ready() } else { e };
        let e = self.prueba_entrada.unwrap_or(e);
        if riv.congelado {
            // BtlInput_Sample no corre: al soltarse compara con el último mando que leyó
            self.b.solo_defensa(&e, p);
            return;
        }
        // el mando para la máquina de reacciones: BTLB_ANY_FACE de la entrada inyectada es la copia de GUARD
        // (BtlInput_BuildRecord), y las direcciones como las del jugador en `paso_reaccion`
        // (con el mando de un guion de prueba, cualquiera de los cuatro, como el del jugador)
        let cara = e.guardia || (self.prueba_entrada.is_some() && (e.rush || e.blast || e.dash));
        self.riv_cara_p |= cara && !self.riv_cara_ant;
        self.riv_cara_ant = cara;
        let dir_h = if e.sx < -0.5 { MANDO_IZQ } else { 0 } | if e.sx > 0.5 { MANDO_DER } else { 0 }
            | if e.sy < -0.5 { MANDO_ARRIBA } else { 0 } | if e.sy > 0.5 { MANDO_ABAJO } else { 0 };
        self.riv_dir_p |= dir_h & !self.riv_dir_ant;
        self.riv_dir_ant = dir_h;
        riv.max_power = self.b.potenciado;
        riv.guardia = e.guardia;
        riv.mando = MandoVictima { cara_p: self.riv_cara_p, dir_p: self.riv_dir_p, dir_h };
        if riv.tick_siguiente() {
            self.riv_cara_p = false;
            self.riv_dir_p = 0;
        }
        self.b.solo_defensa(&e, p);
        // (al empezar la actualización: si el ki blast llegó en el primer paso, a 30 FPS, sigue en su reacción el segundo)
        if self.desvio_a_tiempo && !jug.en_tick() && core::mem::take(&mut self.desvio_a_tiempo) && !riv.ko() {
            // desvío a tiempo (flag 0x6B): de la reacción a la 0x3B en la actualización siguiente
            self.b.retomar(riv.pos, riv.yaw, false);
            self.b.ki = riv.ki;
            // (la absorción a tiempo no da Blast: BtlColl_TryAbsorb)
            let gana = if self.b.ventana_absorcion() { 0 } else { 5000 };
            self.b.blast = (riv.blast + gana).min(self.b.blast_max);
            self.b.forzar_desvio();
            self.controla = true;
            self.volcar(riv);
            return;
        }
        self.detras_desde_tambaleo(jug, riv, p);
    }

    /// BtlAct_HitStaggerHandler (0xBD, 0xC0..0xCA, src/battle/btl_act_a.c:2688) decide con BtlDecide_Main(0x840000):
    /// la 0x24 sale también tambaleándose. Con flags2 & 8 la ventana +0x1080 vale −15 justo en la actualización en que
    /// pulsa GUARD con el objetivo fijado (`solo_defensa` acaba de ponerla) y `t1080_ant` es la de antes: pulsado ahora
    /// con la ventana abierta. Además: cerca (flag 0x13, la distancia de `Batalla::paso`), ki para 20000 y el flag 0xB3
    /// (el paso de desvanecimiento del jugador salió de su combo). La batalla del oponente retoma al rival y la 0x24
    /// entra en la actualización siguiente (medido en PCSX2: t16/05..07, t17/07..08).
    fn detras_desde_tambaleo(&mut self, jug: &Batalla, riv: &mut Rival, p: &Params) {
        let d = self.b.defensa;
        if riv.accion != RAccion::Tambaleo || riv.ko() || p.flags2 & 8 == 0 || !self.b.fijado || d.t1080 != -15
            || d.t1080_ant <= 0 || riv.ki < 20000.0 || !jug.marca_85()
        {
            return;
        }
        let v = [jug.pos[0] - riv.pos[0], jug.pos[1] - riv.pos[1], jug.pos[2] - riv.pos[2]];
        let d3 = crate::sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
        if d3 >= self.b.altura + jug.altura + 3.0 {
            return;
        }
        self.b.retomar(riv.pos, riv.yaw, false);
        self.b.ki = riv.ki;
        self.b.blast = riv.blast;
        self.b.forzar_detras();
        self.controla = true;
        self.volcar(riv);
    }

    /// Lo que la batalla del jugador sabe de los disparos del oponente (antes de `Batalla::paso` del jugador): sus ki
    /// blasts cargados que le llegan (BtlMove_IsBlastIncoming(0, 1, 0, 5), para el desvío 0x3C) y si el oponente está
    /// en su desvío (flag 0x52: los ki blasts del jugador le llegan devueltos).
    pub fn preparar_jugador(&mut self, jug: &mut Batalla, riv: &Rival) {
        // lo que la técnica del jugador le hace a él mismo: BtlMember_Damage (flags 0x42B: no mata) y 0xD9 al acabar
        let d = core::mem::take(&mut jug.dano_propio);
        if d > 0 {
            self.jug.salud = self.jug.salud.saturating_sub(d).max(1);
        }
        if core::mem::take(&mut jug.cae) && !self.reaccionando && !self.jug.ko() {
            self.jugador_pierde_rayos(jug);
        }
        if core::mem::take(&mut jug.rebota) && !self.reaccionando && !self.jug.ko() {
            self.copiar_jugador(jug);
            self.jug.rebota_en_gigante();
            self.empezar_reaccion(jug);
        }
        curar(jug, &mut self.jug);
        if !self.reaccionando {
            self.copiar_jugador(jug);
        }
        mirar_defensa(jug, &self.b, riv);
        jug.blast_cargado_llega = self.b.blast_llega(jug.pos, false, true, 5.0, false)
            || jug.blast_llega(jug.pos, false, true, 5.0, true);
        jug.blast_llega_90 = self.b.blast_llega(jug.pos, true, true, 90.0, false)
            || jug.blast_llega(jug.pos, true, true, 90.0, true);
        jug.tec_llega_90 = self.b.tec_en_camino;
        jug.rival_desvia = if self.controla {
            self.b.desvia()
        } else {
            self.b.ventana_desvio() && riv.desvio_a_tiempo()
        };
        self.desvio_jugador |= jug.cobrar_desvios(self.b.desviados) && self.reaccionando;
        if self.desvio_jugador && !jug.en_tick() && core::mem::take(&mut self.desvio_jugador) && self.reaccionando
            && !self.jug.ko()
        {
            // desvío a tiempo (flag 0x6B): de la reacción a la 0x3B en la actualización siguiente
            self.reaccionando = false;
            jug.retomar(jug.pos, self.jug.yaw, false);
            jug.conservar_pose(self.jug.anim, self.jug.f, self.jug.largo);
            jug.forzar_desvio();
        }
        jug.rival_refleja = self.controla && self.b.refleja();
        jug.rival_oculto = self.controla && self.b.se_pierde_de_vista();
        jug.rival_evasiones = if self.controla { self.b.evasiones } else { 0 };
        jug.rival_por_encima = self.controla && self.b.pasa_por_encima();
    }

    /// La sacudida que pidió lo que recibió el jugador (ChrCam_AddShake(def, …), btl_char_hit.c:301 y 1274): su cámara
    /// siempre; la del oponente, con el flag 0x800 del ataque. Antes se tiraba.
    fn sacudir_jugador(&mut self, jug: &mut Batalla) {
        if let Some((f, t)) = self.jug.temblor.take() {
            jug.cam.temblor(f, t);
            if self.jug.temblor_dos {
                self.b.cam.temblor(f, t);
            }
        }
    }

    /// La batalla de la CPU como defensor (`esquiva`). «CPU Level» Hard y Extreme (no son del juego): parte de las veces
    /// acierta a tiempo el botón, como un jugador bueno: abre la ventana del desvanecimiento (+0x1068) ante los golpes
    /// que la admiten (flag 1) y la del Z Counter (+0x1070) ante los demás. Lo que se puede hacer lo deciden las reglas
    /// de siempre (libre, animación, ki, primer golpe).
    #[inline(never)]
    pub fn defensor_cpu(&mut self, g: &Golpe, p: &Params, cuadro: u32) -> crate::batalla::Defensor {
        a_tiempo(self.b.defensor(cuadro), &mut self.ia, g, p)
    }

    /// Un ki blast del oponente alcanza al jugador (BtlColl_HitByBlast con el jugador de defensor): la reacción o la
    /// guardia de `rival::Rival::impacto_ki` sobre la copia del jugador (`k`: tipo del ki blast, su registro de golpe).
    pub fn impacto_jugador(&mut self, d: i32, yaw: f32, k: u8, jug: &mut Batalla, p: &Params) {
        // BtlColl_TryAbsorb antes que el golpe: el jugador en su 0x3D se come el ki blast
        if !self.reaccionando && jug.absorber_kiblast(p, k, yaw) {
            self.absorbido = true;
            return;
        }
        if self.reaccionando && jug.ventana_absorcion() && self.jug.absorbe_a_tiempo(p, k, yaw) {
            jug.efe.come = true;
            self.desvio_jugador = true; // flag 0x6B: 0x3D en la actualización siguiente
            self.absorbido = true;
            return;
        }
        let (a, n) = (self.jug.accion, self.jug.cuenta_anim());
        self.jug.impacto_ki(&p.kb_golpe_de(k), d, yaw);
        self.sacudir_jugador(jug);
        if self.jug.accion != a || self.jug.cuenta_anim() != n || self.jug.bloqueado {
            self.empezar_reaccion(jug);
        }
    }

    /// Un golpe de una técnica del oponente (Blast 2 / Ultimate de disparo o rayo: `Evento::ImpactoTec` de su batalla)
    /// al jugador: la misma `Rival::impacto_tecnica` que recibe el rival de las técnicas del jugador (BtlHit_ApplyHit
    /// con el registro de la técnica, BtlSuper_GetHitCount golpes a la vez). Devuelve el daño aplicado.
    #[allow(clippy::too_many_arguments)]
    pub fn impacto_tecnica_jugador(&mut self, r: u8, d: i32, dg: i32, yaw: f32, veces: u8, fuerte: bool,
        jug: &mut Batalla, p: &Params) -> i32 {
        let t = p.tec[(r as usize).clamp(2, 4) - 2];
        let veces = if veces == 0 { t.golpes } else { veces as i32 };
        if r >= 2 && !self.reaccionando && jug.absorber_tecnica(&t, yaw, veces) {
            self.absorbido = true;
            return 0;
        }
        let (a, n) = (self.jug.accion, self.jug.cuenta_anim());
        let aplicado = if r < 2 {
            self.jug.impacto_habilidad(&p.hab[r as usize], yaw)
        } else {
            self.jug.impacto_tecnica(&t, d, dg, yaw, veces, fuerte)
        };
        self.sacudir_jugador(jug);
        if self.jug.accion != a || self.jug.cuenta_anim() != n || self.jug.bloqueado {
            self.empezar_reaccion(jug);
        }
        aplicado
    }

    /// El jugador recibe un ki blast suyo que le desviaron o le devolvieron (`Batalla::devuelto`).
    #[inline(never)]
    pub fn devuelto_al_jugador(&mut self, (k, partes, yaw): (u8, u8, f32), jug: &mut Batalla, p: &Params) {
        if !self.reaccionando {
            self.copiar_jugador(jug);
        }
        self.impacto_jugador(p.dano_kb(k) / partes.max(1) as i32, yaw, k, jug, p);
    }

    /// Lo mismo, el oponente (`pj`: los parámetros del jugador, el nuevo dueño). Devuelve si le da (ni parado ni absorbido).
    #[inline(never)]
    pub fn devuelto_al_oponente(&mut self, (k, partes, yaw): (u8, u8, f32), riv: &mut Rival, pj: &Params) -> bool {
        if self.absorbe_oponente(k, yaw, riv, pj) {
            return false;
        }
        riv.impacto_ki(&pj.kb_golpe_de(k), pj.dano_kb(k) / partes.max(1) as i32, yaw);
        !riv.bloqueado
    }

    /// BtlColl_TryAbsorb del oponente con IA ante un ki blast (`pj`: la tabla de quien lo tiró): en la 0x3D, o a tiempo
    /// desde una reacción (flag 0x41 y la ventana +0x1074: flag 0x6B, 0x3D en la actualización siguiente).
    #[inline(never)]
    pub fn absorbe_oponente(&mut self, k: u8, yaw: f32, riv: &mut Rival, pj: &Params) -> bool {
        if self.controla {
            return self.b.absorber_kiblast(pj, k, yaw);
        }
        let si = self.b.ventana_absorcion() && riv.absorbe_a_tiempo(pj, k, yaw);
        self.desvio_a_tiempo |= si;
        self.b.efe.come |= si;
        si
    }

    /// Lo mismo ante una técnica del jugador: solo en la 0x3D.
    #[inline(never)]
    pub fn absorbe_tecnica_oponente(&mut self, t: &Tec, yaw: f32, veces: i32) -> bool {
        self.controla && self.b.absorber_tecnica(t, yaw, veces)
    }

    /// Los dos luchadores como blanco de sus propios ki blasts (`Batalla::propio`), sin la pose: la ponen las esferas
    /// del bucle principal.
    #[inline(never)]
    pub fn poner_propios(&mut self, jug: &mut Batalla, riv: &Rival) {
        self.b.propio.donde = (!self.controla).then_some(riv.pos);
        jug.rival_anim = riv.anim;
        if jug.hay_ajenos() {
            if !self.reaccionando {
                self.copiar_jugador(jug);
            }
            let golpeable = self.jugador_golpeable(jug) && !jug.congelado;
            let pecho = jug.nodo_mundo(0x11);
            let q = &mut jug.propio;
            (q.pos, q.yaw, q.anim, q.pecho, q.n) = (jug.pos, jug.yaw, jug.anim, pecho, 0);
            (q.golpeable, q.rebota) = (golpeable, self.b.rival_rebota);
            q.desvia = !self.reaccionando && jug.accion == Accion::Desviar3B;
            q.refleja = !self.reaccionando && jug.accion == Accion::Desviar3C;
        }
        if self.b.hay_ajenos() {
            let (desvia, refleja) = (self.controla && self.b.desvia(), self.controla && self.b.refleja());
            let q = &mut self.b.propio;
            (q.pos, q.yaw, q.anim, q.n) = (riv.pos, riv.yaw, riv.anim, 0);
            q.pecho = [riv.pos[0], riv.pos[1] + 0.9, riv.pos[2]];
            q.golpeable = riv.golpeable() && !riv.sin_golpes && !riv.congelado;
            (q.rebota, q.desvia, q.refleja) = (jug.rival_rebota, desvia, refleja);
        }
    }

    /// Los dos como blancos al acabar una actualización (posición, si los pueden golpear, desvíos), para la pasada de
    /// golpes de los efectos (EftDet_FighterPass va detrás de los movimientos de los dos).
    #[inline(never)]
    pub fn refrescar_blancos(&mut self, jug: &mut Batalla, riv: &Rival, agresivo: bool) {
        let golpeable = if jug.en_cierre() { riv.golpeable_tecnica() } else { riv.golpeable() };
        if !jug.en_secuencia() {
            jug.opp = riv.pos;
        }
        jug.rival_golpeable = golpeable && !riv.sin_golpes && !riv.congelado;
        (jug.rival_yaw, jug.rival_anim) = (riv.yaw, riv.anim);
        if !agresivo {
            return;
        }
        jug.rival_desvia =
            if self.controla { self.b.desvia() } else { self.b.ventana_desvio() && riv.desvio_a_tiempo() };
        jug.rival_refleja = self.controla && self.b.refleja();
        if !self.reaccionando {
            self.copiar_jugador(jug);
        }
        mirar_defensa(jug, &self.b, riv);
        mirar_defensa(&mut self.b, jug, &self.jug);
        let golpeable = self.jugador_golpeable(jug) && !jug.congelado;
        let b = &mut self.b;
        if !b.en_secuencia() {
            b.opp = jug.pos;
        }
        b.rival_golpeable = golpeable;
        (b.rival_yaw, b.rival_anim) = (jug.yaw, jug.anim);
        b.rival_refleja = !self.reaccionando && jug.refleja();
        b.rival_desvia =
            if self.reaccionando { jug.ventana_desvio() && self.jug.desvio_a_tiempo() } else { jug.desvia() };
        self.poner_propios(jug, riv);
    }

    /// Los disparos que el oponente ya soltó siguen volando mientras reacciona (sus tareas no miran al luchador), como
    /// los del jugador en `Batalla::paso`. `cuerpo`: las esferas del cuerpo del jugador.
    #[inline(never)]
    pub fn disparos_sueltos(&mut self, jug: &Batalla, cuerpo: &mut dyn FnMut(&mut Batalla)) -> Option<Evento> {
        if self.controla || self.b.congelado || !self.b.hay_disparos() {
            return None;
        }
        if !self.reaccionando {
            self.copiar_jugador(jug);
        }
        let b = &mut self.b;
        b.opp = jug.pos;
        b.rival_golpeable = !jug.en_secuencia() && !matches!(jug.accion, Accion::Transformacion | Accion::Relevo)
            && self.jug.golpeable()
            && !self.jug.sin_golpes && !jug.congelado;
        b.rival_yaw = jug.yaw;
        b.rival_anim = jug.anim;
        b.rival_refleja = !self.reaccionando && jug.refleja();
        b.rival_desvia =
            if self.reaccionando { jug.ventana_desvio() && self.jug.desvio_a_tiempo() } else { jug.desvia() };
        b.rival_pecho = Some(jug.nodo_mundo(0x11));
        b.rival_cabeza = Some(jug.nodo_mundo(0x2F));
        mirar_defensa(b, jug, &self.jug);
        cuerpo(b);
        b.evento = None;
        b.mover_sueltos();
        b.evento.take()
    }

    /// El final de su habilidad de id 1 con el jugador cerca (`Evento::Susto`): se tambalea y pierde el objetivo.
    pub fn asustar_jugador(&mut self, yaw: f32, jug: &mut Batalla) -> bool {
        let si = self.jug.asustar(yaw);
        if si {
            self.empezar_reaccion(jug);
            jug.objetivo_por_golpe(true);
        }
        si
    }

    /// El rush del oponente contra la guardia del jugador (BtlHit_CheckRush): tambaleo 0xB8 y −20000 de ki.
    pub fn rush_parado(&mut self, jug: &mut Batalla) {
        self.jug.guardia_aplastada();
        self.empezar_reaccion(jug);
    }

    fn empezar_reaccion(&mut self, jug: &mut Batalla) {
        // el golpe vuelve a fijar el objetivo del jugador, y el agarre también: entra por BtlHit_ApplyHit (reacción 20, 0xB8). Medido
        // en PCSX2 en los dos sentidos: el flag 5 no baja en ningún momento. BtlHit_CheckGrab, que sí lo baja, es el susto
        jug.objetivo_por_golpe(false);
        if self.jug.accion == RAccion::Agarrado {
            // BtlAct_Thrown: 0x97 con un fundido de 0.3 s (0 con react.unk10)
            crate::anim::pedir_fundido_lado(0, if self.jug.mezcla_sujecion().is_some() { 0.3 } else { 0.0 });
        }
        if !self.reaccionando {
            self.reaccionando = true;
            jug.empezar_reaccion();
        }
        // la animación que puso la reacción, ya en este paso (la abre el bucle principal en el siguiente)
        jug.reac_id = self.jug.id_juego();
        jug.colocar_reaccion(self.jug.pos, self.jug.yaw, self.jug.anim, self.jug.f, self.jug.bucle, true);
        jug.ki = self.jug.ki;
    }

    /// El rush del oponente conecta (BtlHit_ApplyRush con el jugador de defensor): el jugador pasa a la secuencia de
    /// víctima (0x139..0x13B, `Rival::empezar_victima`) con el daño en `golpes` partes.
    pub fn empezar_secuencia(&mut self, jug: &mut Batalla, t: &crate::batalla::Tec, dano: i32, ranura: usize,
                             golpes: i32, ventana: (f32, f32)) {
        self.jug.yaw_jugador = self.b.yaw;
        self.jug.pos = jug.pos;
        self.jug.empezar_victima(t, dano, ranura);
        self.jug.preparar_cola_rush(golpes);
        self.jug.preparar_drenaje(t.drenaje, 0, ventana.0, ventana.1);
        jug.golpeado = true;
        self.empezar_reaccion(jug);
    }

    /// Una técnica del oponente atrapa al jugador (BtlColl_StartRushCatch): 0x12A.. y 0x133.. en los dos.
    #[inline(never)]
    pub fn atrapar_jugador(&mut self, jug: &mut Batalla, t: &crate::batalla::Tec, ranura: usize, bucle: bool,
                           golpes: i32) {
        self.jug.yaw_jugador = self.b.yaw;
        self.jug.pos = jug.pos;
        let total = self.b.empezar_cierre(t);
        self.jug.empezar_captura(t, total, ranura, bucle);
        self.jug.preparar_cola_rush(golpes);
        jug.golpeado = true;
        self.empezar_reaccion(jug);
    }

    /// El jugador es la víctima de la secuencia de un rush del oponente.
    pub fn jugador_victima(&self) -> bool {
        self.reaccionando && self.jug.accion == RAccion::Victima
    }

    /// El jugador está agarrado por el oponente (0xB8 / 0xBA / 0xBC).
    pub fn jugador_agarrado(&self) -> bool {
        self.reaccionando && self.jug.accion == RAccion::Agarrado
    }

    /// Altura de la raíz que lleva la posición del jugador de víctima o recuperándose junto al suelo (0xFF): el dibujo
    /// la conserva en el nodo 0 y se resta.
    pub fn raiz_victima(&self) -> f32 {
        if self.reaccionando { self.jug.raiz_y() } else { 0.0 }
    }

    /// Antes de `Batalla::paso`: la onda 0x42 desde una reacción. BtlDecide_Main(0x10000000) la pide en la fase 2 de
    /// la actualización anterior, así que la acción empieza en esta (t14/05 y 06: antes, una de neutral de más).
    #[inline(never)]
    pub fn onda_en_reaccion(&mut self, jug: &mut Batalla, e: &Entrada) {
        if jug.congelado {
            return;
        }
        // entrada 46: LOCKON pulsado y la pulsación anterior a menos de 7 actualizaciones (BTL_TAP_FRAMES)
        let doble = e.fijar_p && self.fijar_t < 16;
        self.fijar_t = if e.fijar_p { 0 } else { self.fijar_t.saturating_add(1) };
        if doble && self.reaccionando && self.jug.puede_onda() {
            // -> 0x42: sale de la reacción y paga 5000 de vida
            self.jug.salud = (self.jug.salud - 5000).max(1);
            self.reaccionando = false;
            jug.retomar(jug.pos, self.jug.rumbo_al_salir(), false);
            jug.conservar_pose(self.jug.anim, self.jug.f, self.jug.largo);
            jug.onda();
        }
    }

    /// `detras_desde_tambaleo` para el jugador: GUARD pulsado tambaleándose cuando el oponente cancela su combo con un
    /// paso de desvanecimiento (BtlDecide_Main(0x840000) en BtlAct_HitStaggerHandler). La 0x24 entra en la actualización siguiente.
    #[inline(never)]
    fn jugador_detras_desde_tambaleo(&mut self, jug: &mut Batalla, pj: &Params) -> bool {
        let d = jug.defensa;
        if !self.reaccionando || !jug.en_tick() || self.jug.accion != RAccion::Tambaleo || self.jug.ko()
            || pj.flags2 & 8 == 0 || !jug.fijado || d.t1080 != -15 || d.t1080_ant <= 0 || jug.ki < 20000.0
            || !self.controla || !self.b.marca_85()
        {
            return false;
        }
        let v = [jug.pos[0] - self.b.pos[0], jug.pos[1] - self.b.pos[1], jug.pos[2] - self.b.pos[2]];
        if crate::sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]) >= self.b.altura + jug.altura + 3.0 {
            return false;
        }
        self.reaccionando = false;
        jug.retomar(jug.pos, self.jug.rumbo_al_salir(), false);
        jug.conservar_pose(self.jug.anim, self.jug.f, self.jug.largo);
        jug.forzar_detras();
        true
    }

    /// Paso de 60 Hz de la reacción del jugador (tras `Batalla::paso`, antes de abrir su animación): la máquina de
    /// reacciones de `rival::Rival` contra el oponente y su resultado en la batalla del jugador; al quedar libre
    /// (neutral, o quieto en la guardia 0xEF con ○ mantenido) y con vida, vuelve a neutral.
    #[inline(never)]
    pub fn paso_reaccion(&mut self, jug: &mut Batalla, e: &Entrada, pj: &Params) {
        // el mando del jugador para la reacción (BlowAwayHandler): botones de cara pulsados y ↓ / ↑, juntados hasta
        // la actualización que los usa
        if jug.congelado {
            // quieto (BtlChar_IsFrozen): ni mando ni reacción
            if self.reaccionando {
                self.jug.poner_fase(jug.tick());
                self.jug.congelado = true;
                self.jug.paso(self.b.pos, None);
            }
            return;
        }
        self.jug.congelado = false;
        if core::mem::take(&mut jug.recuperado) {
            self.reaccionando = false; // salió de 0xE6 con una orden (`Batalla::paso`)
        }
        jug.e6_decide = false;
        if self.jugador_detras_desde_tambaleo(jug, pj) {
            return;
        }
        // (con la IA, BTLB_ANY_FACE es la copia de GUARD: BtlInput_BuildRecord, como en `defensa_sin_control`)
        let cara = e.guardia || (!jug.piloto && (e.rush || e.blast || e.dash));
        self.mando_cara_p |= cara && !self.mando_cara_ant;
        self.mando_cara_ant = cara;
        if !self.reaccionando {
            return;
        }
        self.jug.poner_fase(jug.tick());
        let guardia = e.guardia;
        let dir_h = if e.sx < -0.5 { MANDO_IZQ } else { 0 } | if e.sx > 0.5 { MANDO_DER } else { 0 }
            | if e.sy < -0.5 { MANDO_ARRIBA } else { 0 } | if e.sy > 0.5 { MANDO_ABAJO } else { 0 };
        self.mando_dir_p |= dir_h & !self.mando_dir_ant;
        self.mando_dir_ant = dir_h;
        self.jug.max_power = jug.potenciado;
        self.jug.mando = MandoVictima { cara_p: self.mando_cara_p, dir_p: self.mando_dir_p, dir_h };
        if self.jug.tick_siguiente() {
            self.mando_cara_p = false;
            self.mando_dir_p = 0;
        }
        // la posición tras el choque con el escenario del paso anterior
        self.jug.pos = jug.pos;
        self.jug.cuerpo = jug.cuerpo;
        self.jug.guardia = guardia;
        self.jug.yaw_jugador = self.b.yaw;
        self.jug.arrastrador_sigue = self.b.accion == Accion::Arrastre;
        let estampa = self.b.estampa();
        self.jug.estampa_sigue = estampa.is_some();
        self.jug.estampa_sostiene = estampa == Some(true);
        // agarrado por el oponente: BtlChars_UpdateHold (main.rs, `sujetar_jugador`) mientras lo sostiene
        self.jug.sostenido = self.b.sostiene();
        self.jug.captor = self.b.accion == Accion::Tecnica;
        let n = self.jug.cuenta_anim();
        let anim_ant = self.jug.anim;
        // víctima de la secuencia de un rush del oponente: sigue su cadena paso a paso
        let victima = self.b.victima()
            .filter(|_| self.controla && (self.jug.accion == RAccion::Victima || self.jug.vic_suelta));
        self.jug.paso(self.b.pos, victima.as_ref());
        // BtlAct_UpdateGauges y UpdateTimers también corren en las reacciones del jugador: ki, sin ki (0xBE), blast,
        // la parálisis (sin esto no acababa nunca, t15/05) y las pulsaciones que debe derribado con poca vida
        if self.jug.medidores_corren() {
            jug.ki = self.jug.ki;
            jug.medidores(pj, false, true, self.jug.anim, self.jug.sin_ki);
            self.jug.ki = jug.ki;
        }
        let blast = self.jug.blast;
        self.jug.barras(pj);
        jug.blast += self.jug.blast - blast;
        // la sacudida del final del arrastre: la cámara del jugador está cerca
        self.sacudir_jugador(jug);
        jug.reac_id = self.jug.id_juego();
        jug.colocar_reaccion(self.jug.pos, self.jug.yaw, self.jug.anim, self.jug.f, self.jug.bucle,
            self.jug.cuenta_anim() != n || (victima.is_some() && self.jug.anim != anim_ant));
        jug.ki = self.jug.ki;
        (jug.e6_decide, jug.rumbo_e6) = (self.jug.e6_puede_decidir(), self.jug.rumbo_al_salir());
        if !self.jug.ko()
            && (self.jug.accion == RAccion::Neutral
                || self.jug.guardia_quieta())
        {
            self.reaccionando = false;
            jug.retomar(self.jug.pos, self.jug.yaw, self.jug.accion == RAccion::Guardia);
            if self.jug.accion == RAccion::Guardia {
                jug.rumbo = self.jug.rumbo_guardia();
            }
            jug.seguir(self.jug.tomar_sigue());
        }
    }

    /// Contacto del jugador con el escenario. En una reacción lo lleva la reacción, como la del rival: su caída, el
    /// suelo que pisa (0xF) y la pared que toca (0x1F) deciden dónde rebota (t40/02).
    #[inline(never)]
    pub fn colisionar_jugador(&mut self, jug: &mut Batalla) {
        if !self.reaccionando || jug.congelado {
            jug.colisionar();
            return;
        }
        let nodo = jug.nodo_mundo(0x11)[1] - jug.pos[1];
        self.jug.pos = jug.pos;
        self.jug.cuerpo = jug.cuerpo;
        self.jug.colisionar_nodo(nodo);
        jug.pos = self.jug.pos;
        jug.cuerpo = self.jug.cuerpo;
    }

    /// Movimiento de raíz de la animación de la reacción del jugador (como `Rival::mover_raiz` del rival), con la
    /// animación ya abierta: `largo` y la raíz de la tabla de ese fotograma.
    pub fn raiz_reaccion(&mut self, jug: &mut Batalla, largo: f32, raiz: Option<(usize, Option<[f32; 3]>)>,
                         radio: f32) {
        if !self.reaccionando {
            return;
        }
        self.jug.largo = largo;
        self.jug.mover_raiz(raiz, self.b.pos, radio);
        jug.pos = self.jug.pos;
    }
}

/// Las habilidades (+0x880, BtlSkillData, arrays de 2) y técnicas (+0x600, BtlSuperData, arrays de 3) de
/// `c<pers>_param.bin` (export_psp_params.py) como las lee la IA (BtlCharApi_GetMoveTable / GetSkillTable).
/// Todas utilizables, también las de agarre (`Tec::es_agarre`): su secuencia con el jugador de víctima da los mismos
/// golpes y daño que en la PS2 (t13/09 con los lados cambiados, 14040).
pub(crate) fn kit_de(k: &[u8; KIT]) -> Kit {
    let u16_ = |o: usize| u16::from_le_bytes([k[o], k[o + 1]]);
    let u32_ = |o: usize| u32::from_le_bytes([k[o], k[o + 1], k[o + 2], k[o + 3]]);
    let (t, h) = (0x600, 0x880);
    let hab = core::array::from_fn(|i| KitHab {
        id: u16_(h + 0x10 + 2 * i) as i16,
        flags: u32_(h + 0x08 + 4 * i),
        barras: k[h + 0x94 + i] as i8,
        tipo: k[h + 0x9E + i] as i8,
    });
    let tec = core::array::from_fn(|i| {
        // lo que miran Tec::es_rush (BtlSuper_GetType) y Tec::es_agarre (las cuatro reacciones, +0x141..+0x14A)
        let d = Tec {
            tipo: k[t + 0x13E + i] as i8,
            react: k[t + 0x141 + i] as i8,
            react_alt: k[t + 0x144 + i] as i8,
            react_s800: k[t + 0x147 + i] as i8,
            react_alt_s800: k[t + 0x14A + i] as i8,
            sonido_golpe: [k[t + 0x153 + i] as i8, k[t + 0x156 + i] as i8],
            ..Tec::default()
        };
        KitTec {
            estado: u32_(t + 4 * i),
            flags: u32_(t + 0x0C + 4 * i),
            id: u16_(t + 0x18 + 2 * i) as i16,
            potencia: u16_(t + 0x1E + 2 * i) as i16,
            rango: k[t + 0x93 + i] as i8,
            tipo: d.tipo,
            clase: k[t + 0x165 + i] as i8,
            coste: u32_(t + 0x19C + 4 * i) as i32,
            usable: true,
        }
    });
    Kit { hab, tec }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use core::f32::consts::PI;

    /// BtlColl_HitByBlast (0x1CB6A0): un ki blast no le hace nada a quien está en una técnica (0x105..0x132), tampoco en la ida de un rush; con
    /// cualquier otra acción sí, y corta el combo.
    #[test]
    fn un_ki_blast_no_para_una_tecnica() {
        let p = Params::por_defecto();
        for (accion, le_da) in [(Accion::Tecnica, false), (Accion::Rush, true), (Accion::Neutral, true)] {
            let (mut cpu, mut jug) = (Cpu::nuevo(), Batalla::nuevo());
            jug.accion = accion;
            cpu.copiar_jugador(&jug);
            let vida = cpu.jug.salud;
            cpu.impacto_jugador(500, PI + jug.yaw, 0, &mut jug, &p);
            assert_eq!((cpu.jug.salud < vida, cpu.reaccionando), (le_da, le_da), "el jugador, {}", accion.nombre());
            assert_eq!(jug.accion == accion, !le_da);

            let (mut cpu, mut riv) = (Cpu::nuevo(), Rival::nuevo());
            cpu.b.accion = accion;
            cpu.volcar(&mut riv);
            let (vida, n) = (riv.salud, riv.cuenta_anim());
            riv.impacto_ki(&p.kb_golpe_de(0), 500, PI + riv.yaw);
            assert_eq!((riv.salud < vida, riv.cuenta_anim() != n), (le_da, le_da), "la CPU, {}", accion.nombre());
        }
    }

    /// BtlMember_SpendKi (0x1CEC40) sin forzar: en Max Power no gasta nadie, tampoco encajando golpes; fuera, sí.
    #[test]
    fn en_max_power_encajar_no_gasta_ki() {
        let p = Params::por_defecto();
        for mp in [true, false] {
            let (mut cpu, mut jug, mut riv) = (Cpu::nuevo(), Batalla::nuevo(), Rival::nuevo());
            (jug.potenciado, cpu.b.potenciado) = (mp, mp);
            cpu.poner_durezas(&mut jug, &mut riv, &p, &p);
            for r in [&mut cpu.jug, &mut riv] {
                r.ki = 15000.0;
                r.guardia_aplastada();
                assert_eq!((r.ki, r.sin_ki), if mp { (15000.0, false) } else { (0.0, true) });
            }
        }
    }

    /// El agarre (0xB4) entra como cualquier golpe y no quita el objetivo fijado a ninguno de los dos (PCSX2: flag 5 a 1 en todo 0xB8).
    #[test]
    fn el_agarre_no_quita_el_objetivo() {
        let (mut cpu, mut jug) = (Cpu::nuevo(), Batalla::nuevo());
        cpu.jug.accion = RAccion::Agarrado;
        cpu.empezar_reaccion(&mut jug);
        assert!(jug.fijado && !jug.perdido, "el jugador agarrado");

        let mut riv = Rival::nuevo();
        cpu.controla = false;
        riv.accion = RAccion::Agarrado;
        cpu.recuperar(&mut riv);
        riv.accion = RAccion::Neutral;
        cpu.recuperar(&mut riv);
        assert!(cpu.b.fijado && !cpu.b.perdido, "la CPU agarrada");
    }

    /// La Llamarada Solar: ciego lo que dura, sin fijar ni de cerca ni con un golpe, y la pantalla en blanco hasta que se le pasa.
    #[test]
    fn la_llamarada_ciega_lo_que_dura() {
        let (mut cpu, mut jug) = (Cpu::nuevo(), Batalla::nuevo());
        assert!(cpu.asustar_jugador(PI + cpu.jug.yaw, &mut jug));
        jug.cegar(54);
        let mut velo = 0.0f32;
        for n in 0..54 {
            jug.paso_ceguera();
            assert!(jug.cegado && !jug.fijado && jug.perdido, "{n}");
            velo = velo.max(jug.deslumbrado());
            jug.objetivo_por_golpe(false);
            assert!(!jug.fijado, "un golpe no le devuelve el objetivo");
        }
        assert!(velo > 0.8, "{velo}");
        for _ in 0..8 {
            jug.paso_ceguera();
        }
        assert!(!jug.cegado && jug.deslumbrado() == 0.0);
        jug.objetivo_por_golpe(false);
        assert!(jug.fijado);
    }

    /// El susto de la habilidad de id 1 (BtlHit_CheckGrab) sí se lo quita.
    #[test]
    fn el_mando_de_la_ia() {
        let (mut antes, mut sel) = (0, 0);
        // △ mantenido: pulsado solo en el primer paso
        let e = entrada_ia((4, 0.0, 0.0), &mut antes, &mut sel);
        assert!(e.blast && e.blast_p && e.sx.abs() < 0.01 && e.sy.abs() < 0.01);
        let e = entrada_ia((4, 0.0, 0.0), &mut antes, &mut sel);
        assert!(e.blast && !e.blast_p);
        // los bits de dirección llevan el stick al extremo; L3 + R3, el relevo; 25 y 26, a quién
        let e = entrada_ia((0x40 | 0x8000 | 0x400_0000, 0.3, 0.0), &mut antes, &mut sel);
        assert!(e.sx == -1.0 && e.relevo_p && e.miembro == 1 && !e.blast);
        // los de la IA: arriba y abajo del stick derecho, y el otro lado, que no es nada, entre pulsación y pulsación
        for (b, m) in [(0x1_0000, -1), (0x4_0000, 0), (0x1_0000, -1), (0x2_0000, 1), (0x4_0000, 0), (0x2_0000, 1), (0x2_0000, 0)] {
            assert_eq!(entrada_ia((b, 0.0, 0.0), &mut antes, &mut sel).miembro, m, "{b:x}");
        }
        // R3 soltado antes de 13 actualizaciones, transformarse; mantenido 12, fusionarse
        for n in 1..=25 {
            assert_eq!(entrada_ia((0x2000, 0.0, 0.0), &mut antes, &mut sel).fusion_p, n == 25);
        }
        assert!(entrada_ia((0, 0.0, 0.0), &mut antes, &mut sel).transformar_p);
    }

    #[test]
    fn el_luchador_1_sin_datos_de_ia_se_queda_quieto_y_fija_al_rival() {
        let (mut jug, riv, cpu, p) = (Batalla::nuevo(), Rival::nuevo(), Cpu::nuevo(), Params::por_defecto());
        assert!(piloto().is_none());
        poner_piloto(true);
        jug.piloto = true;
        jug.fijado = false;
        let e = piloto().unwrap().paso(&mut jug, &cpu, &riv, &p, &p);
        assert!(jug.fijado && !e.rush && !e.blast && !e.dash && !e.carga && !e.guardia);
        // si se lo ha quitado el juego, no lo recupera solo
        (jug.fijado, jug.perdido) = (false, true);
        piloto().unwrap().paso(&mut jug, &cpu, &riv, &p, &p);
        assert!(!jug.fijado);
        poner_piloto(false);
        assert!(piloto().is_none());
    }

    #[test]
    fn el_susto_quita_el_objetivo() {
        let (mut cpu, mut jug) = (Cpu::nuevo(), Batalla::nuevo());
        assert!(cpu.asustar_jugador(PI + cpu.jug.yaw, &mut jug));
        assert!(!jug.fijado && jug.perdido);
    }
}
