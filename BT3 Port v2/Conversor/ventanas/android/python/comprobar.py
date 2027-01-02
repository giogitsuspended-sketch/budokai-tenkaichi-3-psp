"""Lo ejecuta la aplicación la primera vez: si algo del paquete no funciona en este teléfono, se sabe aquí y no a media conversión."""
import compileall, os, subprocess, sys


def doble(x):
    return 2 * x


def main():
    que = "python"
    try:
        # con -B no se guardan, y sin ellos cada proceso tardaría segundos en arrancar
        raiz = os.path.dirname(sys.prefix)             # la carpeta «motor»: python/ y app/
        compileall.compile_dir(os.path.dirname(os.path.abspath(__file__)), quiet=2, maxlevels=20)
        compileall.compile_dir(os.path.join(raiz, "app"), quiet=2, maxlevels=20)
        que = "numpy"
        import numpy as np
        assert np.linalg.inv(np.eye(3) * 2)[0, 0] == 0.5
        que = "pillow"
        import io
        from PIL import Image, ImageFont
        im = Image.new("RGB", (64, 64), (200, 30, 30))
        b = io.BytesIO()
        im.save(b, "PNG")
        im.save(io.BytesIO(), "JPEG")
        que = "freetype"
        letra = os.path.join(raiz, "app", "letra", "DejaVuSans.ttf")
        assert ImageFont.truetype(letra, 40).getlength("BT3") > 10
        que = "distancias"
        from scipy import ndimage
        m = np.ones((5, 5), bool)
        m[2, 2] = False
        assert ndimage.distance_transform_edt(m)[2, 4] == 2 and ndimage.label(m)[1] == 1
        que = "rapido"
        sys.path.insert(0, os.path.join(raiz, "app", "RemakePSPAlpha", "Scripts", "extraccion"))
        import rapido
        assert rapido.lib() is not None
        import ctypes
        ctypes.CDLL(os.path.join(rapido.HERE, "libsuavizar_vag.so"))
        que = "procesos"
        from concurrent.futures import ProcessPoolExecutor
        with ProcessPoolExecutor(2) as e:
            assert [f.result() for f in [e.submit(doble, k) for k in range(4)]] == [0, 2, 4, 6]
        que = "ffmpeg"
        for orden, empieza in ((["-c:v", "mjpeg", "-f", "mjpeg"], b"\xff\xd8"), (["-pix_fmt", "yuv420p", "-c:v", "libx264", "-profile:v", "main", "-f", "vob"], b"\0\0\1\xba")):
            r = subprocess.run(["ffmpeg", "-v", "error", "-nostdin", "-f", "lavfi", "-i", "testsrc=s=64x64:d=0.2"] + orden + ["-"],
                               stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            assert r.returncode == 0 and r.stdout.startswith(empieza), "%d %s" % (r.returncode, r.stderr.decode(errors="replace")[-200:])
        # los colores al escalar: con otra forma de compilar FFmpeg salían verdes y morados, sin ningún error
        r = subprocess.run(["ffmpeg", "-v", "error", "-nostdin", "-f", "lavfi", "-i", "color=red:s=512x448:d=0.1,format=yuv420p", "-vf", "scale=364:272:flags=lanczos",
                            "-pix_fmt", "rgb24", "-f", "rawvideo", "-"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        x = np.frombuffer(r.stdout, np.uint8).reshape(-1, 3).astype(int)
        assert len(x) and np.abs(x - (255, 0, 0)).max() < 12, "color"
    except BaseException as e:
        print("@ERROR %s: %s: %s" % (que, type(e).__name__, e), flush=True)
        return 1
    print("@FIN %s, numpy %s, %s" % (sys.version.split()[0], np.__version__, sys.platform), flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
