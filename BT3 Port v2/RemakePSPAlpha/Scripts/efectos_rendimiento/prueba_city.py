#!/usr/bin/env python3
"""Programa de prueba: abre directo CPU contra CPU, 30 segundos, en City Ruins - Evening. Cambia una copia de Logic/, nunca el proyecto.

    python3 prueba_city.py <copia de Logic> [etiqueta]      (lo llama prueba_city.sh; la etiqueta sale en cada pasada de prueba_city.txt)

Va en su propia carpeta de la PSP y usa los datos y los mods de PSP/GAME/BudokaiTenkaichi 3. La pelea es siempre la misma (misma semilla).
Deja allí prueba_city.txt: FPS, GE y CPU de los 30 segundos, la lógica de la pelea por partes con sus peores cuadros y, por muestras, lo que
cuesta cada parte del cuadro. Claude para mofazz.
"""
import os
import sys

R = sys.argv[1] + "/src/"
PRUEBA = "[city]\\nauto = si\\np1 = 14\\np2 = 10\\nmapa = 29\\nready = no\\ndebug = no\\nmodo = agresivo\\ndificultad = 2\\n"
# PELEA="p1 p2 mapa": otra pelea, con ki y barras sin fin: las dos consolas no paran de lanzar técnicas (la de los efectos, "8 83 1")
if os.environ.get("PELEA"):
    p1, p2, mapa = os.environ["PELEA"].split()
    PRUEBA = PRUEBA.replace("p1 = 14", "p1 = " + p1).replace("p2 = 10", "p2 = " + p2).replace("mapa = 29", "mapa = " + mapa) + "p1_infinito = si\\np2_infinito = si\\n"
# LUCHA="p1 forma p2 forma": otros dos luchadores en la pelea de siempre, sin barras sin fin (Goku SSJ4 contra Vegeta: "21 3 10 0")
if os.environ.get("LUCHA"):
    p1, f1, p2, f2 = os.environ["LUCHA"].split()
    PRUEBA = PRUEBA.replace("p1 = 14", "p1 = %s\\np1_forma = %s" % (p1, f1)).replace("p2 = 10", "p2 = %s\\np2_forma = %s" % (p2, f2))
# LIBRE=<actualizaciones>: la pelea y el guion salen de pruebas.txt y guion.txt, junto a los datos del juego, y dura eso. Para medir una técnica
# suelta (p1_tecnica) sin compilar para cada una: medir_tecnicas.ps1
LIBRE = int(os.environ.get("LIBRE") or 0)
# misma semilla, la IA lleva a los dos y la vida no se acaba; 900 actualizaciones de 30 Hz
GUION = "A 7\\nT 0\\nI 1\\nY 30 0 40000\\nY 30 1 40000\\nN 900\\n"


def cambia(f, pares):
    s = open(R + f, encoding="utf-8", newline="").read().replace("\r\n", "\n")
    for a, b in pares:
        if s.count(a) != 1:
            raise SystemExit("%s: %d veces: %s" % (f, s.count(a), a[:90]))
        s = s.replace(a, b)
    open(R + f, "w", encoding="utf-8", newline="").write(s)


cambia("datos/carpeta.rs", [("/// En el hilo principal, al arrancar.\n", """/// Los datos, los del juego ya instalado en la misma tarjeta (ms0: o ef0:).
pub unsafe fn del_juego() {
    unsafe {
        let ruta = &mut *(&raw mut RUTA);
        let disco = if ruta[0] == b'e' { b"ef0:" } else { b"ms0:" };
        let r = b"ms0:/PSP/GAME/BudokaiTenkaichi 3/\\0";
        ruta[..r.len()].copy_from_slice(r);
        ruta[..4].copy_from_slice(disco);
        sys::sceIoChdir(ruta.as_ptr());
    }
}

/// En el hilo principal, al arrancar.
""")])
s = open(R + "interfaz/registro.rs", encoding="utf-8").read()
open(R + "interfaz/registro.rs", "w", encoding="utf-8").write(s.replace('b"registro.txt\\0"', 'b"prueba_registro.txt\\0"'))
if not LIBRE:
    cambia("interfaz/pruebas.rs", [
    ('    let hay = match leer(b"pruebas.txt\\0", buf) {',
     '    const FIJA: &[u8] = b"%s";\n    buf[..FIJA.len()].copy_from_slice(FIJA);\n    let hay = match Some(FIJA.len()) {' % PRUEBA),
    ('    let auto_n = leer(b"auto.txt\\0", buf).map(|n| {', '    let auto_n = None::<usize>.map(|n| {')])
# sin la traza: escribir en la tarjeta en cada paso falsearía la medida
cambia("combate/guion.rs", [
    ('    let mut buf = [0u8; 4096];\n    let n = crate::pruebas::leer(b"guion.txt\\0", &mut buf)?;\n    let g = Guion::leer(&buf[..n])?;\n'
     '    crate::registro::archivo(b"traza.txt\\0", &[b"# port"]);\n', '    let mut buf = [0u8; 4096];\n    let n = crate::pruebas::leer(b"guion.txt\\0", &mut buf)?;\n    let g = Guion::leer(&buf[..n])?;\n' if LIBRE
     else '    let g = Guion::leer(b"%s")?;\n' % GUION)])
