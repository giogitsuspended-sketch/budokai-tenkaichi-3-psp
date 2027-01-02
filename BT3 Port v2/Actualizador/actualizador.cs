// Actualizador del port de Budokai Tenkaichi 3 para PSP. Cambia los dos programas de un juego ya convertido por los de la última versión publicada en
// GitHub, sin volver a convertir. Solo lo hace si esa versión usa los mismos datos; si no, avisa y no toca nada. Un solo .exe con lo que ya trae
// Windows 10 y 11 (.NET Framework 4): se compila con compilar.ps1. El paquete lo hace hacer_paquete.py.
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Globalization;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Net;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Web.Script.Serialization;
using System.Windows.Forms;

[assembly: AssemblyTitle("BT3 PSP Updater (experimental)")]
[assembly: AssemblyProduct("BT3 PSP Updater")]
[assembly: AssemblyVersion("1.0.0.0")]

/// Algo que se enseña tal cual a quien lo usa.
class Fallo : Exception { public Fallo(string t) : base(t) { } }

static class Texto
{
    public static readonly string[] Codigos = { "en", "es", "pt", "de", "fr", "ru", "ja", "hi" };
    public static readonly string[] Nombres = { "English", "Español", "Português", "Deutsch", "Français", "Русский", "日本語", "हिन्दी" };
    public static string Codigo = "en";
    static Dictionary<string, string> otros = new Dictionary<string, string>();

    public static void Poner(string c)
    {
        Codigo = Codigos.Contains(c) ? c : "en";
        otros = new Dictionary<string, string>();
        Stream s = Assembly.GetExecutingAssembly().GetManifestResourceStream(Codigo + ".txt");
        if (s == null)
            return;
        using (var l = new StreamReader(s, Encoding.UTF8))
        {
            string en = null;
            for (string x; (x = l.ReadLine()) != null;)
                if (x.StartsWith("> "))
                    en = x.Substring(2);
                else if (x.StartsWith("< ") && en != null)
                    otros[en] = x.Substring(2);
        }
    }

    /// El español va en el código; los demás, en idiomas/<código>.txt, con el inglés como clave sin los espacios de los lados.
    public static string T(string es, string en)
    {
        string x, k = en.Trim();
        if (Codigo == "es")
            return es;
        return otros.TryGetValue(k, out x) ? en.Replace(k, x) : en;
    }
}

class Version_
{
    public string Nombre, Eboot, Combate;
    public int Numero, Datos, Hueco, Carga;
}

class Paquete
{
    public string Nombre;
    public Dictionary<string, object> Notas;
    public string Nota { get { object x; return Notas.TryGetValue(Texto.Codigo, out x) && (string)x != "" ? (string)x : Notas.TryGetValue("en", out x) ? (string)x : ""; } }
    public int Numero, Datos;
    public byte[] Eboot, Combate;
    public HashSet<string> Lista;
    public List<Version_> Versiones = new List<Version_>();
    public Version_ Esta { get { return Versiones.First(v => v.Numero == Numero); } }

    public static Paquete Leer(byte[] zip)
    {
        try
        {
            var p = new Paquete();
            using (var z = new ZipArchive(new MemoryStream(zip), ZipArchiveMode.Read))
            {
                var m = (Dictionary<string, object>)new JavaScriptSerializer().DeserializeObject(Encoding.UTF8.GetString(Sacar(z, "actualizacion.json")));
                if (Convert.ToInt32(m["formato"]) != 1)
                    throw new Fallo(Texto.T("Esta versión necesita un actualizador más nuevo. Descárgalo de la página del proyecto.", "This version needs a newer updater. Download it from the project page."));
                p.Nombre = (string)m["version"];
                p.Numero = Convert.ToInt32(m["numero"]);
                p.Datos = Convert.ToInt32(m["datos"]);
                p.Notas = (Dictionary<string, object>)m["notas"];
                foreach (Dictionary<string, object> v in (object[])m["versiones"])
                    p.Versiones.Add(new Version_ { Nombre = (string)v["version"], Numero = Convert.ToInt32(v["numero"]), Datos = Convert.ToInt32(v["datos"]), Eboot = (string)v["eboot"],
                        Combate = (string)v["combate"], Hueco = Convert.ToInt32(v["hueco"]), Carga = Convert.ToInt32(v["carga"]) });
                p.Eboot = Sacar(z, "EBOOT.PBP");
                p.Combate = Sacar(z, "COMBATE.PBP");
                byte[] lista = Sacar(z, "juego_completo.txt");
                var s = (Dictionary<string, object>)m["sumas"];
                if ((string)s["EBOOT.PBP"] != Programas.Suma(p.Eboot) || (string)s["COMBATE.PBP"] != Programas.Suma(p.Combate) || (string)s["juego_completo.txt"] != Programas.Suma(lista))
                    throw new InvalidDataException();
                p.Lista = new HashSet<string>(Encoding.UTF8.GetString(lista).Split('\n').Select(x => x.Trim()).Where(x => x != ""));
                if (!Programas.Es(p.Esta, p.Eboot, p.Combate))
                    throw new InvalidDataException();
            }
            return p;
        }
        catch (Fallo) { throw; }
        catch (Exception e)
        {
            throw new Fallo(Texto.T("El paquete de la actualización está dañado: ", "The update package is damaged: ") + e.Message);
        }
    }

    static byte[] Sacar(ZipArchive z, string n)
    {
        ZipArchiveEntry e = z.GetEntry(n);
        if (e == null || e.Length > 64 << 20)
            throw new InvalidDataException(n);
        using (Stream s = e.Open())
        using (var m = new MemoryStream())
        {
            s.CopyTo(m);
            return m.ToArray();
        }
    }
}

