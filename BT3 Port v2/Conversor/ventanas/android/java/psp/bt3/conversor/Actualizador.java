package psp.bt3.conversor;

import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.EOFException;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileNotFoundException;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Date;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.TreeSet;
import java.util.regex.Pattern;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;

/** El motor del actualizador: cambia los dos programas de un juego ya convertido, con las mismas reglas que Actualizador/actualizador.cs, el de Windows. Si cambia
 *  una regla allí, hay que cambiarla aquí. No usa nada de Android: se prueba en un PC con pruebas/probar_actualizador.py. Los textos son claves de textos.js. */
final class Actualizador {
    static final String[] NOMBRES = { "EBOOT.PBP", "COMBATE.PBP" };
    static final String JUEGO = "BudokaiTenkaichi 3", NUEVO = ".new";
    static final int TOPE = 64 << 20;
    private static final byte[] CABEZA_CARGA = { 'B', 'T', '3', 'L', 1, 0, 0, 0 };
    private static final Pattern DE_TECNICAS = Pattern.compile("/(c\\d+_(r\\d+|camtr|abs|jet|n\\d_pmov)|[po]\\d+(_[a-z]+\\d+t?\\d*)?(_(sombra|suelo|anim))?)\\.bin$");

    /** Algo que se enseña a quien lo usa: un texto de textos.js y lo que lleva dentro. */
    static final class Fallo extends Exception {
        final String clave;
        final Object[] datos;
        Fallo(String clave, Object... datos) {
            super(clave + " " + Arrays.toString(datos));
            this.clave = clave;
            this.datos = datos;
        }
    }

    /** Un archivo o una carpeta. `tam` es -1 si no se sabe; `id`, cosa de cada Carpeta. */
    static final class Cosa {
        final String nombre;
        final boolean carpeta;
        final long tam;
        final Object id;
        Cosa(String nombre, boolean carpeta, long tam, Object id) {
            this.nombre = nombre;
            this.carpeta = carpeta;
            this.tam = tam;
            this.id = id;
        }
    }

    /** Dónde está el juego: en Android, lo que deja ver el selector de carpetas; en las pruebas, el disco. */
    interface Carpeta {
        Cosa raiz() throws IOException;
        List<Cosa> listar(Cosa carpeta) throws IOException;
        InputStream leer(Cosa archivo) throws IOException;
        /** Un archivo nuevo. No lo hay ya con ese nombre. */
        void escribir(Cosa carpeta, String nombre, byte[] b) throws IOException;
        void borrar(Cosa archivo) throws IOException;
        void renombrar(Cosa archivo, String nombre) throws IOException;
        /** Lo que queda libre donde está ese archivo, o -1 si no se sabe. */
        long libre(Cosa archivo);
        /** Cómo se reconoce esa carpeta otro día. */
        String sitio(Cosa carpeta);
    }

    // ---- El paquete ----

    static final class Version {
        String nombre, eboot, combate;
        int numero, datos, hueco, carga;
    }

    static final class Paquete {
        String nombre;
        int numero, datos;
        byte[] eboot, combate;
        Map<?, ?> notas;
        final Set<String> lista = new HashSet<>();
        final List<Version> versiones = new ArrayList<>();

        String nota(String idioma) {
            Object x = notas.get(idioma);
            if (x == null || x.equals(""))
                x = notas.get("en");
            return x == null ? "" : x.toString();
        }

        Version esta() throws IOException {
            for (Version v : versiones)
                if (v.numero == numero)
                    return v;
            throw new IOException("version");
        }