cambia("graficos/caida.rs", [("pub const LENTO_US: u32 = 22_222;", "pub const LENTO_US: u32 = 0;"), ("const DESCANSO: u32 = 90;", "const DESCANSO: u32 = 20;")])
cambia("main.rs", [
    ("        mods::carpetas(); // antes de abrir nada", "        carpeta::buscar();\n        carpeta::del_juego();\n        mods::carpetas(); // antes de abrir nada"),
    ("        registro::empezar();\n        carpeta::buscar();\n", "        registro::empezar();\n"),
    ("            lejania: true,\n", "            lejania: false,\n"),
    ("static mut BARRA: bool = false;", "static mut BARRA: bool = true;"),
    ("                                if g.t < g.largo {\n", "                                if false {\n"),
    ("guion.filter(|g| g.t >= 0 && g.t < g.largo)", "guion.filter(|_| false)"),
    ("        b: [u8; 8192],", "        b: [u8; 32768],"), ("Texto { b: [0; 8192],", "Texto { b: [0; 32768],"),
    ("(ya || self.muestras >= 8)", "ya"),
    ('registro::anadir_a(b"caida_fps.txt\\0"', 'registro::anadir_a(b"prueba_city.txt\\0"'),
    ("            cuadros += 1;\n            let ahora", """            cuadros += 1;
            if prueba_city(guion_act.as_ref().map_or(-1, |g| g.t), &st_prev, pad.buttons.contains(CtrlButtons::CROSS), &mut app.pausa) {
                app.salir = true;
            }
            let ahora"""),
    ("            if aviso_t > 0 {", "            resultado_city(&mut st);\n            if aviso_t > 0 {"),
    ("/// La barra, encima de todo.", """/// La prueba de 30 segundos: cuadros, µs, suma de GE y de CPU, y el peor segundo.
struct City {
    n: u32,
    us: u64,
    ge: u64,
    cpu: u64,
    antes: u32,
    seg: (u32, u32),
    peor: u32,
    fin: bool,
    soltado: bool,
}
static mut CITY: City = City { n: 0, us: 0, ge: 0, cpu: 0, antes: 0, seg: (0, 0), peor: 999, fin: false, soltado: false };

/// Al acabar cada cuadro. `t`: la actualización de la pelea (-1, aún no ha empezado). Cierto cuando hay que salir.
#[inline(never)]
unsafe fn prueba_city(t: i32, st: &Stats, x: bool, pausa: &mut bool) -> bool {
    unsafe {
        let c = &mut *(&raw mut CITY);
        sys::scePowerTick(sys::PowerTick::All);
        if c.fin {
            c.soltado |= !x;
            *pausa = true;
            return x && c.soltado;
        }
        let ahora = sys::sceKernelGetSystemTimeLow();
        let us = ahora.wrapping_sub(core::mem::replace(&mut c.antes, ahora));
        if t < 1 {
            return false;
        }
        LOG.en = true;
        c.n += 1;
        c.us += us as u64;
        c.ge += st.ge_us as u64;
        c.cpu += st.cpu_us as u64;
        c.seg = (c.seg.0 + 1, c.seg.1 + us);
        if c.seg.1 >= 1_000_000 {
            c.peor = c.peor.min((c.seg.0 as u64 * 1_000_000 / c.seg.1 as u64) as u32);
            c.seg = (0, 0);
        }
        if t >= 900 {
            c.fin = true;
            LOG.en = false;
            *pausa = true;
            let num = |v: u64, b: &mut [u8; 24]| -> ([u8; 24], usize) {
                let r = registro::num(v as i64, b);
                let mut s = [0u8; 24];
                s[..r.len()].copy_from_slice(r);
                (s, r.len())
            };
            let n = c.n as u64;
            let v = [c.n as u64 * 10_000_000 / c.us.max(1), c.peor as u64, c.ge / n, c.cpu / n, n, c.us / 1000].map(|v| num(v, &mut [0; 24]));
            let d = |k: usize| &v[k].0[..v[k].1];
            registro::anadir_a(b"prueba_city.txt\\0", &[b"== ETIQUETA_City Ruins - Evening, 30 s: FPS x10 ", d(0), b", peor segundo ", d(1), b", GE ", d(2), b" us, CPU ", d(3),
                b" us, cuadros ", d(4), b", ms ", d(5), if mods::hay() { b", con mods" } else { b", sin mods" }]);
            escribir_logica();
        }
        false
    }
}

/// El resultado, al acabar.
#[inline(never)]
unsafe fn resultado_city(st: &mut Stats) {
    unsafe {
        let c = &*(&raw const CITY);
        if !c.fin {
            return;
        }
        sys::sceGuDisable(GuState::DepthTest);
        sys::sceGuDisable(GuState::Lighting);
        sys::sceGuDisable(GuState::Texture2D);
        sys::sceGuEnable(GuState::Blend);
        rect(96, 88, 288, 96, 0xD0000000, st);
        let n = c.n.max(1) as u64;
        let linea = |y: i32, que: &[u8], v: u64, decimales: bool, st: &mut Stats| {
            let mut s = [0u8; 32];
            let mut k = 0;
            let mut b = [0u8; 24];
            let mut pon = |t: &[u8]| {
                s[k..k + t.len()].copy_from_slice(t);
                k += t.len();
            };
            pon(que);
            pon(registro::num(if decimales { v / 10 } else { v } as i64, &mut b));
            if decimales {
                pon(b".");
                pon(registro::num((v % 10) as i64, &mut b));
            }
            texto::dibujar(112, y, 0xffffffff, &s[..k], st);
        };
        texto::dibujar(112, 96, 0xff80ff80, b"PRUEBA TERMINADA", st);
        linea(114, b"FPS de media:   ", n * 10_000_000 / c.us.max(1), true, st);
        linea(126, b"Peor segundo:   ", c.peor as u64, false, st);
        linea(138, b"GPU, ms:        ", c.ge / n / 100, true, st);
        linea(150, b"CPU, ms:        ", c.cpu / n / 100, true, st);
        texto::dibujar(112, 168, 0xffa0a0a0, b"X: salir", st);
    }
}

/// La barra, encima de todo."""),
])