static class Programas
{
    public static readonly byte[] CabezaCarga = { (byte)'B', (byte)'T', (byte)'3', (byte)'L', 1, 0, 0, 0 };

    public static string Suma(byte[] b)
    {
        using (SHA256 h = SHA256.Create())
            return string.Concat(h.ComputeHash(b).Select(x => x.ToString("x2")));
    }

    /// Dónde empieza cada parte de un PBP, y el final.
    public static int[] Partes(byte[] b)
    {
        if (b.Length < 40 || b[0] != 0 || b[1] != 'P' || b[2] != 'B' || b[3] != 'P')
            throw new InvalidDataException("PBP");
        var r = new int[9];
        for (int i = 0; i < 8; i++)
            r[i] = BitConverter.ToInt32(b, 8 + 4 * i);
        r[8] = b.Length;
        for (int i = 0; i < 8; i++)
            if (r[i] < 40 || r[i] > r[i + 1])
                throw new InvalidDataException("PBP");
        return r;
    }

    static byte[] Trozo(byte[] b, int de, int a) { var r = new byte[a - de]; Array.Copy(b, de, r, 0, r.Length); return r; }

    /// Por su código: ni la presentación de la consola ni las imágenes de carga cuentan, que son del disco de cada uno; ni MEMSIZE, que lo cambia el juego.
    public static bool Es(Version_ v, byte[] eboot, byte[] combate) { return EsMenu(v, eboot) && EsCombate(v, combate); }

    static bool EsMenu(Version_ v, byte[] b) { int[] p = Partes(b); return Suma(Trozo(b, p[6], p[7])) == v.Eboot; }

    static bool EsCombate(Version_ v, byte[] b)
    {
        int de = Partes(b)[6];
        if (v.Hueco < de || v.Hueco + v.Carga > b.Length)
            return false;
        byte[] c = Trozo(b, de, b.Length);
        Array.Clear(c, v.Hueco - de, v.Carga);
        return Suma(c) == v.Combate;
    }

    static bool HayCarga(byte[] b, int k) { return CabezaCarga.Select((x, i) => b[k + i] == x).All(x => x); }

    /// Las imágenes de carga del disco del usuario, de su propio COMBATE.PBP. Null si no están.
    public static byte[] Carga(Paquete p, byte[] combate)
    {
        int n = p.Esta.Carga;
        foreach (Version_ v in p.Versiones)
            if (v.Carga == n && EsCombate(v, combate))
                return HayCarga(combate, v.Hueco) ? Trozo(combate, v.Hueco, v.Hueco + n) : null;
        int sitio = -1;
        for (int k = 0; k + n <= combate.Length; k++)
            if (combate[k] == CabezaCarga[0] && HayCarga(combate, k))
            {
                if (sitio >= 0)
                    return null;
                sitio = k;
            }
        return sitio < 0 ? null : Trozo(combate, sitio, sitio + n);
    }

    public static byte[] NuevoCombate(Paquete p, byte[] carga)
    {
        var r = (byte[])p.Combate.Clone();
        Array.Copy(carga, 0, r, p.Esta.Hueco, carga.Length);
        return r;
    }

    /// El programa nuevo con el icono, las imágenes, el vídeo y la música que ya tenía el juego en el menú de la consola.
    public static byte[] NuevoMenu(Paquete p, byte[] viejo)
    {
        int[] a = Partes(viejo), b = Partes(p.Eboot);
        using (var m = new MemoryStream())
        {
            m.Write(p.Eboot, 0, 8);
            int sitio = 40;
            for (int i = 0; i < 8; i++)
            {
                m.Write(BitConverter.GetBytes(sitio), 0, 4);
                sitio += i >= 1 && i <= 5 ? a[i + 1] - a[i] : b[i + 1] - b[i];
            }
            for (int i = 0; i < 8; i++)
                if (i >= 1 && i <= 5)
                    m.Write(viejo, a[i], a[i + 1] - a[i]);
                else
                    m.Write(p.Eboot, b[i], b[i + 1] - b[i]);
            return m.ToArray();
        }
    }
}

enum Estado { AlDia, SePuede, Desconocida, OtrosDatos, MasNueva, Incompleta, NoVale }

class Copia
{
    public string Carpeta, Version, Explica;
    public Estado Estado;
    public string MenuSuma, CombateSuma;

    static readonly Regex DeTecnicas = new Regex(@"/(c\d+_(r\d+|camtr|abs|jet|n\d_pmov)|[po]\d+(_[a-z]+\d+t?\d*)?(_(sombra|suelo|anim))?)\.bin$");

    public static bool Vale(string c)
    {
        return File.Exists(Path.Combine(c, "EBOOT.PBP")) && File.Exists(Path.Combine(c, "COMBATE.PBP")) && Directory.Exists(Path.Combine(c, "data"));
    }

