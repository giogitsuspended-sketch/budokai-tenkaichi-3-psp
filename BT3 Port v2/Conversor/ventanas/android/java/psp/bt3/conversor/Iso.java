package psp.bt3.conversor;

import java.io.EOFException;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.channels.FileChannel;
import java.util.ArrayDeque;
import java.util.HashSet;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;

/** Los archivos de una imagen de disco, como la clase Disco de convertir.py. Android no da la ruta de la ISO elegida, solo la deja leer: aquí se sacan los que
 *  hacen falta y convertir.py los recibe como una carpeta. Así no hay que copiar la ISO entera. */
final class Iso {
    static final class NoVale extends IOException { NoVale() { super("no es una imagen de disco"); } }
    interface Avance { void va(double parte) throws IOException; }

    static final String SLUS = "SLUS_216.78", AFS = "PZS3US1.AFS";
    static final String[] NOMBRES = { SLUS, AFS, "PZS3US2.AFS", "ZS3USOP.PSS", "ZS3USOP.ADX", "ZS3USED.PSS", "ZS3USED.ADX" };
    /** tamaño del sector y lo que lleva delante de los datos */
    private static final int[][] FORMAS = { { 2048, 0 }, { 2352, 24 }, { 2352, 16 }, { 2336, 8 }, { 2448, 24 } };
    private static final int DATOS = 2048;

    private final FileChannel canal;
    private int sector, cabecera;
    /** nombre -> primer sector y tamaño */
    final Map<String, long[]> hay = new TreeMap<>();

    Iso(FileChannel canal) throws IOException {
        this.canal = canal;
        ByteBuffer pvd = null;
        for (int[] f : FORMAS) {
            ByteBuffer b = ByteBuffer.allocate(DATOS).order(ByteOrder.LITTLE_ENDIAN);
            if (leer(b, 16L * f[0] + f[1]) && b.get(1) == 'C' && b.get(2) == 'D' && b.get(3) == '0' && b.get(4) == '0' && b.get(5) == '1') {
                sector = f[0];
                cabecera = f[1];
                pvd = b;
                break;
            }
        }
        if (pvd == null)
            throw new NoVale();
        ArrayDeque<long[]> por = new ArrayDeque<>();
        Set<Long> vistas = new HashSet<>();
        por.add(new long[] { pvd.getInt(156 + 2) & 0xFFFFFFFFL, pvd.getInt(156 + 10) & 0xFFFFFFFFL });
        while (!por.isEmpty()) {
            long[] c = por.pop();
            if (vistas.add(c[0]) && c[1] <= 16 << 20)
                carpeta(c, por);
        }
    }

    private void carpeta(long[] c, ArrayDeque<long[]> por) throws IOException {
        ByteBuffer d = ByteBuffer.allocate((int) c[1]).order(ByteOrder.LITTLE_ENDIAN);
        for (int k = 0; k * DATOS < d.capacity(); k++) {
            d.limit(Math.min(d.capacity(), (k + 1) * DATOS)).position(k * DATOS);
            if (!leer(d, (c[0] + k) * sector + cabecera))
                throw new EOFException();
        }
        d.limit(d.capacity()).position(0);
        for (int p = 0; p < d.capacity(); ) {
            int n = d.get(p) & 0xFF;
            if (n == 0) {               // lo que queda del sector, vacío
                p = (p / DATOS + 1) * DATOS;
                continue;
            }
            if (n < 34 || p + n > d.capacity())
                throw new NoVale();
            int largo = d.get(p + 32) & 0xFF;
            if (33 + largo > n)
                throw new NoVale();
            long[] x = { d.getInt(p + 2) & 0xFFFFFFFFL, d.getInt(p + 10) & 0xFFFFFFFFL };
            byte[] nombre = new byte[largo];
            for (int i = 0; i < largo; i++)
                nombre[i] = d.get(p + 33 + i);
            if ((d.get(p + 25) & 2) == 0) {
                String s = new String(nombre, "ISO-8859-1").split(";")[0].toUpperCase(Locale.ROOT);
                for (String vale : NOMBRES)
                    if (vale.equals(s) && !hay.containsKey(s))
                        hay.put(s, x);
            } else if (largo != 1 || nombre[0] > 1)
                por.add(x);
            p += n;
        }
    }

    /** Llena b desde esa posición; false si la imagen se acaba antes. */
    private boolean leer(ByteBuffer b, long pos) throws IOException {
        while (b.hasRemaining()) {
            int n = canal.read(b, pos);
            if (n <= 0)
                return false;
            pos += n;
        }
        return true;
    }

    boolean esElJuego() { return hay.containsKey(SLUS) && hay.containsKey(AFS); }

    /** Todos los de NOMBRES que haya, a esa carpeta. Lo que ya esté entero no se saca otra vez. La fecha es siempre la misma, para que lo ya convertido siga valiendo. */
    void sacar(File a, long fecha, Avance av) throws IOException {
        long total = 1, hecho = 0;
        for (long[] x : hay.values())
            total += x[1];
        for (Map.Entry<String, long[]> e : hay.entrySet()) {
            File f = new File(a, e.getKey()), parte = new File(a, e.getKey() + ".parte");
            long[] x = e.getValue();
            if (f.length() != x[1] || f.lastModified() != fecha) {
                try (OutputStream s = new FileOutputStream(parte)) {
                    uno(x, s, hecho, total, av);
                }
                f.delete();
                if (!parte.setLastModified(fecha) || !parte.renameTo(f))
                    throw new IOException("rename " + f.getName());
            }
            hecho += x[1];
            av.va((double) hecho / total);
        }
    }

    private void uno(long[] x, OutputStream s, long hecho, long total, Avance av) throws IOException {
        int sectores = 1024;
        byte[] b = new byte[sectores * sector];
        ByteBuffer v = ByteBuffer.wrap(b);
        long quedan = x[1];
        for (long desde = x[0]; quedan > 0; desde += sectores) {
            int datos = (int) Math.min(quedan, (long) sectores * DATOS), ultimos = (datos + DATOS - 1) / DATOS;
            // del último sector, solo lo que hace falta: la imagen puede acabar ahí
            int pide = (ultimos - 1) * sector + cabecera + datos - (ultimos - 1) * DATOS;
            v.clear().limit(pide);
            if (!leer(v, desde * sector))
                throw new EOFException();
            if (sector == DATOS)
                s.write(b, 0, datos);
            else
                for (int k = 0; k < ultimos; k++)
                    s.write(b, k * sector + cabecera, Math.min(DATOS, datos - k * DATOS));
            quedan -= datos;
            av.va((double) (hecho + x[1] - quedan) / total);
        }
    }
}