# ---- la lógica por partes: cada corte apunta a su parte el tiempo desde el anterior
PARTES = ["preparar", "ia jugador", "ia rival", "golpes de tecnicas", "sonidos", "contacto cuerpos", "mover jugador", "mover rival", "animaciones",
          "golpes y choques", "colisiones", "camara", "pedir efectos", "cara y pelo", "pose entre pasos", "formas", "escena", "escombros", "mando", "cargas", "cambios", "repeticion", "tras mover"]
PREP, IA1, IA2, GTEC, SON, CUERPO, JUG, RIV, ANIM, GOLPES, COLIS, CAM, FX, CARA, POSE, FORMAS, ESCENA, ESCOMBROS, MANDO, CARGAS, CAMBIOS, REP, TRAS = range(23)


def corte(p):
    return "crate::logica_corte(%d);\n" % p


def antes(texto, p):
    """El corte `p` justo antes de `texto`, con su mismo margen."""
    margen = texto[:len(texto) - len(texto.lstrip(" "))]
    return texto, margen + corte(p) + texto


cambia("main.rs", [
    antes("            if fundido.acabado() {\n                esperar_ge();", FORMAS),
    ("                        destructibles::paso();\n", "                        " + corte(ESCENA) + "                        destructibles::paso();\n                        " + corte(ESCOMBROS)),
    antes("                // Peek (la última muestra, sin esperar): Read se bloquea", ESCENA),
    antes("                    if bat.piloto && !app.pausa && !asalto.posando() {\n                        let i = equipos[0]", MANDO),
    antes("                    mirar_la_repeticion(nuevo, app.pausa, &cpu);", PREP),
    antes("                    // señal de fin: tras un ataque del P1, el combate quieto 1 s", REP),
    antes("                cam.paso();\n                if let Some(i) = app.cargar.take()", PREP),
    antes("                // ---- animación: peticiones del menú y avance", CARGAS),
    antes("                    poner_cambios(&mut bat, &mut cpu, &params, &app", PREP),
    antes("                    if equipos[0].varios() || equipos[1].varios() {\n                        let salud", CAMBIOS),
    antes("                    // la espera antes del Ready: entrada neutra para el jugador", IA1),
    antes("                    // la pasada de golpes de las técnicas, con lo que dejó", PREP),
    antes("                    if !app.pausa {\n                        sonidos_tocar(", GTEC),
    antes("                    // guion de prueba (guion.txt, combate/guion.rs): sus entradas en vez del mando", SON),
    antes("                    // avance de la animación y, si este paso prueba un golpe", PREP),
    ("                    bat.paso(&entrada, &params);\n", "                    " + corte(CUERPO) + "                    bat.paso(&entrada, &params);\n                    " + corte(JUG)),
    antes("                    // modo agresivo: el oponente con IA en este paso, antes de aplicar", TRAS),
    antes("                        if cpu.b.accion == batalla::Accion::Tecnica {\n                            traer_especial(1,", RIV),
    ("                        cpu.b.colisionar();\n                        cpu.b.camara_tras_escenario();\n",
     "                        " + corte(ANIM) + "                        cpu.b.colisionar();\n                        " + corte(COLIS)
     + "                        cpu.b.camara_tras_escenario();\n                        " + corte(CAM)),
    antes("                    // BtlClash_Update: la secuencia de choque de la pareja", ANIM),
    antes("                    if let Some(a) = anims.as_ref() {\n                        // como el rival (BtlAnim_Play", GOLPES),
    antes("                    // rival: reacciones y víctima de la secuencia de los rush", ANIM),
    antes("                    let t_col = sys::sceKernelGetSystemTimeLow();", RIV),
    antes("                    // las cámaras, con los dos ya en su sitio", COLIS),
    antes("                    col_us += sys::sceKernelGetSystemTimeLow().wrapping_sub(t_col);", CAM),
    antes("                    // peticiones de efectos de este paso (efectos/combate_fx.rs).", GOLPES),
    antes("                mezclador::pausa(en_batalla && app.pausa);", FX),
    antes("                // pelo y cabeza (animacion/vivo.rs): la posición y el rumbo", SON),
    antes("                if en_batalla && k + 1 < pasos {", CARA),
    ("(&mut pelvis_riv_l, &mut pelvis_jug));\n                }\n", "(&mut pelvis_riv_l, &mut pelvis_jug));\n                    " + corte(POSE) + "                }\n"),
    ("            let t_logica = sys::sceKernelGetSystemTimeWide();\n", "            let t_logica = sys::sceKernelGetSystemTimeWide();\n            logica_empieza();\n"),
    ("            let logica_us = (sys::sceKernelGetSystemTimeWide() - t_logica) as u32;\n",
     "            " + corte(PREP) + "            let logica_us = (sys::sceKernelGetSystemTimeWide() - t_logica) as u32;\n"
     "            logica_acaba(pasos, logica_us, guion_act.as_ref().map_or(-1, |g| g.t));\n"),
    ("/// La prueba de 30 segundos: cuadros,", """const NL: usize = %d;
const PARTES_LOG: [&str; NL] = [%s];
#[derive(Clone, Copy)]
struct CuadroLog {
    total: u32,
    t: i32,
    pasos: u32,
    us: [u32; NL],
    /// De ellos, en consultas contra el escenario (combate/colision.rs), y cuántas.
    col: [u32; NL],
    n: [u32; NL],
    /// Y de ellos, lo que se llevaron los hilos de sonido.
    son: [u32; NL],
}
const CUADRO0: CuadroLog = CuadroLog { total: 0, t: 0, pasos: 0, us: [0; NL], col: [0; NL], n: [0; NL], son: [0; NL] };
struct Log {
    en: bool,
    antes: u32,
    /// Consulta en curso: cuántas anidadas y cuándo empezó la de fuera.
    dentro: (u32, u32),
    /// Consultas desde el último corte: µs y número.
    col: (u32, u32),
    ahora: CuadroLog,
    suma: [[u64; NL]; 4],
    /// Reloj de los hilos de sonido en el último corte y al empezar la prueba.
    son: u32,
    son0: u32,
    pasos: u32,
    cuadros: u32,
    peores: [CuadroLog; 8],
}
static mut LOG: Log = Log { en: false, antes: 0, dentro: (0, 0), col: (0, 0), ahora: CUADRO0, suma: [[0; NL]; 4], son: 0, son0: 0, pasos: 0, cuadros: 0,
    peores: [CUADRO0; 8] };

/// Lo que han corrido los hilos de sonido (µs, dando la vuelta).
unsafe fn reloj_son() -> u32 {
    unsafe {
        let mut t = 0u32;
        for id in mezclador::hilos() {
            let mut s: sys::SceKernelThreadRunStatus = core::mem::MaybeUninit::zeroed().assume_init();
            s.size = core::mem::size_of::<sys::SceKernelThreadRunStatus>();
            if id > 0 && sys::sceKernelReferThreadRunStatus(sys::SceUid(id), &mut s) >= 0 {
                t = t.wrapping_add(s.run_clocks.low);
            }
        }
        t
    }
}

#[inline(never)]
unsafe fn logica_empieza() {
    unsafe {
        let l = &mut *(&raw mut LOG);
        (l.ahora, l.col, l.antes) = (CUADRO0, (0, 0), sys::sceKernelGetSystemTimeLow());
        l.son = reloj_son();
        if l.cuadros == 0 {
            l.son0 = l.son;
        }
    }
}

/// Lo hecho desde el corte anterior es de la parte `p`.
#[inline(never)]
pub fn logica_corte(p: usize) {
    unsafe {
        let l = &mut *(&raw mut LOG);
        if !l.en {
            return;
        }
        let t = sys::sceKernelGetSystemTimeLow();
        l.ahora.us[p] += t.wrapping_sub(core::mem::replace(&mut l.antes, t));
        let (us, n) = core::mem::take(&mut l.col);
        l.ahora.col[p] += us;
        let son = reloj_son();
        l.ahora.son[p] += son.wrapping_sub(core::mem::replace(&mut l.son, son));
        l.ahora.n[p] += n;
    }
}

#[inline(never)]
unsafe fn logica_acaba(pasos: u32, total: u32, t: i32) {
    unsafe {
        let l = &mut *(&raw mut LOG);
        if !l.en || pasos == 0 {
            return;
        }
        (l.ahora.total, l.ahora.pasos, l.ahora.t) = (total, pasos, t);
        l.pasos += pasos;
        l.cuadros += 1;
        for i in 0..NL {
            l.suma[0][i] += l.ahora.us[i] as u64;
            l.suma[1][i] += l.ahora.col[i] as u64;
            l.suma[2][i] += l.ahora.n[i] as u64;
            l.suma[3][i] += l.ahora.son[i] as u64;
        }
        if let Some(k) = l.peores.iter().position(|x| x.total < total) {
            l.peores[k..].rotate_right(1);
            l.peores[k] = l.ahora;
        }
    }
}

/// Mide una consulta contra el escenario mientras vive.
pub struct Consulta;
pub fn consulta() -> Consulta {
    unsafe {
        let l = &mut *(&raw mut LOG);
        if l.dentro.0 == 0 {
            l.dentro.1 = sys::sceKernelGetSystemTimeLow();
        }
        l.dentro.0 += 1;
    }
    Consulta
}
impl Drop for Consulta {
    fn drop(&mut self) {
        unsafe {
            let l = &mut *(&raw mut LOG);
            l.dentro.0 -= 1;
            if l.dentro.0 == 0 {
                l.col.0 += sys::sceKernelGetSystemTimeLow().wrapping_sub(l.dentro.1);
                l.col.1 += 1;
            }
        }
    }
}

/// Una línea por parte (µs por cuadro, por paso y en consultas) y una por cada uno de los peores cuadros.
#[inline(never)]
unsafe fn escribir_logica() {
    unsafe {
        let l = &*(&raw const LOG);
        let t = &mut *(&raw mut caida_texto::PENDIENTE);
        let (c, p) = (l.cuadros.max(1) as u64, l.pasos.max(1) as u64);
        t.poner(b"LOGICA cuadros ").num(c as i64).poner(b" pasos ").num(p as i64).poner(b" hilos de sonido por cuadro ")
            .num((reloj_son().wrapping_sub(l.son0) as u64 / c) as i64).poner(b"\\r\\n");
        for i in 0..NL {
            t.poner(b"  L ").poner(PARTES_LOG[i].as_bytes()).poner(b": cuadro ").num((l.suma[0][i] / c) as i64).poner(b" paso ").num((l.suma[0][i] / p) as i64)
                .poner(b" escenario ").num((l.suma[1][i] / c) as i64).poner(b" consultas x100 ").num((l.suma[2][i] * 100 / c) as i64).poner(b" sonido ").num((l.suma[3][i] / c) as i64).poner(b"\\r\\n");
        }
        // lo que cuesta cada llamada al sistema que se hace en un paso, en décimas de µs
        let mide = |f: &mut dyn FnMut()| {
            let a = sys::sceKernelGetSystemTimeLow();
            for _ in 0..100 {
                f();
            }
            (sys::sceKernelGetSystemTimeLow().wrapping_sub(a) / 10) as i64
        };
        let mut pad = SceCtrlData::default();
        t.poner(b"LLAMADAS (x0.1 us): hora ").num(mide(&mut || { core::hint::black_box(sys::sceKernelGetSystemTimeLow()); }))
            .poner(b" memoria total ").num(mide(&mut || { core::hint::black_box(sys::sceKernelTotalFreeMemSize()); }))
            .poner(b" memoria mayor ").num(mide(&mut || { core::hint::black_box(sys::sceKernelMaxFreeMemSize()); }))
            .poner(b" mando ").num(mide(&mut || { sys::sceCtrlPeekBufferPositive(&mut pad, 1); }))
            .poner(b" reloj sonido ").num(mide(&mut || { core::hint::black_box(reloj_son()); })).poner(b"\\r\\n");
        for x in l.peores.iter() {
            t.poner(b"  PEOR t ").num(x.t as i64).poner(b" pasos ").num(x.pasos as i64).poner(b" total ").num(x.total as i64).poner(b":");
            for i in (0..NL).filter(|&i| x.us[i] >= 100) {
                t.poner(b" ").poner(PARTES_LOG[i].as_bytes()).poner(b" ").num(x.us[i] as i64).poner(b" (").num(x.col[i] as i64).poner(b" en ")
                    .num(x.n[i] as i64).poner(b", son ").num(x.son[i] as i64).poner(b"),");
            }
            t.poner(b"\\r\\n");
        }
        t.muestras += 1;
    }
}

/// La prueba de 30 segundos: cuadros,""" % (len(PARTES), ", ".join('"%s"' % x for x in PARTES))),
])
cambia("combate/cpu.rs", [
    ("        self.pensar(jug, riv, pj, p);\n        let e = entrada_ia(self.salida, &mut self.botones_ant, &mut self.r3);\n        self.elige",
     "        " + corte(RIV) + "        self.pensar(jug, riv, pj, p);\n        " + corte(IA2)
     + "        let e = entrada_ia(self.salida, &mut self.botones_ant, &mut self.r3);\n        self.elige"),
    ("        contacto(&mut self.b);\n        self.b.paso(&e, p);\n        self.b.evento.take()",
     "        " + corte(RIV) + "        contacto(&mut self.b);\n        " + corte(CUERPO) + "        self.b.paso(&e, p);\n        self.b.evento.take()"),
])
# las consultas contra el escenario: las funciones públicas de colision.rs que recorren la malla
s = open(R + "combate/colision.rs", encoding="utf-8").read().replace("\r\n", "\n")
for f in ("suelo", "suelo_con_flags", "mover_esfera", "mover_esfera_normal", "mover_esfera_contacto", "barrer_disparo", "golpear_objetos", "barrer_disparo_normal",
          "barrer_esfera", "segmento_cortado"):
    i = s.index("\npub fn %s(" % f)
    j = s.index("{\n", i) + 2
    s = s[:j] + "    let _mide = crate::consulta();\n" + s[j:]