    public static Copia Mirar(string carpeta, Paquete p)
    {
        var c = new Copia { Carpeta = carpeta, Version = "?" };
        try
        {
            byte[] e = File.ReadAllBytes(Path.Combine(carpeta, "EBOOT.PBP")), f = File.ReadAllBytes(Path.Combine(carpeta, "COMBATE.PBP"));
            c.MenuSuma = Programas.Suma(e);
            c.CombateSuma = Programas.Suma(f);
            Version_ v = p.Versiones.FirstOrDefault(x => Programas.Es(x, e, f));
            if (v != null)
                c.Version = v.Nombre;
            if (v != null && v.Numero == p.Numero)
                return c.Con(Estado.AlDia, Texto.T("Ya tiene la última versión.", "Already up to date."));
            if (v != null && v.Numero > p.Numero)
                return c.Con(Estado.MasNueva, Texto.T("Es más nueva que la publicada.", "Newer than the published one."));
            if (v != null && v.Datos != p.Datos)
                return c.Con(Estado.OtrosDatos, Texto.T("La última versión trae archivos nuevos o cambiados del juego: hay que convertir otra vez con el conversor nuevo. No se ha tocado nada.",
                    "The latest version has new or changed game files: convert again with the new converter. Nothing was touched."));
            if (Programas.Carga(p, f) == null)
                return c.Con(Estado.NoVale, Texto.T("COMBATE.PBP no es del conversor o está dañado: hay que convertir otra vez.", "COMBATE.PBP is not from the converter or is damaged: convert again."));
            List<string> faltan = p.Lista.Except(Archivos(carpeta)).Where(x => !DeTecnicas.IsMatch(x)).OrderBy(x => x, StringComparer.Ordinal).ToList();
            if (faltan.Count > 0)
                return c.Con(Estado.Incompleta, string.Format(Texto.T("Le faltan {0} archivos del juego (el primero, {1}): hay que convertir otra vez. No se ha tocado nada.",
                    "{0} game files are missing (the first one, {1}): convert again. Nothing was touched."), faltan.Count, faltan[0]));
            if (v == null)
                return c.Con(Estado.Desconocida, Texto.T("No reconozco su versión. Tiene todos los archivos que hacen falta, pero no puedo saber si son los de la última.",
                    "I don't recognise its version. It has every file it needs, but I can't tell if they match the latest one."));
            return c.Con(Estado.SePuede, Texto.T("Se puede actualizar sin convertir.", "Can be updated without converting."));
        }
        catch (Exception x)
        {
            if (!(x is IOException || x is UnauthorizedAccessException || x is InvalidDataException))
                throw;
            return c.Con(Estado.NoVale, Texto.T("No se puede leer: ", "Can't be read: ") + x.Message);
        }
    }

    Copia Con(Estado e, string t) { Estado = e; Explica = t; return this; }

    /// Lo mismo que comprobar_juego.py: los sueltos y los que van dentro de data/packs.
    static HashSet<string> Archivos(string carpeta)
    {
        var r = new HashSet<string> { "EBOOT.PBP", "COMBATE.PBP" };
        string raiz = Path.GetFullPath(carpeta).TrimEnd('\\') + "\\";
        foreach (FileInfo f in new DirectoryInfo(Path.Combine(carpeta, "data")).EnumerateFiles("*", SearchOption.AllDirectories))
        {
            string n = f.FullName.Substring(raiz.Length).Replace('\\', '/');
            if (!n.StartsWith("data/packs/"))
            {
                if (f.Length > 0)
                    r.Add(n);
                continue;
            }
            if (!n.EndsWith(".bin"))
                continue;
            using (var b = new BinaryReader(f.OpenRead()))
            {
                if (f.Length < 16 || Encoding.ASCII.GetString(b.ReadBytes(4)) != "BTPK")
                    throw new InvalidDataException(n);
                b.ReadInt32();
                int cuantos = b.ReadInt32();
                long fin = b.ReadInt32();
                byte[] ind = cuantos >= 0 && cuantos < 100000 ? b.ReadBytes(40 * cuantos) : new byte[0];
                string pack = Path.GetFileNameWithoutExtension(f.Name);
                if (ind.Length != 40 * cuantos || cuantos < 0)
                    throw new InvalidDataException(n);
                for (int i = 0; i < ind.Length; i += 40)
                {
                    string x = Encoding.ASCII.GetString(ind, i, 32).Split('\0')[0];
                    uint de = BitConverter.ToUInt32(ind, i + 32), t = BitConverter.ToUInt32(ind, i + 36);
                    fin = Math.Max(fin, (long)de + (t + 511L) / 512 * 512);
                    if (t > 0)
                        r.Add("data/" + (pack.StartsWith("m_") ? "menu/" + pack.Substring(2) : (x.EndsWith("_sombra.bin") ? "shaders/" : "characters/") + pack) + "/" + x);
                }
                if (fin != f.Length)
                    throw new InvalidDataException(n);
            }
        }
        return r;
    }
}