        static Paquete leer(byte[] zip) throws Fallo {
            try {
                Map<String, byte[]> z = new HashMap<>();
                try (ZipInputStream s = new ZipInputStream(new ByteArrayInputStream(zip))) {
                    for (ZipEntry e; (e = s.getNextEntry()) != null; )
                        if (Arrays.asList("actualizacion.json", NOMBRES[0], NOMBRES[1], "juego_completo.txt").contains(e.getName()) && !z.containsKey(e.getName()))
                            z.put(e.getName(), todo(s, TOPE));
                }
                Paquete p = new Paquete();
                Map<?, ?> m = (Map<?, ?>) Json.leer(new String(sacar(z, "actualizacion.json"), StandardCharsets.UTF_8));
                if (entero(m, "formato") != 1)
                    throw new Fallo("act_app_vieja");
                p.nombre = (String) m.get("version");
                p.numero = entero(m, "numero");
                p.datos = entero(m, "datos");
                p.notas = (Map<?, ?>) m.get("notas");
                for (Object o : (List<?>) m.get("versiones")) {
                    Map<?, ?> x = (Map<?, ?>) o;
                    Version v = new Version();
                    v.nombre = (String) x.get("version");
                    v.eboot = (String) x.get("eboot");
                    v.combate = (String) x.get("combate");
                    v.numero = entero(x, "numero");
                    v.datos = entero(x, "datos");
                    v.hueco = entero(x, "hueco");
                    v.carga = entero(x, "carga");
                    p.versiones.add(v);
                }
                p.eboot = sacar(z, NOMBRES[0]);
                p.combate = sacar(z, NOMBRES[1]);
                byte[] lista = sacar(z, "juego_completo.txt");
                Map<?, ?> s = (Map<?, ?>) m.get("sumas");
                if (!suma(p.eboot).equals(s.get(NOMBRES[0])) || !suma(p.combate).equals(s.get(NOMBRES[1])) || !suma(lista).equals(s.get("juego_completo.txt")))
                    throw new IOException("SHA-256");
                for (String x : new String(lista, StandardCharsets.UTF_8).split("\n"))
                    if (!x.trim().isEmpty())
                        p.lista.add(x.trim());
                if (p.notas == null || !es(p.esta(), p.eboot, p.combate))
                    throw new IOException("version");
                return p;
            } catch (IOException | RuntimeException e) {
                throw new Fallo("act_mal_paquete", dice(e));
            }
        }

        private static byte[] sacar(Map<String, byte[]> z, String n) throws IOException {
            byte[] b = z.get(n);
            if (b == null)
                throw new FileNotFoundException(n);
            return b;
        }

        private static int entero(Map<?, ?> m, String k) { return Math.toIntExact((Long) m.get(k)); }
    }

    // ---- Los programas ----

    static String suma(byte[] b) {
        try {
            StringBuilder r = new StringBuilder();
            for (byte x : MessageDigest.getInstance("SHA-256").digest(b))
                r.append(String.format(Locale.ROOT, "%02x", x));
            return r.toString();
        } catch (NoSuchAlgorithmException e) {
            throw new IllegalStateException(e);
        }
    }

    /** Dónde empieza cada parte de un PBP, y el final. */
    private static int[] partes(byte[] b) throws IOException {
        if (b.length < 40 || b[0] != 0 || b[1] != 'P' || b[2] != 'B' || b[3] != 'P')
            throw new IOException("PBP");
        int[] r = new int[9];
        for (int i = 0; i < 8; i++)
            r[i] = ByteBuffer.wrap(b).order(ByteOrder.LITTLE_ENDIAN).getInt(8 + 4 * i);
        r[8] = b.length;
        for (int i = 0; i < 8; i++)
            if (r[i] < 40 || r[i] > r[i + 1])
                throw new IOException("PBP");
        return r;
    }

    /** Por su código: ni la presentación de la consola ni las imágenes de carga cuentan, que son del disco de cada uno; ni MEMSIZE, que lo cambia el juego. */
    static boolean es(Version v, byte[] eboot, byte[] combate) throws IOException {
        int[] p = partes(eboot);
        return suma(Arrays.copyOfRange(eboot, p[6], p[7])).equals(v.eboot) && esCombate(v, combate);
    }

    private static boolean esCombate(Version v, byte[] b) throws IOException {
        int de = partes(b)[6];
        if (v.hueco < de || v.carga < 0 || (long) v.hueco + v.carga > b.length)
            return false;
        byte[] c = Arrays.copyOfRange(b, de, b.length);
        Arrays.fill(c, v.hueco - de, v.hueco - de + v.carga, (byte) 0);
        return suma(c).equals(v.combate);
    }

