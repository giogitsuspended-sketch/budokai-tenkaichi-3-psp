//! Sustituto en el PC de las partes de rust-psp que usa la lógica de batalla (solo para compilar y simular
//! `Logic/src/combate/batalla.rs` y `Logic/src/camara/camara_juego.rs` sin la PSP). `sceIoOpen` / `sceIoRead` leen
//! el archivo de verdad del disco, así que el simulador usa el `c<pers>_param.bin` que se le indique.
#![allow(non_snake_case)]
pub mod sys {
    use std::sync::Mutex;

    /// Archivos abiertos por descriptor (las pruebas corren en paralelo: cada una con el suyo).
    static ABIERTOS: Mutex<Vec<(i32, Vec<u8>, usize)>> = Mutex::new(Vec::new());
    static SIGUIENTE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(3);

    #[derive(Clone, Copy)]
    pub struct IoOpenFlags(#[allow(dead_code)] u32);
    impl IoOpenFlags {
        pub const RD_ONLY: IoOpenFlags = IoOpenFlags(1);
    }
    #[derive(Clone, Copy)]
    pub struct SceUid(pub i32);

    pub unsafe fn sceIoOpen(p: *const u8, _f: IoOpenFlags, _m: i32) -> SceUid {
        let ruta = unsafe { std::ffi::CStr::from_ptr(p as *const core::ffi::c_char) }.to_string_lossy().into_owned();
        match std::fs::read(&ruta) {
            Ok(d) => {
                let fd = SIGUIENTE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                ABIERTOS.lock().unwrap().push((fd, d, 0));
                SceUid(fd)
            }
            Err(_) => SceUid(-1),
        }
    }
    #[derive(Clone, Copy)]
    pub enum IoWhence {
        Set,
    }

    pub unsafe fn sceIoLseek32(fd: SceUid, o: i32, _w: IoWhence) -> i32 {
        let mut g = ABIERTOS.lock().unwrap();
        let Some((_, d, pos)) = g.iter_mut().find(|e| e.0 == fd.0) else { return -1 };
        *pos = (o.max(0) as usize).min(d.len());
        *pos as i32
    }

    pub unsafe fn sceIoRead(fd: SceUid, b: *mut core::ffi::c_void, n: u32) -> i32 {
        let mut g = ABIERTOS.lock().unwrap();
        let Some((_, d, pos)) = g.iter_mut().find(|e| e.0 == fd.0) else { return -1 };
        let k = (n as usize).min(d.len() - *pos);
        unsafe { core::ptr::copy_nonoverlapping(d.as_ptr().add(*pos), b as *mut u8, k) };
        *pos += k;
        k as i32
    }
    pub unsafe fn sceKernelDcacheWritebackAll() {}
    pub unsafe fn sceIoClose(fd: SceUid) -> i32 {
        ABIERTOS.lock().unwrap().retain(|e| e.0 != fd.0);
        0
    }
}
pub mod math {
    pub unsafe fn sinf(a: f32) -> f32 {
        a.sin()
    }
    pub unsafe fn cosf(a: f32) -> f32 {
        a.cos()
    }
}