static class Trabajo
{
    public static readonly string[] Nombres = { "EBOOT.PBP", "COMBATE.PBP" };
    public static string Casa = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "BT3 PSP Updater");
    public const string Juego = "BudokaiTenkaichi 3";

    public static void LeerIdioma()
    {
        string c = CultureInfo.CurrentUICulture.TwoLetterISOLanguageName;
        try { c = File.ReadAllText(Path.Combine(Casa, "idioma.txt")).Trim(); }
        catch (Exception e) { if (!(e is IOException || e is UnauthorizedAccessException)) throw; }
        Texto.Poner(c);
    }

    public static void GuardarIdioma()
    {
        try
        {
            Directory.CreateDirectory(Casa);
            File.WriteAllText(Path.Combine(Casa, "idioma.txt"), Texto.Codigo);
        }
        catch (Exception e) { if (!(e is IOException || e is UnauthorizedAccessException)) throw; }
    }

    public static List<string> Buscar()
    {
        var sitios = new List<string>();
        foreach (DriveInfo d in DriveInfo.GetDrives())
        {
            bool hay = false;
            try { hay = d.DriveType != DriveType.Network && d.DriveType != DriveType.CDRom && d.IsReady; }
            catch (IOException) { }
            if (!hay)
                continue;
            sitios.Add(d.RootDirectory.FullName);
            sitios.Add(Path.Combine(d.RootDirectory.FullName, @"Dragon Ball Z - Budokai Tenkaichi 3 Definitive"));
        }
        string aqui = AppDomain.CurrentDomain.BaseDirectory;
        sitios.Add(Path.Combine(aqui, "Finished game"));
        sitios.Add(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), @"BT3 PSP\Finished game"));
        try { sitios.AddRange(File.ReadAllLines(Path.Combine(Casa, "carpetas.txt"))); }
        catch (Exception) { }
        return sitios.Select(DeCarpeta).Where(x => x != null).Distinct(StringComparer.OrdinalIgnoreCase).ToList();
    }

    /// La carpeta del juego a partir de la que se elija: ella misma, la tarjeta, PSP, GAME o la del conversor.
    public static string DeCarpeta(string c)
    {
        foreach (string x in new[] { "", Juego, @"GAME\" + Juego, @"PSP\GAME\" + Juego, @"Finished game\PSP\GAME\" + Juego })
        {
            try
            {
                string r = Path.GetFullPath(Path.Combine(c, x));
                if (Copia.Vale(r))
                    return r.TrimEnd('\\');
            }
            catch (Exception e) { if (!(e is ArgumentException || e is IOException || e is NotSupportedException || e is UnauthorizedAccessException)) throw; }
        }
        return null;
    }

    public static void Recordar(string c)
    {
        try
        {
            Directory.CreateDirectory(Casa);
            string f = Path.Combine(Casa, "carpetas.txt");
            List<string> l = File.Exists(f) ? File.ReadAllLines(f).ToList() : new List<string>();
            if (!l.Contains(c, StringComparer.OrdinalIgnoreCase))
                File.AppendAllText(f, c + "\r\n", Encoding.UTF8);
        }
        catch (Exception e) { if (!(e is IOException || e is UnauthorizedAccessException)) throw; }
    }

    /// Guarda en el PC los programas de antes y pone los nuevos. Si algo sale mal, los de antes vuelven a su sitio.
    public static string Actualizar(Copia c, Paquete p)
    {
        byte[] e = Leer(c.Carpeta, Nombres[0]), f = Leer(c.Carpeta, Nombres[1]);
        if (Programas.Suma(e) != c.MenuSuma || Programas.Suma(f) != c.CombateSuma)
            throw new Fallo(Texto.T("El juego ha cambiado mientras tanto. Vuelve a buscar.", "The game changed in the meantime. Search again."));
        byte[] carga = Programas.Carga(p, f);
        if (carga == null)
            throw new Fallo(Texto.T("No encuentro las pantallas de carga en COMBATE.PBP: hay que convertir otra vez.", "Can't find the loading pictures in COMBATE.PBP: convert again."));
        byte[][] nuevos = { Programas.NuevoMenu(p, e), Programas.NuevoCombate(p, carga) };
        if (!Programas.Es(p.Esta, nuevos[0], nuevos[1]))
            throw new Fallo(Texto.T("Los programas nuevos no han salido bien. No se ha tocado nada.", "The new programs came out wrong. Nothing was touched."));
        string copia = Guardar(c.Carpeta, e, f);
        Poner(c.Carpeta, nuevos, new[] { e, f });
        return copia;
    }

    static byte[] Leer(string carpeta, string n) { return File.ReadAllBytes(Path.Combine(carpeta, n)); }

    static string Guardar(string carpeta, byte[] e, byte[] f)
    {
        string d = Path.Combine(Casa, "copias", DateTime.Now.ToString("yyyyMMdd-HHmmss-fff", CultureInfo.InvariantCulture));
        Directory.CreateDirectory(d);
        Escribir(Path.Combine(d, Nombres[0]), e);
        Escribir(Path.Combine(d, Nombres[1]), f);
        File.WriteAllText(Path.Combine(d, "sitio.txt"), carpeta, Encoding.UTF8);
        return d;
    }

    static void Escribir(string a, byte[] b)
    {
        using (var s = new FileStream(a, FileMode.Create, FileAccess.Write, FileShare.None, 1 << 16, FileOptions.WriteThrough))
        {
            s.Write(b, 0, b.Length);
            s.Flush(true);
        }
        if (!File.ReadAllBytes(a).SequenceEqual(b))
            throw new IOException(Texto.T("lo escrito no coincide: ", "what was written doesn't match: ") + a);
    }

    static void Poner(string carpeta, byte[][] nuevos, byte[][] antes)
    {
        string[] fin = Nombres.Select(n => Path.Combine(carpeta, n)).ToArray();
        long hace = nuevos.Sum(x => (long)x.Length) + (1 << 20), libre = new DriveInfo(Path.GetPathRoot(carpeta)).AvailableFreeSpace;
        if (libre < hace)
            throw new Fallo(string.Format(Texto.T("No hay sitio: hacen falta {0} MB libres.", "Not enough space: {0} MB free are needed."), hace >> 20));
        int hechos = 0;
        try
        {
            // primero los dos enteros al lado, y solo entonces se cambian
            for (int i = 0; i < 2; i++)
                Escribir(fin[i] + ".new", nuevos[i]);
            for (int i = 0; i < 2; i++)
            {
                hechos = i + 1;
                File.Delete(fin[i]);
                File.Move(fin[i] + ".new", fin[i]);
            }
        }
        catch (Exception x)
        {
            if (!(x is IOException || x is UnauthorizedAccessException))
                throw;
            string mas = "";
            try
            {
                for (int i = 0; i < 2; i++)
                {
                    if (i < hechos && !(File.Exists(fin[i]) && File.ReadAllBytes(fin[i]).SequenceEqual(antes[i])))
                        Escribir(fin[i], antes[i]);
                    File.Delete(fin[i] + ".new");
                }
            }
            catch (Exception y)
            {
                if (!(y is IOException || y is UnauthorizedAccessException))
                    throw;
                mas = Texto.T("\nTampoco se han podido devolver los de antes. Están en ", "\nThe previous ones could not be put back either. They are in ") + Path.Combine(Casa, "copias");
            }
            throw new Fallo(Texto.T("No se ha podido escribir. Cierra PPSSPP y mira que la tarjeta no esté protegida. ", "Could not write. Close PPSSPP and check that the card isn't locked. ") + x.Message + mas);
        }
    }

    static string SinUnidad(string c) { return c.Substring(Path.GetPathRoot(c).Length).TrimEnd('\\'); }

    /// La última copia guardada de ese juego. La PSP puede tener otra letra, así que con ella solo cuenta el resto de la ruta.
    public static string Ultima(string carpeta)
    {
        string d = Path.Combine(Casa, "copias");
        if (!Directory.Exists(d))
            return null;
        List<string> todas = Directory.GetDirectories(d).Where(x => File.Exists(Path.Combine(x, "sitio.txt")) && Nombres.All(n => File.Exists(Path.Combine(x, n)))).OrderByDescending(x => x).ToList();
        Func<string, string> sitio = x => File.ReadAllText(Path.Combine(x, "sitio.txt")).Trim();
        bool fuera = new DriveInfo(Path.GetPathRoot(carpeta)).DriveType == DriveType.Removable;
        return todas.FirstOrDefault(x => string.Equals(sitio(x), carpeta, StringComparison.OrdinalIgnoreCase) ||
            fuera && string.Equals(SinUnidad(sitio(x)), SinUnidad(carpeta), StringComparison.OrdinalIgnoreCase));
    }

    public static void Volver(string carpeta)
    {
        string d = Ultima(carpeta);
        if (d == null)
            throw new Fallo(Texto.T("No hay ninguna copia guardada de este juego.", "There is no saved copy of this game."));
        Poner(carpeta, Nombres.Select(n => Leer(d, n)).ToArray(), Nombres.Select(n => Leer(carpeta, n)).ToArray());
        Directory.Move(d, Path.Combine(Path.GetDirectoryName(d), "usada-" + Path.GetFileName(d)));
    }
}

static class Red
{
    public const string Repo = "giogitsuspended-sketch/budokai-tenkaichi-3-psp";
    public const string Archivo = "BT3-PSP-Update.zip";
    public static string Api = "https://api.github.com/repos/" + Repo + "/releases?per_page=30";
    public static string Pagina = "https://github.com/" + Repo + "/releases";

    static byte[] Bajar(string url, int tope)
    {
        var q = (HttpWebRequest)WebRequest.Create(url);
        q.UserAgent = "BT3-PSP-Updater";
        q.Timeout = q.ReadWriteTimeout = 20000;
        q.AutomaticDecompression = DecompressionMethods.GZip;
        using (WebResponse r = q.GetResponse())
        using (Stream s = r.GetResponseStream())
        using (var m = new MemoryStream())
        {
            var b = new byte[1 << 16];
            for (int n; (n = s.Read(b, 0, b.Length)) > 0;)
            {
                m.Write(b, 0, n);
                if (m.Length > tope)
                    throw new InvalidDataException("too big");
            }
            return m.ToArray();
        }
    }

    /// El paquete de la release más reciente que lo lleve, o null si no hay ninguna.
    public static Paquete Ultimo()
    {
        ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
        var todas = (object[])new JavaScriptSerializer { MaxJsonLength = 1 << 24 }.DeserializeObject(Encoding.UTF8.GetString(Bajar(Api, 1 << 24)));
        foreach (Dictionary<string, object> r in todas.Cast<Dictionary<string, object>>().Where(x => !(bool)x["draft"] && !(bool)x["prerelease"]).OrderByDescending(x => (string)x["published_at"], StringComparer.Ordinal))
            foreach (Dictionary<string, object> a in (object[])r["assets"])
                if ((string)a["name"] == Archivo)
                {
                    byte[] b = Bajar((string)a["browser_download_url"], 64 << 20);
                    object d;
                    if (a.TryGetValue("digest", out d) && d is string && ((string)d).StartsWith("sha256:") && (string)d != "sha256:" + Programas.Suma(b))
                        throw new InvalidDataException(Texto.T("la descarga no coincide", "the download doesn't match"));
                    return Paquete.Leer(b);
                }
        return null;
    }

    /// El de GitHub o el que va al lado del programa, el más nuevo de los dos.
    public static Paquete Elegir(out string aviso)
    {
        Paquete red = null, mio = null;
        aviso = null;
        try
        {
            red = Ultimo();
            if (red == null)
                aviso = Texto.T("En GitHub aún no hay ningún paquete de actualización.", "There is no update package on GitHub yet.");
        }
        catch (Fallo) { throw; }
        catch (Exception e)
        {
            if (!(e is WebException || e is IOException || e is InvalidDataException || e is ArgumentException || e is InvalidOperationException || e is KeyNotFoundException || e is InvalidCastException))
                throw;
            aviso = Texto.T("No se ha podido mirar en GitHub: ", "Could not check GitHub: ") + e.Message;
        }
        string aqui = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, Archivo);
        if (File.Exists(aqui))
            mio = Paquete.Leer(File.ReadAllBytes(aqui));
        if (red == null && mio == null)
            throw new Fallo(aviso);
        if (red == null)
            aviso += Texto.T(" Uso la que viene con el actualizador.", " Using the one that came with the updater.");
        return red == null || mio != null && mio.Numero > red.Numero ? mio : red;
    }
}

