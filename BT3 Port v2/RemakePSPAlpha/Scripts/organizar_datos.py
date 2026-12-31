#!/usr/bin/env python3
"""Ordena los datos del juego en carpetas: `assets/` -> `data/characters`, `data/shaders`, `data/stages`, `data/sound`, `data/movies`...

    python3 organizar_datos.py <carpeta del juego>            (la que tiene COMBATE.PBP y assets/)
    python3 organizar_datos.py <carpeta del juego> --mirar    (solo cuenta lo que haría)
    python3 organizar_datos.py <carpeta del juego> --desde <assets> [<assets>...]

Con `--desde`, los archivos salen de esas carpetas (las de los exportadores), que no se tocan, y van directos a su sitio en `data/`: es lo
que usa `generar_todo.sh`. Son enlaces al mismo archivo si el disco lo permite, para no ocupar el doble; si no, copias.

Se puede repetir: cada vez mueve lo que haya nuevo en `assets/` (p. ej. lo que se acaba de exportar) y cambia lo que ya estaba. No borra
nada más; al acabar, si `assets/` queda vacía, la quita si puede. La misma regla está en `Logic/src/datos/rutas.rs` y en
`MenuPSP/Logic/psp/rutas.c`. Claude para mofazz."""
import os, re, shutil, sys

def carpeta(n):
    """La carpeta de `data/` del archivo `n` de `assets/`."""
    sombra = n.endswith('_sombra.bin')
    m = re.match(r'(c[0-9]+)_', n)
    if m:
        return ('shaders/' if sombra else 'characters/') + m[1]
    m = re.match(r'(e[0-9]+)_', n)
    if m:
        return 'stages/' + m[1]
    if re.match(r'o[0-9]', n) or re.match(r'p[0-9]+_', n):
        return 'shaders/objects' if sombra else 'objects'
    if n.endswith('.adx'):
        return 'music'
    if n.startswith(('snd_voz_', 'voces_c', 'voces_h', 'vocesj_h')):
        return 'voices'
    if n.startswith(('snd_', 'voces.', 'se_')):
        return 'sound'
    if n.startswith('escenarios'):
        return 'stages'
    if n.startswith(('hud_', 'menu_batalla', 'caras_equipo')):
        return 'hud'
    if n.endswith('_eft.bin') or n.startswith(('rayos', 'resplandor', 'aura_', 'brillos', 'remate', 'combate_fx')):
        return 'effects'
    return 'common'

def carpeta_menu(n):
    """La de un archivo de `assets/menu/`."""
    if n.endswith('.vid'):
        return 'movies'
    if n.endswith('.adx'):
        return 'music'
    if n == 'voces.bin':
        return 'sound/menu'
    return 'menu/' + n[:3] if re.match(r'a[0-9a-f]{4}', n) else 'menu'

def plan(raiz, a=None):
    """(archivo, su sitio en `data/`) de todo lo que hay en la carpeta `a` (por defecto, `assets/` del juego)."""
    a = a or os.path.join(raiz, 'assets')
    for base, _, archivos in os.walk(a):
        dentro = os.path.relpath(base, a).replace(os.sep, '/')
        for n in archivos:
            if dentro == 'menu':
                d = carpeta_menu(n)
            elif dentro == '.' or re.fullmatch(r'p/[0-9]+', dentro):
                d = carpeta(n)
            else:
                continue        # lo que haya puesto alguien por su cuenta se queda
            yield os.path.join(base, n), os.path.join(raiz, 'data', *d.split('/'), n)

def poner(de, a):
    """Deja en `a` el archivo `de`, sin quitarlo de donde está. False si ya era el mismo."""
    if os.path.exists(a) and os.path.samefile(de, a):
        return False
    nuevo = a + '.nuevo'
    if os.path.exists(nuevo):
        os.remove(nuevo)
    try:
        os.link(de, nuevo)
    except OSError:
        shutil.copy2(de, nuevo)
    os.replace(nuevo, a)
    return True

def desde(raiz, origenes):
    cuenta, hechas, nuevos = {}, set(), 0
    for o in origenes:
        if not os.path.isdir(o):
            sys.exit('no existe ' + o)
        for de, a in plan(raiz, o):
            d = os.path.dirname(a)
            if d not in hechas:
                os.makedirs(d, exist_ok=True)
                hechas.add(d)
            nuevos += poner(de, a)
            k = os.path.relpath(a, os.path.join(raiz, 'data')).replace(os.sep, '/').split('/')[0]
            cuenta[k] = cuenta.get(k, 0) + 1
    for k in sorted(cuenta):
        print('%-12s %5d' % (k, cuenta[k]))
    print('%d archivos en data/, %d nuevos o cambiados' % (sum(cuenta.values()), nuevos))

def main():
    if '--desde' in sys.argv[2:]:
        return desde(sys.argv[1], sys.argv[sys.argv.index('--desde') + 1:])
    raiz = sys.argv[1] if len(sys.argv) > 1 else '.'
    mirar = '--mirar' in sys.argv
    if not os.path.isdir(os.path.join(raiz, 'assets')):
        sys.exit('no hay assets/ en ' + raiz)
    cuenta, hechas = {}, set()
    for de, a in plan(raiz):
        k = os.path.relpath(a, os.path.join(raiz, 'data')).replace(os.sep, '/').split('/')[0]
        cuenta[k] = cuenta.get(k, 0) + 1
        if mirar:
            continue
        d = os.path.dirname(a)
        if d not in hechas:
            os.makedirs(d, exist_ok=True)
            hechas.add(d)
        os.replace(de, a)
    for k in sorted(cuenta):
        print('%-12s %5d' % (k, cuenta[k]))
    if not mirar:
        for base, _, _ in os.walk(os.path.join(raiz, 'assets'), topdown=False):
            try:
                os.rmdir(base)
            except OSError:
                pass

if __name__ == '__main__':
    main()
