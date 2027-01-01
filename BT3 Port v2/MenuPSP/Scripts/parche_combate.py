#!/usr/bin/env python3
"""Une una copia del combate (RemakePSPAlpha/Logic) con el menú. Lo usa Scripts/construir_combate.sh.

    python3 Scripts/parche_combate.py <copia de Logic>

Cada cambio busca un trozo de texto que tiene que estar una sola vez: si una versión nueva del combate lo ha cambiado, se para y dice
cuál, en vez de compilar algo a medias.
"""
import os
import shutil
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.join(AQUI, "..")
# lo que se añade a la copia; carga.bin lo deja Scripts/exportar_carga.py
NUEVOS = [
    ("Logic/combate/traspaso.rs", "src/datos/traspaso.rs"),
    ("Logic/combate/pantalla_carga.rs", "src/interfaz/pantalla_carga.rs"),
    ("BT3Assets/combate/carga.bin", "src/interfaz/carga.bin"),
]

CAMBIOS = {
    "src/main.rs": [
        ("el módulo", '#[path = "datos/carpeta.rs"]\nmod carpeta;\n',
         '#[path = "datos/carpeta.rs"]\nmod carpeta;\n#[path = "datos/traspaso.rs"]\nmod traspaso;\n#[path = "interfaz/pantalla_carga.rs"]\nmod pantalla_carga;\n'),
        ("la pantalla de carga, lo antes posible", "        registro::empezar();\n        carpeta::buscar();\n",
         """        registro::empezar();
        carpeta::buscar();
        let pelea = traspaso::leer();
        if pelea.is_some() {
            // hasta que empiece la pelea se dibuja solo en el tercer búfer: los otros dos son de la pantalla de carga
            fb_i = 2;
            traspaso::poner_ultima_carga(pantalla_carga::empezar([fb_ver[0], fb_ver[1]], traspaso::ultima_carga()));
        } else if traspaso::activo() {
            // lo ha abierto el menú, pero lo que ha dejado no vale
            traspaso::volver(&traspaso::Final { gana: None, empate: false, motivo: 0, abandona: 0, vida: [0.0; 2], segundos: 0 });
        }
"""),
        ("sin la música del título", "        if app.canciones > 0 {\n            mezclador::musica_pista(0);\n",
         "        if app.canciones > 0 && pelea.is_none() {\n            mezclador::musica_pista(0);\n"),
        ("only the song chosen in the menu", "                        musica_combate(app.cancion, app.canciones);\n",
         "                        if pelea.as_ref().is_none_or(|p| p.musica >= app.canciones) {\n                            musica_combate(app.cancion, app.canciones);\n                        }\n"),
        ("la pelea del menú, al arrancar",
         "        if let Some(i) = menu::recargar_pruebas(&mut app) {\n            menu::lanzar_prueba(&mut m, &mut app, i);\n        }\n",
         """        let mut peleado = (0u32, false); // cuadros de combate, y si ha acabado con un ganador
        if let Some(p) = pelea.as_ref() {
            if !menu::lanzar_pelea(&mut m, &mut app, p) {
                traspaso::volver(&traspaso::Final { gana: None, empate: false, motivo: 0, abandona: 0, vida: [0.0; 2], segundos: 0 });
            }
            mezclador::volumen_efectos(p.volumen[1]);
            mezclador::volumen_musica(p.volumen[0]);
        } else if let Some(i) = menu::recargar_pruebas(&mut app) {
            menu::lanzar_prueba(&mut m, &mut app, i);
        }
"""),
        ("el mando, para la pantalla de carga", "                let mut b = pad.buttons;\n",
         "                let mut b = if pantalla_carga::activa() { CtrlButtons::empty() } else { pad.buttons };\n"),
        ("empezar cuando se ha ido la pantalla de carga",
         "                        && app.cielo_cargado == app.cielo\n                    {\n                        app.prueba_pendiente = None;\n",
         "                        && app.cielo_cargado == app.cielo && pantalla_carga::lista()\n                    {\n"
         "                        app.prueba_pendiente = None;\n"),
        ("el final de la pelea", "                en_batalla = matches!(app.modo, ModoTest::Pasivo | ModoTest::Agresivo);\n",
         """                en_batalla = matches!(app.modo, ModoTest::Pasivo | ModoTest::Agresivo);
                if traspaso::activo() {
                    if en_batalla && !en_batalla_antes {
                        // la música, con la pelea y no con la carga; en la revancha sigue la que sonaba
                        if let Some(p) = pelea.as_ref().filter(|p| !traspaso::empezada() && p.musica < app.canciones) {
                            mezclador::musica_pista(p.musica);
                        }
                        traspaso::empieza();
                        peleado = (0, false);
                    } else if en_batalla {
                        peleado.0 += !asalto.sin_mando() as u32;
                        peleado.1 |= !asalto.posando() && asalto.estado == asalto::Estado::Ko || asalto.estado == asalto::Estado::Resultado
                            || asalto.estado == asalto::Estado::Pose;
                    } else if traspaso::empezada() {
                        // se ha salido de la pelea: de vuelta al menú con lo que haya pasado
                        esperar_ge();
                        let vida = [cpu.jug.salud.max(0) as f32 * 100.0 / cpu.jug.salud_max.max(1) as f32,
                            riv.salud.max(0) as f32 * 100.0 / riv.salud_max.max(1) as f32];
                        traspaso::volver(&traspaso::Final { gana: (peleado.1 && !asalto.empate).then_some(asalto.gana_jugador),
                            empate: peleado.1 && asalto.empate, motivo: asalto.motivo, abandona: asalto.abandona, vida, segundos: peleado.0 / 60 });
                    }
                }
"""),
        ("ni dibujar sus menús",
         "            medida_cpu_marca(medida_cpu::Parte::Texto);\n            let usada = sys::sceGuFinish();\n",
         """            if pantalla_carga::activa() && !en_batalla {
                rect(0, 0, SCREEN_WIDTH as i32, SCREEN_HEIGHT as i32, 0xff000000, &mut st);
            }
            medida_cpu_marca(medida_cpu::Parte::Texto);
            let usada = sys::sceGuFinish();
"""),
        ("no enseñar nada mientras carga",
         "                sys::sceDisplaySetFrameBuf(fb_ver[(fb_i + 2) % 3], BUF_WIDTH as usize, DisplayPixelFormat::Psm8888,\n"
         "                    sys::DisplaySetBufSync::NextFrame);\n",
         "                if !pantalla_carga::activa() {\n"
         "                    sys::sceDisplaySetFrameBuf(fb_ver[(fb_i + 2) % 3], BUF_WIDTH as usize, DisplayPixelFormat::Psm8888,\n"
         "                        sys::DisplaySetBufSync::NextFrame);\n                }\n"),
        ("ni cambiar de búfer", "            fb_i = (fb_i + 1) % 3;\n",
         "            if pantalla_carga::cuadro(en_batalla) {\n                fb_i = (fb_i + 1) % 3;\n            }\n"),
    ],
    "src/interfaz/menu.rs": [
        ("lanzar una pelea ya leída",
         """pub fn lanzar_prueba(m: &mut Menu, app: &mut App, i: usize) {
    use crate::pruebas::{Modo, Valor};
    use crate::registro;
    let Some(p) = (unsafe { (*(&raw const crate::pruebas::LISTA)).lista().get(i).copied() }) else { return };
""",
         """pub fn lanzar_prueba(m: &mut Menu, app: &mut App, i: usize) {
    let Some(p) = (unsafe { (*(&raw const crate::pruebas::LISTA)).lista().get(i).copied() }) else { return };
    lanzar(m, app, p, i)
}

/// La pelea que ha preparado el menú (MenuPSP): como una prueba, pero con todo lo de un combate normal. false si aquí no están el
/// personaje o el escenario.
pub fn lanzar_pelea(m: &mut Menu, app: &mut App, pelea: &crate::traspaso::Pelea) -> bool {
    use crate::pruebas::{Modo, Prueba, Valor};
    let mut p = Prueba::nueva();
    let mut equipos = [crate::pruebas::Plantilla::NADIE; 2];
    let mut objetos = [[crate::objetos::Objetos::NADA; 5]; 2];
    let mut tipos_ia = [[-1; 5]; 2];
    let mut vida = [[100; 5]; 2];
    for (k, lado) in pelea.lados.iter().enumerate() {
        for (i, l) in lado.m[..lado.n].iter().enumerate() {
            let Some((pers, forma)) = personajes().iter().enumerate()
                .find_map(|(i, x)| x.formas.iter().position(|f| f.chara == l.chara).map(|j| (i, j))) else {
                crate::registro::linea(&[b"menu: falta un personaje"]);
                return false;
            };
            equipos[k].m[i] = (pers as u16, forma as u8, l.traje as u8, l.danado);
            objetos[k][i] = l.objetos;
            vida[k][i] = l.vida;
            tipos_ia[k][i] = l.tipo_ia;
            if i == lado.primero {
                p.p[k].personaje = Valor::Num(pers as u32);
                p.p[k].forma = Valor::Num(forma as u32);
                p.p[k].traje = Some(l.traje as u8);
                p.p[k].danado = Some(l.danado);
            }
        }
        (equipos[k].n, equipos[k].primero) = (lado.n as u8, lado.primero as u8);
        if lado.n < 2 {
            vida[k][0] = lado.m[lado.primero].vida;
            objetos[k][0] = lado.m[lado.primero].objetos; // sin equipo, el que pelea es el 0
            tipos_ia[k][0] = lado.m[lado.primero].tipo_ia;
        }
    }
    let Some(mapa) = escenarios().iter().position(|e| e.1 == pelea.escenario) else {
        crate::registro::linea(&[b"menu: falta el escenario"]);
        return false;
    };
    p.mapa = Valor::Num(mapa as u32);
    unsafe {
        crate::ia::NIVEL_EXACTO = pelea.nivel;
        let l = &pelea.lados[1];
        // sin equipo, el que pelea es el 0
        crate::ia::NIVELES = if l.n < 2 { [pelea.nivel; 5] } else { core::array::from_fn(|i| l.m[i].nivel) };
    }
    // los rivales en cola del modo 3
    let cola = crate::cola::cola();
    cola.vaciar();
    for i in 0.. {
        let Some(l) = crate::traspaso::cola(i) else { break };
        let Some((pers, forma)) = personajes().iter().enumerate()
            .find_map(|(i, x)| x.formas.iter().position(|f| f.chara == l.chara).map(|j| (i, j))) else {
            crate::registro::linea(&[b"menu: falta un personaje de la cola"]);
            return false;
        };
        cola.anadir(crate::cola::Puesto { quien: (pers as u16, forma as u8, l.traje as u8, l.danado), nivel: l.nivel, tipo_ia: l.tipo_ia,
            vida: l.vida, objetos: l.objetos });
    }
    if pelea.modo == 3 && !cola.hay() {
        crate::registro::linea(&[b"menu: la cola esta vacia"]);
        return false;
    }
    p.modo = Modo::Agresivo;
    p.debug = Some(false);
    lanzar(m, app, p, 0);
    app.combate = crate::pruebas::Combate { reglas: pelea.reglas, equipos, objetos, historia: pelea.historia, tipos_ia: tipos_ia[1], vida,
        cpu1: pelea.cpu1, tipos_ia1: tipos_ia[0], modo: if pelea.historia.is_some() { 0 } else { pelea.modo }, leccion: pelea.leccion, ..crate::pruebas::Combate::NORMAL };
    app.ultima_prueba = None;
    app.prueba_pendiente.is_some()
}

fn lanzar(m: &mut Menu, app: &mut App, p: crate::pruebas::Prueba, i: usize) {
    use crate::pruebas::{Modo, Valor};
    use crate::registro;
"""),
    ],
    "src/interfaz/registro.rs": [
        ("vaciar lo agrupado antes de saltar", "/// Añade una línea: los trozos se escriben seguidos y se termina con un salto de línea.\npub fn linea(",
         "/// Escribe lo que quede agrupado: el programa va a acabar.\npub fn cerrar_grupo() {\n    agrupar(false);\n}\n\n"
         "/// Añade una línea: los trozos se escriben seguidos y se termina con un salto de línea.\npub fn linea("),
        # en una ISO, lo que se escribe va a la tarjeta (traspaso::propia)
        ("el registro, donde se pueda escribir", "sys::sceIoOpen(b\"registro.txt\\0\".as_ptr(), IoOpenFlags::WR_ONLY | IoOpenFlags::CREAT | IoOpenFlags::APPEND, 0o777)", "sys::sceIoOpen(crate::traspaso::propia(b\"registro.txt\\0\").as_ptr(), IoOpenFlags::WR_ONLY | IoOpenFlags::CREAT | IoOpenFlags::APPEND, 0o777)"),
        ("los archivos propios que se crean", "pub fn archivo(ruta: &[u8], trozos: &[&[u8]]) {\n",
         "pub fn archivo(ruta: &[u8], trozos: &[&[u8]]) {\n    let ruta = crate::traspaso::propia(ruta);\n"),
        ("los que se borran", "pub fn borrar(ruta: &[u8]) {\n", "pub fn borrar(ruta: &[u8]) {\n    let ruta = crate::traspaso::propia(ruta);\n"),
        ("los que se amplían", "pub fn anadir_a(ruta: &[u8], trozos: &[&[u8]]) {\n",
         "pub fn anadir_a(ruta: &[u8], trozos: &[&[u8]]) {\n    let ruta = crate::traspaso::propia(ruta);\n"),
    ],
    "src/red/red.rs": [
        ("la sesión que deja el menú", "crate::pruebas::leer(a, &mut b)", "crate::pruebas::leer(&crate::traspaso::propia(a), &mut b)"),
    ],
    "Psp.toml": [("el título", 'title = "BudokaiTenkaichi 3 Dev"', 'title = "BT3 Combate (se abre desde BT3 Menu)"')],
}


def aplicar(texto, cambios, archivo):
    for que, antes, despues in cambios:
        if texto.count(antes) != 1:
            raise SystemExit("ERROR: %s: no encuentro dónde poner «%s» (%d sitios). El combate ha cambiado ahí: hay que ajustar "
                             "Scripts/parche_combate.py" % (archivo, que, texto.count(antes)))
        texto = texto.replace(antes, despues)
    return texto


def main():
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    copia = sys.argv[1]
    nuevos = {}
    for archivo, cambios in CAMBIOS.items():
        with open(os.path.join(copia, archivo), encoding="utf-8", newline="") as f:
            texto = f.read()
        finales = "\r\n" if "\r\n" in texto else "\n"
        nuevos[archivo] = aplicar(texto.replace("\r\n", "\n"), cambios, archivo).replace("\n", finales)
    for archivo, texto in nuevos.items():
        with open(os.path.join(copia, archivo), "w", encoding="utf-8", newline="") as f:
            f.write(texto)
    for de, a in NUEVOS:
        shutil.copy(os.path.join(RAIZ, de), os.path.join(copia, a))


if __name__ == "__main__":
    main()