open(R + "combate/colision.rs", "w", encoding="utf-8").write(s)
s = open(R + "sonido/mezclador.rs", encoding="utf-8").read()
open(R + "sonido/mezclador.rs", "w", encoding="utf-8").write(s + "\npub fn hilos() -> [i32; 2] {\n    [HILO_MEZCLA.load(Ordering::Relaxed), HILO_SALIDA.load(Ordering::Relaxed)]\n}\n")
etiqueta = "[%s] " % sys.argv[2] if len(sys.argv) > 2 and sys.argv[2] else ""
cambia("main.rs", [("== ETIQUETA_City", "== %sCity" % etiqueta)])

# ---- el terreno por partes (la línea TERRENO, en µs por cuadro)
TERR = ["arbol de teselas", "ordenar", "objetos", "lotes", "arboles", "animados", "impostores", "sombras", "resto", "superficies"]
s = open(R + "graficos/escenario.rs", encoding="utf-8").read()
for texto, parte, veces, detras in [
        ("            st.mapa_rec_us = sys::sceKernelGetSystemTimeLow().wrapping_sub(t_rec);\n", 0, 1, True),
        ("            // los objetos rompibles: la versión que toca de cada uno, por lotes", 1, 1, False),
        ("            let base_obj = crate::reserva_esc::ver(&raw const OBJETOS).as_ptr();\n            for k in 0..nc {", 2, 1, False),
        ("ns = self.dibujar_arboles(vista, &pir, diag, st, ns);", 3, 2, False), ("ns = self.dibujar_arboles(vista, &pir, diag, st, ns);", 4, 2, True),
        ("crate::animados::dibujar(vista, &pir, st);", 5, 2, True), ("self.dibujar_impostores(vista, &lejanos[..nlej], st);", 6, 2, True),
        ("ns = self.dibujar_sombras(vista, &pir, diag, st, ns);", 7, 2, True), ("            self.dibujar_trozos(vista, st);\n", 8, 1, True)]:
    if s.count(texto) != veces:
        raise SystemExit("escenario.rs: %d veces: %s" % (s.count(texto), texto[:90]))
    corta = " crate::terr_corte(%d); " % parte
    s = s.replace(texto, texto.rstrip("\n") + corta + ("\n" if texto.endswith("\n") else "") if detras else corta + texto)
