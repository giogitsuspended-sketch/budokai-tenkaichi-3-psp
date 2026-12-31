//! El transporte ad hoc de la PSP: sceNetAdhocctl para encontrarse (mismo código de producto y mismo grupo) y PDP para los
//! paquetes. Es `RedPrueba/red_adhoc.c` (Claude Code, probado 300 s entre dos PPSSPP) pasado a Rust. Ninguna función espera, salvo
//! `abrir` y `cerrar`, que cargan y quitan los módulos de red. Sirve igual con aemu o XLink Kai, que hacen de ad hoc por internet.

use core::ffi::c_void;
use psp::sys;

/// Los nueve caracteres que juntan a los jugadores de este juego. El menú usa el mismo (MenuPSP/Logic/psp/red_adhoc.c).
pub const PRODUCTO: [u8; 9] = *b"BT3PSP001";
/// El puerto PDP de la pelea (el del menú es otro: sus paquetes viejos no llegan aquí).
const PUERTO: u16 = 3658;
const VECINOS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Estado {
    Cerrada,
    Buscando,
    /// Hay alguien en el grupo, aunque aún no se sepa si es el otro jugador (`fijar`).
    Conectada,
    /// Qué falló y el código del sistema.
    Error(&'static str, i32),
}

pub struct Adhoc {
    pub estado: Estado,
    comun: bool,
    adhoc: bool,
    red: bool,
    iniciado: bool,
    ctl: bool,
    grupo: bool,
    pdp: i32,
    mac: [u8; 8],
    otro: [u8; 8],
    /// Quién envió el último paquete.
    de: [u8; 8],
    /// Ya se sabe quién es el otro. Hasta entonces se envía a todos los del grupo y se recibe de cualquiera.
    pub fijado: bool,
    vecinos: [[u8; 8]; VECINOS],
    cuantos: usize,
    turno: u32,
}

impl Adhoc {
    pub const CERRADO: Adhoc = Adhoc { estado: Estado::Cerrada, comun: false, adhoc: false, red: false, iniciado: false, ctl: false,
        grupo: false, pdp: -1, mac: [0; 8], otro: [0; 8], de: [0; 8], fijado: false, vecinos: [[0; 8]; VECINOS], cuantos: 0, turno: 0 };

    pub unsafe fn abrir(&mut self, anfitrion: bool, grupo: &[u8; 8]) {
        unsafe {
            if let Err((que, r)) = self.abrir_(anfitrion, grupo) {
                self.estado = Estado::Error(que, r);
            } else {
                self.estado = Estado::Buscando;
            }
        }
    }

    unsafe fn abrir_(&mut self, anfitrion: bool, grupo: &[u8; 8]) -> Result<(), (&'static str, i32)> {
        let ve = |que, r: i32| if r < 0 { Err((que, r)) } else { Ok(()) };
        unsafe {
            ve("net common", sys::sceUtilityLoadNetModule(sys::NetModule::NetCommon))?;
            self.comun = true;
            ve("net adhoc", sys::sceUtilityLoadNetModule(sys::NetModule::NetAdhoc))?;
            self.adhoc = true;
            ve("sceNetInit", sys::sceNetInit(128 * 1024, 42, 4 * 1024, 42, 4 * 1024))?;
            self.red = true;
            ve("sceNetAdhocInit", sys::sceNetAdhocInit())?;
            self.iniciado = true;
            let mut p = sys::SceNetAdhocctlAdhocId { unknown: 0, adhoc_id: PRODUCTO, unk: [0; 3] };
            ve("sceNetAdhocctlInit", sys::sceNetAdhocctlInit(32 * 1024, 0x20, &mut p))?;
            self.ctl = true;
            let mut g = [0u8; 9];
            g[..8].copy_from_slice(grupo);
            if anfitrion {
                ve("sceNetAdhocctlCreate", sys::sceNetAdhocctlCreate(g.as_ptr()))?;
            } else {
                ve("sceNetAdhocctlConnect", sys::sceNetAdhocctlConnect(g.as_ptr()))?;
            }
            self.grupo = true;
        }
        Ok(())
    }

    /// Mientras no se sabe quién es el otro: los que hay en el grupo. Con el primero se abre el PDP.
    pub unsafe fn avanzar(&mut self) {
        match self.estado {
            Estado::Buscando => {}
            Estado::Conectada if !self.fijado => {
                self.turno += 1;
                if self.turno % 15 != 0 {
                    return;
                }
            }
            _ => return,
        }
        unsafe {
            let mut e = 0;
            if sys::sceNetAdhocctlGetState(&mut e) < 0 || e != 1 {
                return;
            }
            // (antes de estar en el grupo puede no darla)
            if self.mac == [0; 8] && sys::sceNetGetLocalEtherAddr(self.mac.as_mut_ptr()) < 0 {
                self.mac = [0; 8];
                return;
            }
            const NADIE: sys::SceNetAdhocctlPeerInfo = sys::SceNetAdhocctlPeerInfo { next: core::ptr::null_mut(), nickname: [0; 128],
                mac: [0; 6], unknown: [0; 6], timestamp: 0 };
            let mut lista = [NADIE; VECINOS];
            let mut largo = core::mem::size_of_val(&lista) as i32;
            if sys::sceNetAdhocctlGetPeerList(&mut largo, lista.as_mut_ptr() as *mut c_void) < 0 {
                return;
            }
            let n = (largo.max(0) as usize / core::mem::size_of_val(&NADIE)).min(lista.len());
            self.cuantos = 0;
            for q in lista[..n].iter().filter(|q| q.mac != self.mac[..6]) {
                self.vecinos[self.cuantos][..6].copy_from_slice(&q.mac);
                self.cuantos += 1;
            }
            if self.cuantos > 0 && self.pdp < 0 {
                let r = sys::sceNetAdhocPdpCreate(self.mac.as_mut_ptr(), PUERTO, 8 * 1024, 0);
                if r < 0 {
                    self.estado = Estado::Error("sceNetAdhocPdpCreate", r);
                } else {
                    self.pdp = r;
                    self.estado = Estado::Conectada;
                }
            }
        }
    }

    /// Si no se puede enviar, se pierde: el protocolo repite las entradas.
    pub unsafe fn enviar(&mut self, d: &mut [u8]) {
        if self.pdp < 0 {
            return;
        }
        let a = if self.fijado { core::slice::from_mut(&mut self.otro) } else { &mut self.vecinos[..self.cuantos] };
        for mac in a {
            unsafe {
                sys::sceNetAdhocPdpSend(self.pdp, mac.as_mut_ptr(), PUERTO as u32, d.as_mut_ptr() as *mut c_void, d.len() as u32, 0, 1);
            }
        }
    }

    /// El otro jugador es quien envió el último paquete: los de los demás ya no cuentan.
    pub fn fijar(&mut self) {
        self.otro = self.de;
        self.fijado = true;
    }

    /// Un paquete del otro, si hay (su largo); mientras no se sepa quién es, de cualquiera.
    pub unsafe fn recibir(&mut self, d: &mut [u8]) -> Option<usize> {
        if self.pdp < 0 {
            return None;
        }
        unsafe {
            let (mut puerto, mut largo) = (0u16, d.len() as i32);
            let r = sys::sceNetAdhocPdpRecv(self.pdp, self.de.as_mut_ptr(), &mut puerto, d.as_mut_ptr() as *mut c_void,
                &mut largo as *mut i32 as *mut c_void, 0, 1);
            if r < 0 {
                return None;
            }
            // de otra consola del mismo grupo: como si estuviera vacío
            Some(if !self.fijado || self.de[..6] == self.otro[..6] { (largo.max(0) as usize).min(d.len()) } else { 0 })
        }
    }

    pub unsafe fn cerrar(&mut self) {
        unsafe {
            if self.pdp >= 0 {
                sys::sceNetAdhocPdpDelete(self.pdp, 0);
            }
            if self.grupo {
                sys::sceNetAdhocctlDisconnect();
            }
            if self.ctl {
                sys::sceNetAdhocctlTerm();
            }
            if self.iniciado {
                sys::sceNetAdhocTerm();
            }
            if self.red {
                sys::sceNetTerm();
            }
            if self.adhoc {
                sys::sceUtilityUnloadNetModule(sys::NetModule::NetAdhoc);
            }
            if self.comun {
                sys::sceUtilityUnloadNetModule(sys::NetModule::NetCommon);
            }
        }
        *self = Adhoc::CERRADO;
    }
}