class Ventana : Form
{
    static readonly Color Azul = Color.FromArgb(25, 92, 176), Claro = Color.FromArgb(244, 248, 253);
    readonly ListView lista = new ListView();
    readonly Label version = new Label(), explica = new Label();
    readonly Button actualizar, carpeta, buscar, volver, pagina;
    readonly ProgressBar va = new ProgressBar();
    readonly ComboBox idioma = new ComboBox();
    public bool Otra;       // hay que abrirla otra vez, en otro idioma
    Paquete paquete;
    string aviso;

    public Ventana()
    {
        Text = Texto.T("Actualizador (experimental) - Budokai Tenkaichi 3 para PSP", "Updater (experimental) - Budokai Tenkaichi 3 for PSP");
        Font = new Font("Segoe UI", 10f);
        AutoScaleMode = AutoScaleMode.Dpi;
        AutoScaleDimensions = new SizeF(96, 96);
        ClientSize = new Size(760, 470);
        MinimumSize = new Size(700, 480);
        StartPosition = FormStartPosition.CenterScreen;
        BackColor = Claro;
        try { Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath); } catch (Exception) { }

        var franja = new Panel { Dock = DockStyle.Top, Size = new Size(760, 84) };
        idioma.DropDownStyle = ComboBoxStyle.DropDownList;
        idioma.Items.AddRange(Texto.Nombres);
        idioma.SelectedIndex = Array.IndexOf(Texto.Codigos, Texto.Codigo);
        idioma.SetBounds(614, 12, 130, 28);
        idioma.Anchor = AnchorStyles.Top | AnchorStyles.Right;
        idioma.SelectionChangeCommitted += (s, e) => { Texto.Poner(Texto.Codigos[idioma.SelectedIndex]); Trabajo.GuardarIdioma(); Otra = true; Close(); };
        franja.Controls.Add(idioma);
        franja.Paint += (s, e) =>
        {
            using (var g = new LinearGradientBrush(franja.ClientRectangle, Color.FromArgb(24, 86, 168), Color.FromArgb(76, 160, 232), 0f))
                e.Graphics.FillRectangle(g, franja.ClientRectangle);
            using (var g = new SolidBrush(Color.FromArgb(255, 150, 20)))
                e.Graphics.FillRectangle(g, 0, franja.Height - 4, franja.Width, 4);
        };
        franja.Controls.Add(new Label { Text = "Budokai Tenkaichi 3 PSP", Font = new Font("Segoe UI", 18f, FontStyle.Bold), ForeColor = Color.White, BackColor = Color.Transparent, AutoSize = true, Location = new Point(16, 8) });
        franja.Controls.Add(new Label { Text = Texto.T("EXPERIMENTAL", "EXPERIMENTAL"), Font = new Font("Segoe UI", 9f, FontStyle.Bold), ForeColor = Color.FromArgb(74, 21, 0), BackColor = Color.FromArgb(255, 176, 46), AutoSize = true, Padding = new Padding(4, 2, 4, 2), Location = new Point(332, 17) });
        version.ForeColor = Color.White;
        version.BackColor = Color.Transparent;
        version.SetBounds(20, 48, 720, 24);
        version.Anchor = AnchorStyles.Left | AnchorStyles.Top | AnchorStyles.Right;
        version.AutoEllipsis = true;
        franja.Controls.Add(version);