open(R + "graficos/escenario.rs", "w", encoding="utf-8").write(s)
cambia("main.rs", [
    ("                e.dibujar(&vista, if en_batalla { 0.0 } else { ENCUADRE_X }, &app.diag, &mut st);\n",
     "                TERR.0 = t0;\n                e.dibujar(&vista, if en_batalla { 0.0 } else { ENCUADRE_X }, &app.diag, &mut st);\n"),
    ("                st.mapa_us = sys::sceKernelGetSystemTimeLow().wrapping_sub(t0);\n",
     "                st.mapa_us = sys::sceKernelGetSystemTimeLow().wrapping_sub(t0);\n                terr_corte(9);\n                terr_suma(&st);\n"),
    ("/// La prueba de 30 segundos: cuadros,", """const TERR_P: [&str; %d] = [%s];
/// El reloj del último corte, µs por parte, y: µs y lotes por la CPU, triángulos recortados, llamadas y cuadros.
static mut TERR: (u32, [u64; %d], [u64; 5]) = (0, [0; %d], [0; 5]);
pub fn terr_corte(p: usize) {
    unsafe {
        if (*(&raw const LOG)).en {
            let t = sys::sceKernelGetSystemTimeLow();
            (*(&raw mut TERR)).1[p] += t.wrapping_sub(core::mem::replace(&mut (*(&raw mut TERR)).0, t)) as u64;
        }
    }
}
unsafe fn terr_suma(st: &Stats) {
    unsafe {
        if (*(&raw const LOG)).en {
            for (a, b) in (*(&raw mut TERR)).2.iter_mut().zip([st.mapa_cpu_us, st.mapa_cpu, st.mapa_rec, st.mapa_llam, 1]) {
                *a += b as u64;
            }
        }
    }
}

/// La prueba de 30 segundos: cuadros,""" % (len(TERR), ", ".join('"%s"' % x for x in TERR), len(TERR), len(TERR))),
    ("""        // lo que cuesta cada llamada al sistema que se hace en un paso""", """        let e = &*(&raw const TERR);
        let k = e.2[4].max(1);
        t.poner(b"TERRENO");
        for (i, x) in TERR_P.iter().enumerate() {
            t.poner(if i == 0 { b": " as &[u8] } else { b", " }).poner(x.as_bytes()).poner(b" ").num((e.1[i] / k) as i64);
        }
        t.poner(b" | por la CPU us ").num((e.2[0] / k) as i64).poner(b", teselas ").num((e.2[1] / k) as i64).poner(b", recortados ").num((e.2[2] / k) as i64)
            .poner(b", llamadas ").num((e.2[3] / k) as i64).poner(b"\\r\\n");
        // lo que cuesta cada llamada al sistema que se hace en un paso"""),
])

