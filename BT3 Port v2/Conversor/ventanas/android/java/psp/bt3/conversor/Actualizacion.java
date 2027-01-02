package psp.bt3.conversor;

import android.content.ContentResolver;
import android.content.Context;
import android.content.SharedPreferences;
import android.database.Cursor;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;
import android.system.ErrnoException;
import android.system.Os;
import android.system.StructStatVfs;
import android.util.Log;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.File;
import java.io.FileNotFoundException;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.List;

/** Une el motor del actualizador (Actualizador y Descarga) con Android: la carpeta que se elige, el paquete que va dentro del APK y los mensajes para la ventana.
 *  Mirar va en un hilo suelto; escribir, dentro de Trabajo, para que Android no lo corte a medias. */
final class Actualizacion {
    private static final class Mirada {
        Arbol arbol;
        Actualizador.Copia copia;
        Actualizador.Paquete paquete;
    }

    /** Dónde se pregunta por las versiones. Solo la cambia Ventana, y solo si la aplicación es depurable. */
    static volatile String api = Descarga.API;
    private static volatile Mirada mirada;

    /** La carpeta elegida. Se pregunta al sistema carpeta a carpeta, no archivo a archivo: un juego tiene unos 3000. */
    private static final class Arbol implements Actualizador.Carpeta {
        private static final String[] COLUMNAS = { Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE, Document.COLUMN_SIZE };
        private final ContentResolver r;
        private final Uri arbol;

        Arbol(ContentResolver r, Uri arbol) {
            this.r = r;
            this.arbol = arbol;
        }

        private Uri de(Actualizador.Cosa c) { return DocumentsContract.buildDocumentUriUsingTree(arbol, (String) c.id); }

        @Override public Actualizador.Cosa raiz() { return new Actualizador.Cosa("", true, -1, DocumentsContract.getTreeDocumentId(arbol)); }

        @Override public List<Actualizador.Cosa> listar(Actualizador.Cosa carpeta) throws IOException {
            List<Actualizador.Cosa> x = new ArrayList<>();
            try (Cursor c = r.query(DocumentsContract.buildChildDocumentsUriUsingTree(arbol, (String) carpeta.id), COLUMNAS, null, null, null)) {
                if (c == null)
                    throw new IOException(carpeta.nombre);
                while (c.moveToNext())
                    if (c.getString(0) != null && c.getString(1) != null)
                        x.add(new Actualizador.Cosa(c.getString(1), Document.MIME_TYPE_DIR.equals(c.getString(2)), c.isNull(3) ? -1 : c.getLong(3), c.getString(0)));
            }
            return x;
        }

        @Override public InputStream leer(Actualizador.Cosa a) throws IOException {
            InputStream s = r.openInputStream(de(a));
            if (s == null)
                throw new FileNotFoundException(a.nombre);
            return s;
        }

        @Override public void escribir(Actualizador.Cosa carpeta, String nombre, byte[] b) throws IOException {
            Uri u = DocumentsContract.createDocument(r, de(carpeta), "application/octet-stream", nombre);
            if (u == null)
                throw new IOException(nombre);
            try (ParcelFileDescriptor d = r.openFileDescriptor(u, "w")) {
                if (d == null)
                    throw new IOException(nombre);
                try (FileOutputStream s = new FileOutputStream(d.getFileDescriptor())) {
                    s.write(b);
                    s.getFD().sync();
                }
            }
        }

        @Override public void borrar(Actualizador.Cosa a) throws IOException {
            if (!DocumentsContract.deleteDocument(r, de(a)))
                throw new IOException(a.nombre);
        }

        @Override public void renombrar(Actualizador.Cosa a, String nombre) throws IOException {
            if (DocumentsContract.renameDocument(r, de(a), nombre) == null)
                throw new IOException(nombre);
        }

        @Override public long libre(Actualizador.Cosa a) {
            try (ParcelFileDescriptor d = r.openFileDescriptor(de(a), "r")) {
                StructStatVfs s = Os.fstatvfs(d.getFileDescriptor());
                return s.f_bavail * s.f_frsize;
            } catch (IOException | ErrnoException | RuntimeException e) {
                Log.w(Trabajo.TAG, "libre", e);
                return -1;
            }
        }

        /** El identificador lleva el volumen y la ruta: es el mismo aunque otro día se elija otra carpeta de más arriba. */
        @Override public String sitio(Actualizador.Cosa c) { return arbol.getAuthority() + "|" + c.id; }
    }

    private static File casa(Context c) { return new File(c.getFilesDir(), "copias"); }

    private static JSONObject mensaje(String paso, String clave, Object... datos) {
        JSONArray d = new JSONArray();
        for (Object x : datos)
            d.put(String.valueOf(x));
        return Trabajo.mensaje("tipo", "actualizar", "paso", paso, "clave", clave, "dato", d);
    }

    static JSONObject va(String clave) { return mensaje("va", clave); }

