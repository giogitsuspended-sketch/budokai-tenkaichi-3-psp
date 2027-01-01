//! Impactos (EftImpact, src/battle/eft_v_b.c): las chispas de golpe (grupo 0) y la explosión que deja un proyectil
//! donde golpea (grupo 1). Solo dibujo: una tarea que corre un conjunto de emisores del paquete común en un punto; no
//! crea registros de golpe ni toca al luchador, al escenario ni a la cámara.
//!
//! El paquete es `comun_eft.bin` (el archivo común 3 con su numeración): EftImpactMgr_Init lee 6 conjuntos de golpe
//! (cabeceras 0xC, 0x20, 0x25, 0x4C, 0x66, 0x73) y 8 de explosión (0x88, 0x91, 0xA4, 0xB9, 0xF2, 0x11A, 0x137,
//! 0x158), con la cabecera en esa entrada y sus recursos detrás (EftEmit_LoadSet con common = 1). Los 14 comparten
//! el archivo, así que comparten el identificador de dibujo (las hojas se piden por su entrada).
//!
//! Orden de un paso (como la lista de tareas del juego): Update y luego PostUpdate. La petición llega tras la pasada
//! de golpes del cuadro del golpe, cuyo PostUpdate ya visita la tarea nueva (BtlTaskList_AddTail la pone al final de
//! la lista): por eso nace con STARTED y su primer paso ya es el Update del cuadro siguiente.
//!
//! Diferencias: BtlScene_GetCharScale = 1 (el port no escala los cuerpos); EftImpact_Reset (matar todo) es `vaciar`,
//! que deja las partes a quien las tiene (Partes::vaciar).

use crate::emisor::{Archivo, Conjunto, Ctx, Instancia, Partes};
use crate::ptcl::{self, V3};

const TAREAS: usize = 30;
// EFT_IMPACT_HIT_SETS / EFT_IMPACT_BLAST_SETS y sus cabeceras (EftImpactMgr_Init)
const GOLPE: [usize; 6] = [0xC, 0x20, 0x25, 0x4C, 0x66, 0x73];
const EXPLOSION: [usize; 8] = [0x88, 0x91, 0xA4, 0xB9, 0xF2, 0x11A, 0x137, 0x158];

// EFT_IMPACT_* (include/battle/eft_v.h)
const ENDING: u32 = 0x01;
const DEAD: u32 = 0x02;
const KILL: u32 = 0x04;
const STARTED: u32 = 0x10;

/// Una petición de impacto (EftImpactInit: EftImpactArg + grupo, escala y subida), en coordenadas del juego.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peticion {
    /// 0 chispa de golpe (EftImpact_SpawnHit), 1 explosión (EftImpact_SpawnBlast).
    pub grupo: u8,
    /// Id del impacto (EftImpact_GetSet: 0..16 en el grupo 0, 0..12 en el 1; otro, el conjunto 0).
    pub id: i32,
    pub pos: V3,
    /// Dirección (se normaliza al iniciar).
    pub dir: V3,
    /// Escala; en el grupo 0, <= 0 = la del luchador (EftImpact_Init).
    pub escala: f32,
    /// Unidades que sube por paso la explosión (pos.y -= subida).
    pub subida: f32,
}

/// La escala de una chispa de golpe (EftImpact_Init, eft_v_b.c:128): BtlScene_GetCharScale de su dueño (altura / 19.35, en
/// unidades del juego), mínimo 0.7, × 0.75 y × 1.2 en el id 1. Antes todos chispeaban con el tamaño de 19.35.
pub fn escala_de(altura: f32, id: i32) -> f32 {
    (altura / 19.35).max(0.7) * if id == 1 { 0.75 * 1.2 } else { 0.75 }
}

#[derive(Clone, Copy)]
struct Imp {
    vivo: bool,
    grupo: u8,
    conj: usize,
    flags: u32,
    pos: V3,
    dir: V3,
    escala: f32,
    subida: f32,
    time: f32,
    end_frames: f32,
    mask: u32,
    emit: Instancia,
}

const IMP0: Imp = Imp { vivo: false, grupo: 0, conj: 0, flags: 0, pos: [0.0; 3], dir: [0.0, 0.0, 1.0], escala: 1.0,
    subida: 0.0, time: 0.0, end_frames: 0.0, mask: 0, emit: Instancia::nuevo() };

/// EftImpactMgr y su lista de 30 tareas.
pub struct Impactos {
    // golpe 0..5, explosión 6..13
    conj: [Option<Conjunto>; 14],
    t: [Imp; TAREAS],
}

/// EftImpact_GetSet: índice en `conj`.
fn conjunto_de(grupo: u8, id: i32) -> usize {
    if grupo == 0 {
        match id {
            4..=6 => 1,
            7..=10 => 2,
            11..=13 => 3,
            14 => 4,
            15 | 16 => 5,
            _ => 0,
        }
    } else {
        6 + match id {
            0 => 0,
            1 => 1,
            2 => 2,
            3 | 4 => 3,
            5 | 6 => 4,
            7 | 8 => 5,
            9 | 10 => 6,
            11 | 12 => 7,
            _ => 0,
        }
    }
}