# cuánto mira el camino de la CPU, por cuadro (la línea CERCA)
cambia("graficos/escenario.rs", [
    ("        let umbral = l.lado * K_LADO + C_LADO;\n", "        let umbral = l.lado * K_LADO + C_LADO;\n        crate::CERCA_N[0] += 1;\n        crate::CERCA_N[1] += nv as u32;\n        crate::CERCA_N[2] += (ni / 3) as u32;\n"),
    ("                if fuera[k] & SIN_XY != 0 {\n", "                if fuera[k] & SIN_XY != 0 {\n                    crate::CERCA_N[3] += 1;\n"),
])
cambia("graficos/profundidad.rs", [("        if let Some(w) = en_pantalla(t, fx, fy) {", "        unsafe { crate::CERCA_N[4] += 1 };\n        if let Some(w) = en_pantalla(t, fx, fy) {")])
cambia("main.rs", [
    ("pub fn terr_corte(p: usize) {", "/// Lotes, vértices, triángulos, vértices con x e y, y triángulos recortados para saber lo más cercano.\npub static mut CERCA_N: [u32; 5] = [0; 5];\npub fn terr_corte(p: usize) {"),
    ("        LOG.en = true;\n", "        if !LOG.en {\n            CERCA_N = [0; 5];\n        }\n        LOG.en = true;\n"),
    ("            .poner(b\", llamadas \").num((e.2[3] / k) as i64).poner(b\"\\\\r\\\\n\");\n".replace("\\\\", "\\"),
     "            .poner(b\", llamadas \").num((e.2[3] / k) as i64).poner(b\" | cerca (x10 por cuadro)\");\n        for x in CERCA_N {\n            t.poner(b\" \").num((x as u64 * 10 / k) as i64);\n        }\n        t.poner(b\"\\r\\n\");\n"),
])

