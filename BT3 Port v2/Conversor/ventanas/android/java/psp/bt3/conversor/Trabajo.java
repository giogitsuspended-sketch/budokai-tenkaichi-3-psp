package psp.bt3.conversor;

import android.app.ActivityManager;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.ServiceInfo;
import android.net.Uri;
import android.os.Build;
import android.os.Environment;
import android.os.IBinder;
import android.os.ParcelFileDescriptor;
import android.os.PowerManager;
import android.os.Process;
import android.system.Os;
import android.util.Log;

import org.json.JSONException;
import org.json.JSONObject;

import java.io.BufferedReader;
import java.io.EOFException;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.FileWriter;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintWriter;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Map;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;

/** La conversión. Es un servicio en primer plano, con su aviso: así Android no la corta al salir de la ventana o apagar la pantalla. */
public class Trabajo extends Service {
    /** La ventana, si está abierta. */
    interface Oyente { void dice(JSONObject m); }

    private static final class Mal extends Exception {
        final String dato;
        Mal(String texto, String dato) { super(texto); this.dato = dato; }
    }

    static final String TAG = "BT3", JUEGO = "BudokaiTenkaichi 3", CARPETA = "BT3 PSP", CANAL = "conversion";
    private static final int AVISO = 1, AVISO_FIN = 2;
    /** Lo que ocupan a la vez el disco, lo convertido y el juego, y con la ISO: Android no deja enlazar un archivo con otro. En GB. */
    private static final double SITIO = 10.5, SITIO_ISO = 13.7;
    /** Hasta dónde llega cada parte, en tantos por mil. */
    private static final int PREPARAR = 10, SACAR = 80, CONVERTIR = 930;

    static volatile Oyente oyente;
    /** Hay algo en marcha: una conversión o, si además está `actualizando`, el actualizador. Nunca los dos a la vez. */
    static volatile boolean trabajando, actualizando;
    static volatile String ultima = "";
    /** Lo último que ha dicho el actualizador mientras trabaja, y cómo acabó lo último que se hizo. */
    static volatile JSONObject va, fin;

    private volatile boolean parado;
    private volatile java.lang.Process proceso;
    private PowerManager.WakeLock despierto;
    private long avisado;

    static JSONObject mensaje(Object... x) {
        JSONObject m = new JSONObject();
        try {
            for (int i = 0; i < x.length; i += 2)
                m.put((String) x[i], x[i + 1]);
        } catch (JSONException e) {
            throw new IllegalArgumentException(e);
        }
        return m;
    }

    static JSONObject poner(JSONObject m, String k, Object v) {
        try {
            return m.put(k, v);
        } catch (JSONException e) {
            throw new IllegalArgumentException(e);
        }
    }

    static void decir(JSONObject m) {
        Oyente o = oyente;
        if (o != null)
            o.dice(m);
    }

    @Override public IBinder onBind(Intent i) { return null; }