        lista.View = View.Details;
        lista.FullRowSelect = true;
        lista.MultiSelect = false;
        lista.HideSelection = false;
        lista.HeaderStyle = ColumnHeaderStyle.Nonclickable;
        lista.Columns.Add(Texto.T("Tu juego", "Your game"), 430);
        lista.Columns.Add(Texto.T("Versión", "Version"), 110);
        lista.Columns.Add(Texto.T("Estado", "Status"), 170);
        lista.SetBounds(16, 98, 728, 170);
        lista.Anchor = AnchorStyles.Top | AnchorStyles.Bottom | AnchorStyles.Left | AnchorStyles.Right;
        lista.SelectedIndexChanged += (s, e) => Refrescar();

        explica.SetBounds(16, 278, 728, 88);
        explica.Anchor = AnchorStyles.Bottom | AnchorStyles.Left | AnchorStyles.Right;
        va.SetBounds(16, 370, 728, 8);
        va.Anchor = AnchorStyles.Bottom | AnchorStyles.Left | AnchorStyles.Right;
        va.Style = ProgressBarStyle.Marquee;
        va.Visible = false;

        actualizar = Boton(Texto.T("Actualizar", "Update"), 16, 388, 200, (s, e) => Actualizar());
        actualizar.Height = 64;
        actualizar.Font = new Font("Segoe UI", 14f, FontStyle.Bold);
        actualizar.BackColor = Azul;
        actualizar.ForeColor = Color.White;
        actualizar.FlatStyle = FlatStyle.Flat;
        actualizar.FlatAppearance.BorderSize = 0;
        carpeta = Boton(Texto.T("Elegir carpeta...", "Choose folder..."), 232, 388, 180, (s, e) => Elegir());
        buscar = Boton(Texto.T("Buscar otra vez", "Search again"), 232, 422, 180, (s, e) => Buscar());
        volver = Boton(Texto.T("Volver a la versión anterior", "Go back to the previous version"), 424, 388, 250, (s, e) => Volver());
        pagina = Boton(Texto.T("Página de descargas", "Downloads page"), 424, 422, 250, (s, e) => System.Diagnostics.Process.Start(Red.Pagina));
        Controls.AddRange(new Control[] { lista, explica, va, actualizar, carpeta, buscar, volver, pagina, franja });
        AcceptButton = actualizar;
        Shown += (s, e) => Buscar();
    }

    Button Boton(string t, int x, int y, int w, EventHandler h)
    {
        var b = new Button { Text = t, Anchor = AnchorStyles.Bottom | AnchorStyles.Left, FlatStyle = FlatStyle.System };
        b.SetBounds(x, y, w, 30);
        b.Click += h;
        return b;
    }

    Copia Elegida { get { return lista.SelectedItems.Count == 1 ? (Copia)lista.SelectedItems[0].Tag : null; } }

    static string Nombre(Estado e)
    {
        switch (e)
        {
            case Estado.AlDia: return Texto.T("Al día", "Up to date");
            case Estado.SePuede: return Texto.T("Se puede actualizar", "Update available");
            case Estado.Desconocida: return Texto.T("Versión desconocida", "Unknown version");
            case Estado.OtrosDatos: return Texto.T("Hay que convertir", "Convert again");
            case Estado.MasNueva: return Texto.T("Más nueva", "Newer");
            case Estado.Incompleta: return Texto.T("Incompleto", "Incomplete");
            default: return Texto.T("No vale", "Not usable");
        }
    }

    void Refrescar()
    {
        Copia c = Elegida;
        bool libre = !va.Visible;
        actualizar.Enabled = libre && c != null && paquete != null && (c.Estado == Estado.SePuede || c.Estado == Estado.Desconocida);
        actualizar.BackColor = actualizar.Enabled ? Azul : Color.FromArgb(170, 184, 202);
        volver.Enabled = libre && c != null && Trabajo.Ultima(c.Carpeta) != null;
        carpeta.Enabled = libre && paquete != null;
        buscar.Enabled = idioma.Enabled = libre;
        if (c != null && libre)
            explica.Text = c.Explica;
    }

    /// El trabajo, en otro hilo; al acabar, `fin` en la ventana.
    void Hacer(string que, Action trabajo, Action fin)
    {
        va.Visible = true;
        explica.Text = que;
        Refrescar();
        var h = new Thread(() =>
        {
            Exception mal = null;
            try { trabajo(); }
            catch (Exception e) { mal = e; }
            try
            {
                BeginInvoke((Action)(() =>
                {
                    va.Visible = false;
                    Refrescar();
                    if (mal == null)
                        fin();
                    else
                    {
                        explica.Text = mal.Message;
                        MessageBox.Show(this, mal.Message, Text, MessageBoxButtons.OK, MessageBoxIcon.Warning);
                    }
                }));
            }
            catch (InvalidOperationException) { }
        });
        h.IsBackground = true;
        h.Start();
    }

    protected override void OnFormClosing(FormClosingEventArgs e)
    {
        if (va.Visible && ocupado)
            e.Cancel = true;        // nunca a medio escribir en la tarjeta
        base.OnFormClosing(e);
    }

    bool ocupado;

    void Buscar()
    {
        List<Copia> copias = null;
        version.Text = "";
        lista.Items.Clear();
        Hacer(Texto.T("Buscando la última versión y tu juego...", "Looking for the latest version and your game..."), () =>
        {
            paquete = Red.Elegir(out aviso);
            copias = Trabajo.Buscar().Select(x => Copia.Mirar(x, paquete)).ToList();
        }, () =>
        {
            version.Text = Texto.T("Última versión: ", "Latest version: ") + paquete.Nombre + "   " + paquete.Nota;
            foreach (Copia c in copias)
                Anadir(c);
            if (copias.Count == 0)
                explica.Text = Texto.T("No encuentro tu juego. Conecta la PSP por USB y pulsa «Buscar otra vez», o pulsa «Elegir carpeta...».", "Can't find your game. Connect the PSP by USB and press \"Search again\", or press \"Choose folder...\".");
            else
                (lista.Items.Cast<ListViewItem>().FirstOrDefault(x => ((Copia)x.Tag).Estado == Estado.SePuede) ?? lista.Items[0]).Selected = true;
            if (aviso != null)
                explica.Text += "\n" + aviso;
            Refrescar2();
        });
    }

    void Refrescar2() { string t = explica.Text; Refrescar(); explica.Text = t; }

    void Anadir(Copia c)
    {
        foreach (ListViewItem x in lista.Items.Cast<ListViewItem>().Where(x => string.Equals(((Copia)x.Tag).Carpeta, c.Carpeta, StringComparison.OrdinalIgnoreCase)).ToList())
            x.Remove();
        var i = new ListViewItem(new[] { c.Carpeta, c.Version, Nombre(c.Estado) }) { Tag = c, ToolTipText = c.Carpeta };
        lista.ShowItemToolTips = true;
        i.ForeColor = c.Estado == Estado.AlDia ? Color.FromArgb(20, 120, 50) : c.Estado == Estado.SePuede ? Azul : Color.FromArgb(160, 70, 0);
        lista.Items.Add(i);
        i.Selected = true;
    }

    void Elegir()
    {
        using (var d = new FolderBrowserDialog { Description = Texto.T("La tarjeta de la PSP, o la carpeta del juego (la que tiene EBOOT.PBP y data)", "The PSP's card, or the game's folder (the one with EBOOT.PBP and data)"), ShowNewFolderButton = false })
        {
            if (d.ShowDialog(this) != DialogResult.OK)
                return;
            string c = Trabajo.DeCarpeta(d.SelectedPath);
            if (c == null)
            {
                MessageBox.Show(this, Texto.T("Ahí no está el juego. Si lo tienes como ISO, no se puede actualizar así: actualiza la carpeta o haz otra ISO con el conversor.",
                    "The game isn't there. An ISO can't be updated this way: update the folder, or make another ISO with the converter."), Text, MessageBoxButtons.OK, MessageBoxIcon.Information);
                return;
            }
            Mirar(c, null);
            Trabajo.Recordar(c);
        }
    }

    void Mirar(string c, string dice)
    {
        Copia r = null;
        Hacer(Texto.T("Mirando el juego...", "Checking the game..."), () => r = Copia.Mirar(c, paquete), () =>
        {
            Anadir(r);
            if (dice != null)
                explica.Text = dice;
        });
    }

    void Actualizar()
    {
        Copia c = Elegida;
        if (c == null)
            return;
        if (c.Estado == Estado.Desconocida && MessageBox.Show(this, c.Explica + "\n\n" + Texto.T("¿Actualizar de todas formas? Se guarda una copia para volver atrás.", "Update anyway? A copy is kept so you can go back."),
            Text, MessageBoxButtons.YesNo, MessageBoxIcon.Warning, MessageBoxDefaultButton.Button2) != DialogResult.Yes)
            return;
        ocupado = true;
        Hacer(Texto.T("Actualizando. No desconectes la PSP...", "Updating. Don't disconnect the PSP..."), () => { try { Trabajo.Actualizar(c, paquete); } finally { ocupado = false; } },
            () => Mirar(c.Carpeta, Texto.T("Actualizado. Tus partidas y los datos del juego siguen igual. Expulsa la PSP antes de quitar el cable. Para jugar entre dos PSP, las dos necesitan esta versión.",
                "Updated. Your saves and the game data are untouched. Eject the PSP before unplugging it. To play between two PSPs, both need this version.")));
    }

    void Volver()
    {
        Copia c = Elegida;
        if (c == null)
            return;
        ocupado = true;
        Hacer(Texto.T("Volviendo a la versión anterior. No desconectes la PSP...", "Going back to the previous version. Don't disconnect the PSP..."), () => { try { Trabajo.Volver(c.Carpeta); } finally { ocupado = false; } },
            () => Mirar(c.Carpeta, Texto.T("Ya tienes otra vez la versión anterior.", "You have the previous version again.")));
    }
}