# ---- los efectos por partes (la línea EFECTOS, en µs por cuadro)
MODS = ["ptcl", "cinta", "sprite", "animado", "rayos", "cadena", "quads", "anillos", "enlace", "rafaga"]
EFX = ["tecnicas y disparos"] + ["mover " + m for m in MODS] + ["aura baja"] + ["dibujar " + m for m in ["cinta", "sprite", "animado", "rayos", "cadena", "quads", "anillos", "enlace", "ptcl"]] \
    + ["mallas, trazos y golpes", "auras y brillos", "resto", "lista", "aire", "agua y pared", "preparar", "luchador 1", "luchador 2", "golpes y lineas"]
s = open(R + "efectos/emisor.rs", encoding="utf-8").read()
for i, m in enumerate(MODS):
    for a in ("        self.%s.paso();\n" % m, "        self.%s.paso(&mut self.ptcl.azar);\n" % m):
        if a in s:
            assert s.count(a) == 1
            s = s.replace(a, a + "        crate::ef_corte(%d);\n" % (1 + i))
i = s.index("            self.cinta.dibujar(&h, ojo, st);")
c, d = s[:i], s[i:]
for k, m in enumerate(["cinta", "sprite", "animado", "rayos", "cadena", "quads", "anillos", "enlace", "ptcl"]):
    a = "            self.%s.dibujar(&h, ojo, st);\n" % m
    assert d.count(a) == 1
    d = d.replace(a, a + "            crate::ef_corte(%d);\n" % (12 + k))
