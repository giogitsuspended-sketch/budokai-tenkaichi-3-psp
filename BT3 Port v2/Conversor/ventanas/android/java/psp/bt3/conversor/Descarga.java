package psp.bt3.conversor;

import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;

/** La última versión publicada en GitHub, como la clase Red de Actualizador/actualizador.cs. Es lo único de la aplicación que usa internet, y solo al pulsar Actualizar.
 *  No manda nada del usuario. Tampoco usa nada de Android. */
final class Descarga {
    static final String REPO = "giogitsuspended-sketch/budokai-tenkaichi-3-psp", ARCHIVO = "BT3-PSP-Update.zip";
    static final String API = "https://api.github.com/repos/" + REPO + "/releases?per_page=30";
    private static final int ESPERA = 20000, DEMASIADO = 180000;

    /** El paquete elegido y, si no es el de GitHub, por qué: un texto de textos.js. */
    static final class Elegido {
        Actualizador.Paquete paquete;
        String aviso, dato = "";
    }

    private static byte[] bajar(String url, int tope) throws IOException {
        HttpURLConnection q = (HttpURLConnection) new URL(url).openConnection();
        try {
            q.setRequestProperty("User-Agent", "BT3-PSP-Updater");
            q.setConnectTimeout(ESPERA);
            q.setReadTimeout(ESPERA);
            if (q.getResponseCode() != 200)
                throw new IOException("HTTP " + q.getResponseCode());
            long desde = System.nanoTime();
            try (InputStream s = q.getInputStream()) {
                return Actualizador.todo(new InputStream() {
                    @Override public int read() throws IOException { return s.read(); }
                    @Override public int read(byte[] b, int de, int n) throws IOException {
                        if ((System.nanoTime() - desde) / 1000000 > DEMASIADO)
                            throw new IOException("timeout");
                        return s.read(b, de, n);
                    }
                }, tope);
            }
        } finally {
            q.disconnect();
        }
    }

    /** El paquete de la release más reciente que lo lleve, o null si no hay ninguna. */
    private static Actualizador.Paquete ultimo(String api) throws IOException, Actualizador.Fallo {
        List<Map<?, ?>> todas = new ArrayList<>();
        for (Object o : (List<?>) Json.leer(new String(bajar(api, 1 << 24), StandardCharsets.UTF_8))) {
            Map<?, ?> r = (Map<?, ?>) o;
            if (!(Boolean) r.get("draft") && !(Boolean) r.get("prerelease"))
                todas.add(r);
        }
        todas.sort((a, b) -> ((String) b.get("published_at")).compareTo((String) a.get("published_at")));
        for (Map<?, ?> r : todas)
            for (Object o : (List<?>) r.get("assets")) {
                Map<?, ?> a = (Map<?, ?>) o;
                if (!ARCHIVO.equals(a.get("name")))
                    continue;
                byte[] b = bajar((String) a.get("browser_download_url"), Actualizador.TOPE);
                Object d = a.get("digest");
                if (d instanceof String && ((String) d).startsWith("sha256:") && !d.equals("sha256:" + Actualizador.suma(b)))
                    throw new IOException("SHA-256");
                return Actualizador.Paquete.leer(b);
            }
        return null;
    }

    /** El de GitHub o `mio`, el que va dentro de la aplicación (null si no lleva), el más nuevo de los dos. */
    static Elegido elegir(String api, byte[] mio) throws Actualizador.Fallo {
        Elegido r = new Elegido();
        try {
            r.paquete = ultimo(api);
            if (r.paquete == null)
                r.aviso = "act_sin_paquete";
        } catch (IOException | RuntimeException e) {
            r.aviso = "act_sin_red";
            r.dato = Actualizador.dice(e);
        }
        Actualizador.Paquete p = mio == null ? null : Actualizador.Paquete.leer(mio);
        if (r.paquete == null && p == null)
            throw new Actualizador.Fallo(r.aviso, r.dato);
        if (r.paquete == null || p != null && p.numero > r.paquete.numero)
            r.paquete = p;
        return r;
    }

    private Descarga() { }
}
