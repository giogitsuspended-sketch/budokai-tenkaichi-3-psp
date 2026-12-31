#!/usr/bin/env python3
"""Añade a la prueba de City Ruins (prueba_city.py) una foto de la pantalla cada segundo, para comparar dos versiones píxel a píxel.

    python3 prueba_imagenes.py poner <copia de Logic ya pasada por prueba_city.py>
    python3 prueba_imagenes.py comparar <antes.bin> <después.bin>

Las deja en imagenes.bin, junto a prueba_city.txt. Solo para PPSSPP y con su «Software Rendering»: con la tarjeta gráfica del PC la memoria de vídeo no
tiene la imagen. Claude para mofazz.
"""
import os
import sys

TAM = 512 * 272 * 4 + 16


def poner(copia):
    p = copia + "/src/main.rs"
    s = open(p, encoding="utf-8").read()
    a = "        LOG.en = true;\n        c.n += 1;\n"
    assert s.count(a) == 1
    s = s.replace(a, a + """        static mut FOTO: i32 = -1;
        if t % CADA == 0 && FOTO != t {
            FOTO = t;
            let (mut dir, mut ancho, mut formato) = (core::ptr::null_mut(), 0usize, sys::DisplayPixelFormat::Psm8888);
            sys::sceDisplayGetFrameBuf(&mut dir, &mut ancho, &mut formato, sys::DisplaySetBufSync::Immediate);
            let fd = sys::sceIoOpen(b"imagenes.bin\\0".as_ptr(), sys::IoOpenFlags::WR_ONLY | sys::IoOpenFlags::CREAT | sys::IoOpenFlags::APPEND, 0o777);
            let cab = [t as u32, ancho as u32, formato as u32, dir as u32];
            sys::sceIoWrite(fd, cab.as_ptr() as *const c_void, 16);
            sys::sceIoWrite(fd, (dir as u32 | 0x4400_0000) as *const c_void, 512 * 272 * 4);
            sys::sceIoClose(fd);
        }
""")
    # un paso por cuadro, tarde lo que tarde: si no, dos versiones de distinta velocidad enseñan momentos distintos
    a = "let toca = pasados + deuda;"
    assert s.count(a) == 1
    s = s.replace(a, "let toca = 1;")
    # nubes y humo, quietos: se mueven desde la carga, que no siempre dura lo mismo
    for a, b in [("                        c.paso();\n                    }\n                    // EftSurf_Update", "                        let _ = c;\n                    }\n                    // EftSurf_Update"),
                 ("(*(&raw mut humo_ge::E)).paso(&aire::vista(", "let _ = (&aire::vista(")]:
        assert s.count(a) == 1
        s = s.replace(a, b)
    s = s.replace("t % CADA == 0", "t %% %d == 0" % int(os.environ.get("CADA") or 30))
    # FILTRO=1 (CRT) o 2 (PS2): el filtro de pantalla, con la calidad automática en lo más bajo
    if os.environ.get("FILTRO"):
        a = "let mut calidad = Calidad::default();"
        assert s.count(a) == 1
        s = s.replace(a, "let mut calidad = Calidad { nivel: 2, ..Calidad::default() };\n        filtro::elegir(%d);" % int(os.environ["FILTRO"]))
        a = "calidad.cuadro(st.ge_us);"
        assert s.count(a) == 1
        s = s.replace(a, "calidad.nivel = 2;")
    open(p, "w", encoding="utf-8").write(s)
    # el humo se siembra con el reloj
    p = copia + "/src/efectos/dibujo/humo.rs"
    s = open(p, encoding="utf-8").read()
    assert s.count("e.cargar(b, sys::sceKernelGetSystemTimeLow())") == 1
    open(p, "w", encoding="utf-8").write(s.replace("e.cargar(b, sys::sceKernelGetSystemTimeLow())", "e.cargar(b, 1)"))


def fotos(ruta):
    b = open(ruta, "rb").read()
    r = {}
    for o in range(0, len(b) - TAM + 1, TAM):
        t, ancho, formato = (int.from_bytes(b[o + 4 * i:o + 4 * i + 4], "little") for i in range(3))
        n = 4 if formato == 3 else 2
        f = b[o + 16:o + TAM]
        # sin las 10 primeras filas: ahí van los milisegundos de la barra, que cambian siempre
        r[t] = (n, [f[y * ancho * n:y * ancho * n + 480 * n] for y in range(10, 272)])
    return r


def comparar(a, b):
    a, b = fotos(a), fotos(b)
    malas = 0
    for t in sorted(set(a) & set(b)):
        n = a[t][0]
        d = sum(x[i:i + n] != y[i:i + n] for x, y in zip(a[t][1], b[t][1]) if x != y for i in range(0, 480 * n, n))
        malas += d > 0
        if d:
            print("t %d: %d píxeles distintos (%.2f %%)" % (t, d, d * 100 / 130560))
    vacias = sum(all(l == f[1][0] for l in f[1]) for f in a.values())
    print("%d fotos en común, %d con diferencias, %d lisas" % (len(set(a) & set(b)), malas, vacias))


if __name__ == "__main__":
    poner(sys.argv[2]) if sys.argv[1] == "poner" else comparar(*sys.argv[2:4])