static class Programa
{
    [DllImport("user32.dll")]
    static extern bool SetProcessDPIAware();

    /// Sin nada, la ventana. Para las pruebas: /juego <carpeta> [/paquete <zip>] [/api <url>] [/casa <carpeta>] [/idioma <código>] [/mirar | /volver] [/forzar] /registro <archivo>
    [STAThread]
    static int Main(string[] a)
    {
        var o = new Dictionary<string, string>();
        for (int i = 0; i < a.Length; i++)
            if (a[i].StartsWith("/"))
                o[a[i]] = i + 1 < a.Length && !a[i + 1].StartsWith("/") ? a[++i] : "";
        if (o.ContainsKey("/api"))
            Red.Api = o["/api"];
        if (o.ContainsKey("/casa"))
            Trabajo.Casa = Path.GetFullPath(o["/casa"]);
        Trabajo.LeerIdioma();
        if (o.ContainsKey("/idioma"))
            Texto.Poner(o["/idioma"]);
        if (!o.ContainsKey("/juego"))
        {
            SetProcessDPIAware();
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            for (bool otra = true; otra;)
                using (var v = new Ventana())
                {
                    Application.Run(v);
                    otra = v.Otra;
                }
            return 0;
        }
        string dice;
        int sale = 0;
        try
        {
            string aviso = null, c = Trabajo.DeCarpeta(o["/juego"]);
            if (c == null)
                throw new Fallo("no game");
            if (o.ContainsKey("/volver"))
            {
                Trabajo.Volver(c);
                dice = "volver: bien";
            }
            else
            {
                Paquete p = o.ContainsKey("/paquete") ? Paquete.Leer(File.ReadAllBytes(o["/paquete"])) : Red.Elegir(out aviso);
                Copia x = Copia.Mirar(c, p);
                dice = string.Format("{0} | {1} -> {2} | {3}{4}", x.Estado, x.Version, p.Nombre, x.Explica, aviso == null ? "" : " | " + aviso);
                if (!o.ContainsKey("/mirar"))
                {
                    if (x.Estado == Estado.SePuede || x.Estado == Estado.Desconocida && o.ContainsKey("/forzar"))
                    {
                        Trabajo.Actualizar(x, p);
                        dice += " | " + Copia.Mirar(c, p).Estado;
                    }
                    else if (x.Estado != Estado.AlDia)
                        sale = 2;
                }
            }
        }
        catch (Exception e) { dice = e.GetType().Name + ": " + e.Message; sale = 1; }
        if (o.ContainsKey("/registro"))
            File.AppendAllText(o["/registro"], dice + "\r\n", Encoding.UTF8);
        return sale;
    }
}