    private static boolean hayCarga(byte[] b, int k) {
        for (int i = 0; i < CABEZA_CARGA.length; i++)
            if (k + i >= b.length || b[k + i] != CABEZA_CARGA[i])
                return false;
        return true;
    }

    /** Las imágenes de carga del disco del usuario, de su propio COMBATE.PBP. Null si no están. */
    static byte[] carga(Paquete p, byte[] combate) throws IOException {
        int n = p.esta().carga, sitio = -1;
        for (Version v : p.versiones)
            if (v.carga == n && esCombate(v, combate))
                return hayCarga(combate, v.hueco) ? Arrays.copyOfRange(combate, v.hueco, v.hueco + n) : null;
        for (int k = 0; k + n <= combate.length; k++)
            if (combate[k] == CABEZA_CARGA[0] && hayCarga(combate, k)) {
                if (sitio >= 0)
                    return null;
                sitio = k;
            }
        return sitio < 0 ? null : Arrays.copyOfRange(combate, sitio, sitio + n);
    }

    private static byte[] nuevoCombate(Paquete p, byte[] carga) throws IOException {
        byte[] r = p.combate.clone();
        System.arraycopy(carga, 0, r, p.esta().hueco, carga.length);
        return r;
    }

    /** El programa nuevo con el icono, las imágenes, el vídeo y la música que ya tenía el juego en el menú de la consola. */
    private static byte[] nuevoMenu(Paquete p, byte[] viejo) throws IOException {
        int[] a = partes(viejo), b = partes(p.eboot);
        int total = 40;
        for (int i = 0; i < 8; i++)
            total += i >= 1 && i <= 5 ? a[i + 1] - a[i] : b[i + 1] - b[i];
        ByteBuffer r = ByteBuffer.allocate(total).order(ByteOrder.LITTLE_ENDIAN);
        r.put(p.eboot, 0, 8);
        for (int i = 0, sitio = 40; i < 8; i++) {
            r.putInt(sitio);
            sitio += i >= 1 && i <= 5 ? a[i + 1] - a[i] : b[i + 1] - b[i];
        }
        for (int i = 0; i < 8; i++)
            if (i >= 1 && i <= 5)
                r.put(viejo, a[i], a[i + 1] - a[i]);
            else
                r.put(p.eboot, b[i], b[i + 1] - b[i]);
        return r.array();
    }

    // ---- El juego de cada uno ----

    enum Estado { AlDia, SePuede, Desconocida, OtrosDatos, MasNueva, Incompleta, NoVale }

    /** Lo que hay en una carpeta. */
    static final class Copia {
        Cosa carpeta;
        String version = "?", clave;
        Object[] datos;
        Estado estado;
        private String menuSuma, combateSuma;

        private Copia con(Estado e, String clave, Object... datos) {
            estado = e;
            this.clave = clave;
            this.datos = datos;
            return this;
        }
    }

    static String dice(Throwable e) { return e.getMessage() == null ? e.getClass().getSimpleName() : e.getMessage(); }

    /** Las tarjetas de la PSP no distinguen mayúsculas; si hay uno con el nombre exacto, ese. */
    private static Cosa hijo(List<Cosa> todos, String nombre, boolean carpeta) {
        Cosa r = null;
        for (Cosa c : todos)
            if (c.carpeta == carpeta && c.nombre.equalsIgnoreCase(nombre) && (r == null || c.nombre.equals(nombre)))
                r = c;
        return r;
    }

    /** La carpeta del juego a partir de la que se elija: ella misma, la tarjeta, PSP, GAME o la del conversor. Null si no está.
     *  Vale también una a la que le falte un programa si hay una copia suya: se cortó al escribir, y así se puede volver atrás. */
    static Cosa deCarpeta(Carpeta c, File casa) throws IOException {
        for (String ruta : new String[] { "", JUEGO, "GAME/" + JUEGO, "PSP/GAME/" + JUEGO, "Finished game/PSP/GAME/" + JUEGO }) {
            Cosa x = c.raiz();
            for (String n : ruta.isEmpty() ? new String[0] : ruta.split("/"))
                x = x == null ? null : hijo(c.listar(x), n, true);
            if (x == null)
                continue;
            List<Cosa> hay = c.listar(x);
            if (hijo(hay, "data", true) != null && (hijo(hay, NOMBRES[0], false) != null && hijo(hay, NOMBRES[1], false) != null || ultima(casa, c.sitio(x)) != null))
                return x;
        }
        return null;
    }