/// EftImpact_GetNodeMask: los huecos de nodos (bit n = hueco n) que el impacto pone en su punto; también son las
/// peticiones de su primer paso (EftEmit_GetFlagsFromMask). El original lee la tabla sin comprobar el id; aquí un id
/// fuera de la tabla toma el hueco 0.
fn mascara(grupo: u8, id: i32) -> u32 {
    const GOLPE_M: [u8; 17] = [1, 1, 8, 0x10, 1, 2, 8, 1, 2, 8, 0x10, 1, 2, 8, 1, 1, 2];
    const EXPL_M: [u8; 13] = [1, 1, 1, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2];
    let t: &[u8] = if grupo == 0 { &GOLPE_M } else { &EXPL_M };
    usize::try_from(id).ok().and_then(|i| t.get(i)).copied().unwrap_or(1) as u32
}

/// Hojas de fotogramas de los impactos sin color en el borde de sus celdas (para `emisor::cargar_ruta_con`).
/// Las llamas de la explosión del ki blast (entrada 137) son 4 x 4 celdas de 16 texeles con hasta 26 / 255 de color en el
/// borde: con la mezcla aditiva y el cuadro ampliado se veía el contorno cuadrado de la imagen alrededor de la explosión
/// (la propia fila del borde y la de la celda vecina, que mezcla el filtro). Diferencia con el juego, pedida por el
/// usuario: el marco de 1 texel de cada celda pasa al color de la paleta que no aporta nada en su capa.
pub fn limpiar_celdas(buf: &mut [u8]) {
    // EftUPtclDef: flags +0x00 (4 = hoja de fotogramas), layer +0x0A, cols +0x0E, rows +0x0F
    const HOJA: u32 = 4;
    #[derive(Clone, Copy)]
    struct Hoja {
        off: usize,
        tex: usize,
        capa: u8,
        cols: usize,
        filas: usize,
    }
    let mut hojas: [Option<Hoja>; 24] = [None; 24];
    let mut n = 0;
    {
        // solo vive en este bloque: nada guarda referencias al búfer cuando se escribe en él
        let b: &'static [u8] = unsafe { core::slice::from_raw_parts(buf.as_ptr(), buf.len()) };
        let Some(arch) = Archivo::de(b) else { return };
        for &cab in GOLPE.iter().chain(EXPLOSION.iter()) {
            let Some(c) = Conjunto::leer(arch, cab, 0) else { continue };
            let g = c.grupos[5];
            for k in 0..c.emisores_de(5) {
                let part = c.part(g.first_part as usize + k);
                let hoja = g.first_res as usize + part.b(crate::emisor::p::RES) as usize;
                let (Some((def, _)), Some((img, 1))) = (arch.entrada(g.first_pair as usize + k * 2), arch.entrada(hoja))
                    else { continue };
                let def = ptcl::Blk(def);
                let (cols, filas) = (def.b(0x0E) as usize, def.b(0x0F) as usize);
                if def.u32(0) & HOJA == 0 || cols * filas < 2 || n == hojas.len() {
                    continue;
                }
                hojas[n] = Some(Hoja { off: img.as_ptr() as usize - b.as_ptr() as usize,
                    tex: part.b(crate::emisor::p::TEX) as usize, capa: def.b(0x0A), cols, filas });
                n += 1;
            }
        }
    }
    let r16 = |b: &[u8], o: usize| u16::from_le_bytes([b[o], b[o + 1]]) as usize;
    let r32 = |b: &[u8], o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as usize;
    for h in hojas.iter().flatten() {
        let img = &mut buf[h.off..];
        if crate::texpack::desde_memoria(img).is_none() || h.tex >= r32(img, 8) {
            continue;
        }
        let o = 16 + h.tex * 16;
        let (w, alto, bits, marca) = (r16(img, o), r16(img, o + 2), img[o + 4], img[o + 5]);
        let (colores, pix, pal) = (r16(img, o + 6), r32(img, o + 8), r32(img, o + 12));
        let (cw, ch) = (w / h.cols, alto / h.filas);
        if bits != 8 || marca != 0 || pix == 0 || pal == 0 || cw < 8 || ch < 8 {
            continue;
        }
        // lo que suma un color: rgb x alfa en la capa aditiva, el alfa en la 3 (Cd x (1 + As)); otras capas no se tocan
        let nada = |c: &[u8]| match h.capa {
            1 => c[3] == 0 || c[..3] == [0, 0, 0],
            3 => c[3] == 0,
            _ => false,
        };
        let Some(i) = img[pal..pal + colores * 4].chunks_exact(4).position(nada) else { continue };
        for y in 0..alto {
            for x in 0..w {
                if x % cw == 0 || x % cw == cw - 1 || y % ch == 0 || y % ch == ch - 1 {
                    img[pix + y * w + x] = i as u8;
                }
            }
        }
    }
}

