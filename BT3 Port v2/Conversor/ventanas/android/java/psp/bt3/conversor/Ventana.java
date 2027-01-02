package psp.bt3.conversor;

import android.Manifest;
import android.app.Activity;
import android.app.DownloadManager;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageManager;
import android.database.Cursor;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.DocumentsContract;
import android.provider.OpenableColumns;
import android.util.Log;
import android.webkit.JavascriptInterface;
import android.webkit.WebView;
import android.webkit.WebViewClient;

import org.json.JSONException;
import org.json.JSONObject;
import org.json.JSONTokener;

import java.util.Arrays;
import java.util.Locale;

/** La ventana: la interfaz de assets/interfaz en un WebView. Todo lo que tarda lo hace Trabajo, que sigue aunque esto se cierre. */
public class Ventana extends Activity implements Trabajo.Oyente {
    private static final int ELEGIR = 1, PERMISO = 2, CARPETA = 3;
    private static final int LEER_Y_ESCRIBIR = Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
    private static final String[] IDIOMAS = { "en", "es", "pt", "de", "fr", "ru", "ja", "hi" };

    private WebView v;
    private SharedPreferences ajustes;
    private JSONObject pedido = new JSONObject();

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        ajustes = getSharedPreferences("ajustes", MODE_PRIVATE);
        v = new WebView(this);
        v.setBackgroundColor(0xFF2F86D8);
        v.getSettings().setJavaScriptEnabled(true);
        v.getSettings().setTextZoom(100);
        v.getSettings().setBlockNetworkLoads(true);         // internet es solo para el actualizador
        v.setWebViewClient(new WebViewClient() {
            @Override public boolean shouldOverrideUrlLoading(WebView w, android.webkit.WebResourceRequest r) { return true; }      // no sale de su página
        });
        v.addJavascriptInterface(new Object() {
            @JavascriptInterface public void pedir(String accion, String dato) { runOnUiThread(() -> atender(accion, dato)); }
        }, "Android");
        setContentView(v);
        v.loadUrl("file:///android_asset/interfaz/index.html");
        Trabajo.oyente = this;
        deOtraApi(getIntent());
        if (b == null && getIntent().getBooleanExtra("comprobar", false))      // probar_emulador.py: prepara el paquete y mira que todo funcione
            startForegroundService(new Intent(this, Trabajo.class).putExtra("comprobar", true));
    }

    @Override protected void onNewIntent(Intent i) {
        super.onNewIntent(i);
        deOtraApi(i);
    }

    /** Para probar el actualizador sin publicar nada: am start ... --es api http://10.0.2.2:8000/releases.json. Solo en una compilación depurable. */
    private void deOtraApi(Intent i) {
        String api = i.getStringExtra("api");
        if (api != null && (getApplicationInfo().flags & ApplicationInfo.FLAG_DEBUGGABLE) != 0) {
            Actualizacion.api = api;
            Log.i(Trabajo.TAG, "api: " + api);
        }
    }

    @Override protected void onDestroy() {
        if (Trabajo.oyente == this)
            Trabajo.oyente = null;
        v.destroy();
        super.onDestroy();
    }

    @Override public void dice(JSONObject m) {
        // U+2028 y U+2029 no valen dentro de un texto de JavaScript en los WebView antiguos
        // (si la página aún no ha cargado se pierde: al acabar pide el estado con «listo»)
        String s = "window.desdeApp && desdeApp(" + m.toString().replace("\u2028", " ").replace("\u2029", " ") + ")";
        runOnUiThread(() -> {
            if (!isDestroyed())
                v.evaluateJavascript(s, null);
        });
    }

    private String idioma() {
        String s = Locale.getDefault().getLanguage();
        return ajustes.getString("idioma", Arrays.asList(IDIOMAS).contains(s) ? s : "en");
    }

    private void estado() {
        dice(Trabajo.mensaje("tipo", "estado", "so", "android", "idioma", idioma(), "disco", ajustes.getString("disco", "").isEmpty() ? "" : ajustes.getString("nombre", "ISO"),
            "iso", ajustes.getBoolean("iso", false), "trabajando", Trabajo.trabajando && !Trabajo.actualizando, "actualizando", Trabajo.actualizando, "hay", ajustes.getBoolean("hay", false)));
    }

    private void atender(String accion, String dato) {
        try {
            Object d = dato.isEmpty() ? "" : new JSONTokener(dato).nextValue();
            switch (accion) {
            case "listo":
                estado();
                if (Trabajo.actualizando && Trabajo.va != null)
                    dice(Trabajo.va);
                else if (Trabajo.trabajando && !Trabajo.ultima.isEmpty())
                    dice(Trabajo.mensaje("tipo", "linea", "texto", Trabajo.ultima));
                else if (Trabajo.fin != null)
                    dice(Trabajo.fin);
                break;
            case "idioma":
                ajustes.edit().putString("idioma", String.valueOf(d)).apply();
                break;
            case "disco":
                startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*"), ELEGIR);
                break;
            case "actualizar":
                if (!Trabajo.trabajando)
                    elegirCarpeta();
                break;
            case "poner":
            case "volver":
                if (!Trabajo.trabajando)
                    Trabajo.programas(this, accion);
                break;
            case "convertir":
                if (Trabajo.trabajando) {
                    estado();
                    break;
                }
                pedido = d instanceof JSONObject ? (JSONObject) d : new JSONObject();
                permisos();
                break;
            case "parar":
                Trabajo.parar(this);
                break;
            case "abrir":
                startActivity(new Intent(DownloadManager.ACTION_VIEW_DOWNLOADS));
                break;
            }
        } catch (ActivityNotFoundException e) {
            boolean carpeta = accion.equals("actualizar");      // sin selector de carpetas: pasa en algunas teles
            dice(Trabajo.mensaje("tipo", "aviso", "clave", carpeta ? "act_no_lee" : "no_abre", "dato", carpeta ? "OPEN_DOCUMENT_TREE" : "Download/" + Trabajo.CARPETA, "mal", carpeta));
        } catch (JSONException e) {
            Log.w(Trabajo.TAG, accion, e);
        }
    }

    /** La carpeta del juego. El selector se abre en la última, o en la que deja el conversor en Descargas. */
    private void elegirCarpeta() {
        String antes = ajustes.getString("carpeta", "");
        Uri u = antes.isEmpty() ? DocumentsContract.buildDocumentUri("com.android.externalstorage.documents", "primary:Download/" + Trabajo.CARPETA)
            : DocumentsContract.buildDocumentUriUsingTree(Uri.parse(antes), DocumentsContract.getTreeDocumentId(Uri.parse(antes)));
        startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).putExtra(DocumentsContract.EXTRA_INITIAL_URI, u)
            .addFlags(LEER_Y_ESCRIBIR | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION), CARPETA);
    }

    private boolean falta(String permiso) { return checkSelfPermission(permiso) != PackageManager.PERMISSION_GRANTED; }

    /** Hasta Android 10 hace falta permiso para escribir en Descargas. Desde el 13, para enseñar el aviso; sin ese convierte igual. */
    private void permisos() {
        if (Build.VERSION.SDK_INT <= 29 && falta(Manifest.permission.WRITE_EXTERNAL_STORAGE))
            requestPermissions(new String[] { Manifest.permission.WRITE_EXTERNAL_STORAGE }, PERMISO);
        else if (Build.VERSION.SDK_INT >= 33 && falta(Manifest.permission.POST_NOTIFICATIONS) && !ajustes.getBoolean("preguntado", false)) {
            ajustes.edit().putBoolean("preguntado", true).apply();
            requestPermissions(new String[] { Manifest.permission.POST_NOTIFICATIONS }, PERMISO);
        } else
            empezar();
    }

    @Override public void onRequestPermissionsResult(int que, String[] p, int[] r) {
        if (que != PERMISO)
            return;
        if (Build.VERSION.SDK_INT <= 29 && falta(Manifest.permission.WRITE_EXTERNAL_STORAGE))
            dice(Trabajo.mensaje("tipo", "fin", "como", "mal", "texto", "#sin_permiso"));
        else
            empezar();
    }

    private void empezar() {
        boolean iso = pedido.optBoolean("iso");
        ajustes.edit().putBoolean("iso", iso).putString("idioma", idioma()).apply();
        Trabajo.empezar(this, iso, pedido.optBoolean("deCero"));
    }

    @Override protected void onActivityResult(int que, int como, Intent i) {
        if (que == CARPETA) {
            Uri c = como == RESULT_OK && i != null ? i.getData() : null;
            if (c != null && !Trabajo.trabajando) {
                Actualizacion.guardarPermiso(this, ajustes, c, LEER_Y_ESCRIBIR);
                Actualizacion.mirar(this, c, idioma());
            }
            return;
        }
        Uri u = que == ELEGIR && como == RESULT_OK && i != null ? i.getData() : null;
        if (u == null)
            return;
        try {
            getContentResolver().takePersistableUriPermission(u, Intent.FLAG_GRANT_READ_URI_PERMISSION);
        } catch (SecurityException e) {
            Log.w(Trabajo.TAG, "permiso", e);      // vale hasta que se cierre la aplicación
        }
        String nombre = "ISO";
        long fecha = 1000000000000L;
        try (Cursor c = getContentResolver().query(u, null, null, null, null)) {
            if (c != null && c.moveToFirst()) {
                int n = c.getColumnIndex(OpenableColumns.DISPLAY_NAME), f = c.getColumnIndex(DocumentsContract.Document.COLUMN_LAST_MODIFIED);
                nombre = n >= 0 && c.getString(n) != null ? c.getString(n) : nombre;
                // en segundos enteros: no todos los sistemas de archivos guardan más
                fecha = f >= 0 && c.getLong(f) > 0 ? c.getLong(f) / 1000 * 1000 : fecha;
            }
        } catch (RuntimeException e) {
            Log.w(Trabajo.TAG, "nombre", e);
        }
        ajustes.edit().putString("disco", u.toString()).putString("nombre", nombre).putLong("fecha", fecha).apply();
        estado();
    }

    @Override public void onBackPressed() {
        v.evaluateJavascript("atras()", r -> {
            if (!"true".equals(r))
                moveTaskToBack(true);
        });
    }
}