    private static JSONObject mal(Throwable e) {
        Log.w(Trabajo.TAG, "actualizar", e);
        JSONObject m;
        if (e instanceof Actualizador.Fallo)
            m = mensaje("fin", ((Actualizador.Fallo) e).clave, ((Actualizador.Fallo) e).datos);
        else
            m = mensaje("fin", "act_no_lee", Actualizador.dice(e));
        return Trabajo.poner(m, "mal", true);
    }

    private static byte[] deDentro(Context c) throws IOException {
        try (InputStream s = c.getAssets().open(Descarga.ARCHIVO)) {
            return Actualizador.todo(s, Actualizador.TOPE);
        } catch (FileNotFoundException e) {
            return null;
        }
    }

    /** Busca la última versión y mira el juego de esa carpeta. No escribe nada. Se llama desde la ventana. */
    static void mirar(Context ventana, Uri arbol, String idioma) {
        Context c = ventana.getApplicationContext();
        Trabajo.trabajando = Trabajo.actualizando = true;
        Trabajo.fin = null;
        mirada = null;
        Trabajo.va = va("act_mirando");
        Trabajo.decir(Trabajo.va);
        new Thread(() -> {
            JSONObject m;
            try {
                m = mirado(c, arbol, idioma);
            } catch (Actualizador.Fallo | IOException | RuntimeException | OutOfMemoryError e) {
                m = mal(e);
            }
            Log.i(Trabajo.TAG, "actualizar: " + m);
            Trabajo.fin = m;
            Trabajo.actualizando = Trabajo.trabajando = false;
            Trabajo.decir(m);
        }, "mirar").start();
    }

    private static JSONObject mirado(Context c, Uri uri, String idioma) throws Actualizador.Fallo, IOException {
        Mirada x = new Mirada();
        x.arbol = new Arbol(c.getContentResolver(), uri);
        Actualizador.Cosa carpeta = Actualizador.deCarpeta(x.arbol, casa(c));
        if (carpeta == null)
            throw new Actualizador.Fallo("act_no_esta");
        Descarga.Elegido e = Descarga.elegir(api, deDentro(c));
        x.paquete = e.paquete;
        x.copia = Actualizador.mirar(x.arbol, carpeta, e.paquete);
        mirada = x;
        JSONObject m = mensaje("mirado", x.copia.clave, x.copia.datos);
        Trabajo.poner(m, "estado", x.copia.estado.name());
        Trabajo.poner(m, "tiene", x.copia.version);
        Trabajo.poner(m, "nueva", e.paquete.nombre);
        Trabajo.poner(m, "nota", e.paquete.nota(idioma));
        if (e.aviso != null) {
            Trabajo.poner(m, "aviso", e.aviso);
            Trabajo.poner(m, "avisoDato", e.dato);
        }
        File copia = Actualizador.ultima(casa(c), x.arbol.sitio(carpeta));
        if (copia != null) {
            String antes = "?";
            try {
                Actualizador.Version v = Actualizador.version(e.paquete, Actualizador.deCopia(copia, 0), Actualizador.deCopia(copia, 1));
                antes = v == null ? "?" : v.nombre;
            } catch (IOException y) {
                Log.w(Trabajo.TAG, "copia", y);
            }
            Trabajo.poner(m, "antes", antes);
        }
        return m;
    }

    /** Cambia los programas del juego que se acaba de mirar, o pone los de la copia. Lo llama Trabajo en su hilo. */
    static JSONObject escribir(Context c, boolean volver) {
        Mirada x = mirada;
        mirada = null;
        try {
            if (x == null)      // Android cerró la aplicación entre medias
                throw new Actualizador.Fallo("act_ha_cambiado");
            if (volver)
                Actualizador.volver(x.arbol, x.copia.carpeta, casa(c));
            else if (x.copia.estado == Actualizador.Estado.SePuede || x.copia.estado == Actualizador.Estado.Desconocida)
                Actualizador.actualizar(x.arbol, x.copia, x.paquete, casa(c));
            else
                throw new Actualizador.Fallo(x.copia.clave, x.copia.datos);
            return mensaje("fin", volver ? "act_vuelto" : "act_hecho");
        } catch (Actualizador.Fallo | IOException | RuntimeException | OutOfMemoryError e) {
            return mal(e);
        }
    }

    /** Se queda con el permiso de esa carpeta, que así dura aunque se cierre la ventana a media escritura, y suelta el de la anterior. */
    static void guardarPermiso(Context c, SharedPreferences ajustes, Uri arbol, int cuales) {
        ContentResolver r = c.getContentResolver();
        String antes = ajustes.getString("carpeta", "");
        try {
            r.takePersistableUriPermission(arbol, cuales);
            ajustes.edit().putString("carpeta", arbol.toString()).apply();
            if (!antes.isEmpty() && !antes.equals(arbol.toString()))
                r.releasePersistableUriPermission(Uri.parse(antes), cuales);
        } catch (SecurityException e) {
            Log.w(Trabajo.TAG, "permiso", e);
        }
    }

    private Actualizacion() { }
}