impl Impactos {
    pub const fn nuevo() -> Impactos {
        Impactos { conj: [None; 14], t: [IMP0; TAREAS] }
    }

    /// EftImpactMgr_Init con `comun_eft.bin` (None: sin impactos). `id`: identificador de dibujo de los 14 conjuntos.
    /// Devuelve si se leyeron los 14.
    #[inline(never)]
    pub fn cargar(&mut self, arch: Option<Archivo>, id: u8) -> bool {
        self.vaciar();
        let mut n = 0;
        for (k, &cab) in GOLPE.iter().chain(EXPLOSION.iter()).enumerate() {
            self.conj[k] = arch.and_then(|a| Conjunto::leer(a, cab, id));
            n += self.conj[k].is_some() as usize;
        }
        n == self.conj.len()
    }

    /// Sin tareas (BtlScene_Reset); los conjuntos se quedan.
    #[inline(never)]
    pub fn vaciar(&mut self) {
        self.t = [IMP0; TAREAS];
    }

    /// EftImpact_SpawnHit / SpawnHitScaled / SpawnBlast + EftImpact_Init: false si la lista está llena o no hay
    /// conjunto.
    pub fn lanzar(&mut self, q: &Peticion) -> bool {
        let k = conjunto_de(q.grupo, q.id);
        let Some(c) = self.conj[k] else { return false };
        let Some(w) = self.t.iter_mut().find(|w| !w.vivo) else { return false };
        *w = IMP0;
        w.vivo = true;
        w.grupo = q.grupo.min(1);
        w.conj = k;
        w.pos = q.pos;
        w.dir = ptcl::norm(q.dir); // Vec3_Normalize
        if w.grupo == 0 {
            w.escala = if q.escala <= 0.0 {
                // BtlScene_GetCharScale (1 en el port), mínimo 0.7, × 0.75 y × 1.2 en el id 1
                let s = 1.0f32.max(0.7) * 0.75;
                if q.id == 1 { s * 1.2 } else { s }
            } else {
                q.escala
            };
        } else {
            w.escala = q.escala;
            w.subida = q.subida;
        }
        w.emit.iniciar(&c);
        w.end_frames = c.end_frames();
        w.mask = mascara(q.grupo, q.id);
        for i in 0..6 {
            if (w.mask >> i) & 1 != 0 {
                w.emit.poner_hueco(i, q.pos);
            }
        }
        // el PostUpdate del cuadro del golpe (ver el comentario del módulo)
        w.flags |= STARTED;
        true
    }

    /// Un paso de 30 Hz (EftImpactMgr_Update + Update y PostUpdate de cada tarea). `parado`: BtlScene_IsEffectStopped
    /// / IsTimeStopped (pausa o hit-stop). Las partes las avanza quien llama.
    pub fn paso(&mut self, parado: bool, ctx: &Ctx, p: &mut Partes) {
        if parado {
            return;
        }
        for w in self.t.iter_mut().filter(|w| w.vivo) {
            let Some(c) = self.conj[w.conj] else {
                w.vivo = false;
                continue;
            };
            // EftImpact_Update
            if w.grupo != 0 {
                w.pos[1] -= w.subida;
            }
            for i in 0..6 {
                if (w.mask >> i) & 1 != 0 {
                    w.emit.poner_hueco(i, w.pos);
                }
            }
            // EftImpact_SpawnParts: EftEmit_Spawn(set, ..., &pos, &dir, ..., scale)
            let cx = Ctx { escala: w.escala, dir: w.dir, pos: w.pos, ..*ctx };
            w.emit.mask = w.mask;
            w.emit.crear_partes(&c, p, &cx, w.flags & ENDING != 0, w.flags & KILL != 0, u32::MAX);
            if w.flags & ENDING != 0 {
                w.time += 1.0;
            }
            if w.flags & DEAD != 0 {
                w.vivo = false;
                continue;
            } else if w.flags & ENDING != 0 && (w.flags & KILL != 0 || w.time >= w.end_frames) {
                w.flags |= DEAD;
            }
            // EftImpact_PostUpdate
            if w.flags & STARTED != 0 {
                if !w.emit.vivas(&c, p) {
                    w.flags |= ENDING;
                }
                w.mask = 0;
            }
            w.flags |= STARTED;
        }
    }

    /// Tareas vivas.
    pub fn vivos(&self) -> usize {
        self.t.iter().filter(|w| w.vivo).count()
    }

    /// Punto del hueco de nodos `hueco` del impacto vivo número `n` (en orden de la lista; pruebas).
    pub fn hueco(&self, n: usize, hueco: usize) -> Option<V3> {
        self.t.iter().filter(|w| w.vivo).nth(n).map(|w| w.emit.pos_hueco(hueco))
    }

    /// El conjunto 0 (todos comparten el archivo: las hojas de texturas del dibujo).
    pub fn conjunto(&self) -> Option<&Conjunto> {
        self.conj.iter().flatten().next()
    }
}
