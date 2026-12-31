//! Árbol de menús, navegación y estado de la aplicación. El dibujo está en main.rs.
//! Controles: arriba/abajo mover, X aceptar, O volver, izquierda/derecha cambiar valores (volumen, debug, idioma).

use crate::modelo::personajes;
use crate::escena::MAPAS;
use crate::escenario::escenarios;
use crate::cielo::cielos;
use crate::indices::{linea, pagina, Linea};

/// Añade "< Anterior" / "Siguiente >" tras los elementos de una página.
fn paginas(it: &mut Items, ant: bool, sig: bool) {
    if ant {
        it.add("< Anterior");
    }
    if sig {
        it.add("Siguiente >");
    }
}

/// Cambia de página y pone el cursor arriba.
fn pasar_pagina(m: &mut Menu, pag: &mut usize, adelante: bool) {
    *pag = if adelante { *pag + 1 } else { pag.saturating_sub(1) };
    m.pila[m.nivel].1 = 0;
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Id {
    Principal,
    /// Personaje: Cambiar personaje, Opciones P1, Opciones P2, Dificultad COM.
    MenuPersonaje,
    /// Cambiar personaje: Player 1 / Player 2 (abre la lista de personajes para ese lado).
    CambiarPersonaje,
    Personajes,
    Personaje,
    Estado,
    Animacion,
    Transformacion,
    Personalizacion,
    Color,
    Mapa,
    MapaLista,
    Cielo,
    Musica,
    Test,
    /// Test de batalla > Pruebas rápidas: las configuraciones de `pruebas.txt` (interfaz/pruebas.rs).
    Pruebas,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModoTest {
    Ninguno,
    Pasivo,
    Agresivo,
    CamaraLibre,
}

/// Estados del personaje (pendientes de desarrollar: hoy solo se elige y se muestra).
pub const ESTADOS: [&str; 30] = [
    "Idle", "Cargando ki", "Defendiendo",
    "Moviendo izquierda", "Moviendo derecha", "Moviendo adelante", "Moviendo atras",
    "Mov. con X izquierda", "Mov. con X derecha", "Mov. con X adelante", "Mov. con X atras",
    "Mov. rapido izquierda", "Mov. rapido derecha", "Mov. rapido adelante", "Mov. rapido atras",
    "Aturdido", "Cayendo", "Levantandose",
    // agregados (estan en la logica extraida)
    "Saltando", "Volando (reposo)", "Subiendo", "Bajando", "Paso lateral", "Desvanecimiento",
    "Ki blast", "Combo de golpes", "Smash cargado", "Recibiendo golpe", "Lanzado", "Derrotado",
];

/// Velocidad relativa a la del juego original (x1 = la del juego; ver RITMO_JUEGO en main.rs).
/// Animación del juego para cada estado (ids de las acciones en src/battle/btl_act_*.c). Las laterales son capas que el
/// juego mezcla sobre la animación principal; solas se ven como la pose de inclinación.
pub const ESTADO_ANIM: [u16; 30] = [
    0x000, 0x035, 0x0EF,             // reposo (0xB), carga de ki (0x37: 0x34 -> 0x35 bucle), guardia (0x38)
    0x00A, 0x00B, 0x008, 0x009,      // andar con lock-on (0xE): capas 0xA / 0xB, adelante 8, atras 9
    0x010, 0x013, 0x00D, 0x015,      // dash con X (0xF): capas 0x10 / 0x13 (bucle), 0xD bucle, 0x15 media vuelta
    0x01A, 0x01A, 0x019, 0x01A,      // dash rapido (0x19 / 0x1A)
    0x0B7, 0x021, 0x0E2,             // aturdido (0xD3), cayendo (0x11), levantarse (0xE1)
    0x01F, 0x026, 0x02B, 0x02C,      // salto (0x10), vuelo (reposo), subir (0x14), bajar (0x15)
    0x01B, 0x0F6, 0x071, 0x037,      // paso (0x1E), desvanecimiento (0x20), ki blast (0xAE), combo (0x44)
    0x04C, 0x0B9, 0x0BA, 0x0D6,      // smash cargado, golpe / derribo (0xDA), lanzado (0xDA aire), derrotado (0xF6)
];

pub const VELOCIDADES: [(&str, f32); 5] = [("x0.25", 0.25), ("x0.5", 0.5), ("x1", 1.0), ("x2", 2.0), ("x4", 4.0)];

pub const TRAJES: [&str; 4] = ["Traje 1 (original)", "Traje 2", "Traje 3", "Traje 4"];

/// Lo que se elige del Player 2 (el rival del test de batalla): personaje, forma, traje, variante dañada y estado.
#[derive(Clone, Copy)]
pub struct Jugador2 {
    pub personaje: usize,
    pub transformacion: usize,
    pub traje: usize,
    pub danado: bool,
    pub estado: usize,
}

impl Jugador2 {
    pub const fn nuevo() -> Self {
        Jugador2 { personaje: 0, transformacion: 0, traje: 0, danado: false, estado: 0 }
    }
}

pub struct App {
    /// Lado que editan los menús de Opciones (0 = Player 1, 1 = Player 2); fuera de batalla el visor muestra ese lado.
    pub lado: usize,
    /// Player 2 (el rival) y la petición de recargar su modelo y sus datos (lo hace el bucle principal).
    pub p2: Jugador2,
    pub recargar_p2: bool,
    pub personaje: usize,
    pub estado: usize,
    pub transformacion: usize,
    pub traje: usize,
    pub danado: bool,
    /// Pide recargar el modelo (forma, traje o variante cambiaron).
    pub recargar: bool,
    /// Animación actual del lado que muestra el visor, pausa y velocidad (índice de VELOCIDADES).
    pub anim: usize,
    /// Animación guardada del otro lado del visor (cada lado tiene la suya; se intercambian al cambiar de lado).
    pub anim_otro: usize,
    pub anim_largo: u16,
    pub pausa: bool,
    pub velocidad: usize,
    /// Peticiones para el bucle principal: animación concreta o paso a la siguiente / anterior que exista.
    pub anim_pedida: Option<usize>,
    pub anim_paso: i32,
    /// Mapa elegido: índice de escena::MAPAS y, a continuación, de escenario::escenarios() (terreno del juego); el
    /// cargado lo lleva el bucle principal.
    pub mapa: usize,
    pub mapa_cargado: usize,
    /// Cielo elegido (índice de cielo::cielos(); cielos().len() = sin cielo), el que está cargado (lo lleva el bucle
    /// principal) y si se dibuja también el fondo lejano (montañas, grupo 1 del escenario).
    pub cielo: usize,
    pub cielo_cargado: usize,
    pub montanas: bool,
    /// recortar el cielo en la CPU (el camino anterior) en vez de dejarlo al GE
    pub cielo_cpu: bool,
    /// Opciones de rendimiento (graficos/ritmo_pose.rs), activas por defecto: "Animacion PJ" = pose del jugador a 30
    /// FPS y la del rival a 30 / 20 según la distancia; "Animacion efectos" = efectos dibujados a 30 FPS.
    pub anim_pj: bool,
    pub anim_efectos: bool,
    /// "Sombra cel" (graficos/celshading.rs): sombra de 2 tonos de los peleadores, como el original.
    pub cel: bool,
    /// "Contorno" (graficos/celshading_ge.rs): línea oscura de la silueta de los peleadores (ObjOutline_Draw).
    pub contorno: bool,
    /// "Contorno: Completo": con las líneas de dentro (pelo, cara, mangas), como el juego.
    pub contorno_completo: bool,
    /// "Sombra suelo" (graficos/sombra_suelo.rs): sombra de los peleadores en el suelo (ObjShadow_*).
    pub sombra: crate::medida_ge::Sombra,
    /// "Brillo sol" (graficos/glare.rs): brillo del cuadro según el sol en pantalla (StgGlare_*).
    pub glare: bool,
    /// "Desenfoque" (graficos/lejania_ge.rs): el escenario lejano, borroso; los peleadores no.
    pub lejania: bool,
    /// Aura de carga de ki a baja resolución (graficos/aura_media.rs).
    pub aura_rapida: bool,
    /// "Diag GE" (diagnóstico del tiempo del GE, `DIAG_GE`): qué partes del cuadro no se dibujan (0 = todo). Solo quita
    /// llamadas de dibujo; la lógica, las poses y los pasos de 30 Hz siguen igual.
    pub diag_ge: usize,
    /// Página de las listas largas (indices::pagina): personajes, mapas y cielos.
    pub pag_pers: usize,
    pub pag_mapa: usize,
    pub pag_cielo: usize,
    /// opciones de diagnóstico del terreno (menú Mapa; escenario::Diag)
    pub diag: crate::escenario::Diag,
    /// Música: pista elegida (assets/bgm_NNN.adx = la música NNN del juego, archivo 0x10B16 + NNN), cuántas hay
    /// (las cuenta el arranque) y volumen de la música (0..9 como la opción del juego, 9 por defecto).
    pub cancion: usize,
    pub canciones: usize,
    pub volumen: i32,
    pub debug: bool,
    pub modo: ModoTest,
    /// El rival del test se queda en guardia (opción "Oponente en guardia").
    pub rival_guardia: bool,
    pub salir: bool,
    /// Personaje pedido (lo carga el bucle principal).
    pub cargar: Option<usize>,
    pub aviso: Texto,
    /// Prueba rápida lanzada (interfaz/pruebas.rs): el modo con que empezará el combate y si el rival se queda en
    /// guardia. El bucle principal lo pasa a `modo` cuando terminan las recargas de los dos lados y del mapa.
    pub prueba_pendiente: Option<(ModoTest, bool)>,
    /// La última prueba lanzada (SELECT en el menú la repite).
    pub ultima_prueba: Option<usize>,
    /// Lo de la prueba lanzada que actúa dentro del combate (sin Ready / Fight, ki y barras, técnica automática); los
    /// tests del menú Test de batalla vuelven a `Combate::NORMAL`.
    pub combate: crate::pruebas::Combate,
    /// Batería de habilidades en curso (`bateria = si`) y el modo de sus combates.
    pub bateria: Option<(crate::pruebas::Bateria, (ModoTest, bool))>,
}

impl App {
    /// Personaje, forma, traje y variante del lado que editan los menús de Opciones (`lado`).
    pub fn sel_personaje(&self) -> usize {
        if self.lado == 1 { self.p2.personaje } else { self.personaje }
    }
    pub fn sel_transformacion(&self) -> usize {
        if self.lado == 1 { self.p2.transformacion } else { self.transformacion }
    }
    pub fn sel_traje(&self) -> usize {
        if self.lado == 1 { self.p2.traje } else { self.traje }
    }
    pub fn sel_danado(&self) -> bool {
        if self.lado == 1 { self.p2.danado } else { self.danado }
    }
    /// Cambia la variante dañada del lado editado y pide su recarga.
    fn alternar_danado(&mut self) {
        if self.lado == 1 {
            self.p2.danado = !self.p2.danado;
            self.recargar_p2 = true;
        } else {
            self.danado = !self.danado;
            self.recargar = true;
        }
    }
}

/// El visor muestra al Player 2: solo dentro de sus menús (su lista de personajes y Opciones P2 con sus submenús);
/// en todos los demás, el Player 1.
pub fn visor_p2(m: &Menu, app: &App) -> bool {
    app.lado == 1 && m.pila[1..=m.nivel].iter().any(|(id, _)| matches!(id, Id::Personaje | Id::Personajes))
}

/// Pasa al nivel `nivel` de la pila (1 = el menú Personaje desde cualquier submenú suyo).
fn ir_a_nivel(m: &mut Menu, nivel: usize) {
    m.nivel = nivel.min(m.nivel);
}

/// Cambia la dificultad de la CPU (Dificultad COM) un paso adelante o atrás.
fn cambiar_dificultad(app: &mut App, adelante: bool) {
    let n = crate::ia::NIVELES_CPU.len();
    unsafe {
        let v = &mut *(&raw mut crate::ia::NIVEL_ELEGIDO);
        *v = (*v + if adelante { 1 } else { n - 1 }) % n;
        app.aviso = texto("Dificultad COM: ");
        anadir(&mut app.aviso, crate::ia::NIVELES_CPU[*v].1);
    }
}

pub type Texto = [u8; 48];

/// Texto de la pantalla (traducido con `idioma::tr` si el idioma es inglés).
pub fn texto(s: &str) -> Texto {
    let s = crate::idioma::tr(s);
    let mut t = [0u8; 48];
    for (i, b) in s.bytes().take(47).enumerate() {
        t[i] = b;
    }
    t
}

/// Añade texto a un buffer terminado en 0.
pub fn anadir(t: &mut Texto, s: &str) {
    let s = crate::idioma::tr(s);
    let mut n = t.iter().position(|&b| b == 0).unwrap_or(47);
    for b in s.bytes() {
        if n >= 47 {
            break;
        }
        t[n] = b;
        n += 1;
    }
    t[n] = 0;
}

pub fn anadir_num(t: &mut Texto, mut v: i64) {
    let mut buf = [0u8; 20];
    let mut i = buf.len();
    let neg = v < 0;
    if neg {
        v = -v;
    }
    loop {
        i -= 1;
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    if neg {
        i -= 1;
        buf[i] = b'-';
    }
    anadir(t, core::str::from_utf8(&buf[i..]).unwrap_or("?"));
}

pub struct Items {
    pub titulo: Texto,
    pub n: usize,
    pub txt: [Texto; 32],
}

impl Items {
    fn nuevo(titulo: &str) -> Self {
        Items { titulo: texto(titulo), n: 0, txt: [[0; 48]; 32] }
    }
    fn add(&mut self, s: &str) -> &mut Texto {
        self.txt[self.n] = texto(s);
        self.n += 1;
        &mut self.txt[self.n - 1]
    }
}

pub struct Menu {
    pub pila: [(Id, usize); 8],
    pub nivel: usize,
}

impl Menu {
    pub fn nuevo() -> Self {
        Menu { pila: [(Id::Principal, 0); 8], nivel: 0 }
    }
    pub fn actual(&self) -> (Id, usize) {
        self.pila[self.nivel]
    }
    fn abrir(&mut self, id: Id) {
        if self.nivel + 1 < self.pila.len() {
            self.nivel += 1;
            self.pila[self.nivel] = (id, 0);
        }
    }
    fn volver(&mut self) {
        if self.nivel > 0 {
            self.nivel -= 1;
        }
    }
    fn al_principal(&mut self) {
        self.nivel = 0;
    }
}

/// Opciones de un menú según el estado actual.
/// Valores de "Diag GE" (`App::diag_ge`): 0 todo, 1 sin peleadores, 2 sin cielo, 3 sin HUD, 4 sin efectos, 5 solo
/// peleadores (sin cielo, HUD ni efectos; el escenario se quita en el menú Mapa), 6 peleadores recortados (se dibujan
/// con el recorte del GE en 1 píxel: transforma todos los vértices pero casi no rellena; la diferencia con "Todo" es
/// el coste de rellenar sus píxeles, como el recorte de diagnóstico del escenario). Para ver en la PSP real qué parte
/// se lleva el tiempo G del OSD.
pub const DIAG_GE: [&str; 7] =
    ["Todo", "Sin peleadores", "Sin cielo", "Sin HUD", "Sin efectos", "Solo peleadores", "Peleadores recortados"];

pub fn items(id: Id, app: &App) -> Items {
    match id {
        Id::Principal => {
            let mut it = Items::nuevo("MENU");
            it.add("Personaje");
            it.add("Mapa");
            it.add("Musica");
            it.add("Test de batalla");
            let d = it.add("Mostrar Debug: ");
            anadir(d, if app.debug { "Si" } else { "No" });
            // idioma de la interfaz (opción del port, interfaz/idioma.rs)
            let l = it.add("Idioma: ");
            anadir(l, if crate::idioma::ingles() { "English" } else { "Espanol" });
            let a = it.add("Animacion PJ: ");
            anadir(a, if app.anim_pj { "30 - 20 dinamico" } else { "60" });
            let e = it.add("Animacion efectos: ");
            anadir(e, if app.anim_efectos { "30 FPS" } else { "60" });
            let c = it.add("Sombra cel: ");
            anadir(c, if app.cel { "Si" } else { "No" });
            let o = it.add("Contorno: ");
            anadir(o, if !app.contorno { "No" } else if app.contorno_completo { "Completo" } else { "Silueta" });
            let s = it.add("Sombra suelo: ");
            anadir(s, match app.sombra {
                crate::medida_ge::Sombra::Ligera => "Ligera",
                crate::medida_ge::Sombra::Entera => "Detallada",
                crate::medida_ge::Sombra::No => "No",
            });
            let b = it.add("Brillo sol: ");
            anadir(b, if app.glare { "Si" } else { "No" });
            let g = it.add("Diag GE: ");
            anadir(g, DIAG_GE[app.diag_ge % DIAG_GE.len()]);
            anadir(it.add("Terreno: "), match unsafe { *(&raw const crate::escenario::PEDIDA) } {
                crate::terreno_seguido::Lectura::Seguido => "normal",
                crate::terreno_seguido::Lectura::Seguido16 => "16 bits",
            });
            anadir(it.add("Aura de ki: "), if app.aura_rapida { "Rapida" } else { "Detallada" });
            anadir(it.add("Desenfoque: "), if app.lejania { "Si" } else { "No" });
            it.add("Medir GE");
            it.add("Medir CPU");
            it.add("Salir a XMB");
            it
        }
        Id::MenuPersonaje => {
            let mut it = Items::nuevo("PERSONAJE");
            it.add("Cambiar personaje");
            it.add("Opciones P1");
            it.add("Opciones P2");
            let d = it.add("Dificultad COM: < ");
            anadir(d, crate::ia::NIVELES_CPU[unsafe { *(&raw const crate::ia::NIVEL_ELEGIDO) }
                .min(crate::ia::NIVELES_CPU.len() - 1)].1);
            anadir(d, " >");
            it.add("Volver a menu");
            it
        }
        Id::CambiarPersonaje => {
            let mut it = Items::nuevo("CAMBIAR PERSONAJE");
            let p1 = it.add("Player 1: ");
            anadir(p1, personajes()[app.personaje].nombre);
            let p2 = it.add("Player 2: ");
            anadir(p2, personajes()[app.p2.personaje].nombre);
            it.add("Volver");
            it
        }
        Id::Personajes => {
            let mut it = Items::nuevo(if app.lado == 1 { "PERSONAJE P2" } else { "PERSONAJE P1" });
            let (ini, fin, ant, sig) = pagina(personajes().len(), app.pag_pers);
            for p in personajes()[ini..fin].iter() {
                it.add(p.nombre);
            }
            paginas(&mut it, ant, sig);
            it.add("Volver");
            it
        }
        Id::Personaje => {
            let mut it = Items::nuevo(personajes()[app.sel_personaje()].nombre);
            anadir(&mut it.titulo, if app.lado == 1 { " (P2)" } else { " (P1)" });
            for s in ["Estado", "Animacion", "Transformacion", "Personalizacion", "Color", "Volver al menu"] {
                it.add(s);
            }
            it
        }
        Id::Estado => {
            let mut it = Items::nuevo("ESTADO");
            for s in ESTADOS.iter() {
                it.add(s);
            }
            it.add("Volver");
            it
        }
        Id::Animacion => {
            let mut it = Items::nuevo("ANIMACION");
            let a = it.add("Id: < 0x");
            for sh in [8, 4, 0] {
                let d = (app.anim >> sh) & 15;
                let c = [if d < 10 { b'0' + d as u8 } else { b'A' + d as u8 - 10 }];
                anadir(a, core::str::from_utf8(&c).unwrap_or("?"));
            }
            anadir(a, " >  ");
            anadir_num(a, app.anim_largo as i64);
            anadir(a, " f");
            let p = it.add("Pausa: ");
            anadir(p, if app.pausa { "Si" } else { "No" });
            let v = it.add("Velocidad: < ");
            anadir(v, VELOCIDADES[app.velocidad].0);
            anadir(v, " >");
            it.add("Reiniciar");
            it.add("Volver");
            it
        }
        Id::Transformacion => {
            let mut it = Items::nuevo("TRANSFORMACION");
            for (i, f) in personajes()[app.sel_personaje()].formas.iter().enumerate() {
                let t = it.add(if i == app.sel_transformacion() { "* " } else { "  " });
                anadir(t, f.nombre);
            }
            it.add("Volver");
            it
        }
        Id::Personalizacion => {
            let mut it = Items::nuevo("PERSONALIZACION");
            let d = it.add("Variante danada: ");
            anadir(d, if app.sel_danado() { "Si" } else { "No" });
            it.add("Accesorios (pendiente)");
            it.add("Volver");
            it
        }
        Id::Color => {
            let mut it = Items::nuevo("COLOR");
            let n = personajes()[app.sel_personaje()].formas[app.sel_transformacion()].trajes as usize;
            for (i, s) in TRAJES.iter().take(n).enumerate() {
                let t = it.add(if i == app.sel_traje() { "* " } else { "  " });
                anadir(t, s);
            }
            it.add("Volver");
            it
        }
        Id::Mapa => {
            let mut it = Items::nuevo("MAPA");
            it.add("Mapa");
            it.add("Cielo");
            // diagnóstico del terreno (escenario::Diag): para medir el GE en la PSP real
            let d = &app.diag;
            anadir(it.add("Terreno: "), if d.terreno { "Si" } else { "No" });
            anadir(it.add("Transparentes: "), if d.mezclados { "Si" } else { "No" });
            anadir(it.add("Caras traseras: "), ["No", "Antihorario", "Horario"][d.caras as usize % 3]);
            anadir(it.add("Filtro: "), if d.bilineal { "Bilineal" } else { "Cercano" });
            anadir(it.add("Texturas: "), if d.texturas { "Si" } else { "No" });
            anadir(it.add("Mipmaps: "), if d.mipmaps { "Si" } else { "No" });
            anadir(it.add("Pixeles: "), if d.un_pixel { "Solo 1" } else { "Todos" });
            anadir(it.add("Planos GE: "), if d.planos_ge { "Si" } else { "No" });
            anadir(it.add("Nivel mip: "), if d.mip_fijo { "Fijo" } else { "Auto" });
            anadir(it.add("Colisiones: "), if unsafe { *(&raw const crate::colision::USAR) } { "Si" } else { "No" });
            it.add("Volver a menu");
            it
        }
        Id::Cielo => {
            // los cielos del juego, "Sin cielo", el fondo lejano (montañas) y Volver
            let mut it = Items::nuevo("CIELO");
            let (ini, fin, ant, sig) = pagina(cielos().len(), app.pag_cielo);
            for (i, (nombre, _)) in cielos().iter().enumerate().take(fin).skip(ini) {
                let t = it.add(if i == app.cielo { "* " } else { "  " });
                anadir(t, nombre);
            }
            paginas(&mut it, ant, sig);
            let t = it.add(if app.cielo >= cielos().len() { "* " } else { "  " });
            anadir(t, "Sin cielo");
            let m = it.add("Montanas lejanas: ");
            anadir(m, if app.montanas { "Si" } else { "No" });
            // quién transforma y recorta el cielo: el GE (malla subdividida) o la CPU (para comparar)
            let r = it.add("Dibujo del cielo: ");
            anadir(r, if app.cielo_cpu { "CPU" } else { "GE" });
            it.add("Volver");
            it
        }
        Id::MapaLista => {
            let mut it = Items::nuevo("ELEGIR MAPA");
            let (ini, fin, ant, sig) = pagina(MAPAS.len() + escenarios().len(), app.pag_mapa);
            for (i, s) in MAPAS.iter().chain(escenarios().iter().map(|e| &e.0)).enumerate().take(fin).skip(ini) {
                let t = it.add(if i == app.mapa { "* " } else { "  " });
                anadir(t, s);
            }
            paginas(&mut it, ant, sig);
            it.add("Volver");
            it
        }
        Id::Musica => {
            let mut it = Items::nuevo("MUSICA");
            let c = it.add("Cancion: ");
            if app.canciones == 0 {
                anadir(c, "(sin canciones todavia)");
            } else {
                anadir(c, "< ");
                anadir_num(c, app.cancion as i64 + 1);
                anadir(c, " / ");
                anadir_num(c, app.canciones as i64);
                anadir(c, " >");
            }
            let v = it.add("Volumen: < ");
            anadir_num(v, app.volumen as i64);
            anadir(v, " >");
            it.add(["Reverb: < No >", "Reverb: < Ligero >", "Reverb: < Medio >"][crate::mezclador::nivel_reverb() as usize % 3]);
            it.add("Volver al menu");
            it
        }
        Id::Test => {
            let mut it = Items::nuevo("TEST DE BATALLA");
            it.add("Oponente pasivo");
            it.add("Oponente en guardia");
            it.add("Oponente agresivo");
            it.add("Camara libre");
            it.add("Pruebas rapidas");
            it.add("Volver a menu");
            it
        }
        Id::Pruebas => {
            let mut it = Items::nuevo("PRUEBAS RAPIDAS (SELECT repite)");
            let lista = unsafe { (*(&raw const crate::pruebas::LISTA)).lista() };
            for (i, p) in lista.iter().enumerate() {
                let t = it.add(if app.ultima_prueba == Some(i) { "* " } else { "  " });
                // el nombre es del usuario: sin traducir
                let n = t.iter().position(|&b| b == 0).unwrap_or(47);
                for (k, b) in p.nombre().bytes().take(47 - n).enumerate() {
                    t[n + k] = b;
                }
            }
            it.add(if lista.is_empty() { "Recargar pruebas.txt (vacio)" } else { "Recargar pruebas.txt" });
            it.add("Volver");
            it
        }
    }
}

pub struct Botones {
    pub arriba: bool,
    pub abajo: bool,
    pub izq: bool,
    pub der: bool,
    pub aceptar: bool,
    pub volver: bool,
}

/// No, Silueta, Completo.
fn otro_contorno(app: &mut App, adelante: bool) {
    let v = if !app.contorno { 0 } else { 1 + app.contorno_completo as usize };
    let v = (v + if adelante { 1 } else { 2 }) % 3;
    (app.contorno, app.contorno_completo) = (v > 0, v == 2);
}

/// Empieza la medida del GE (graficos/medida_ge.rs) o de la CPU (medida_cpu.rs), como `medir_ge` / `medir_cpu` de pruebas.txt.
fn medir(app: &mut App, cpu: bool) {
    app.combate = crate::pruebas::Combate { ready: false, prueba: true, medir_ge: !cpu, medir_cpu: cpu, ..crate::pruebas::Combate::NORMAL };
    app.bateria = None;
    app.modo = ModoTest::Ninguno;
    app.prueba_pendiente = Some((ModoTest::Pasivo, false));
}

/// "Sombra suelo": la siguiente opción.
fn otra_sombra(s: crate::medida_ge::Sombra) -> crate::medida_ge::Sombra {
    use crate::medida_ge::Sombra::*;
    match s {
        Ligera => Entera,
        Entera => No,
        No => Ligera,
    }
}

/// "Terreno": 24 bytes o 16 bits por vértice (graficos/terreno_seguido.rs); se prepara al volver a cargar el escenario.
fn cambiar_terreno(app: &mut App) {
    use crate::terreno_seguido::Lectura::*;
    unsafe {
        let l = &mut *(&raw mut crate::escenario::PEDIDA);
        *l = if *l == Seguido { Seguido16 } else { Seguido };
    }
    app.mapa_cargado = usize::MAX;
}

/// Aplica una pulsación al menú.
pub fn entrada(m: &mut Menu, app: &mut App, b: &Botones) {
    let (id, cur) = m.actual();
    let n = items(id, app).n;
    // sonidos del menú principal del juego (MainMenu_*, src/menu/menu_a.c): mover Snd_PlaySe(1, 0), aceptar
    // (1, 1), volver (1, 2), del banco común (archivo 0x14B en la ranura de la máscara 1)
    if b.arriba || b.abajo {
        crate::mezclador::tocar(1, 0);
    }
    if b.aceptar {
        crate::mezclador::tocar(1, 1);
    } else if b.volver {
        crate::mezclador::tocar(1, 2);
    }
    if b.arriba {
        m.pila[m.nivel].1 = if cur == 0 { n - 1 } else { cur - 1 };
    }
    if b.abajo {
        m.pila[m.nivel].1 = (cur + 1) % n;
    }
    let cur = m.pila[m.nivel].1;
    // Izquierda / derecha cambian valores
    if b.izq || b.der {
        match (id, cur) {
            (Id::Principal, 4) => app.debug = !app.debug,
            (Id::Principal, 5) => crate::idioma::cambiar(),
            (Id::Principal, 6) => app.anim_pj = !app.anim_pj,
            (Id::Principal, 7) => app.anim_efectos = !app.anim_efectos,
            (Id::Principal, 8) => app.cel = !app.cel,
            (Id::Principal, 9) => otro_contorno(app, b.der),
            (Id::Principal, 10) => app.sombra = otra_sombra(app.sombra),
            (Id::Principal, 11) => app.glare = !app.glare,
            (Id::Principal, 12) => {
                let n = DIAG_GE.len();
                app.diag_ge = (app.diag_ge + if b.der { 1 } else { n - 1 }) % n;
            }
            (Id::Principal, 13) => cambiar_terreno(app),
            (Id::Principal, 14) => app.aura_rapida = !app.aura_rapida,
            (Id::Principal, 15) => app.lejania = !app.lejania,
            (Id::Animacion, 0) => app.anim_paso = if b.der { 1 } else { -1 },
            (Id::Animacion, 2) => {
                app.velocidad = (app.velocidad as i32 + if b.der { 1 } else { -1 }).clamp(0, VELOCIDADES.len() as i32 - 1) as usize
            }
            (Id::Personalizacion, 0) => app.alternar_danado(),
            (Id::MenuPersonaje, 3) => cambiar_dificultad(app, b.der),
            (Id::Musica, 0) if app.canciones > 0 => {
                let n = app.canciones as i32;
                app.cancion = ((app.cancion as i32 + if b.der { 1 } else { -1 } + n) % n) as usize;
            }
            (Id::Musica, 1) => {
                app.volumen = (app.volumen + if b.der { 1 } else { -1 }).clamp(0, 9);
                crate::mezclador::volumen_musica(app.volumen);
            }
            (Id::Musica, 2) => crate::mezclador::reverb((crate::mezclador::nivel_reverb() + if b.der { 1 } else { 2 }) % 3),
            (Id::Cielo, c) if linea(cielos().len(), app.pag_cielo, c) == Linea::Fija(1) => app.montanas = !app.montanas,
            (Id::Cielo, c) if linea(cielos().len(), app.pag_cielo, c) == Linea::Fija(2) => app.cielo_cpu = !app.cielo_cpu,
            (Id::Mapa, c @ 2..=11) => cambiar_diag(app, c),
            _ => {}
        }
    }
    if b.volver {
        m.volver();
        return;
    }
    if !b.aceptar {
        return;
    }
    let ultimo = cur == n - 1;
    match id {
        Id::Principal => match cur {
            0 => m.abrir(Id::MenuPersonaje),
            1 => m.abrir(Id::Mapa),
            2 => m.abrir(Id::Musica),
            3 => m.abrir(Id::Test),
            4 => app.debug = !app.debug,
            5 => crate::idioma::cambiar(),
            6 => app.anim_pj = !app.anim_pj,
            7 => app.anim_efectos = !app.anim_efectos,
            8 => app.cel = !app.cel,
            9 => otro_contorno(app, true),
            10 => app.sombra = otra_sombra(app.sombra),
            11 => app.glare = !app.glare,
            12 => app.diag_ge = (app.diag_ge + 1) % DIAG_GE.len(),
            13 => cambiar_terreno(app),
            14 => app.aura_rapida = !app.aura_rapida,
            15 => app.lejania = !app.lejania,
            16 => medir(app, false),
            17 => medir(app, true),
            _ => app.salir = true,
        },
        Id::MenuPersonaje => match cur {
            0 => m.abrir(Id::CambiarPersonaje),
            1 | 2 => {
                // el visor muestra el lado elegido: su animación se vuelve a abrir en su búfer
                app.lado = cur - 1;
                app.anim_pedida = Some(app.anim);
                m.abrir(Id::Personaje);
            }
            3 => cambiar_dificultad(app, true),
            _ => m.al_principal(),
        },
        Id::CambiarPersonaje => match cur {
            0 | 1 => {
                app.lado = cur;
                app.anim_pedida = Some(app.anim);
                m.abrir(Id::Personajes);
            }
            _ => m.volver(),
        },
        Id::Personajes => match linea(personajes().len(), app.pag_pers, cur) {
            Linea::Elemento(i) if app.lado == 1 => {
                app.p2 = Jugador2 { personaje: i, ..Jugador2::nuevo() };
                app.recargar_p2 = true;
                app.aviso = texto("P2: ");
                anadir(&mut app.aviso, personajes()[i].nombre);
                m.abrir(Id::Personaje);
            }
            Linea::Elemento(i) => {
                app.cargar = Some(i);
                app.estado = 0;
                app.transformacion = 0;
                app.traje = 0;
                app.danado = false;
                m.abrir(Id::Personaje);
            }
            Linea::Anterior => pasar_pagina(m, &mut app.pag_pers, false),
            Linea::Siguiente => pasar_pagina(m, &mut app.pag_pers, true),
            Linea::Fija(_) => m.volver(),
        },
        Id::Personaje => match cur {
            0 => m.abrir(Id::Estado),
            1 => m.abrir(Id::Animacion),
            2 => m.abrir(Id::Transformacion),
            3 => m.abrir(Id::Personalizacion),
            4 => m.abrir(Id::Color),
            // Volver al menu: al menú Personaje
            _ => ir_a_nivel(m, 1),
        },
        Id::Estado => {
            if ultimo {
                m.volver();
            } else {
                if app.lado == 1 {
                    app.p2.estado = cur;
                } else {
                    app.estado = cur;
                }
                app.anim_pedida = Some(ESTADO_ANIM[cur] as usize);
                app.pausa = false;
                app.aviso = texto("Estado: ");
                anadir(&mut app.aviso, ESTADOS[cur]);
            }
        }
        Id::Transformacion => {
            if ultimo {
                m.volver();
            } else {
                let formas = personajes()[app.sel_personaje()].formas;
                let n = formas[cur].trajes as usize;
                if app.lado == 1 {
                    app.p2.transformacion = cur;
                    if app.p2.traje >= n {
                        app.p2.traje = 0;
                    }
                    app.recargar_p2 = true;
                } else {
                    app.transformacion = cur;
                    if app.traje >= n {
                        app.traje = 0;
                    }
                    app.recargar = true;
                }
                app.aviso = texto("Forma: ");
                anadir(&mut app.aviso, formas[cur].nombre);
            }
        }
        Id::Color => {
            if ultimo {
                m.volver();
            } else {
                if app.lado == 1 {
                    app.p2.traje = cur;
                    app.recargar_p2 = true;
                } else {
                    app.traje = cur;
                    app.recargar = true;
                }
                app.aviso = texto("Traje ");
                anadir_num(&mut app.aviso, cur as i64 + 1);
            }
        }
        Id::Personalizacion if cur == 0 => {
            app.alternar_danado();
            app.aviso = texto(if app.sel_danado() { "Variante danada" } else { "Variante normal" });
        }
        Id::Animacion => match cur {
            0 => app.anim_paso = 1,
            1 => app.pausa = !app.pausa,
            2 => app.velocidad = (app.velocidad + 1) % VELOCIDADES.len(),
            3 => app.anim_pedida = Some(app.anim),
            _ => m.volver(),
        },
        Id::Personalizacion => {
            if ultimo {
                m.volver();
            } else {
                app.aviso = texto("No desarrollado todavia");
            }
        }
        Id::Mapa => match cur {
            0 => m.abrir(Id::MapaLista),
            1 => m.abrir(Id::Cielo),
            c @ 2..=11 => cambiar_diag(app, c),
            _ => m.al_principal(),
        },
        Id::Cielo => match linea(cielos().len(), app.pag_cielo, cur) {
            Linea::Elemento(i) => {
                app.cielo = i;
                app.aviso = texto("Cielo: ");
                anadir(&mut app.aviso, cielos()[i].0);
            }
            Linea::Anterior => pasar_pagina(m, &mut app.pag_cielo, false),
            Linea::Siguiente => pasar_pagina(m, &mut app.pag_cielo, true),
            Linea::Fija(0) => {
                app.cielo = cielos().len();
                app.aviso = texto("Sin cielo");
            }
            Linea::Fija(1) => app.montanas = !app.montanas,
            Linea::Fija(2) => app.cielo_cpu = !app.cielo_cpu,
            Linea::Fija(_) => m.volver(),
        },
        Id::MapaLista => match linea(MAPAS.len() + escenarios().len(), app.pag_mapa, cur) {
            Linea::Elemento(i) => {
                app.mapa = i;
                // el cielo sigue al escenario del juego elegido (EXPORTAR_TODO_DISENO.md §8); Mapa > Cielo puede
                // forzar otro después (diagnóstico)
                if let Some(&(_, esc)) = i.checked_sub(MAPAS.len()).and_then(|k| escenarios().get(k)) {
                    app.cielo = cielos().iter().position(|c| c.1 == esc).unwrap_or(cielos().len());
                }
                app.aviso = texto("Mapa cargado");
            }
            Linea::Anterior => pasar_pagina(m, &mut app.pag_mapa, false),
            Linea::Siguiente => pasar_pagina(m, &mut app.pag_mapa, true),
            Linea::Fija(_) => m.volver(),
        },
        Id::Musica => match cur {
            0 => {
                // Bgm_Play de la pista elegida (src/sys/adx.c: reproductor 0, volumen 0x40)
                if app.canciones > 0 {
                    crate::mezclador::musica_pista(app.cancion);
                    app.aviso = texto("Musica: ");
                    anadir_num(&mut app.aviso, app.cancion as i64 + 1);
                } else {
                    app.aviso = texto("Falta assets/bgm_000.adx");
                }
            }
            1 | 2 => {}
            _ => m.al_principal(),
        },
        Id::Test => match cur {
            0 => {
                app.modo = ModoTest::Pasivo;
                app.rival_guardia = false;
                app.combate = crate::pruebas::Combate::NORMAL;
                app.bateria = None;
                app.aviso = texto("Oponente pasivo: START vuelve al menu");
                m.al_principal();
            }
            1 => {
                // muñeco de entrenamiento que se queda en guardia (BtlAct_GuardHandler; sin IA todavía)
                app.modo = ModoTest::Pasivo;
                app.rival_guardia = true;
                app.combate = crate::pruebas::Combate::NORMAL;
                app.bateria = None;
                app.aviso = texto("Oponente en guardia: START vuelve");
                m.al_principal();
            }
            2 => {
                // oponente con la misma batalla que el jugador movida por una IA provisional (combate/cpu.rs)
                app.modo = ModoTest::Agresivo;
                app.rival_guardia = false;
                app.combate = crate::pruebas::Combate::NORMAL;
                app.bateria = None;
                app.aviso = texto("Oponente agresivo (IA provisional): START vuelve");
                m.al_principal();
            }
            3 => {
                app.modo = ModoTest::CamaraLibre;
                app.aviso = texto("Camara libre (pendiente)");
            }
            4 => m.abrir(Id::Pruebas),
            _ => {
                app.modo = ModoTest::Ninguno;
                m.al_principal();
            }
        },
        Id::Pruebas => {
            let n_pruebas = unsafe { (*(&raw const crate::pruebas::LISTA)).n };
            if cur < n_pruebas {
                lanzar_prueba(m, app, cur);
            } else if cur == n_pruebas {
                recargar_pruebas(app);
            } else {
                m.volver();
            }
        }
    }
}

/// Vuelve a leer `pruebas.txt` (y `auto.txt`); lo anota en registro.txt y en el aviso. Devuelve la prueba
/// automática, si hay.
pub fn recargar_pruebas(app: &mut App) -> Option<usize> {
    use crate::pruebas;
    use crate::registro;
    let mut auto = [0u8; pruebas::LARGO];
    let (hay, auto_n) = pruebas::cargar(&mut auto);
    let lista = unsafe { &*(&raw const pruebas::LISTA) };
    let (mut b1, mut b2) = ([0u8; 24], [0u8; 24]);
    registro::linea(&[b"pruebas.txt: ", if hay { b"si" as &[u8] } else { b"no" }, b", pruebas ",
        registro::num(lista.n as i64, &mut b1), b", lineas con error ", registro::num(lista.n_errores as i64, &mut b2)]);
    for &l in lista.errores.iter().take(lista.n_errores.min(pruebas::MAX_ERRORES)) {
        let mut b = [0u8; 24];
        registro::linea(&[b"  pruebas.txt: no se entiende la linea ", registro::num(l as i64, &mut b)]);
    }
    let auto_txt = auto_n.map(|k| &auto[..k]);
    let elegida = lista.automatica(auto_txt);
    if let Some(t) = auto_txt {
        registro::linea(&[b"auto.txt: ", t, if elegida.is_some() { b" (ok)" } else { b" (no existe esa prueba)" }]);
    }
    // ultima_prueba puede apuntar fuera de la lista nueva
    if app.ultima_prueba.is_some_and(|i| i >= lista.n) {
        app.ultima_prueba = None;
    }
    app.aviso = texto(if hay { "pruebas.txt: " } else { "Falta pruebas.txt" });
    if hay {
        anadir_num(&mut app.aviso, lista.n as i64);
        anadir(&mut app.aviso, " pruebas");
        if lista.n_errores > 0 {
            anadir(&mut app.aviso, ", ");
            anadir_num(&mut app.aviso, lista.n_errores as i64);
            anadir(&mut app.aviso, " errores (registro)");
        }
    }
    elegida
}

/// Índice de `v` en `nombres`: Ok(None) si la clave no estaba, Err si estaba y no se encontró.
fn resolver<'a>(v: crate::pruebas::Valor, nombres: impl Iterator<Item = &'a str> + Clone) -> Result<Option<usize>, ()> {
    if v == crate::pruebas::Valor::Nada {
        return Ok(None);
    }
    v.buscar(nombres).map(Some).ok_or(())
}

/// Lanza la prueba rápida `i` de `pruebas::LISTA`: elige los dos lados, el mapa, la dificultad y las opciones como lo
/// harían los menús y deja el modo en `prueba_pendiente` (el bucle principal empieza el combate cuando terminan las
/// recargas). Lo que la prueba no dice se queda como está, salvo forma, traje y variante dañada (base, 1 y normal).
/// Si un nombre o número no existe, no lanza nada y lo dice en el aviso y en registro.txt.
pub fn lanzar_prueba(m: &mut Menu, app: &mut App, i: usize) {
    use crate::pruebas::{Modo, Valor};
    use crate::registro;
    let Some(p) = (unsafe { (*(&raw const crate::pruebas::LISTA)).lista().get(i).copied() }) else { return };
    let fallo = |app: &mut App, clave: &str| {
        app.aviso = texto("Prueba: no existe ");
        anadir(&mut app.aviso, clave);
        registro::linea(&[b"prueba ", p.nombre().as_bytes(), b": no existe el valor de ", clave.as_bytes()]);
    };
    let ps = personajes();
    // los dos lados: (personaje, forma, traje, dañado)
    let mut lados = [(0usize, 0usize, 0usize, false); 2];
    for (k, clave) in [(0usize, ["p1", "p1_forma"]), (1, ["p2", "p2_forma"])] {
        let l = &p.p[k];
        let actual = if k == 0 { app.personaje } else { app.p2.personaje };
        let Ok(pers) = resolver(l.personaje, ps.iter().map(|x| x.nombre)) else { return fallo(app, clave[0]) };
        let pers = pers.unwrap_or(actual);
        let formas = ps[pers].formas;
        let Ok(forma) = resolver(l.forma, formas.iter().map(|f| f.nombre)) else { return fallo(app, clave[1]) };
        let forma = forma.unwrap_or(0);
        let traje = (l.traje.unwrap_or(0) as usize).min((formas[forma].trajes as usize).saturating_sub(1));
        lados[k] = (pers, forma, traje, l.danado.unwrap_or(false));
    }
    let nombres_mapa = MAPAS.iter().copied().chain(escenarios().iter().map(|e| e.0));
    let mapa = match p.mapa {
        // un número es el escenario del juego (0 = el primero de la lista del juego, sin contar los mapas propios)
        Valor::Num(n) => match escenarios().get(n as usize) {
            Some(_) => Some(MAPAS.len() + n as usize),
            None => return fallo(app, "mapa"),
        },
        v => match resolver(v, nombres_mapa) {
            Ok(x) => x,
            Err(()) => return fallo(app, "mapa"),
        },
    };
    let cielo = if p.cielo.bool() == Some(false) {
        Some(cielos().len())
    } else {
        match resolver(p.cielo, cielos().iter().map(|c| c.0)) {
            Ok(x) => x,
            Err(()) => return fallo(app, "cielo"),
        }
    };
    let Ok(dificultad) = resolver(p.dificultad, crate::ia::NIVELES_CPU.iter().map(|n| n.1)) else {
        return fallo(app, "dificultad");
    };
    let Ok(bateria_hasta) = resolver(p.bateria_hasta, ps.iter().map(|x| x.nombre)) else {
        return fallo(app, "bateria_hasta");
    };

    // todo existe: se aplica como lo harían los menús
    let (pers, forma, traje, danado) = lados[0];
    if (pers, forma, traje, danado) != (app.personaje, app.transformacion, app.traje, app.danado) {
        (app.personaje, app.transformacion, app.traje, app.danado) = (pers, forma, traje, danado);
        app.recargar = true;
    }
    app.estado = 0;
    let (pers, forma, traje, danado) = lados[1];
    // el P2 se recarga siempre: así su forma del menú (main.rs `p2_forma_menu`) vuelve a ser la de la prueba aunque
    // la IA se hubiera transformado en el combate anterior
    app.p2 = Jugador2 { personaje: pers, transformacion: forma, traje, danado, estado: 0 };
    app.recargar_p2 = true;
    if let Some(mapa) = mapa {
        app.mapa = mapa;
        // el cielo sigue al escenario del juego (como Mapa > Mapa)
        if let Some(&(_, esc)) = mapa.checked_sub(MAPAS.len()).and_then(|k| escenarios().get(k)) {
            app.cielo = cielos().iter().position(|c| c.1 == esc).unwrap_or(cielos().len());
        }
    }
    if let Some(c) = cielo {
        app.cielo = c;
    }
    if let Some(d) = dificultad {
        unsafe { *(&raw mut crate::ia::NIVEL_ELEGIDO) = d };
    }
    if let Some(c) = p.contorno {
        (app.contorno, app.contorno_completo) = (true, c);
    }
    if let Some(d) = p.debug {
        app.debug = d;
    }
    let modo = match p.modo {
        Modo::Pasivo => (ModoTest::Pasivo, false),
        Modo::Guardia => (ModoTest::Pasivo, true),
        Modo::Agresivo => (ModoTest::Agresivo, false),
    };
    app.lado = 0;
    app.modo = ModoTest::Ninguno;
    app.prueba_pendiente = Some(modo);
    app.combate = crate::pruebas::Combate { prueba: true, ..p.combate };
    // batería de habilidades: empieza por la ranura 0 (o `bateria_ranura`) del P1 de la prueba (bateria_siguiente pasa a las demás)
    app.bateria = None;
    if p.bateria {
        let (pers, forma, ..) = lados[0];
        let r0 = p.bateria_ranura.unwrap_or(0);
        let b = crate::pruebas::Bateria { pers, forma, ranura: r0, hasta: bateria_hasta.unwrap_or(ps.len() - 1).max(pers),
            formas: p.bateria_formas, solo: p.bateria_ranura, n: 1 };
        app.bateria = Some((b, modo));
        app.combate.tecnica = Some(crate::pruebas::Tecnica::Ranura(r0));
    }
    app.ultima_prueba = Some(i);
    m.al_principal();
    app.aviso = texto("Prueba: ");
    anadir(&mut app.aviso, p.nombre());
    anadir(&mut app.aviso, " (START vuelve)");
    registro::linea(&[b"prueba lanzada: ", p.nombre().as_bytes()]);
}

/// Cambia la opción de diagnóstico del terreno de la fila `c` del menú Mapa (2..=11, en el orden de `items`; 11 = colisiones, `colision::USAR`).
fn cambiar_diag(app: &mut App, c: usize) {
    let d = &mut app.diag;
    match c {
        2 => d.terreno = !d.terreno,
        3 => d.mezclados = !d.mezclados,
        4 => d.caras = (d.caras + 1) % 3,
        5 => d.bilineal = !d.bilineal,
        6 => d.texturas = !d.texturas,
        7 => d.mipmaps = !d.mipmaps,
        8 => d.un_pixel = !d.un_pixel,
        9 => d.planos_ge = !d.planos_ge,
        10 => d.mip_fijo = !d.mip_fijo,
        _ => unsafe { *(&raw mut crate::colision::USAR) = !*(&raw const crate::colision::USAR) },
    }
}

/// Batería de habilidades: pasa a la habilidad siguiente (pruebas::Bateria::avanzar) y la deja lista como un combate
/// nuevo de la prueba (el P1 en su personaje y forma, la técnica automática en su ranura). false = se acabó (la batería
/// se quita y se vuelve al menú).
pub fn bateria_siguiente(app: &mut App) -> bool {
    let Some((mut b, modo)) = app.bateria else { return false };
    let ps = personajes();
    let sigue = b.avanzar(|p| ps.get(p).map(|x| x.formas.len()).unwrap_or(1)) && b.pers < ps.len();
    if !sigue {
        app.bateria = None;
        app.modo = ModoTest::Ninguno;
        app.prueba_pendiente = None;
        app.combate = crate::pruebas::Combate::NORMAL;
        app.aviso = texto("Bateria de habilidades: terminada");
        return false;
    }
    app.bateria = Some((b, modo));
    if (b.pers, b.forma) != (app.personaje, app.transformacion) {
        (app.personaje, app.transformacion, app.traje, app.danado) = (b.pers, b.forma, 0, false);
        app.recargar = true;
    }
    app.combate.tecnica = Some(crate::pruebas::Tecnica::Ranura(b.ranura));
    // un combate nuevo (main.rs lo empieza cuando termina la recarga, como al lanzar la prueba)
    app.modo = ModoTest::Ninguno;
    app.prueba_pendiente = Some(modo);
    true
}