    /** La versión de esos dos programas, o null si no se conoce. */
    static Version version(Paquete p, byte[] eboot, byte[] combate) throws IOException {
        for (Version v : p.versiones)
            if (es(v, eboot, combate))
                return v;
        return null;
    }

    static Copia mirar(Carpeta c, Cosa carpeta, Paquete p) {
        Copia r = new Copia();
        r.carpeta = carpeta;
        try {
            byte[] e = programa(c, carpeta, 0), f = programa(c, carpeta, 1);
            r.menuSuma = suma(e);
            r.combateSuma = suma(f);
            Version v = version(p, e, f);
            if (v != null)
                r.version = v.nombre;
            if (v != null && v.numero == p.numero)
                return r.con(Estado.AlDia, "act_al_dia");
            if (v != null && v.numero > p.numero)
                return r.con(Estado.MasNueva, "act_mas_nueva");
            if (v != null && v.datos != p.datos)
                return r.con(Estado.OtrosDatos, "act_otros_datos");
            if (carga(p, f) == null)
                return r.con(Estado.NoVale, "act_sin_carga");
            Set<String> faltan = new TreeSet<>(p.lista);
            faltan.removeAll(archivos(c, carpeta));
            faltan.removeIf(x -> DE_TECNICAS.matcher(x).find());
            if (!faltan.isEmpty())
                return r.con(Estado.Incompleta, "act_faltan", faltan.size(), faltan.iterator().next());
            return v == null ? r.con(Estado.Desconocida, "act_desconocida") : r.con(Estado.SePuede, "act_se_puede");
        } catch (IOException | RuntimeException e) {
            return r.con(Estado.NoVale, "act_no_lee", dice(e));
        }
    }

    /** Lo mismo que comprobar_juego.py: los sueltos y los que van dentro de data/packs. */
    static Set<String> archivos(Carpeta c, Cosa carpeta) throws IOException {
        Set<String> r = new HashSet<>(Arrays.asList(NOMBRES));
        Cosa data = hijo(c.listar(carpeta), "data", true);
        if (data == null)
            throw new FileNotFoundException("data");
        ramas(c, data, "data/", r);
        return r;
    }

    private static void ramas(Carpeta c, Cosa carpeta, String ruta, Set<String> r) throws IOException {
        for (Cosa x : c.listar(carpeta))
            if (x.carpeta)
                ramas(c, x, ruta + x.nombre + "/", r);
            else if (!ruta.startsWith("data/packs/")) {
                if (x.tam != 0)
                    r.add(ruta + x.nombre);
            } else if (x.nombre.endsWith(".bin"))
                pack(c, x, ruta + x.nombre, r);
    }

    private static void pack(Carpeta c, Cosa x, String n, Set<String> r) throws IOException {
        ByteBuffer b;
        int cuantos;
        long fin, tam = x.tam;
        try (InputStream s = c.leer(x)) {
            b = ByteBuffer.wrap(justos(s, 16, n)).order(ByteOrder.LITTLE_ENDIAN);
            cuantos = b.getInt(8);
            fin = b.getInt(12);
            if (b.get(0) != 'B' || b.get(1) != 'T' || b.get(2) != 'P' || b.get(3) != 'K' || cuantos < 0 || cuantos >= 100000)
                throw new IOException(n);
            b = ByteBuffer.wrap(justos(s, 40 * cuantos, n)).order(ByteOrder.LITTLE_ENDIAN);
            if (tam < 0) {
                tam = 16 + 40L * cuantos;
                byte[] q = new byte[1 << 16];
                for (int k; (k = s.read(q)) > 0; )
                    tam += k;
            }
        }
        String pack = x.nombre.substring(0, x.nombre.length() - 4);
        for (int i = 0; i < 40 * cuantos; i += 40) {
            int largo = 0;
            while (largo < 32 && b.get(i + largo) != 0)
                largo++;
            String y = new String(b.array(), i, largo, StandardCharsets.US_ASCII);
            long de = b.getInt(i + 32) & 0xFFFFFFFFL, t = b.getInt(i + 36) & 0xFFFFFFFFL;
            fin = Math.max(fin, de + (t + 511) / 512 * 512);
            if (t > 0)
                r.add("data/" + (pack.startsWith("m_") ? "menu/" + pack.substring(2) : (y.endsWith("_sombra.bin") ? "shaders/" : "characters/") + pack) + "/" + y);
        }
        if (fin != tam)
            throw new IOException(n);
    }