open(R + "efectos/emisor.rs", "w", encoding="utf-8").write(c + d)
cambia("main.rs", [
    ("                            let t_ef = sys::sceKernelGetSystemTimeWide();\n", "                            let t_ef = sys::sceKernelGetSystemTimeWide();\n                            ef_corte(99);\n"),
    ("                            partes.paso();\n", "                            ef_corte(0);\n                            partes.paso();\n                            ef_cuenta(partes);\n"),
    ("                        ritmo_ef.camara(bat.cam.ojo, bat.cam.mira);\n", "                        ef_corte(99);\n                        ritmo_ef.camara(bat.cam.ojo, bat.cam.mira);\n"),
    ("                            (*(&raw const PARTES)).dibujar(&hoja_efecto, g(bat.cam.ojo), &mut st);\n",
     "                            ef_corte(11);\n                            (*(&raw const PARTES)).dibujar(&hoja_efecto, g(bat.cam.ojo), &mut st);\n"),
    ("                        st.carga_us = (sys::sceKernelGetSystemTimeWide() - t_carga) as u32;\n", "                        st.carga_us = (sys::sceKernelGetSystemTimeWide() - t_carga) as u32;\n                        ef_corte(21);\n"),
    ("                        match accion {\n                            ritmo_pose::Accion::Grabar(b) => {\n", "                        ef_corte(22);\n                        match accion {\n                            ritmo_pose::Accion::Grabar(b) => {\n"),
    ("                    aire_del_escenario(&bat, &cpu, &riv,", "                    ef_corte(24);\n                    aire_del_escenario(&bat, &cpu, &riv,"),
    ("                    // efectos del agua (EftWater_Update a 30 Hz y EftWater_Draw)\n", "                    ef_corte(25);\n"),
    ("            if en_batalla && cargado.is_some() && matches!(app.modo, ModoTest::Pasivo | ModoTest::Agresivo) {\n                // silueta", "            ef_corte(26);\n            if en_batalla && cargado.is_some() && matches!(app.modo, ModoTest::Pasivo | ModoTest::Agresivo) {\n                // silueta"),
    ("                                efe_sal_r = Some(efe_r);\n                            }\n", "                                efe_sal_r = Some(efe_r);\n                            }\n                            ef_corte(29);\n"),
    ("                            ranuras.paso_con_batalla(&mut efe, bat", "                            ef_corte(27);\n                            ranuras.paso_con_batalla(&mut efe, bat"),
    ("                                let carga_r = &mut *(&raw mut CARGA_R);\n                                let pide", "                                ef_corte(28);\n                                let carga_r = &mut *(&raw mut CARGA_R);\n                                let pide"),
    ("                            imp.paso(app.pausa, &ctx, partes);\n", "                            ef_corte(30);\n                            imp.paso(app.pausa, &ctx, partes);\n"),
    ("            medida_cpu_marca(medida_cpu::Parte::Efectos);\n            if alfa_pendiente {", "            ef_corte(23);\n            medida_cpu_marca(medida_cpu::Parte::Efectos);\n            if alfa_pendiente {"),
    ("/// La prueba de 30 segundos: cuadros,", """const EFX_P: [&str; %d] = [%s];
static mut EFX: (u32, [u64; %d], [u64; 4]) = (0, [0; %d], [0; 4]);
pub fn ef_corte(p: usize) {
    unsafe {
        if (*(&raw const LOG)).en {
            let t = sys::sceKernelGetSystemTimeLow();
            let d = t.wrapping_sub(core::mem::replace(&mut (*(&raw mut EFX)).0, t)) as u64;
            if p < EFX_P.len() {
                (*(&raw mut EFX)).1[p] += d;
            }
        }
    }
}
/// Pasos, emisores y partículas vivos, y las más que hubo a la vez.
unsafe fn ef_cuenta(p: &emisor::Partes) {
    unsafe {
        if (*(&raw const LOG)).en {
            let (e, n) = (p.ptcl.emisores_vivos() as u64, p.ptcl.resumen().0 as u64);
            let c = &mut (*(&raw mut EFX)).2;
            (c[0], c[1], c[2], c[3]) = (c[0] + 1, c[1] + e, c[2] + n, c[3].max(n));
        }
    }
}

/// La prueba de 30 segundos: cuadros,""" % (len(EFX), ", ".join('"%s"' % x for x in EFX), len(EFX), len(EFX))),
    ("        // lo que cuesta cada llamada al sistema que se hace en un paso", """        let e = &*(&raw const EFX);
        t.poner(b"EFECTOS");
        for (i, x) in EFX_P.iter().enumerate() {
            t.poner(if i == 0 { b": " as &[u8] } else { b", " }).poner(x.as_bytes()).poner(b" ").num((e.1[i] / c) as i64);
        }
        let k = e.2[0].max(1);
        t.poner(b" | pasos ").num(e.2[0] as i64).poner(b", emisores ").num((e.2[1] / k) as i64).poner(b", particulas ").num((e.2[2] / k) as i64)
            .poner(b", maximo ").num(e.2[3] as i64).poner(b"\\r\\n");
        // lo que cuesta cada llamada al sistema que se hace en un paso"""),
])

if LIBRE:
    cambia("main.rs", [("        if t >= 900 {", "        if t >= %d {" % LIBRE)])
