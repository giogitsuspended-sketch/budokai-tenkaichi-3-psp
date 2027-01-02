package psp.bt3.conversor;

import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.PrintStream;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** El motor del actualizador en un PC, con las opciones de prueba del de Windows. Lo lanza probar_actualizador.py; no va en el APK.
 *    --juego <carpeta> --casa <copias> [--paquete <zip>] [--api <url>] [--dentro <zip>] [--mirar | --volver] [--forzar] [--falla N | --corta N] [--libre N]
 *  --falla N: el cambio número N en la carpeta da un error; --corta N: el programa muere ahí, a medias. */
public final class PruebaActualizador {
    static final class Disco implements Actualizador.Carpeta {
        final File raiz;
        int cambios, falla = -1, corta = -1;
        long libre = -1;

        Disco(String r) { raiz = new File(r).getAbsoluteFile(); }

        private Actualizador.Cosa cosa(File f) { return new Actualizador.Cosa(f.getName(), f.isDirectory(), f.length(), f); }
        private static File de(Actualizador.Cosa c) { return (File) c.id; }

        private void cambio(File f, byte[] b) throws IOException {
            cambios++;
            if (cambios != falla && cambios != corta)
                return;
            if (b != null)
                Files.write(f.toPath(), Arrays.copyOf(b, b.length / 2));
            if (cambios == corta)
                Runtime.getRuntime().halt(9);
            if (cambios % 2 == 0)
                throw new IllegalStateException("a propósito");
            throw new IOException("a propósito");
        }

        @Override public Actualizador.Cosa raiz() { return cosa(raiz); }
        @Override public List<Actualizador.Cosa> listar(Actualizador.Cosa c) throws IOException {
            List<Actualizador.Cosa> r = new ArrayList<>();
            File[] fs = de(c).listFiles();
            if (fs == null)
                throw new IOException(c.nombre);
            for (File f : fs)
                r.add(cosa(f));
            return r;
        }
        @Override public InputStream leer(Actualizador.Cosa a) throws IOException { return new FileInputStream(de(a)); }
        @Override public void escribir(Actualizador.Cosa c, String nombre, byte[] b) throws IOException {
            File f = new File(de(c), nombre);
            if (f.exists())
                throw new IOException("ya está: " + nombre);
            cambio(f, b);
            Files.write(f.toPath(), b);
        }
        @Override public void borrar(Actualizador.Cosa a) throws IOException {
            cambio(de(a), null);
            Files.delete(de(a).toPath());
        }
        @Override public void renombrar(Actualizador.Cosa a, String nombre) throws IOException {
            cambio(de(a), null);
            Files.move(de(a).toPath(), new File(de(a).getParentFile(), nombre).toPath());
        }
        @Override public long libre(Actualizador.Cosa a) { return libre >= 0 ? libre : de(a).getUsableSpace(); }
        @Override public String sitio(Actualizador.Cosa c) { return de(c).getPath(); }
    }

    private static byte[] zip(String f) throws IOException { return f == null ? null : Files.readAllBytes(new File(f).toPath()); }

    public static void main(String[] a) throws Exception {
        Map<String, String> o = new HashMap<>();
        for (int i = 0; i < a.length; i++)
            o.put(a[i], i + 1 < a.length && !a[i + 1].startsWith("--") ? a[++i] : "");
        PrintStream sal = new PrintStream(System.out, true, "UTF-8");
        Disco d = new Disco(o.get("--juego"));
        File casa = new File(o.get("--casa"));
        d.falla = Integer.parseInt(o.getOrDefault("--falla", "-1"));
        d.corta = Integer.parseInt(o.getOrDefault("--corta", "-1"));
        d.libre = Long.parseLong(o.getOrDefault("--libre", "-1"));
        String dice = "";
        int sale = 0;
        try {
            Actualizador.Cosa c = Actualizador.deCarpeta(d, casa);
            if (c == null)
                throw new Actualizador.Fallo("act_no_esta");
            if (o.containsKey("--volver")) {
                Actualizador.volver(d, c, casa);
                dice = "volver: bien";
            } else {
                Descarga.Elegido e = new Descarga.Elegido();
                if (o.containsKey("--paquete"))
                    e.paquete = Actualizador.Paquete.leer(zip(o.get("--paquete")));
                else
                    e = Descarga.elegir(o.get("--api"), zip(o.get("--dentro")));
                Actualizador.Copia x = Actualizador.mirar(d, c, e.paquete);
                dice = x.estado + " | " + x.version + " -> " + e.paquete.nombre + " | " + x.clave + " " + Arrays.toString(x.datos) + (e.aviso == null ? "" : " | " + e.aviso + " " + e.dato);
                if (!o.containsKey("--mirar")) {
                    if (x.estado == Actualizador.Estado.SePuede || x.estado == Actualizador.Estado.Desconocida && o.containsKey("--forzar")) {
                        Actualizador.actualizar(d, x, e.paquete, casa);
                        dice += " | " + Actualizador.mirar(d, c, e.paquete).estado;
                    } else if (x.estado != Actualizador.Estado.AlDia)
                        sale = 2;
                }
            }
        } catch (Actualizador.Fallo e) {
            dice += (dice.isEmpty() ? "" : " | ") + "Fallo: " + e.getMessage();
            sale = 1;
        }
        sal.println(dice + " | cambios " + d.cambios);
        System.exit(sale);
    }
}