    // ---- Escribir ----

    /** Guarda en `casa` los programas de antes y pone los nuevos. Si algo sale mal, los de antes vuelven a su sitio. */
    static void actualizar(Carpeta c, Copia x, Paquete p, File casa) throws Fallo, IOException {
        byte[] e = programa(c, x.carpeta, 0), f = programa(c, x.carpeta, 1);
        if (!suma(e).equals(x.menuSuma) || !suma(f).equals(x.combateSuma))
            throw new Fallo("act_ha_cambiado");
        byte[] carga = carga(p, f);
        if (carga == null)
            throw new Fallo("act_sin_carga");
        byte[][] nuevos = { nuevoMenu(p, e), nuevoCombate(p, carga) };
        if (!es(p.esta(), nuevos[0], nuevos[1]))
            throw new Fallo("act_mal_programas");
        guardar(casa, c.sitio(x.carpeta), e, f);
        poner(c, x.carpeta, nuevos, new byte[][] { e, f });
    }

    /** Pone los programas de la última copia guardada de ese juego. */
    static void volver(Carpeta c, Cosa carpeta, File casa) throws Fallo, IOException {
        File d = ultima(casa, c.sitio(carpeta));
        if (d == null)
            throw new Fallo("act_sin_copia");
        byte[][] antes = new byte[2][], nuevos = { deCopia(d, 0), deCopia(d, 1) };
        for (int i = 0; i < 2; i++)
            try {
                antes[i] = programa(c, carpeta, i);
            } catch (FileNotFoundException e) {
                antes[i] = null;        // se cortó al escribir
            }
        poner(c, carpeta, nuevos, antes);
        d.renameTo(new File(d.getParentFile(), "usada-" + d.getName()));
    }

    private static byte[] programa(Carpeta c, Cosa carpeta, int i) throws IOException {
        Cosa x = hijo(c.listar(carpeta), NOMBRES[i], false);
        if (x == null)
            throw new FileNotFoundException(NOMBRES[i]);
        try (InputStream s = c.leer(x)) {
            return todo(s, TOPE);
        }
    }

    private static void escribir(Carpeta c, Cosa carpeta, String nombre, byte[] b) throws IOException {
        quitar(c, carpeta, nombre);
        c.escribir(carpeta, nombre, b);
        if (!esta(c, carpeta, nombre, b))
            throw new IOException(nombre);
    }

    private static void quitar(Carpeta c, Cosa carpeta, String nombre) throws IOException {
        Cosa x = hijo(c.listar(carpeta), nombre, false);
        if (x != null)
            c.borrar(x);
    }

    /** Si ese archivo está y es justo eso. */
    private static boolean esta(Carpeta c, Cosa carpeta, String nombre, byte[] b) throws IOException {
        Cosa x = hijo(c.listar(carpeta), nombre, false);
        if (x == null)
            return false;
        try (InputStream s = c.leer(x)) {
            return Arrays.equals(todo(s, TOPE), b);
        }
    }

