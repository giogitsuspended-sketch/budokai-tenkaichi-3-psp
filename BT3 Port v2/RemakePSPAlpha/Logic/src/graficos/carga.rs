//! Aura de carga del juego (EftCharge, src/battle/eft_r.c): el conjunto de emisores del paquete de efectos del
//! personaje (entrada 2; `assets/c<pers>_carga.bin`, Scripts/extraccion/export_psp_carga.py) puesto en su nodo 3
//! mientras carga ki (petición 7), con la biblioteca de conjuntos de emisores (efectos/emisor.rs).
//!
//! Con todos sus tipos: 5 (partículas), 9 (cuadros), 14 (sprites animados), 16 (sprites de cara a la cámara) y 18 (rayos
//! en cadena). Al llenarse la barra de Max Power (petición 8, EftCharge_Burst): los emisores de fase 1 en el nodo 1 y una
//! onda de pantalla (ScrWarp_Spawn), que recoge quien lleva las ondas (`tomar_onda`).

use crate::emisor::{self, Archivo, Conjunto, Ctx, Instancia, Partes};
use crate::ptcl::V3;

/// Lee `assets/c<chara>_carga.bin` en `buf`.
pub unsafe fn cargar(chara: u32, buf: &'static mut [u8]) -> Option<Archivo> {
    let mut r = [0u8; 32];
    crate::modelo::ruta_txt(&mut r, chara, b"_carga.bin");
    unsafe { emisor::cargar_ruta(&r, buf) }
}

/// Conjunto de la carga: cabecera en la entrada 1 del paquete (EftEmit_LoadSet(NULL, set, 0, pack, 2, 1)).
pub fn leer(arch: Archivo, id: u8) -> Option<Conjunto> {
    Conjunto::leer(arch, 1, id)
}

// EftCharge.flags
const CH_ACTIVE: u32 = 0x1;
const CH_END: u32 = 0x4;
const CH_KILL: u32 = 0x8;
const CH_BURST: u32 = 0x10;
const CH_BURST_DONE: u32 = 0x20;
const CH_POSTED: u32 = 0x40;

/// La tarea de la carga de un luchador (EftCharge). Sus partes van a la reserva común (`Partes`).
pub struct Carga {
    pub conj: Option<Conjunto>,
    activa: bool,
    flags: u32,
    timer: f32,
    life: f32,
    scale: f32,
    pos: V3,
    inst: Instancia,
    onda: Option<V3>,
}

impl Carga {
    /// `const` para poder vivir en un `static` (main.rs).
    pub const fn nuevo() -> Carga {
        Carga { conj: None, activa: false, flags: 0, timer: 0.0, life: 0.0, scale: 1.0, pos: [0.0; 3],
            inst: Instancia::nuevo(), onda: None }
    }

    /// Cambia de personaje (EftChargeMgr_Init con el paquete nuevo): se acaba lo que hubiera. Las partes ya creadas
    /// las vacía quien vacíe la reserva común.
    pub fn poner_conjunto(&mut self, c: Option<Conjunto>) {
        self.conj = c;
        self.activa = false;
        self.flags = 0;
    }

    /// Sin tarea (al entrar en el test).
    pub fn reiniciar(&mut self) {
        self.activa = false;
        self.flags = 0;
    }

    pub fn activa(&self) -> bool {
        self.activa && self.flags & CH_ACTIVE != 0
    }

    /// EftCharge_Start + EftCharge_Init.
    fn empezar(&mut self, nodo: &dyn Fn(i32) -> Option<V3>, altura: f32) {
        let Some(c) = self.conj.as_ref() else { return };
        self.activa = true;
        self.flags = CH_ACTIVE;
        self.scale = (altura / 19.35).max(0.5);
        self.pos = nodo(3).unwrap_or([0.0; 3]);
        self.inst.iniciar(c);
        self.inst.mask = 1;
        self.inst.fijar_nodo(0, 3); // EftEmit_SetNode(nodes, 0, 3)
        self.timer = 0.0;
        self.life = c.end_frames();
    }

    /// BtlFx_UpdateChargeFx + EftCharge_Update / PostUpdate: un paso del juego. `cargando` = petición 7. No avanza
    /// las partes (lo hace quien lleve la reserva común, una vez por paso).
    pub fn paso(&mut self, p: &mut Partes, cargando: bool, nodo: &dyn Fn(i32) -> Option<V3>, altura: f32) {
        if cargando {
            if !self.activa() {
                self.empezar(nodo, altura);
            }
        } else if self.activa() {
            self.flags |= CH_END; // EftCharge_Stop
        }
        if self.activa {
            self.actualizar(p, nodo);
        }
    }

    /// El punto (coordenadas del juego) de la onda de pantalla del estallido, una vez.
    pub fn tomar_onda(&mut self) -> Option<V3> {
        self.onda.take()
    }

    /// EftCharge_Burst (petición 8): antes del `paso` de la misma actualización.
    pub fn rafaga(&mut self) {
        if self.activa() {
            self.flags |= CH_BURST;
        }
    }

    fn actualizar(&mut self, p: &mut Partes, nodo: &dyn Fn(i32) -> Option<V3>) {
        // en PCSX2 los círculos del estallido se quedan donde estaba el nodo 3 al nacer: la última actualización de la
        // tarea ya no los mueve
        let fija = self.flags & CH_BURST_DONE != 0;
        if !fija {
            self.pos = nodo(3).unwrap_or(self.pos);
        }
        if self.flags & CH_BURST != 0 && self.flags & CH_BURST_DONE == 0 {
            self.inst.mask |= 2;
            self.inst.fijar_nodo(1, 3);
            self.onda = Some(self.pos);
            self.flags |= CH_BURST_DONE;
        }
        // EftCharge_SpawnParts: cada emisor de cada tipo del conjunto, apuntando hacia arriba (0, -1, 0)
        let sin_rival = |_: i32| None;
        let ctx = Ctx { nodo, nodo_rival: &sin_rival, escala: self.scale, cuerpo: [self.scale; 2], rival_sin_ki: false, dir: [0.0, -1.0, 0.0], pos: self.pos };
        if !fija {
            self.inst.refrescar_nodos(&ctx);
        }
        if let Some(c) = self.conj.as_ref() {
            self.inst.crear_partes(c, p, &ctx, self.flags & CH_END != 0, false, u32::MAX);
        }
        if self.flags & CH_END != 0 {
            self.timer += 1.0;
            if self.timer >= self.life {
                self.flags |= CH_KILL;
            }
        }
        if self.flags & CH_KILL != 0 {
            // la tarea muere; sus partículas siguen hasta acabar (EftCharge_Term no las mata)
            self.activa = false;
            self.flags = 0;
            return;
        }
        // EftCharge_PostUpdate
        if self.flags & CH_POSTED != 0 {
            self.inst.mask = 0;
        }
        self.flags |= CH_POSTED;
    }
}