    @Override public int onStartCommand(Intent i, int flags, int id) {
        if (i != null && "parar".equals(i.getAction())) {
            parado = true;
            new Thread(this::matar).start();
            if (!trabajando)
                stopSelf();
            return START_NOT_STICKY;
        }
        String programas = i == null ? null : i.getStringExtra("programas");         // «poner» o «volver»: el actualizador
        NotificationManager n = getSystemService(NotificationManager.class);
        n.createNotificationChannel(new NotificationChannel(CANAL, getString(R.string.convirtiendo), NotificationManager.IMPORTANCE_LOW));
        n.cancel(AVISO_FIN);
        Notification a = aviso(getString(programas == null ? R.string.convirtiendo : R.string.actualizando), "", 0, true);
        if (Build.VERSION.SDK_INT >= 34)
            startForeground(AVISO, a, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE);
        else if (Build.VERSION.SDK_INT >= 29)
            startForeground(AVISO, a, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC);
        else
            startForeground(AVISO, a);
        if (trabajando || i == null)
            return START_NOT_STICKY;
        trabajando = true;
        actualizando = programas != null;
        parado = false;
        ultima = "";
        fin = null;
        despierto = getSystemService(PowerManager.class).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "bt3:conversion");
        despierto.acquire(12 * 3600 * 1000L);
        if (programas != null) {
            new Thread(() -> programas("volver".equals(programas)), "actualizar").start();
            return START_NOT_STICKY;
        }
        boolean iso = i.getBooleanExtra("iso", false), deCero = i.getBooleanExtra("deCero", false), soloComprobar = i.getBooleanExtra("comprobar", false);
        new Thread(() -> todo(iso, deCero, soloComprobar), "conversion").start();
        return START_NOT_STICKY;
    }

    private Notification aviso(String titulo, String texto, int parte, boolean sigue) {
        PendingIntent abrir = PendingIntent.getActivity(this, 0, new Intent(this, Ventana.class), PendingIntent.FLAG_IMMUTABLE);
        Notification.Builder b = new Notification.Builder(this, CANAL).setSmallIcon(R.drawable.aviso).setContentTitle(titulo).setContentText(texto)
            .setContentIntent(abrir).setOngoing(sigue).setOnlyAlertOnce(true).setAutoCancel(!sigue);
        if (sigue)
            b.setProgress(1000, parte, parte == 0);
        return b.build();
    }

    /** Una línea como las de convertir.py. «#clave» es un texto de la ventana (textos.js). */
    private void va(int parte, String texto) {
        ultima = "@P " + parte + " " + texto;
        decir(mensaje("tipo", "linea", "texto", ultima));
        long t = System.currentTimeMillis();
        if (t - avisado > 2000) {       // Android descarta los avisos que cambian demasiado deprisa
            avisado = t;
            getSystemService(NotificationManager.class).notify(AVISO, aviso(getString(R.string.convirtiendo), texto.startsWith("#") ? "" : texto.replace('|', ' '), parte, true));
        }
    }

    private void todo(boolean iso, boolean deCero, boolean soloComprobar) {
        JSONObject f;
        try {
            f = mensaje("tipo", "fin", "como", "bien", "texto", convertir(iso, deCero, soloComprobar));
        } catch (Mal e) {
            f = mensaje("tipo", "fin", "como", "mal", "texto", e.getMessage(), "dato", e.dato);
        } catch (Exception | OutOfMemoryError e) {
            Log.e(TAG, "conversion", e);
            f = mensaje("tipo", "fin", "como", "mal", "texto", String.valueOf(e.getMessage()));
        }
        if (parado)
            f = mensaje("tipo", "fin", "como", "parado", "texto", "");
        acabar(f, "bien".equals(f.optString("como")) ? R.string.hecho : R.string.mal);
    }

    /** El actualizador: pone los programas nuevos, o vuelve a los de antes. */
    private void programas(boolean volver) {
        va = Actualizacion.va(volver ? "act_volviendo" : "act_poniendo");
        decir(va);
        JSONObject f = Actualizacion.escribir(this, volver);
        acabar(f, f.optBoolean("mal") ? R.string.mal_actualizado : volver ? R.string.vuelto : R.string.actualizado);
    }

    private void acabar(JSONObject f, int titulo) {
        Log.i(TAG, "fin: " + f);
        fin = f;
        actualizando = trabajando = false;
        decir(f);
        if (despierto.isHeld())
            despierto.release();
        stopForeground(STOP_FOREGROUND_REMOVE);
        if (!parado)
            getSystemService(NotificationManager.class).notify(AVISO_FIN, aviso(getString(titulo), "", 0, false));
        stopSelf();
    }

    private void sigue() throws IOException {
        if (parado)
            throw new IOException("parado");
    }

    private String convertir(boolean iso, boolean deCero, boolean soloComprobar) throws Exception {
        matar();                // lo que quedara de otra vez, si Android cerró la aplicación
        File casa = getFilesDir(), disco = new File(casa, "disco"), salida = new File(casa, "salida"), trabajo = new File(casa, "trabajo"), motor = new File(casa, "motor");
        va(0, "#preparar");
        new File(getExternalFilesDir(null), "log.txt").delete();
        preparar(motor);
        if (soloComprobar)
            return "";
        if (deCero) {
            borrar(trabajo);
            borrar(salida);
        }
        long ya = tam(disco) + tam(salida) + tam(trabajo);
        double falta = iso ? SITIO_ISO : SITIO;
        if (casa.getUsableSpace() + ya < falta * 1e9)
            throw new Mal("#sin_sitio", String.valueOf(falta));

        SharedPreferences p = getSharedPreferences("ajustes", MODE_PRIVATE);
        sacar(Uri.parse(p.getString("disco", "")), disco, p.getLong("fecha", 1000000000000L));
        borrar(salida);         // por si la última vez se cortó a media copia
        List<String> orden = new ArrayList<>(Arrays.asList(motor + "/app/Conversor/convertir.py", "juego", "--disco", disco.getPath(), "--salida", salida.getPath(),
            "--trabajo", trabajo.getPath(), "--idioma", p.getString("idioma", "en")));
        if (iso)
            orden.add("--iso");
        python(motor, SACAR, CONVERTIR, orden.toArray(new String[0]));
        borrar(disco);
        String donde = aDescargas(salida);
        borrar(salida);
        borrar(trabajo);
        p.edit().putBoolean("hay", true).apply();
        return donde;
    }

    /** Python y los guiones, del paquete a la carpeta de la aplicación. Solo la primera vez y tras cada versión nueva. */
    private void preparar(File motor) throws Exception {
        String version = String.valueOf(getPackageManager().getPackageInfo(getPackageName(), 0).lastUpdateTime);
        File sello = new File(motor, "version.txt");
        if (!version.equals(leer(sello))) {
            borrar(motor);
            String raiz = motor.getCanonicalPath() + File.separator;
            byte[] b = new byte[1 << 16];
            int k = 0;
            try (ZipInputStream z = new ZipInputStream(getAssets().open("motor.zip"))) {
                for (ZipEntry e; (e = z.getNextEntry()) != null; ) {
                    sigue();
                    File f = new File(motor, e.getName());
                    if (!f.getCanonicalPath().startsWith(raiz))
                        throw new IOException(e.getName());
                    f.getParentFile().mkdirs();
                    try (OutputStream s = new FileOutputStream(f)) {
                        for (int n; (n = z.read(b)) > 0; )
                            s.write(b, 0, n);
                    }
                    if (++k % 100 == 0)
                        va(Math.min(PREPARAR, k / 200), "#preparar");
                }
            }
            enlazar(motor);
            Log.i(TAG, "comprobado: " + python(motor, PREPARAR, PREPARAR, motor + "/python/lib/python3.13/site-packages/comprobar.py"));
            try (FileWriter s = new FileWriter(sello)) {
                s.write(version);
            }
        }
        enlazar(motor);
    }

    /** Los guiones llaman a «ffmpeg»; la carpeta de bibliotecas, donde está, cambia de nombre con cada versión. */
    private void enlazar(File motor) throws Exception {
        File bin = new File(motor, "bin"), ff = new File(bin, "ffmpeg");
        bin.mkdirs();
        ff.delete();
        Os.symlink(getApplicationInfo().nativeLibraryDir + "/libffmpeg.so", ff.getPath());
    }

    private void sacar(Uri iso, File disco, long fecha) throws IOException, Mal {
        File de = new File(disco, "de.txt");
        if (!iso.toString().equals(leer(de)))       // de otra ISO
            borrar(disco);
        disco.mkdirs();
        try (FileWriter s = new FileWriter(de)) {
            s.write(iso.toString());
        }
        try (ParcelFileDescriptor d = getContentResolver().openFileDescriptor(iso, "r"); FileInputStream f = new FileInputStream(d.getFileDescriptor())) {
            Iso i = new Iso(f.getChannel());
            if (!i.esElJuego())
                throw new Mal("#no_es", "");
            i.sacar(disco, fecha, x -> {
                sigue();
                va(PREPARAR + (int) ((SACAR - PREPARAR) * x), "#sacar");
            });
        } catch (Iso.NoVale | EOFException | SecurityException | java.io.FileNotFoundException | NullPointerException e) {
            Log.w(TAG, "disco", e);
            throw new Mal("#no_disco", "");
        }
    }

    /** Ejecuta un guion y devuelve lo que dice su «@FIN». Su avance va de `desde` a `hasta`. */
    private String python(File motor, int desde, int hasta, String... guion) throws Exception {
        String bib = getApplicationInfo().nativeLibraryDir;
        List<String> orden = new ArrayList<>(Arrays.asList(bib + "/libbt3python.so", "-B", "-X", "utf8"));
        orden.addAll(Arrays.asList(guion));
        ActivityManager.MemoryInfo m = new ActivityManager.MemoryInfo();
        getSystemService(ActivityManager.class).getMemoryInfo(m);
        // cada proceso llega a gastar cientos de MB, y Android cierra lo que gasta de más
        int hilos = (int) Math.max(1, Math.min(Math.min(4, Runtime.getRuntime().availableProcessors()), m.totalMem / 2500000000L));
        File tmp = new File(getCacheDir(), "tmp");
        tmp.mkdirs();
        ProcessBuilder b = new ProcessBuilder(orden).redirectErrorStream(true).directory(motor);
        Map<String, String> e = b.environment();
        e.put("PYTHONHOME", motor + "/python");
        e.put("LD_LIBRARY_PATH", bib);
        e.put("PATH", motor + "/bin:" + System.getenv("PATH"));
        e.put("HOME", getFilesDir().getPath());
        e.put("TMPDIR", tmp.getPath());
        e.put("LANG", "C.UTF-8");
        e.put("BT3_HILOS", String.valueOf(hilos));
        e.put("PYTHON_CPU_COUNT", String.valueOf(hilos));
        sigue();
        String mal = "", bien = null;
        proceso = b.start();
        proceso.getOutputStream().close();
        try (BufferedReader r = new BufferedReader(new InputStreamReader(proceso.getInputStream(), "UTF-8"));
             PrintWriter log = new PrintWriter(new OutputStreamWriter(new FileOutputStream(new File(getExternalFilesDir(null), "log.txt"), true), "UTF-8"))) {
            log.println("Android " + Build.VERSION.RELEASE + ", " + Build.SUPPORTED_ABIS[0] + ", " + hilos + " hilos, " + m.totalMem / 1000000 + " MB");
            for (String l; (l = r.readLine()) != null; ) {
                log.println(l);
                log.flush();
                if (l.startsWith("@P ")) {
                    String[] x = l.split(" ", 3);
                    va(desde + Integer.parseInt(x[1]) * (hasta - desde) / 1000, x.length > 2 ? x[2] : "");
                } else if (l.startsWith("@ERROR "))
                    mal = l.substring(7);
                else if (l.startsWith("@FIN "))
                    bien = l.substring(5);
            }
        }
        int codigo = proceso.waitFor();
        proceso = null;
        borrar(tmp);
        sigue();
        if (codigo != 0 || bien == null)
            throw new Mal(mal.isEmpty() ? "#cerrado" : mal, "");
        return bien;
    }

    /** El juego (y la ISO) a Descargas, borrando cada archivo de aquí según se copia, para no ocupar el doble. */
    private String aDescargas(File salida) throws IOException, Mal {
        File raiz = Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS), d = null;
        for (int k = 1; k < 20 && d == null; k++) {     // lo que dejó otra instalación no se puede cambiar: entonces, otra carpeta
            File x = new File(raiz, k == 1 ? CARPETA : CARPETA + " " + k), marca = new File(x, "PSP/GAME/" + JUEGO + "/EBOOT.PBP");
            if (!marca.exists() || marca.delete())
                d = x;
        }
        if (d == null || !d.isDirectory() && !d.mkdirs())
            throw new Mal("#sin_permiso", "");
        List<File> todos = new ArrayList<>();
        lista(salida, todos);
        long total = 1, hecho = 0;
        for (File f : todos)
            total += f.length();
        int quita = salida.getPath().length() + 1;
        byte[] b = new byte[1 << 20];
        File ultimo = null;
        for (File f : todos) {
            sigue();
            if (f.getName().equals("EBOOT.PBP")) {      // el último: si está, está todo
                ultimo = f;
                continue;
            }
            hecho = copiar(f, new File(d, f.getPath().substring(quita)), b, hecho, total);
        }
        if (ultimo == null)
            throw new IOException("EBOOT.PBP");
        copiar(ultimo, new File(d, ultimo.getPath().substring(quita)), b, hecho, total);
        return "Download/" + d.getName() + "/PSP/GAME/" + JUEGO;
    }

    private long copiar(File de, File a, byte[] b, long hecho, long total) throws IOException {
        a.getParentFile().mkdirs();
        try (InputStream e = new FileInputStream(de); OutputStream s = new FileOutputStream(a)) {
            for (int n; (n = e.read(b)) > 0; ) {
                s.write(b, 0, n);
                hecho += n;
                sigue();
            }
        }
        if (a.length() != de.length())
            throw new IOException(a.getName());
        de.delete();
        va(CONVERTIR + (int) ((999 - CONVERTIR) * hecho / total), "#copiar");
        return hecho;
    }

    /** Cierra python, sus trabajadores y ffmpeg: lo que se ejecute desde la carpeta de bibliotecas de la aplicación. */
    private void matar() {
        java.lang.Process p = proceso;
        if (p != null)
            p.destroyForcibly();
        String bib = getApplicationInfo().nativeLibraryDir;
        File[] todos = new File("/proc").listFiles();
        for (int vez = 0; vez < 2; vez++)
            for (File f : todos == null ? new File[0] : todos)
                if (f.getName().matches("\\d+"))
                    try {
                        if (Os.readlink(f.getPath() + "/exe").startsWith(bib))
                            Process.killProcess(Integer.parseInt(f.getName()));
                    } catch (Exception e) {
                        // de otra aplicación, o ya se ha cerrado
                    }
    }

    // ---- Archivos ----

    private static String leer(File f) {
        try (BufferedReader r = new BufferedReader(new java.io.FileReader(f))) {
            return r.readLine();
        } catch (IOException e) {
            return null;
        }
    }

    private static void lista(File d, List<File> a) {
        File[] fs = d.listFiles();
        for (File f : fs == null ? new File[0] : fs)
            if (f.isDirectory())
                lista(f, a);
            else
                a.add(f);
    }

    private static long tam(File d) {
        List<File> x = new ArrayList<>();
        lista(d, x);
        long n = 0;
        for (File f : x)
            n += f.length();
        return n;
    }

    static void borrar(File f) {
        File[] fs = f.listFiles();
        for (File x : fs == null ? new File[0] : fs)
            borrar(x);
        f.delete();
    }

    @Override public void onDestroy() {
        if (despierto != null && despierto.isHeld())
            despierto.release();
        super.onDestroy();
    }

    static void empezar(Context c, boolean iso, boolean deCero) {
        c.startForegroundService(new Intent(c, Trabajo.class).putExtra("iso", iso).putExtra("deCero", deCero));
    }

    static void programas(Context c, String que) {
        c.startForegroundService(new Intent(c, Trabajo.class).putExtra("programas", que));
    }

    static void parar(Context c) {
        if (trabajando && !actualizando)
            c.startService(new Intent(c, Trabajo.class).setAction("parar"));
    }
}