    private static void poner(Carpeta c, Cosa carpeta, byte[][] nuevos, byte[][] antes) throws Fallo, IOException {
        long hace = (long) nuevos[0].length + nuevos[1].length + (1 << 20), libre = -1;
        for (String n : NOMBRES) {
            Cosa x = hijo(c.listar(carpeta), n, false);
            if (x != null && libre < 0)
                libre = c.libre(x);
        }
        if (libre >= 0 && libre < hace)
            throw new Fallo("act_sin_sitio", hace >> 20);
        int hechos = 0;
        try {
            // primero los dos enteros al lado, y solo entonces se cambian
            for (int i = 0; i < 2; i++)
                escribir(c, carpeta, NOMBRES[i] + NUEVO, nuevos[i]);
            for (int i = 0; i < 2; i++) {
                hechos = i + 1;
                quitar(c, carpeta, NOMBRES[i]);
                c.renombrar(hijo(c.listar(carpeta), NOMBRES[i] + NUEVO, false), NOMBRES[i]);
                if (!esta(c, carpeta, NOMBRES[i], nuevos[i]))
                    throw new IOException(NOMBRES[i]);
            }
        } catch (IOException | RuntimeException | OutOfMemoryError x) {
            boolean mal = false;
            for (int i = 0; i < 2; i++) {
                try {
                    if (i < hechos && antes[i] != null && !esta(c, carpeta, NOMBRES[i], antes[i]))
                        escribir(c, carpeta, NOMBRES[i], antes[i]);
                } catch (IOException | RuntimeException | OutOfMemoryError y) {
                    mal = true;
                }
                try {
                    quitar(c, carpeta, NOMBRES[i] + NUEVO);
                } catch (IOException | RuntimeException y) {
                    // sobra, pero no estorba: la próxima vez se pisa
                }
            }
            throw new Fallo(mal ? "act_ni_antes" : "act_no_escribe", dice(x));
        }
    }

    // ---- Las copias de antes, en la carpeta privada ----

    private static void guardar(File casa, String sitio, byte[] e, byte[] f) throws IOException {
        File d = new File(casa, new SimpleDateFormat("yyyyMMdd-HHmmss-SSS", Locale.ROOT).format(new Date()));
        if (!d.mkdirs())
            throw new IOException(d.getName());
        aDisco(new File(d, NOMBRES[0]), e);
        aDisco(new File(d, NOMBRES[1]), f);
        aDisco(new File(d, "sitio.txt"), sitio.getBytes(StandardCharsets.UTF_8));       // lo último: sin él, la copia no cuenta
    }

    private static void aDisco(File a, byte[] b) throws IOException {
        try (FileOutputStream s = new FileOutputStream(a)) {
            s.write(b);
            s.getFD().sync();
        }
        if (!Arrays.equals(deDisco(a), b))
            throw new IOException(a.getName());
    }

    private static byte[] deDisco(File f) throws IOException {
        try (InputStream s = new FileInputStream(f)) {
            return todo(s, TOPE);
        }
    }

    static byte[] deCopia(File copia, int i) throws IOException { return deDisco(new File(copia, NOMBRES[i])); }

    /** La última copia guardada de ese juego, o null. */
    static File ultima(File casa, String sitio) throws IOException {
        File r = null;
        File[] todas = casa.listFiles();
        for (File d : todas == null ? new File[0] : todas)
            if (!d.getName().startsWith("usada-") && new File(d, "sitio.txt").isFile() && new File(d, NOMBRES[0]).isFile() && new File(d, NOMBRES[1]).isFile()
                && (r == null || d.getName().compareTo(r.getName()) > 0) && new String(deDisco(new File(d, "sitio.txt")), StandardCharsets.UTF_8).trim().equals(sitio))
                r = d;
        return r;
    }

    // ---- Leer ----

    static byte[] todo(InputStream s, int tope) throws IOException {
        ByteArrayOutputStream m = new ByteArrayOutputStream();
        byte[] b = new byte[1 << 16];
        for (int n; (n = s.read(b)) > 0; ) {
            m.write(b, 0, n);
            if (m.size() > tope)
                throw new IOException("too big");
        }
        return m.toByteArray();
    }

    private static byte[] justos(InputStream s, int n, String nombre) throws IOException {
        byte[] b = new byte[n];
        for (int k = 0, x; k < n; k += x)
            if ((x = s.read(b, k, n - k)) <= 0)
                throw new EOFException(nombre);
        return b;
    }

    private Actualizador() { }
}
