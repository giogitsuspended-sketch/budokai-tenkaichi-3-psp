// BT3Extractor: extrae del disco original del jugador (SLUS-21678, PZS3US1.AFS) los datos que necesita el port de PSP
// (Logic) y los deja en BT3Assets/psp/assets. Es un port exacto de Scripts/extraccion/export_psp_anims.py,
// export_psp_params.py y export_psp_model.py (con afs_list.py, bt3tex.py y extract_model.py): la salida es idéntica
// byte a byte, y se comprueba contra las huellas SHA-256 de abajo (reglas: Docs/reglas_de_extraccion.md).
//
// Uso:  BT3Extractor.exe [--afs <PZS3US1.AFS>] [--salida <carpeta>] [--sin-pausa]
//   Sin --afs abre un diálogo para elegir el archivo. Sin --salida escribe en <raíz del proyecto>/BT3Assets/psp/assets
//   (la raíz es la primera carpeta hacia arriba que contiene Logic y Scripts).
// Compilar: Scripts/extractor_windows/compilar.bat (csc de .NET Framework 4, incluido en Windows).
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Security.Cryptography;
using System.Text;
using System.Windows.Forms;

static class BT3Extractor
{
    const int VERSION_AFS_ENTRADAS = 3399;            // PZS3US1.AFS de SLUS-21678
    // personajes: todo el plantel del selector del juego (Plantel, como Scripts/extraccion/plantel.py)
    static readonly int[] CIELOS = { 0 };                       // escenarios con cielo exportado: 0 = Yermo (mediodía)

    // ------------------------------------------------------------------ utilidades
    static uint U32(byte[] d, int o) { return BitConverter.ToUInt32(d, o); }
    static ushort U16(byte[] d, int o) { return BitConverter.ToUInt16(d, o); }
    static ulong U64(byte[] d, int o) { return BitConverter.ToUInt64(d, o); }
    static float F32(uint w) { return BitConverter.ToSingle(BitConverter.GetBytes(w), 0); }
    static int A16(int x) { return (x + 15) & ~15; }
    static byte[] Sub(byte[] d, int o, int n) { var r = new byte[Math.Max(0, n)]; if (n > 0) Buffer.BlockCopy(d, o, r, 0, n); return r; }

    // ------------------------------------------------------------------ AFS (afs_list.py)
    class Afs
    {
        public readonly string Ruta; public readonly uint[] Off, Tam;
        public Afs(string ruta)
        {
            Ruta = ruta;
            using (var f = File.OpenRead(ruta))
            using (var r = new BinaryReader(f))
            {
                if (Encoding.ASCII.GetString(r.ReadBytes(4)) != "AFS\0") throw new Exception("no es un archivo AFS");
                int n = r.ReadInt32();
                Off = new uint[n]; Tam = new uint[n];
                for (int i = 0; i < n; i++) { Off[i] = r.ReadUInt32(); Tam[i] = r.ReadUInt32(); }
            }
        }
        public byte[] Leer(int id)   // id del juego = índice + 1
        {
            using (var f = File.OpenRead(Ruta))
            {
                f.Seek(Off[id - 1], SeekOrigin.Begin);
                var b = new byte[Tam[id - 1]];
                int p = 0; while (p < b.Length) { int k = f.Read(b, p, b.Length - p); if (k <= 0) break; p += k; }
                return b;
            }
        }
    }

    // ------------------------------------------------------------------ contenedor (extract_model.members)
    static byte[][] Miembros(byte[] d)
    {
        int n = (int)U32(d, 0);
        var offs = new int[n];
        for (int i = 0; i < n; i++) offs[i] = (int)U32(d, 4 + 4 * i);
        var nz = offs.Where(o => o != 0).Distinct().OrderBy(o => o).ToList();
        var fin = new Dictionary<int, int>();
        for (int i = 0; i < nz.Count; i++) fin[nz[i]] = i + 1 < nz.Count ? nz[i + 1] : d.Length;
        var r = new byte[n][];
        for (int i = 0; i < n; i++) r[i] = offs[i] != 0 ? Sub(d, offs[i], fin[offs[i]] - offs[i]) : new byte[0];
        return r;
    }

    // ------------------------------------------------------------------ BPE (bt3tex.unpack)
    static byte[] Bpe(byte[] data)
    {
        int size = (int)U32(data, 0), end = 8 + (int)U32(data, 4), p = 8;
        var o = new List<byte>(size);
        var left = new byte[256]; var right = new byte[256]; var pila = new Stack<byte>();
        while (p < end)
        {
            for (int i = 0; i < 256; i++) { left[i] = (byte)i; right[i] = 0; }
            int ch = 0;
            while (ch < 256)
            {
                int count = data[p++];
                if (count > 127) { ch += count - 127; count = 0; }
                if (ch == 256) break;
                for (int i = 0; i < count + 1; i++)
                {
                    left[ch] = data[p++];
                    if (ch != left[ch]) right[ch] = data[p++];
                    ch++;
                }
            }
            int block = data[p] * 256 + data[p + 1]; p += 2;
            for (int k = 0; k < block; k++)
            {
                pila.Push(data[p + k]);
                while (pila.Count > 0)
                {
                    byte v = pila.Pop();
                    if (left[v] == v) o.Add(v); else { pila.Push(right[v]); pila.Push(left[v]); }
                }
            }
            p += block;
        }
        if (o.Count != size) throw new Exception("BPE: tamaño " + o.Count + " != " + size);
        return o.ToArray();
    }

    // ------------------------------------------------------------------ texturas del GS (bt3tex.texture), solo lo que usa el port
    static readonly int[,] kBlock32 = { { 0, 1, 4, 5, 16, 17, 20, 21 }, { 2, 3, 6, 7, 18, 19, 22, 23 }, { 8, 9, 12, 13, 24, 25, 28, 29 }, { 10, 11, 14, 15, 26, 27, 30, 31 } };
    static readonly int[,] kCol32 = { { 0, 1, 4, 5, 8, 9, 12, 13 }, { 2, 3, 6, 7, 10, 11, 14, 15 }, { 16, 17, 20, 21, 24, 25, 28, 29 }, { 18, 19, 22, 23, 26, 27, 30, 31 },
        { 32, 33, 36, 37, 40, 41, 44, 45 }, { 34, 35, 38, 39, 42, 43, 46, 47 }, { 48, 49, 52, 53, 56, 57, 60, 61 }, { 50, 51, 54, 55, 58, 59, 62, 63 } };
    static readonly int[,] kCol8First = { { 0, 4, 16, 20, 32, 36, 48, 52, 2, 6, 18, 22, 34, 38, 50, 54 }, { 8, 12, 24, 28, 40, 44, 56, 60, 10, 14, 26, 30, 42, 46, 58, 62 },
        { 33, 37, 49, 53, 1, 5, 17, 21, 35, 39, 51, 55, 3, 7, 19, 23 }, { 41, 45, 57, 61, 9, 13, 25, 29, 43, 47, 59, 63, 11, 15, 27, 31 } };
    static readonly int[,] kMlBlock4 = { { 0, 2, 8, 10 }, { 1, 3, 9, 11 }, { 4, 6, 12, 14 }, { 5, 7, 13, 15 }, { 16, 18, 24, 26 }, { 17, 19, 25, 27 }, { 20, 22, 28, 30 }, { 21, 23, 29, 31 } };
    static readonly int[,] kMlCol4 = {
        { 0, 8, 32, 40, 64, 72, 96, 104, 2, 10, 34, 42, 66, 74, 98, 106, 4, 12, 36, 44, 68, 76, 100, 108, 6, 14, 38, 46, 70, 78, 102, 110 },
        { 16, 24, 48, 56, 80, 88, 112, 120, 18, 26, 50, 58, 82, 90, 114, 122, 20, 28, 52, 60, 84, 92, 116, 124, 22, 30, 54, 62, 86, 94, 118, 126 },
        { 65, 73, 97, 105, 1, 9, 33, 41, 67, 75, 99, 107, 3, 11, 35, 43, 69, 77, 101, 109, 5, 13, 37, 45, 71, 79, 103, 111, 7, 15, 39, 47 },
        { 81, 89, 113, 121, 17, 25, 49, 57, 83, 91, 115, 123, 19, 27, 51, 59, 85, 93, 117, 125, 21, 29, 53, 61, 87, 95, 119, 127, 23, 31, 55, 63 } };
    const int GS_BYTES = 512 * 512 * 4;

    class Textura { public int W, H, Psm, PalAt; public byte[] Colores; public byte[] Idx; }

    // tabla: dónde está la tabla de entradas (-1 = la palabra +4 de d, como bt3tex.entry); maxW 1024 para los cielos de
    // los escenarios (export_psp_cielo.py), 512 para lo demás.
    static Textura DecodificarTextura(byte[] d, int index, int tabla = -1, int maxW = 512)
    {
        int table = tabla >= 0 ? tabla : (int)U32(d, 4) * 4, e = table + index * 64;
        uint pixAt = U32(d, e), palAt = U32(d, e + 4), blt = U32(d, e + 24);
        ulong tex0 = U64(d, e + 48);
        int w = 1 << (int)((tex0 >> 26) & 15), h = 1 << (int)((tex0 >> 30) & 15), psm = (int)((tex0 >> 20) & 63);
        if (w > maxW || h > 512 || (psm != 19 && psm != 20) || (blt >> 8) != 0) return null;
        int pixels = (int)pixAt * 4 + 96, palette = (int)palAt * 4 + 96;
        ulong reg = U64(d, pixels - 48);
        int uw = (int)(reg & 4095), uh = (int)((reg >> 32) & 4095);
        int dbw = (int)(blt & 63), tbw = (int)((tex0 >> 14) & 63);
        var gs = new int[GS_BYTES];
        for (int i = 0; i < GS_BYTES; i++) gs[i] = -1;
        for (int y = 0; y < uh; y++)
            for (int x = 0; x < uw; x++)
            {
                int a = ((((y & ~31) * dbw + ((x >> 1) & ~31) + kBlock32[(y >> 3) & 3, (x >> 3) & 7]) << 6) + kCol32[y & 7, x & 7]);
                int at = (y * uw + x) * 4;
                for (int k = 0; k < 4; k++) gs[a * 4 + k] = at + k;
            }
        int count = psm == 19 ? 256 : 16;
        var col = new byte[count * 4];
        for (int i = 0; i < count; i++)
        {
            int j = psm == 19 ? ((i & 0xE7) | ((i & 8) << 1) | ((i & 16) >> 1)) : i;
            Buffer.BlockCopy(d, palette + j * 4, col, i * 4, 4);
        }
        var idx = new byte[w * h];
        for (int y = 0; y < h; y++)
            for (int x = 0; x < w; x++)
            {
                int c = (y & 15) >> 2, sx = x ^ ((c & 1) != 0 ? 4 : 0), address, shift;
                if (psm == 19)
                {
                    int a = (((((y >> 1) & ~31) * (tbw >> 1) + ((x >> 2) & ~31) + kBlock32[(y >> 4) & 3, (x >> 4) & 7]) << 8) + kCol8First[y & 3, sx & 15] + c * 64);
                    address = a; shift = 0;
                }
                else
                {
                    int a = (((((y >> 2) & ~31) * (tbw >> 1) + ((x >> 2) & ~31) + kMlBlock4[(y >> 4) & 7, (x >> 5) & 3]) << 9) + kMlCol4[y & 3, sx & 31] + c * 128);
                    address = a >> 1; shift = (a & 1) * 4;
                }
                int g = gs[address];
                if (g < 0) return null;
                idx[y * w + x] = (byte)((d[pixels + g] >> shift) & (count - 1));
            }
        return new Textura { W = w, H = h, Psm = psm, Colores = col, Idx = idx, PalAt = palette };
    }

    // ------------------------------------------------------------------ pmdl (extract_model.parse_pmdl / parse_chain)
    class Vert { public float[] P = new float[4]; public float[] St = new float[2]; public float[] N = new float[3]; }
    class Lote { public ulong Tex0a; public List<Vert> Verts = new List<Vert>(); }
    class Registro { public int Node, Parent; public float[] Origin = new float[4], Rest = new float[4]; public List<Lote> Lotes = new List<Lote>(); }

    static int CbpDe(ulong t0) { return (int)((t0 >> 37) & 0x3FFF); }
    static int WDe(ulong t0) { return 1 << (int)((t0 >> 26) & 15); }
    static int HDe(ulong t0) { return 1 << (int)((t0 >> 30) & 15); }

    static List<uint[]> UnpackElems(byte[] data, int p, int cmd, int num, out int consumidos)
    {
        int vn = (cmd >> 2) & 3, vl = cmd & 3, comps = vn + 1, bits = 32 >> vl;
        if (num == 0) num = 256;
        int nbytes = (vn == 3 && vl == 3) ? num * 2 : num * comps * bits / 8;
        consumidos = (nbytes + 3) & ~3;
        var o = new List<uint[]>(num);
        for (int i = 0; i < num; i++)
        {
            if (vn == 3 && vl == 3)
            {
                uint v = U16(data, p + i * 2);
                o.Add(new uint[] { (v & 31) << 3, ((v >> 5) & 31) << 3, ((v >> 10) & 31) << 3, (v >> 15) << 7 });
                continue;
            }
            var e = new uint[comps];
            for (int c = 0; c < comps; c++)
            {
                int at = p + (i * comps + c) * bits / 8;
                e[c] = bits == 32 ? U32(data, at) : bits == 16 ? U16(data, at) : data[at];
            }
            o.Add(e);
        }
        return o;
    }

    static List<Lote> LeerCadena(byte[] m, int at)
    {
        var lotes = new List<Lote>();
        var mem = new Dictionary<int, uint[]>();
        int p = at;
        for (int guard = 0; guard < 10000; guard++)
        {
            uint tag = U32(m, p);
            int qwc = (int)(tag & 0xFFFF), tid = (int)((tag >> 28) & 7);
            int vifLen = Math.Min(m.Length, p + 16 + qwc * 16) - (p + 8);
            var vif = Sub(m, p + 8, vifLen);
            int q = 0;
            while (q + 4 <= vif.Length)
            {
                uint code = U32(vif, q);
                int cmd = (int)((code >> 24) & 0x7F), num = (int)((code >> 16) & 0xFF), imm = (int)(code & 0xFFFF);
                q += 4;
                if ((cmd & 0x60) == 0x60)
                {
                    int nb; var el = UnpackElems(vif, q, cmd, num, out nb);
                    int addr = imm & 0x3FF;
                    for (int i = 0; i < el.Count; i++) mem[addr + i] = el[i];
                    q += nb;
                }
                else if (cmd == 0x14 || cmd == 0x15 || cmd == 0x17)
                {
                    if (mem.ContainsKey(3))
                    {
                        int n = (int)(mem[3][0] & 0x7FFF);
                        var lote = new Lote();
                        for (int i = 0; i < n; i++)
                        {
                            uint[] pos, nrm, st;
                            if (!mem.TryGetValue(5 + 3 * i, out pos) || !mem.TryGetValue(6 + 3 * i, out nrm) || !mem.TryGetValue(7 + 3 * i, out st)) break;
                            var v = new Vert();
                            for (int k = 0; k < 4; k++) v.P[k] = F32(pos[k]);
                            v.St[0] = F32(st[0]); v.St[1] = F32(st[1]);
                            for (int k = 0; k < 3; k++) v.N[k] = F32(nrm[k]);
                            lote.Verts.Add(v);
                        }
                        lote.Tex0a = mem.ContainsKey(1) ? (mem[1][0] | ((ulong)mem[1][1] << 32)) : 0;
                        lotes.Add(lote);
                    }
                    foreach (var k in mem.Keys.Where(k => k >= 3).ToList()) mem.Remove(k);
                }
                else if (cmd == 0x20) q += 4;
                else if (cmd == 0x30 || cmd == 0x31) q += 16;
                else if (cmd == 0x4A) q += (num == 0 ? 256 : num) * 8;
                else if (cmd == 0x50 || cmd == 0x51) q += (imm == 0 ? 0x10000 : imm) * 16;
            }
            if (tid == 6 || tid == 7 || (qwc == 0 && tid != 1)) break;
            p += 16 + qwc * 16;
        }
        return lotes;
    }

    static List<Registro> LeerPmdl(byte[] m)
    {
        var recs = new List<Registro>();
        int p = (int)U32(m, 0x6C);
        var pila = new List<int>();
        while (true)
        {
            int nxt = BitConverter.ToInt32(m, p);
            int pop = U16(m, p + 4), last = U16(m, p + 6), nv = U16(m, p + 8), node = U16(m, p + 10);
            var r = new Registro { Node = node, Parent = pila.Count > 0 ? pila[pila.Count - 1] : -1 };
            for (int k = 0; k < 4; k++) { r.Origin[k] = BitConverter.ToSingle(m, p + 0x10 + 4 * k); r.Rest[k] = BitConverter.ToSingle(m, p + 0x30 + 4 * k); }
            pila.Add(node);
            for (int k = 0; k < pop; k++) if (pila.Count > 0) pila.RemoveAt(pila.Count - 1);
            if (nv != 0) r.Lotes = LeerCadena(m, p + 0x60);
            recs.Add(r);
            if (last != 0 || nxt <= 0) break;
            p += nxt;
        }
        return recs;
    }

    static byte[] BuscarTexturas(byte[][] mems, Dictionary<int, int[]> tam)
    {
        foreach (var t in mems)
        {
            if (t.Length < 16) continue;
            uint cnt = U32(t, 0); long tbl = (long)U32(t, 4) * 4; // long: en C# el int se desborda (Python no)
            if (!(cnt > 0 && cnt < 256 && tbl + cnt * 64 <= t.Length)) continue;
            int tb = (int)tbl;
            bool ok = true;
            foreach (var kv in tam)
            {
                if (kv.Key >= cnt) { ok = false; break; }
                ulong t0 = U64(t, tb + kv.Key * 64 + 48);
                if (WDe(t0) != kv.Value[0] || HDe(t0) != kv.Value[1]) { ok = false; break; }
            }
            if (ok) return t;
        }
        return null;
    }

    // ------------------------------------------------------------------ export_psp_model.py leer_seam
    class Seam { public float[][] P; public int[] Nodo; public float[][] Uv; public int[] Tris; public ulong Tex0; }

    // Sección seam del pmdl (gfxm_d_c.h): seamOfs en +0x70 -> {vtxCount, triCount, vtxOfs, triOfs}; vértice 0x70 B
    // (pos +0x00 con w = peso, nodo +0x1C, uv +0x20); triángulo 0x20 B (índices +0x00, TEX0 +0x10). null si no hay.
    static Seam LeerSeam(byte[] m)
    {
        int so = (int)U32(m, 0x70);
        if (so == 0) return null;
        int nv = BitConverter.ToInt32(m, so), nt = BitConverter.ToInt32(m, so + 4);
        int vo = BitConverter.ToInt32(m, so + 8), to = BitConverter.ToInt32(m, so + 12);
        if (nv <= 0 || nt <= 0) return null;
        var s = new Seam { P = new float[nv][], Nodo = new int[nv], Uv = new float[nv][], Tris = new int[nt * 3] };
        for (int i = 0; i < nv; i++)
        {
            int o = vo + i * 0x70;
            s.P[i] = new[] { BitConverter.ToSingle(m, o), BitConverter.ToSingle(m, o + 4), BitConverter.ToSingle(m, o + 8), BitConverter.ToSingle(m, o + 12) };
            s.Nodo[i] = BitConverter.ToInt32(m, o + 0x1C);
            s.Uv[i] = new[] { BitConverter.ToSingle(m, o + 0x20), BitConverter.ToSingle(m, o + 0x24) };
        }
        for (int i = 0; i < nt; i++)
            for (int j = 0; j < 3; j++) s.Tris[i * 3 + j] = BitConverter.ToInt32(m, to + i * 0x20 + j * 4);
        s.Tex0 = U64(m, to + 0x10);
        return s;
    }

    // ------------------------------------------------------------------ export_psp_boca.py (BT3B: ojos, bocas y labios)
    static byte[] TexturaBoca(byte[] d, int index, byte[] coloresCara, out int w, out int h)
    {
        var r = DecodificarTextura(d, index);
        w = h = 0;
        if (r == null || r.Psm != 20) return null;
        w = r.W; h = r.H;
        var o = new byte[64 + w * h / 2];
        for (int i = 0; i < 16; i++)
        {
            for (int k = 0; k < 3; k++) o[i * 4 + k] = r.Colores[i * 4 + k];
            o[i * 4 + 3] = (byte)Math.Min(255, coloresCara[i * 4 + 3] * 2);
        }
        for (int i = 0; i < w * h; i += 2) o[64 + i / 2] = (byte)((r.Idx[i] & 15) | ((r.Idx[i + 1] & 15) << 4));
        return o;
    }

    static List<Vert> TriangulosDe(Lote b)
    {
        var o = new List<Vert>();
        var vs = b.Verts;
        for (int i = 0; i < vs.Count - 2; i++)
        {
            if (Igual3(vs[i], vs[i + 1]) || Igual3(vs[i + 1], vs[i + 2]) || Igual3(vs[i], vs[i + 2])) continue;
            bool impar = i % 2 == 1;
            o.Add(vs[impar ? i + 1 : i]); o.Add(vs[impar ? i : i + 1]); o.Add(vs[i + 2]);
        }
        return o;
    }

    static byte[] ExportarBoca(Afs afs, int chara, int traje)
    {
        var d = afs.Leer(0x590 + chara * 10 + traje);
        var mems = Miembros(d);
        Func<int, byte[]> entrada = k => k <= mems.Length ? mems[k - 1] : new byte[0];
        var pm = mems[2];
        var recs = LeerPmdl(pm);
        uint flags = U32(pm, 0xC) & 0xC00000;
        int cara0 = pm[0x4C];
        var tex0s = recs.SelectMany(r => r.Lotes).Select(b => b.Tex0a).ToList();
        var seam = LeerSeam(pm);
        if (seam != null) tex0s.Add(seam.Tex0);
        int minc = tex0s.Min(t => CbpDe(t));
        var tam = new Dictionary<int, int[]>();
        foreach (var t in tex0s) tam[CbpDe(t) - minc] = new[] { WDe(t), HDe(t) };
        var tf = BuscarTexturas(mems, tam);
        var remap = new Dictionary<int, int>();
        foreach (var k in tam.Keys.OrderBy(k => k)) remap[k] = remap.Count;

        uint cara = 0xFFFFFFFF, nojos = 0, mtex = 0;
        int cw = 0, ch = 0;
        var texs = new byte[6][];
        if (remap.ContainsKey(cara0))
        {
            var bt = DecodificarTextura(tf, cara0);
            cw = bt.W; ch = bt.H;
            for (int j = 0; j < 5; j++)
            {
                var x = entrada(0xD + j);
                if (x.Length <= 256) continue;
                int cuantas = j == 0 ? (int)Math.Min(2u, U32(x, 0)) : 1;
                for (int i = 0; i < cuantas; i++)
                {
                    int w, h;
                    var t = TexturaBoca(x, i, bt.Colores, out w, out h);
                    if (t == null || w != cw || h != ch) continue;
                    if (j == 0) { if (i != nojos) continue; nojos++; texs[i] = t; }
                    else { mtex |= 1u << (j - 1); texs[1 + j] = t; }
                }
            }
            if (texs.Any(t => t != null)) cara = (uint)remap[cara0];
        }

        // lotes del BT3M por (textura, registro) y los del nodo 0x30
        var claves = new SortedSet<long>();
        for (int k = 0; k < recs.Count; k++)
        {
            if (recs[k].Node == 111) continue;
            foreach (var b in recs[k].Lotes)
                if (TriangulosDe(b).Count > 0) claves.Add((long)remap[CbpDe(b.Tex0a) - minc] * 100000 + k);
        }
        var boca = claves.Select((c, i) => Tuple.Create(i, (int)(c / 100000), (int)(c % 100000)))
            .Where(t => recs[t.Item3].Node == 0x30).ToList();
        var formas = new byte[8];
        var bloques = new List<byte[]>();
        for (int f = 0; f < 8; f++)
        {
            formas[f] = 0xFF;
            if (boca.Count == 0 || boca.Count > 4) continue;
            var x = entrada(4 + f);
            if (x.Length < 64 || x[3] >> 4 != 6) continue;
            var bas = new Dictionary<int, MemoryStream>(); var som = new Dictionary<int, MemoryStream>();
            foreach (var t in boca) { bas[t.Item2] = new MemoryStream(); som[t.Item2] = new MemoryStream(); }
            bool ok = true;
            foreach (var b in LeerCadena(x, 0))
            {
                int t;
                if (!remap.TryGetValue(CbpDe(b.Tex0a) - minc, out t) || !bas.ContainsKey(t)) { ok = false; break; }
                var wb = new BinaryWriter(bas[t]); var ws = new BinaryWriter(som[t]);
                foreach (var v in TriangulosDe(b))
                {
                    float w0 = v.P[3], w1 = (float)(1.0 - (double)v.P[3]);
                    wb.Write(w0); wb.Write(w1); wb.Write(v.St[0]); wb.Write(v.St[1]);
                    ws.Write(w0); ws.Write(w1); for (int k = 0; k < 3; k++) ws.Write(v.N[k]);
                    for (int k = 0; k < 3; k++) { wb.Write(v.P[k]); ws.Write(v.P[k]); }
                }
            }
            if (!ok || bas.Values.All(m => m.Length == 0)) continue;
            var ms = new MemoryStream(); var bw = new BinaryWriter(ms);
            for (int i = 0; i < 4; i++) bw.Write(i < boca.Count ? (uint)(bas[boca[i].Item2].Length / 28) : 0u);
            foreach (var t in boca) { bw.Write(bas[t.Item2].ToArray()); bw.Write(som[t.Item2].ToArray()); }
            while (ms.Length % 16 != 0) ms.WriteByte(0);
            var blob = ms.ToArray();
            int ya = bloques.FindIndex(q => q.SequenceEqual(blob));
            if (ya < 0) { ya = bloques.Count; bloques.Add(blob); }
            formas[f] = (byte)ya;
        }

        var data = new MemoryStream();
        var labios = new uint[20]; var dt = new uint[6];
        for (int i = 0; i < 10; i++)
        {
            var x = entrada(0x35 + 0x53 + i);
            uint n = x.Length >= 16 && x[0] == 'L' && x[1] == 'I' && x[2] == 'P' && x[3] == 'S' ? U32(x, 8) : 0;
            if (n <= 1 || n > (x.Length - 16) / 4) continue;
            labios[i * 2] = (uint)(0xC0 + data.Length); labios[i * 2 + 1] = n;
            data.Write(x, 0x10, (int)n * 4);
        }
        while (data.Length % 16 != 0) data.WriteByte(0);
        for (int i = 0; i < 6; i++)
            if (texs[i] != null) { dt[i] = (uint)(0xC0 + data.Length); data.Write(texs[i], 0, texs[i].Length); }
        var sal = new MemoryStream(); var o = new BinaryWriter(sal);
        o.Write(Encoding.ASCII.GetBytes("BT3B")); o.Write(1u); o.Write(flags); o.Write(cara);
        o.Write((ushort)cw); o.Write((ushort)ch); o.Write(nojos); o.Write(mtex); o.Write((uint)(0xC0 + data.Length));
        o.Write(bloques.Count > 0 ? (uint)boca.Count : 0u); o.Write((uint)bloques.Count); o.Write(formas);
        for (int i = 0; i < 4; i++) o.Write(i < boca.Count ? (uint)boca[i].Item1 : 0u);
        foreach (var l in labios) o.Write(l);
        foreach (var t in dt) o.Write(t);
        o.Write(new byte[24]);
        o.Write(data.ToArray());
        foreach (var b in bloques) o.Write(b);
        o.Flush();
        return sal.ToArray();
    }

    // ------------------------------------------------------------------ export_psp_model.py (BT3M v2; v3 con seam)
    static byte[] ExportarModelo(Afs afs, int chara, int traje, double escala = 0.1, int archivo = -1)
    {
        var skip = new HashSet<int> { 111 };
        // archivo >= 0: export_psp_model.py --archivo (partners de las técnicas, export_psp_partner.py)
        var d = afs.Leer(archivo >= 0 ? archivo : 0x590 + chara * 10 + traje);
        if (d.Length <= 64) return null; // el traje no existe
        var mems = Miembros(d);
        var recs = LeerPmdl(mems[2]);
        var tex0s = recs.SelectMany(r => r.Lotes).Select(b => b.Tex0a).ToList();
        var seam = LeerSeam(mems[2]);
        if (seam != null) tex0s.Add(seam.Tex0);
        int minc = tex0s.Min(t => CbpDe(t));
        var tam = new Dictionary<int, int[]>();
        foreach (var t in tex0s) tam[CbpDe(t) - minc] = new[] { WDe(t), HDe(t) };
        var tf = BuscarTexturas(mems, tam);
        if (tf == null) throw new Exception("no se encontró el archivo de texturas");
        var texids = tam.Keys.OrderBy(k => k).ToList();
        var remap = new Dictionary<int, int>();
        for (int i = 0; i < texids.Count; i++) remap[texids[i]] = i;
        var texs = new List<Tuple<int, int, byte[], byte[]>>();
        foreach (var k in texids)
        {
            var r = DecodificarTextura(tf, k);
            if (r == null || r.Psm != 20) throw new Exception("textura " + k + " no es de 4 bits o no se decodifica");
            var pal = new byte[16 * 4];
            for (int i = 0; i < 16; i++)
            {
                pal[i * 4] = r.Colores[i * 4]; pal[i * 4 + 1] = r.Colores[i * 4 + 1]; pal[i * 4 + 2] = r.Colores[i * 4 + 2];
                pal[i * 4 + 3] = (byte)Math.Min(255, r.Colores[i * 4 + 3] * 2);
            }
            var px = new byte[r.W * r.H / 2];
            for (int i = 0; i < r.W * r.H; i += 2) px[i / 2] = (byte)((r.Idx[i] & 15) | ((r.Idx[i + 1] & 15) << 4));
            texs.Add(Tuple.Create(r.W, r.H, pal, px));
        }
        // esqueleto
        var posDe = new Dictionary<int, int>();
        var nodos = new List<byte[]>(); var padreIdx = new List<int>();
        for (int k = 0; k < recs.Count; k++)
        {
            var r = recs[k];
            if (!posDe.ContainsKey(r.Node)) posDe[r.Node] = k;
            int pi = r.Parent >= 0 ? (posDe.ContainsKey(r.Parent) ? posDe[r.Parent] : -1) : -1;
            var ms = new MemoryStream(); var w = new BinaryWriter(ms);
            w.Write((uint)r.Node); w.Write(pi);
            for (int i = 0; i < 3; i++) w.Write(r.Rest[i]);
            for (int i = 0; i < 3; i++) w.Write(r.Origin[i]);
            nodos.Add(ms.ToArray()); padreIdx.Add(pi);
        }
        // lotes por (textura, registro)
        var lotes = new SortedDictionary<long, List<byte[]>>();
        double ymax = 0.0;
        for (int k = 0; k < recs.Count; k++)
        {
            var r = recs[k];
            if (skip.Contains(r.Node)) continue;
            foreach (var b in r.Lotes)
            {
                var vs = b.Verts;
                int t = remap[CbpDe(b.Tex0a) - minc];
                long clave = (long)t * 100000 + k;
                List<byte[]> lst;
                if (!lotes.TryGetValue(clave, out lst)) { lst = new List<byte[]>(); lotes[clave] = lst; }
                for (int i = 0; i < vs.Count - 2; i++)
                {
                    var tri = new[] { vs[i], vs[i + 1], vs[i + 2] };
                    if (Igual3(tri[0], tri[1]) || Igual3(tri[1], tri[2]) || Igual3(tri[0], tri[2])) continue;
                    if (i % 2 == 1) { var a = tri[0]; tri[0] = tri[1]; tri[1] = a; }
                    foreach (var v in tri)
                    {
                        double x = v.P[0], y = v.P[1], z = v.P[2], wv = v.P[3];
                        ymax = Math.Max(ymax, -y * escala);
                        var vb = new byte[28];
                        Buffer.BlockCopy(BitConverter.GetBytes((float)wv), 0, vb, 0, 4);
                        Buffer.BlockCopy(BitConverter.GetBytes((float)(1.0 - wv)), 0, vb, 4, 4);
                        Buffer.BlockCopy(BitConverter.GetBytes(v.St[0]), 0, vb, 8, 4);
                        Buffer.BlockCopy(BitConverter.GetBytes(v.St[1]), 0, vb, 12, 4);
                        Buffer.BlockCopy(BitConverter.GetBytes((float)x), 0, vb, 16, 4);
                        Buffer.BlockCopy(BitConverter.GetBytes((float)y), 0, vb, 20, 4);
                        Buffer.BlockCopy(BitConverter.GetBytes((float)z), 0, vb, 24, 4);
                        lst.Add(vb);
                    }
                }
            }
        }
        var lotesL = lotes.Where(kv => kv.Value.Count > 0).Select(kv => Tuple.Create((int)(kv.Key / 100000), (int)(kv.Key % 100000), kv.Value)).ToList();
        int head = 48 + texs.Count * 16 + lotesL.Count * 16;
        int nodosOff = A16(head);
        int off = A16(nodosOff + nodos.Count * 32);
        var data = new MemoryStream(); var texTab = new MemoryStream(); var lotTab = new MemoryStream();
        Action pad = () => { while (data.Length % 16 != 0) data.WriteByte(0); };
        foreach (var tx in texs)
        {
            int po = off + (int)data.Length; data.Write(tx.Item3, 0, tx.Item3.Length); pad();
            int xo = off + (int)data.Length; data.Write(tx.Item4, 0, tx.Item4.Length); pad();
            var w = new BinaryWriter(texTab); w.Write((ushort)tx.Item1); w.Write((ushort)tx.Item2); w.Write((uint)po); w.Write((uint)xo); w.Write(0u);
        }
        foreach (var l in lotesL)
        {
            int vo = off + (int)data.Length;
            foreach (var vb in l.Item3) data.Write(vb, 0, vb.Length);
            pad();
            int pi = padreIdx[l.Item2];
            var w = new BinaryWriter(lotTab); w.Write((uint)l.Item1); w.Write((uint)l.Item3.Count); w.Write((uint)vo);
            w.Write((short)l.Item2); w.Write((short)(pi >= 0 ? pi : l.Item2));
        }
        int seamOff = 0;
        if (seam != null)
        {
            seamOff = off + (int)data.Length;
            var w = new BinaryWriter(data);
            for (int i = 0; i < seam.P.Length; i++)
            {
                if (!posDe.ContainsKey(seam.Nodo[i])) throw new Exception("seam: nodo " + seam.Nodo[i] + " sin registro");
                int k = posDe[seam.Nodo[i]], pi = padreIdx[k];
                w.Write((short)k); w.Write((short)(pi >= 0 ? pi : k)); w.Write(seam.P[i][3]);
                w.Write(seam.Uv[i][0]); w.Write(seam.Uv[i][1]);
                w.Write(seam.P[i][0]); w.Write(seam.P[i][1]); w.Write(seam.P[i][2]); w.Write(0u);
            }
            foreach (int t in seam.Tris)
            {
                if (t < 0 || t > 0xFFFF) throw new Exception("seam: índice " + t + " fuera de u16");
                w.Write((ushort)t);
            }
            w.Flush(); pad();
            w.Write((uint)remap[CbpDe(seam.Tex0) - minc]); w.Write(new byte[12]); w.Flush();
        }
        var blob = new MemoryStream(); var bw = new BinaryWriter(blob);
        bw.Write(Encoding.ASCII.GetBytes("BT3M")); bw.Write(seam != null ? 3u : 2u); bw.Write((uint)texs.Count); bw.Write((uint)lotesL.Count);
        bw.Write((float)ymax); bw.Write((uint)nodos.Count); bw.Write((uint)nodosOff); bw.Write((float)escala);
        bw.Write(BitConverter.ToSingle(mems[2], 0x24)); // pmdl +0x24 (ChrCam_GetSideLimit)
        if (seam != null) { bw.Write((uint)seam.P.Length); bw.Write((uint)(seam.Tris.Length / 3)); bw.Write((uint)seamOff); }
        else bw.Write(new byte[12]);
        bw.Write(texTab.ToArray()); bw.Write(lotTab.ToArray());
        while (blob.Length < nodosOff) blob.WriteByte(0);
        foreach (var n in nodos) bw.Write(n);
        while (blob.Length < off) blob.WriteByte(0);
        bw.Write(data.ToArray());
        return blob.ToArray();
    }

    static bool Igual3(Vert a, Vert b) { return a.P[0] == b.P[0] && a.P[1] == b.P[1] && a.P[2] == b.P[2]; }

    // ------------------------------------------------------------------ export_psp_anims.py / export_psp_params.py
    static byte[] ExportarAnimaciones(Afs afs, int chara)
    {
        var d = afs.Leer(0x590 + chara * 10 + 8);
        var ms = Miembros(d);
        for (int i = 0; i < 0x19E; i++)
        {
            var m = ms[i];
            if (m.Length < 8 || U32(m, 0) == 0) continue;
            var a = Bpe(m);
            if (a.Length > 0xC000) throw new Exception(string.Format("movimiento 0x{0:X} mayor que el búfer del juego", i));
        }
        return d;
    }

    // ------------------------------------------------------------------ export_psp_partner.py
    // BObjFile_GetEntry (bobj_a.c:2271) con el final en el siguiente desplazamiento distinto (como export_psp_partner.entrada)
    static byte[] EntradaArchivo(byte[] d, int n)
    {
        int cnt = (int)U32(d, 0);
        if (n < 1 || n > cnt || 4 * (n + 1) + 4 > d.Length) return new byte[0];
        uint a0 = U32(d, 4 * n), b0 = U32(d, 4 * (n + 1));
        if (a0 == b0) return new byte[0];
        int a = (int)(a0 >> 2 << 2);
        var offs = new SortedSet<int>();
        for (int i = 0; i < cnt; i++) { int o = (int)U32(d, 4 + 4 * i); if (o != 0) offs.Add(o); }
        offs.Add(d.Length);
        int fin = offs.First(o => o > a);
        return Sub(d, a, fin - a);
    }

    // Las 8 animaciones de modelo (entradas 0x1D..0x24, BtlObj_BindTables) en un BT3P; null si no hay ninguna.
    static byte[] ExportarPartnerAnims(byte[] d)
    {
        var movs = new byte[8][];
        for (int i = 0; i < 8; i++)
        {
            var m = EntradaArchivo(d, 0x1D + i);
            if (m.Length < 6) { movs[i] = new byte[0]; continue; }
            if (m.Length > 0xC000) throw new Exception("animación de modelo " + i + " mayor que el búfer del juego (" + m.Length + ")");
            movs[i] = m;
        }
        if (movs.All(m => m.Length == 0)) return null;
        var datos = new MemoryStream();
        var tabla = new List<int[]>();
        int bas = 16 + 8 * 8;
        foreach (var m in movs)
        {
            if (m.Length == 0) { tabla.Add(new[] { 0, 0 }); continue; }
            tabla.Add(new[] { bas + (int)datos.Length, m.Length });
            datos.Write(m, 0, m.Length);
            int pad = (-m.Length) & 15;
            datos.Write(new byte[pad], 0, pad);
        }
        var ms = new MemoryStream();
        var bw = new BinaryWriter(ms);
        bw.Write(Encoding.ASCII.GetBytes("BT3P")); bw.Write(1u); bw.Write(8u); bw.Write(0u);
        foreach (var t in tabla) { bw.Write(t[0]); bw.Write(t[1]); }
        bw.Write(datos.ToArray());
        return ms.ToArray();
    }

    // ids de partner (throwChara +0x208 / throwCharaAlt +0x20E de las ranuras 2..4) de un c<N>_param.bin
    static IEnumerable<int> ReferenciasPartner(byte[] param)
    {
        if (param.Length < 0x600 + 0x214) yield break;
        for (int i = 0; i < 3; i++)
            foreach (int o in new[] { 0x208, 0x20E })
            {
                int v = BitConverter.ToInt16(param, 0x600 + o + i * 2);
                if (v >= 0) yield return v;
            }
    }

    static byte[] ExportarParams(Afs afs, int chara)
    {
        var m = Miembros(afs.Leer(0x590 + chara * 10));
        var o = new MemoryStream();
        foreach (var par in new[] { new[] { 0x11, 256 }, new[] { 0x13, 704 }, new[] { 0x14, 192 }, new[] { 0x1B, 384 }, new[] { 0x17, 640 }, new[] { 0x18, 256 }, new[] { 0x12, 0xA3 * 0x30 } })
        {
            var b = new byte[par[1]];
            var src = m[par[0]];
            Buffer.BlockCopy(src, 0, b, 0, Math.Min(src.Length, par[1]));
            o.Write(b, 0, b.Length);
        }
        return o.ToArray();
    }

    // ------------------------------------------------------------------ export_psp_camtec.py
    // Entrada i de un paquete: la palabra i (y la i + 1 como final) redondeadas a 4 (BtlScene_GetPackEntry).
    static byte[] EntradaPaquete(byte[] b, int i)
    {
        int ini = (int)(U32(b, 4 * i) >> 2 << 2), fin = (int)(U32(b, 4 * (i + 1)) >> 2 << 2);
        var o = new byte[Math.Max(0, fin - ini)];
        Buffer.BlockCopy(b, ini, o, 0, o.Length);
        return o;
    }

    // Animaciones de cámara de las técnicas: archivo 0x590 + pers * 10 + 9, entrada 6, su entrada 8 tal cual.
    // ------------------------------------------------------------------ export_psp_cuerpo.py
    // Bloque de cuerpo (mdl->body): miembro 1 del modelo del traje 0, tal cual.
    static byte[] ExportarCuerpo(Afs afs, int chara)
    {
        return Miembros(afs.Leer(0x590 + chara * 10))[1];
    }

    // ------------------------------------------------------------------ export_psp_cara.py
    // Hoja de la cara del HUD: miembro 0 del archivo del modelo (mdl->unk38, HudGauge_DrawFace), en formato BT3T.
    static byte[] ExportarCara(Afs afs, int chara)
    {
        return PaqueteBT3T(Miembros(afs.Leer(0x590 + chara * 10))[0]);
    }

    static byte[] ExportarCamTec(Afs afs, int chara)
    {
        return EntradaPaquete(EntradaPaquete(afs.Leer(0x590 + chara * 10 + 9), 6), 8);
    }

    // ------------------------------------------------------------------ export_psp_lugar.py
    // Colocación de las secuencias de técnica (Docs/port/SECUENCIA_RUSH_DISENO.md §11). c<pers>_lugar.bin "LUGR" v1:
    // cabecera {'LUGR', 1, 3 ranuras, 36 escenarios, máscara de ranuras con tabla} y 3 x 36 x 5 x {x, y, z, rumbo°}
    // tal cual: archivo 0x590 + pers * 10 + 9, entrada ranura + 1, tabla en la palabra 3 de la entrada
    // (BtlChar_BindObject, btl_char_mgr.c:259; BtlSuper_GetStagePlacement, btl_tech_b.c:1462). Ranura sin tabla = ceros.
    const int LUGAR_ESC = 36, LUGAR_TABLA = 36 * 5 * 16;
    static byte[] ExportarLugar(Afs afs, int chara)
    {
        var d = afs.Leer(0x590 + chara * 10 + 9);
        var o = new MemoryStream();
        var cuerpo = new byte[3 * LUGAR_TABLA];
        uint mascara = 0, n = U32(d, 0);
        for (int ranura = 2; ranura <= 4; ranura++)
        {
            int k = ranura + 1;
            long ent = k <= n ? U32(d, 4 * k) : 0;
            long off = ent != 0 && ent + 16 <= d.Length ? ent + U32(d, (int)ent + 12) : 0;
            if (ent != 0 && off + LUGAR_TABLA <= d.Length)
            {
                mascara |= 1u << (ranura - 2);
                Buffer.BlockCopy(d, (int)off, cuerpo, (ranura - 2) * LUGAR_TABLA, LUGAR_TABLA);
            }
        }
        o.Write(Encoding.ASCII.GetBytes("LUGR"), 0, 4);
        foreach (uint w in new uint[] { 1, 3, LUGAR_ESC, mascara }) o.Write(BitConverter.GetBytes(w), 0, 4);
        o.Write(cuerpo, 0, cuerpo.Length);
        return o.ToArray();
    }

    // escenarios_lugar.bin "ESLG" v1: {'ESLG', 1, 36, máscara baja, máscara alta (bit e = hay lugar)} y 36 x {pos[3],
    // target[3]} del primer StgPlace (StgDataA +0x38 / +0x3C del archivo 0x171 + e; BtlStage_GetPlace, stg_a_b.c:849)
    // tal cual del archivo. Escenario sin lugar = ceros.
    static byte[] ExportarEscenariosLugar(Afs afs)
    {
        var o = new MemoryStream();
        var cuerpo = new byte[LUGAR_ESC * 24];
        ulong mascara = 0;
        for (int e = 0; e < LUGAR_ESC; e++)
        {
            var d = afs.Leer(0x171 + e);
            long data = U32(d, 8) / 4 * 4;
            if (data + 0x40 > d.Length) continue;
            long cnt = U32(d, (int)data + 0x38), p = data + U32(d, (int)data + 0x3C);
            if (cnt == 0 || p + 0x20 > d.Length) continue;
            mascara |= 1ul << e;
            Buffer.BlockCopy(d, (int)p, cuerpo, e * 24, 12);
            Buffer.BlockCopy(d, (int)p + 0x10, cuerpo, e * 24 + 12, 12);
        }
        o.Write(Encoding.ASCII.GetBytes("ESLG"), 0, 4);
        foreach (uint w in new uint[] { 1, LUGAR_ESC, (uint)(mascara & 0xFFFFFFFF), (uint)(mascara >> 32) })
            o.Write(BitConverter.GetBytes(w), 0, 4);
        o.Write(cuerpo, 0, cuerpo.Length);
        return o.ToArray();
    }

    // ------------------------------------------------------------------ export_psp_inicio.py
    // Posiciones iniciales del combate (BtlStage_GetStartPlace, src/battle/stg_a_b.c:812): los dos primeros StgPlace de
    // StgDataA +0x28 / +0x2C de cada escenario. "ESIN", versión 1, 36, máscara baja y alta; 36 x 2 x {pos[3], target[3]}.
    static byte[] ExportarEscenariosInicio(Afs afs)
    {
        var cuerpo = new byte[LUGAR_ESC * 48];
        ulong mascara = 0;
        for (int e = 0; e < LUGAR_ESC; e++)
        {
            var d = afs.Leer(0x171 + e);
            long data = U32(d, 8) / 4 * 4;
            if (data + 0x40 > d.Length) continue;
            long cnt = U32(d, (int)data + 0x28), p = data + U32(d, (int)data + 0x2C);
            if (cnt < 2 || p + 0x40 > d.Length) continue;
            mascara |= 1ul << e;
            for (int k = 0; k < 4; k++) Buffer.BlockCopy(d, (int)p + k * 0x10, cuerpo, e * 48 + k * 12, 12);
        }
        var o = new MemoryStream();
        o.Write(Encoding.ASCII.GetBytes("ESIN"), 0, 4);
        foreach (uint w in new uint[] { 1, LUGAR_ESC, (uint)(mascara & 0xFFFFFFFF), (uint)(mascara >> 32) })
            o.Write(BitConverter.GetBytes(w), 0, 4);
        o.Write(cuerpo, 0, cuerpo.Length);
        return o.ToArray();
    }

    // ------------------------------------------------------------------ export_psp_cadenas.py
    // Movimiento secundario (pelo, tela) y límites de la cabeza: entrada 0x17 del modelo de cada forma, y el viento de
    // cada escenario (StgData + 0x24). "CADN", versión 1, 161, 0x358; 35 x f32[4]; 161 x 0x358 bytes.
    static byte[] ExportarCadenas(Afs afs)
    {
        const int N = 161, TAM = 0x358, ESC = 35;
        var o = new byte[16 + ESC * 16 + N * TAM];
        Buffer.BlockCopy(Encoding.ASCII.GetBytes("CADN"), 0, o, 0, 4);
        Buffer.BlockCopy(new int[] { 1, N, TAM }, 0, o, 4, 12);
        for (int e = 0; e < ESC; e++)
        {
            var d = afs.Leer(0x171 + e);
            int data = (int)(U32(d, 8) / 4 * 4);
            if (U32(d, data + 0x20) != 0) Buffer.BlockCopy(d, data + (int)U32(d, data + 0x24), o, 16 + e * 16, 16);
        }
        for (int c = 0; c < N; c++)
        {
            var d = afs.Leer(0x590 + c * 10);
            int a = (int)U32(d, 4 * 0x17), b = (int)U32(d, 4 * 0x18);
            Buffer.BlockCopy(d, a, o, 16 + ESC * 16 + c * TAM, Math.Min(TAM, b - a));
        }
        return o;
    }

    // ------------------------------------------------------------------ export_psp_clase_modelo.py
    // clases_modelo.bin "CLMD" v1: {'CLMD', 1, 170, 0} y un u32 por personaje (chara 0..169): flags de la cabecera "pmdl"
    // del modelo (miembro 2 del archivo 0x590 + chara * 10, +0x0C) & 0x70000, las clases de partes que lee
    // BtlObj_IsNodeShown (src/battle/bobj_a.c:2683); 0 sin modelo.
    const int CLASE_PERSONAJES = 170;
    static byte[] ExportarClasesModelo(Afs afs)
    {
        var o = new MemoryStream();
        o.Write(Encoding.ASCII.GetBytes("CLMD"), 0, 4);
        foreach (uint w in new uint[] { 1, CLASE_PERSONAJES, 0 }) o.Write(BitConverter.GetBytes(w), 0, 4);
        for (int c = 0; c < CLASE_PERSONAJES; c++)
        {
            var d = afs.Leer(0x590 + c * 10);
            uint f = 0;
            if (d.Length > 64)
            {
                var ms = Miembros(d);
                if (ms.Length > 2 && ms[2].Length >= 16 && Encoding.ASCII.GetString(ms[2], 0, 4) == "pmdl")
                    f = (uint)U32(ms[2], 0x0C) & 0x70000;
            }
            o.Write(BitConverter.GetBytes(f), 0, 4);
        }
        return o.ToArray();
    }

    // ------------------------------------------------------------------ export_psp_pared.py
    // Pared de mosaico del límite del escenario (EftBoundMgr_Init, src/battle/eft_g.c:1430): del paquete del
    // escenario (archivo 0x171 + escenario) la entrada 21 (texturas, como paquete BT3T), la 22 (color, 4 x f32) y la
    // 23 (EftBoundParam, 60 bytes). "PARD", versión 1, 0, 0; parámetros en +16; color en +80; BT3T en +96.
    // null si el escenario no tiene pared (4 y 27).
    static byte[] ExportarPared(Afs afs, int esc)
    {
        var d = afs.Leer(0x171 + esc);
        if (d.Length < 4 * 24) return null;
        byte[] tex = EntradaComun(d, 21), color = EntradaComun(d, 22), prm = EntradaComun(d, 23);
        if (tex.Length < 16 || color.Length < 16 || prm.Length < 60 || U32(tex, 0) == 0) return null;
        var o = new MemoryStream();
        o.Write(Encoding.ASCII.GetBytes("PARD"), 0, 4);
        foreach (uint w in new uint[] { 1, 0, 0 }) o.Write(BitConverter.GetBytes(w), 0, 4);
        o.Write(prm, 0, 60);
        o.Write(new byte[4], 0, 4);
        o.Write(color, 0, 16);
        var b = PaqueteBT3T(tex);
        o.Write(b, 0, b.Length);
        return o.ToArray();
    }

    // ------------------------------------------------------------------ export_psp_rayos.py
    // Textura de las ráfagas de rayos (EftRay): archivo común 3, entrada 10. Ver export_psp_rayos.py.
    static byte[] ExportarRayos(Afs afs)
    {
        return PaqueteBT3T(EntradaComun(afs.Leer(3), 10));
    }

    // ------------------------------------------------------------------ export_psp_combate_fx.py
    // combate_fx.bin: texturas de las líneas de velocidad (común 3, entrada 0x237) y del polvo de suelo (entrada 0xB)
    // y los dos colores de luz de cada escenario (archivo 0x171 + escenario, entrada 2, +0x78 / +0x7C). Mismo formato
    // y mismos bytes que el script.
    static byte[] ExportarCombateFx(Afs afs)
    {
        const int N = 35;
        var tabla = new byte[N * 8];
        for (int e = 0; e < N; e++)
        {
            for (int k = 0; k < 7; k++) tabla[e * 8 + k] = 0x80;
            var d = afs.Leer(0x171 + e);
            long b = U32(d, 8) / 4 * 4;
            if (b + 0x80 > d.Length) continue;
            long n = U32(d, (int)b + 0x78), o2 = b + U32(d, (int)b + 0x7C);
            if (n > 0 && n < 0x80000000L && o2 + 8 <= d.Length) Buffer.BlockCopy(d, (int)o2, tabla, e * 8, 8);
        }
        var c3 = afs.Leer(3);
        byte[] lineas = PaqueteBT3T(EntradaComun(c3, 0x237)), polvo = PaqueteBT3T(EntradaComun(c3, 0xB));
        int largo = (lineas.Length + 15) & ~15, ini = (32 + tabla.Length + 15) & ~15;
        var o = new MemoryStream();
        o.Write(Encoding.ASCII.GetBytes("BTFX"), 0, 4);
        foreach (int w in new int[] { 1, N, 0, ini, largo, ini + largo, polvo.Length })
            o.Write(BitConverter.GetBytes(w), 0, 4);
        o.Write(tabla, 0, tabla.Length);
        o.Write(new byte[ini - 32 - tabla.Length], 0, ini - 32 - tabla.Length);
        o.Write(lineas, 0, lineas.Length);
        o.Write(new byte[largo - lineas.Length], 0, largo - lineas.Length);
        o.Write(polvo, 0, polvo.Length);
        return o.ToArray();
    }

    // ------------------------------------------------------------------ export_psp_ataques.py
    // Tabla de ataques del roster: común 2 (id 2), palabra 7 de la cabecera (gBtlChars->tbl[3] = roster + 0x2C),
    // los 62 registros de 0x18 bytes de las acciones 0x70..0xAD.
    static byte[] ExportarAtaques(Afs afs)
    {
        var c2 = afs.Leer(2);
        int b = (int)U32(c2, 4 * 7);
        var o = new byte[(0xAE - 0x70) * 0x18];
        Buffer.BlockCopy(c2, b, o, 0, Math.Max(0, Math.Min(o.Length, c2.Length - b)));
        return o;
    }

    // ------------------------------------------------------------------ export_psp_animflags.py
    // Flags de animación: común 2 (id 2), palabra 3 de la cabecera, las 0x19E palabras que lee BtlAnim_GetFlags.
    static byte[] ExportarAnimFlags(Afs afs)
    {
        var c2 = afs.Leer(2);
        int b = (int)U32(c2, 4 * 3);
        var o = new byte[0x19E * 4];
        Buffer.BlockCopy(c2, b, o, 0, Math.Max(0, Math.Min(o.Length, c2.Length - b)));
        return o;
    }

    // ------------------------------------------------------------------ export_psp_comun.py
    // Tabla común de cortes de cámara: común 2 (id 2), palabra 5 de la cabecera, 40 ChrCamCutDef de 0x24 tal cual.
    static byte[] ExportarComunCortes(Afs afs)
    {
        var c2 = afs.Leer(2);
        int b = (int)U32(c2, 4 * 5);
        var o = new byte[40 * 0x24];
        Buffer.BlockCopy(c2, b, o, 0, Math.Max(0, Math.Min(o.Length, c2.Length - b)));
        return o;
    }

    // ------------------------------------------------------------------ export_psp_interfaz.py
    // Paleta de n colores en `at` (CSM1 deshecho para 256); alfa del PS2 (0x80 = opaco) a 0..255 como min(255, a * 2).
    static byte[] PaletaPsp(byte[] d, int at, int n)
    {
        var o = new byte[n * 4];
        for (int i = 0; i < n; i++)
        {
            int j = n == 256 ? ((i & 0xE7) | ((i & 8) << 1) | ((i & 16) >> 1)) : i;
            o[i * 4] = d[at + j * 4]; o[i * 4 + 1] = d[at + j * 4 + 1]; o[i * 4 + 2] = d[at + j * 4 + 2];
            o[i * 4 + 3] = (byte)Math.Min(255, d[at + j * 4 + 3] * 2);
        }
        return o;
    }

    static void EscribirA16(MemoryStream m, byte[] b) { m.Write(b, 0, b.Length); int p = (-b.Length) & 15; m.Write(new byte[p], 0, p); }

    // Mipmaps de una textura de paleta para el GE (= Scripts/extraccion/mipmaps_psp.py, mismos bytes; regla en su
    // cabecera). idx: un índice por texel, filas seguidas. Devuelve los niveles 1..n (un índice por texel).
    static bool MipReordenable(int w, int h, int bits)
    {
        int fila = w * bits / 8;
        return w >= 8 && h >= 8 && fila % 16 == 0 && h % 8 == 0 && fila <= 512;
    }

    static List<byte[]> MipmapsPsp(byte[] idx, int w, int h, int bits, byte[] pal)
    {
        var out_ = new List<byte[]>();
        if (!MipReordenable(w, h, bits)) return out_;
        int nc = pal.Length / 4;
        byte[] act = idx;
        while (out_.Count < 7 && MipReordenable(w >> 1, h >> 1, bits))
        {
            int w2 = w >> 1, h2 = h >> 1;
            var sig = new byte[w2 * h2];
            for (int y = 0; y < h2; y++)
                for (int x = 0; x < w2; x++)
                {
                    int i00 = act[(2 * y) * w + 2 * x], i01 = act[(2 * y) * w + 2 * x + 1];
                    int i10 = act[(2 * y + 1) * w + 2 * x], i11 = act[(2 * y + 1) * w + 2 * x + 1];
                    var prom = new int[4];
                    for (int c = 0; c < 4; c++)
                        prom[c] = (pal[i00 * 4 + c] + pal[i01 * 4 + c] + pal[i10 * 4 + c] + pal[i11 * 4 + c] + 2) >> 2;
                    long mejor = long.MaxValue; int elegido = 0;
                    for (int k = 0; k < nc; k++)
                    {
                        long d = 0;
                        for (int c = 0; c < 4; c++) { long e = prom[c] - pal[k * 4 + c]; d += e * e; }
                        if (d < mejor) { mejor = d; elegido = k; }
                    }
                    sig[y * w2 + x] = (byte)elegido;
                }
            out_.Add(sig);
            act = sig; w = w2; h = h2;
        }
        return out_;
    }

    // Paquete de texturas del juego -> "BT3T" (formato en la cabecera de export_psp_interfaz.py).
    static byte[] PaqueteBT3T(byte[] d)
    {
        int n = (int)U32(d, 0), table = (int)U32(d, 4) * 4, bas = 16 + n * 16, colPrev = 0;
        var ent = new MemoryStream(); var datos = new MemoryStream();
        var bw = new BinaryWriter(ent);
        for (int i = 0; i < n; i++)
        {
            int e = table + i * 64;
            uint pix = U32(d, e), pal = U32(d, e + 4);
            int w = 0, h = 0, bits = 0, col = 0, pixOff = 0, palOff = 0, marca = 0;
            var t = pix != 0 ? DecodificarTextura(d, i) : null;
            if (t != null)
            {
                w = t.W; h = t.H; bits = t.Psm == 19 ? 8 : 4; col = bits == 8 ? 256 : 16; colPrev = col;
                byte[] px;
                if (bits == 8) px = t.Idx;
                else { px = new byte[t.Idx.Length / 2]; for (int k = 0; k < px.Length; k++) px[k] = (byte)(t.Idx[2 * k] | (t.Idx[2 * k + 1] << 4)); }
                // filas de menos de 16 bytes rellenadas a 16 y marca 2 (export_psp_interfaz.filas16: el GE lee las
                // filas de una textura de 16 en 16 bytes como mínimo; texpack.rs FILA16)
                int fila = w * bits / 8;
                if (fila > 0 && fila < 16)
                {
                    var p16 = new byte[16 * h];
                    for (int y = 0; y < h; y++) Array.Copy(px, y * fila, p16, y * 16, fila);
                    px = p16; marca = 2;
                }
                pixOff = bas + (int)datos.Length; EscribirA16(datos, px);
                palOff = bas + (int)datos.Length; EscribirA16(datos, PaletaPsp(d, (int)pal * 4 + 96, col));
            }
            else if (pal != 0 && colPrev != 0)
            {
                col = colPrev;
                palOff = bas + (int)datos.Length; EscribirA16(datos, PaletaPsp(d, (int)pal * 4 + 96, col));
            }
            bw.Write((ushort)w); bw.Write((ushort)h); bw.Write((byte)bits); bw.Write((byte)marca); bw.Write((ushort)col);
            bw.Write((uint)pixOff); bw.Write((uint)palOff);
        }
        var o = new MemoryStream();
        o.Write(Encoding.ASCII.GetBytes("BT3T"), 0, 4);
        var hw = new BinaryWriter(o); hw.Write(1u); hw.Write((uint)n); hw.Write(0u);
        var eb = ent.ToArray(); o.Write(eb, 0, eb.Length);
        var db = datos.ToArray(); o.Write(db, 0, db.Length);
        return o.ToArray();
    }

    // Entrada k de un archivo común (BtlScene_GetCommonEntry): de la palabra k a la k + 1, redondeadas a 4.
    static byte[] EntradaComun(byte[] d, int k)
    {
        int ini = (int)(U32(d, 4 * k) >> 2 << 2), fin = (int)(U32(d, 4 * (k + 1)) >> 2 << 2);
        return Sub(d, ini, fin - ini);
    }

    // Hoja de sprites 0 del archivo de HUD (id 6, Hud_Init): de la palabra 1 a la 2 de su cabecera.
    static byte[] ExportarHudTex(Afs afs) { return PaqueteBT3T(EntradaComun(afs.Leer(6), 1)); }
    // Hoja de la parte de combo: palabra 5 de la cabecera del HUD (gHud->res[2], HudCombo_Init).
    // Hoja de la parte de avisos (anuncios a pantalla completa): palabra 4 de la cabecera del HUD (gHud->res[1],
    // HudNotice_Init). export_psp_hud_aviso.py.
    static byte[] ExportarHudAvisoTex(Afs afs) { return PaqueteBT3T(EntradaComun(afs.Leer(6), 4)); }
    static byte[] ExportarHudComboTex(Afs afs) { return PaqueteBT3T(EntradaComun(afs.Leer(6), 5)); }
    // Llamas del aura: común 3, entrada 3 (EftAuraMgr_Init). Parámetros del aura: común 3, entrada 1, tal cual.
    static byte[] ExportarAuraTex(Afs afs) { return PaqueteBT3T(EntradaComun(afs.Leer(3), 3)); }
    static byte[] ExportarAuraPrm(Afs afs) { return EntradaComun(afs.Leer(3), 1); }

    // ------------------------------------------------------------------ export_psp_cielo.py
    // El cielo de un escenario (cúpula = grupo 0, fondo lejano = grupo 1, franja = materiales del grupo 2 con una textura
    // del grupo 0): mallas "BT3C" (e<NN>_cielo.bin) y texturas "BT3T" (e<NN>_cielo_tex.bin; la de 1024 de ancho partida en
    // mitades de 512). Formatos y fuentes en la cabecera de export_psp_cielo.py. Los cálculos van en double y se
    // redondean a float al escribir, como en Python.
    static List<double[][]> LotesCadenaCielo(byte[] m, int c0, out List<int> prims)
    {
        var lotes = new List<double[][]>(); prims = new List<int>();
        int o = c0, cab = -1;
        while (true)
        {
            uint tag = U32(m, o);
            int qwc = (int)(tag & 0xFFFF), tid = (int)((tag >> 28) & 7);
            int p = o + 8, fin = o + 16 + qwc * 16;
            while (p < fin)
            {
                uint code = U32(m, p);
                int cmd = (int)((code >> 24) & 0x7F), num = (int)((code >> 16) & 0xFF), imm = (int)(code & 0xFFFF);
                if ((cmd & 0x60) == 0x60)
                {
                    int vn = (cmd >> 2) & 3, vl = cmd & 3, n = num != 0 ? num : 256;
                    int tam = ((32 >> vl) * (vn + 1) * n + 31) / 32 * 4;
                    if (cmd != 0x6C) throw new Exception("cielo: UNPACK que no es V4-32");
                    int dat = p + 4;
                    if (n == 3 && (imm & 0x3FF) == 0) cab = dat;
                    else if ((imm & 0x3FF) == 3 && cab >= 0)
                    {
                        int nloop = (int)(U32(m, cab + 32) & 0x7FFF), prim = (int)((U32(m, cab + 36) >> 15) & 7);
                        if (nloop * 3 != n) throw new Exception("cielo: NLOOP no cuadra");
                        var vs = new double[nloop][];
                        for (int i = 0; i < nloop; i++)
                        {
                            vs[i] = new double[10];
                            for (int k = 0; k < 10; k++) vs[i][k] = F32(U32(m, dat + i * 48 + k * 4));
                        }
                        lotes.Add(vs); prims.Add(prim);
                        cab = -1;
                    }
                    p += 4 + tam;
                }
                else if (cmd == 0x50 || cmd == 0x51) p += 4 + (imm != 0 ? imm : 65536) * 16;
                else if (cmd == 0x20) p += 8;
                else if (cmd == 0x30 || cmd == 0x31) p += 20;
                else p += 4;
            }
            o = fin;
            if (tid != 1) return lotes;
        }
    }

    static List<int[]> TriangulosCielo(int prim, int n)
    {
        var t = new List<int[]>();
        if (prim == 3) for (int i = 0; i < n - 2; i += 3) t.Add(new[] { i, i + 1, i + 2 });
        else if (prim == 4) for (int i = 0; i < n - 2; i++) t.Add(i % 2 == 0 ? new[] { i, i + 1, i + 2 } : new[] { i + 1, i, i + 2 });
        else if (prim == 5) for (int i = 1; i < n - 1; i++) t.Add(new[] { 0, i, i + 1 });
        else throw new Exception("cielo: primitiva " + prim);
        return t;
    }

    // (x, y, z, r, g, b, a, s, t) con w dividida
    static double[] VertCielo(double[] v)
    {
        double x = v[0], y = v[1], z = v[2], w = v[3];
        if (w != 0.0 && w != 1.0) { x = x / w; y = y / w; z = z / w; }
        return new[] { x, y, z, v[4], v[5], v[6], v[7], v[8], v[9] };
    }

    static void CortarCielo(List<double[]> poli, double k, List<double[]> a, List<double[]> b)
    {
        for (int i = 0; i < poli.Count; i++)
        {
            double[] p = poli[i], q = poli[(i + 1) % poli.Count];
            double dp = p[7] - k, dq = q[7] - k;
            (dp < 0 ? a : b).Add(p);
            if ((dp < 0) != (dq < 0))
            {
                double t = dp / (dp - dq);
                var mm = new double[9];
                for (int j = 0; j < 9; j++) mm[j] = p[j] + (q[j] - p[j]) * t;
                mm[7] = k;
                a.Add(mm); b.Add((double[])mm.Clone());
            }
        }
    }

    // subdividir de export_psp_cielo.py: parte por el punto medio el lado de mayor ángulo (visto desde el origen del
    // escenario) mientras alguno pase de 20 grados, para que el GE dibuje el cielo sin recorte en la CPU (no es del juego)
    const double COS_MAX_CIELO = 0.9396926207859084;

    static void SubdividirCielo(double[][] tri, List<double[]> outV)
    {
        int peor = -1; double cmin = COS_MAX_CIELO;
        for (int i = 0; i < 3; i++)
        {
            double[] a = tri[i], b = tri[(i + 1) % 3];
            double la = a[0] * a[0] + a[1] * a[1] + a[2] * a[2];
            double lb = b[0] * b[0] + b[1] * b[1] + b[2] * b[2];
            if (la == 0.0 || lb == 0.0) continue;
            double c = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) / Math.Sqrt(la * lb);
            if (c < cmin) { peor = i; cmin = c; }
        }
        if (peor < 0) { outV.Add(tri[0]); outV.Add(tri[1]); outV.Add(tri[2]); return; }
        double[] pa = tri[peor], pb = tri[(peor + 1) % 3], pc = tri[(peor + 2) % 3];
        var m = new double[pa.Length];
        for (int j = 0; j < pa.Length; j++) m[j] = (pa[j] + pb[j]) * 0.5;
        SubdividirCielo(new[] { pa, m, pc }, outV);
        SubdividirCielo(new[] { m, pb, pc }, outV);
    }

    static List<double[]> SubdivididoCielo(double[][] tri)
    {
        var l = new List<double[]>();
        SubdividirCielo(tri, l);
        return l;
    }

    static void VerticePsp(BinaryWriter w, double[] v, double u, double vv)
    {
        uint col = 0;
        for (int c = 0; c < 4; c++) col |= (uint)Math.Min(255, (int)Math.Floor(v[3 + c] * 255.0 / 128.0 + 0.5)) << (8 * c);
        w.Write((float)u); w.Write((float)vv); w.Write(col);
        w.Write((float)(v[0] * 0.1)); w.Write((float)(-v[1] * 0.1)); w.Write((float)(-v[2] * 0.1));
    }

    // ------------------------------------------------------------------ terreno del escenario (export_psp_mapa.py)
    // dos niveles de detalle en árbol (formato y reglas en la cabecera de export_psp_mapa.py); unidades del juego
    const double L1_MAPA = 80.0, L2_MAPA = 320.0, RC_MAPA = 800.0;
    static readonly double[] TESELA_MAPA = { 320.0, 1280.0 }; // LOD 0, LOD 1
    const double SUB0_MAPA = 80.0; // lotes del LOD 0 por cuadrados de 8 m
    // en metros (escenario.rs: K_LADO, C_LADO)
    const double RC_M_MAPA = 80.0, K_LADO_MAPA = 2.0, C_LADO_MAPA = 1.0;

    static double Lim2Mapa(double[] a, double[] b)
    {
        double ra = Math.Sqrt(a[0] * a[0] + a[2] * a[2]);
        double rb = Math.Sqrt(b[0] * b[0] + b[2] * b[2]);
        return Math.Max(L2_MAPA, (Math.Min(ra, rb) - RC_MAPA) / 3.5);
    }

    static void SubdividirMapa(double[][] tri, Func<double[], double[], double> lim, List<double[][]> outT)
    {
        int peor = -1; double qmax = 1.0;
        for (int i = 0; i < 3; i++)
        {
            double[] a = tri[i], b = tri[(i + 1) % 3];
            double dx = a[0] - b[0], dy = a[1] - b[1], dz = a[2] - b[2];
            double q = Math.Sqrt(dx * dx + dy * dy + dz * dz) / lim(a, b);
            if (q > qmax) { peor = i; qmax = q; }
        }
        if (peor < 0) { outT.Add(tri); return; }
        double[] pa = tri[peor], pb = tri[(peor + 1) % 3], pc = tri[(peor + 2) % 3];
        var m = new double[9];
        for (int j = 0; j < 9; j++) m[j] = (pa[j] + pb[j]) * 0.5;
        SubdividirMapa(new[] { pa, m, pc }, lim, outT);
        SubdividirMapa(new[] { m, pb, pc }, lim, outT);
    }

    static byte[] VerticeMapa(double[] v)
    {
        uint col = 0;
        for (int c = 0; c < 3; c++) col |= (uint)Math.Min(255, (int)Math.Floor(v[3 + c] + 0.5)) << (8 * c);
        col |= (uint)Math.Min(255, (int)Math.Floor(v[6] * 255.0 / 128.0 + 0.5)) << 24;
        var ms = new MemoryStream(24); var w = new BinaryWriter(ms);
        w.Write((float)v[7]); w.Write((float)v[8]); w.Write(col);
        w.Write((float)(v[0] * 0.1)); w.Write((float)(-v[1] * 0.1)); w.Write((float)(-v[2] * 0.1));
        w.Flush();
        return ms.ToArray();
    }

    /// ¿Lo dibuja bien el GE esté donde esté la cámara (a menos de RC_M del centro)? (segura de export_psp_mapa.py)
    static bool SeguraMapa(double[][] tr)
    {
        double lado = 0.0, rmin = double.MaxValue;
        for (int i = 0; i < 3; i++)
        {
            double[] a = tr[i], b = tr[(i + 1) % 3];
            double dx = a[0] - b[0], dy = a[1] - b[1], dz = a[2] - b[2];
            lado = Math.Max(lado, Math.Sqrt(dx * dx + dy * dy + dz * dz));
            rmin = Math.Min(rmin, Math.Sqrt(a[0] * a[0] + a[2] * a[2]));
        }
        lado *= 0.1;
        return rmin * 0.1 - lado - RC_M_MAPA > K_LADO_MAPA * lado + C_LADO_MAPA;
    }

    class PiezaMapa { public int G, T; public double[][] Tri; }

    class TeselaMapa
    {
        public int Nivel; public List<PiezaMapa> Piezas;
        public List<Tuple<int, int, List<byte[]>, List<int>, float, float[]>> Lotes = new List<Tuple<int, int, List<byte[]>, List<int>, float, float[]>>();
        public float[] C = new float[3]; public float R, Lado, Prueba, Error = 0f;
        public List<TeselaMapa> Hijas = new List<TeselaMapa>();
    }

    static List<Tuple<Tuple<int, int>, List<PiezaMapa>>> AgruparMapa(List<PiezaMapa> piezas, double lado)
    {
        var d = new Dictionary<Tuple<int, int>, List<PiezaMapa>>();
        foreach (var p in piezas)
        {
            double cx = (p.Tri[0][0] + p.Tri[1][0] + p.Tri[2][0]) / 3.0;
            double cz = (p.Tri[0][2] + p.Tri[1][2] + p.Tri[2][2]) / 3.0;
            var k = Tuple.Create((int)Math.Floor(cz / lado), (int)Math.Floor(cx / lado));
            List<PiezaMapa> l;
            if (!d.TryGetValue(k, out l)) { l = new List<PiezaMapa>(); d[k] = l; }
            l.Add(p);
        }
        var claves = d.Keys.ToList();
        claves.Sort((a, b) => a.Item1 != b.Item1 ? a.Item1.CompareTo(b.Item1) : a.Item2.CompareTo(b.Item2));
        return claves.Select(k => Tuple.Create(k, d[k])).ToList();
    }

    /// centro (punto medio de la caja, en f32) y radio (+ 0.01, en f32): {x, y, z, r} (esfera de export_psp_mapa.py)
    static float[] EsferaMapa(List<double[]> pts)
    {
        var cen = new double[3];
        for (int a = 0; a < 3; a++)
        {
            double lo = pts.Min(p => p[a]), hi = pts.Max(p => p[a]);
            cen[a] = (double)(float)((lo + hi) * 0.5);
        }
        double r = 0.0;
        foreach (var p in pts)
        {
            double dx = p[0] - cen[0], dy = p[1] - cen[1], dz = p[2] - cen[2];
            r = Math.Max(r, Math.Sqrt(dx * dx + dy * dy + dz * dz));
        }
        return new[] { (float)cen[0], (float)cen[1], (float)cen[2], (float)(r + 0.01) };
    }

    static TeselaMapa HacerTeselaMapa(List<PiezaMapa> piezas, int nivel, Dictionary<int, int> entrada)
    {
        var te = new TeselaMapa { Nivel = nivel, Piezas = piezas };
        // clave (grupo, cuadrado z, cuadrado x de 8 m en el LOD 0, textura)
        var bolsas = new Dictionary<Tuple<int, int, int, int>, List<double[][]>>();
        foreach (var p in piezas)
        {
            int sz = 0, sx = 0;
            if (nivel == 0)
            {
                double cx = (p.Tri[0][0] + p.Tri[1][0] + p.Tri[2][0]) / 3.0;
                double cz = (p.Tri[0][2] + p.Tri[1][2] + p.Tri[2][2]) / 3.0;
                sz = (int)Math.Floor(cz / SUB0_MAPA); sx = (int)Math.Floor(cx / SUB0_MAPA);
            }
            var k = Tuple.Create(p.G, sz, sx, p.T);
            List<double[][]> l;
            if (!bolsas.TryGetValue(k, out l)) { l = new List<double[][]>(); bolsas[k] = l; }
            l.Add(p.Tri);
        }
        var claves = bolsas.Keys.ToList();
        claves.Sort((a, b) => a.Item1 != b.Item1 ? a.Item1.CompareTo(b.Item1) : a.Item2 != b.Item2 ? a.Item2.CompareTo(b.Item2)
            : a.Item3 != b.Item3 ? a.Item3.CompareTo(b.Item3) : a.Item4.CompareTo(b.Item4));
        var pts = new List<double[]>();
        double ladoT = 0.0;
        foreach (var clave in claves)
        {
            var vbytes = new List<byte[]>(); var mapa = new Dictionary<string, int>(); var idx = new List<int>();
            double ladoLote = 0.0;
            foreach (var tr in bolsas[clave])
            {
                var ps = new double[3][];
                for (int a = 0; a < 3; a++)
                {
                    var b = VerticeMapa(tr[a]);
                    string kb = Convert.ToBase64String(b);
                    int n;
                    if (!mapa.TryGetValue(kb, out n)) { n = vbytes.Count; mapa[kb] = n; vbytes.Add(b); }
                    idx.Add(n);
                    ps[a] = new double[] { BitConverter.ToSingle(b, 12), BitConverter.ToSingle(b, 16), BitConverter.ToSingle(b, 20) };
                }
                for (int a = 0; a < 3; a++)
                {
                    double[] p = ps[a], q = ps[(a + 1) % 3];
                    double dx = p[0] - q[0], dy = p[1] - q[1], dz = p[2] - q[2];
                    double lado = Math.Sqrt(dx * dx + dy * dy + dz * dz);
                    if (lado > ladoLote) ladoLote = lado;
                }
            }
            if (vbytes.Count > 65535) throw new Exception("mapa: lote con demasiados vértices");
            var ptsLote = new List<double[]>();
            foreach (var b in vbytes)
                ptsLote.Add(new double[] { BitConverter.ToSingle(b, 12), BitConverter.ToSingle(b, 16), BitConverter.ToSingle(b, 20) });
            pts.AddRange(ptsLote);
            ladoT = Math.Max(ladoT, ladoLote);
            te.Lotes.Add(Tuple.Create(clave.Item1, entrada[clave.Item4], vbytes, idx, (float)ladoLote, EsferaMapa(ptsLote)));
        }
        var esf = EsferaMapa(pts);
        for (int a = 0; a < 3; a++) te.C[a] = esf[a];
        te.R = esf[3];
        te.Lado = (float)ladoT;
        te.Prueba = piezas.All(p => SeguraMapa(p.Tri)) ? 0.0f : (float)ladoT;
        return te;
    }

    // ---------------------------------------------- simplificación del LOD 1 (simplificar_mapa.py, mismas operaciones)
    const double EPS_AREA_SIMPL = 1e-6;
    const double TOL_BORDE_SIMPL = 0.1;
    // error por raíz (presupuesto de export_psp_mapa.py)
    const double K_PX_MAPA = 1.9209821 * 136.0, UMBRAL_PX_MAPA = 1.0, ERR_MAX_M_MAPA = 2.0;

    static double[] RestaS(double[] a, double[] b) { return new[] { a[0] - b[0], a[1] - b[1], a[2] - b[2] }; }
    static double[] CruzS(double[] a, double[] b)
    {
        return new[] { a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0] };
    }
    static double PuntoS(double[] a, double[] b) { return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]; }
    // dist2_seg de simplificar_mapa.py
    static double Dist2SegS(double[] p, double[] a, double[] b)
    {
        var ab = RestaS(b, a); var ap = RestaS(p, a);
        double l2 = PuntoS(ab, ab);
        double t = l2 == 0.0 ? 0.0 : PuntoS(ap, ab) / l2;
        if (t < 0.0) t = 0.0;
        if (t > 1.0) t = 1.0;
        var d = new[] { ap[0] - ab[0] * t, ap[1] - ab[1] * t, ap[2] - ab[2] * t };
        return PuntoS(d, d);
    }

    static double[] CuadricaS(double[] a, double[] b, double[] c)
    {
        var n = CruzS(RestaS(b, a), RestaS(c, a));
        double ln = Math.Sqrt(PuntoS(n, n));
        if (ln == 0.0) return null;
        double nx = n[0] / ln, ny = n[1] / ln, nz = n[2] / ln;
        double d = -(nx * a[0] + ny * a[1] + nz * a[2]);
        double w = ln * 0.5;
        return new[] { w * nx * nx, w * nx * ny, w * nx * nz, w * nx * d, w * ny * ny, w * ny * nz, w * ny * d,
            w * nz * nz, w * nz * d, w * d * d };
    }

    static double EvaluarS(double[] q, double[] v)
    {
        double x = v[0], y = v[1], z = v[2];
        return q[0] * x * x + 2.0 * q[1] * x * y + 2.0 * q[2] * x * z + 2.0 * q[3] * x + q[4] * y * y
            + 2.0 * q[5] * y * z + 2.0 * q[6] * y + q[7] * z * z + 2.0 * q[8] * z + q[9];
    }

    /// distancia al cuadrado de p al triángulo abc (dist2_tri de simplificar_mapa.py)
    static double Dist2TriS(double[] p, double[] a, double[] b, double[] c)
    {
        double[] ab = RestaS(b, a), ac = RestaS(c, a), ap = RestaS(p, a), q;
        double d1 = PuntoS(ab, ap), d2 = PuntoS(ac, ap);
        if (d1 <= 0.0 && d2 <= 0.0) q = a;
        else
        {
            var bp = RestaS(p, b);
            double d3 = PuntoS(ab, bp), d4 = PuntoS(ac, bp);
            double vc = d1 * d4 - d3 * d2;
            var cp = RestaS(p, c);
            double d5 = PuntoS(ab, cp), d6 = PuntoS(ac, cp);
            double vb = d5 * d2 - d1 * d6;
            double va = d3 * d6 - d5 * d4;
            if (d3 >= 0.0 && d4 <= d3) q = b;
            else if (vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0)
            {
                double v = d1 / (d1 - d3);
                q = new[] { a[0] + ab[0] * v, a[1] + ab[1] * v, a[2] + ab[2] * v };
            }
            else if (d6 >= 0.0 && d5 <= d6) q = c;
            else if (vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0)
            {
                double w = d2 / (d2 - d6);
                q = new[] { a[0] + ac[0] * w, a[1] + ac[1] * w, a[2] + ac[2] * w };
            }
            else if (va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0)
            {
                double w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
                q = new[] { b[0] + (c[0] - b[0]) * w, b[1] + (c[1] - b[1]) * w, b[2] + (c[2] - b[2]) * w };
            }
            else
            {
                double s = va + vb + vc;
                if (s == 0.0) return double.PositiveInfinity;
                double v = vb / s, w = vc / s;
                q = new[] { a[0] + ab[0] * v + ac[0] * w, a[1] + ab[1] * v + ac[1] * w, a[2] + ab[2] * v + ac[2] * w };
            }
        }
        var dd = RestaS(p, q);
        return PuntoS(dd, dd);
    }

    static int CmpDoubles(double[] a, double[] b, int ini, int n)
    {
        for (int i = ini; i < ini + n; i++) { int c = a[i].CompareTo(b[i]); if (c != 0) return c; }
        return 0;
    }

    /// candidato de colapso: (coste, a, b, versión de a, de b), orden total como la tupla de Python
    class CandS : IComparable<CandS>
    {
        public double Coste; public int A, B, VA, VB;
        public int CompareTo(CandS o)
        {
            int c = Coste.CompareTo(o.Coste); if (c != 0) return c;
            c = A.CompareTo(o.A); if (c != 0) return c;
            c = B.CompareTo(o.B); if (c != 0) return c;
            c = VA.CompareTo(o.VA); if (c != 0) return c;
            return VB.CompareTo(o.VB);
        }
    }

    /// montículo mínimo (las entradas iguales son intercambiables: el orden entre ellas no cambia el resultado)
    class MonticuloS
    {
        readonly List<CandS> h = new List<CandS>();
        public int Count { get { return h.Count; } }
        public void Meter(CandS x)
        {
            h.Add(x); int i = h.Count - 1;
            while (i > 0) { int p = (i - 1) / 2; if (h[p].CompareTo(h[i]) <= 0) break; var t = h[p]; h[p] = h[i]; h[i] = t; i = p; }
        }
        public CandS Sacar()
        {
            var r = h[0]; var u = h[h.Count - 1]; h.RemoveAt(h.Count - 1);
            if (h.Count > 0)
            {
                h[0] = u; int i = 0;
                while (true)
                {
                    int l = 2 * i + 1, m = i;
                    if (l < h.Count && h[l].CompareTo(h[m]) < 0) m = l;
                    if (l + 1 < h.Count && h[l + 1].CompareTo(h[m]) < 0) m = l + 1;
                    if (m == i) break;
                    var t = h[m]; h[m] = h[i]; h[i] = t; i = m;
                }
            }
            return r;
        }
    }

    class TriS { public int[] P = new int[3]; public int[] V = new int[3]; public int G, T; }

    /// simplificar de simplificar_mapa.py: vs (9 doubles), tris (i0, i1, i2, g, t) -> triángulos que quedan y error
    static List<int[]> SimplificarMapa(List<double[]> vs, List<int[]> tris, HashSet<int> bloqueados, double errMax,
        Func<double[], double[], double> lim, out double errOut)
    {
        // posiciones distintas en orden lexicográfico
        var posL = new List<double[]>();
        foreach (var t in tris) for (int j = 0; j < 3; j++) posL.Add(vs[t[j]]);
        posL.Sort((x, y) => CmpDoubles(x, y, 0, 3));
        var P = new List<double[]>();
        foreach (var x in posL) if (P.Count == 0 || CmpDoubles(P[P.Count - 1], x, 0, 3) != 0) P.Add(new[] { x[0], x[1], x[2] });
        Func<double[], int> pid = x =>
        {
            int lo = 0, hi = P.Count - 1;
            while (lo <= hi) { int mid = (lo + hi) / 2; int c = CmpDoubles(P[mid], x, 0, 3); if (c == 0) return mid; if (c < 0) lo = mid + 1; else hi = mid - 1; }
            throw new Exception("simplificar: posición perdida");
        };
        int np = P.Count;
        // triángulos canónicos
        var T = new List<TriS>();
        foreach (var t in tris)
        {
            var cp = new int[3]; for (int j = 0; j < 3; j++) cp[j] = pid(vs[t[j]]);
            if (cp[0] == cp[1] || cp[0] == cp[2] || cp[1] == cp[2]) continue;
            int k = 0; for (int j = 1; j < 3; j++) if (cp[j] < cp[k]) k = j;
            var r = new TriS { G = t[3], T = t[4] };
            for (int j = 0; j < 3; j++) { r.P[j] = cp[(k + j) % 3]; r.V[j] = t[(k + j) % 3]; }
            T.Add(r);
        }
        T.Sort((x, y) =>
        {
            for (int j = 0; j < 3; j++) { int c = x.P[j].CompareTo(y.P[j]); if (c != 0) return c; }
            int cc = x.G.CompareTo(y.G); if (cc != 0) return cc;
            cc = x.T.CompareTo(y.T); if (cc != 0) return cc;
            for (int j = 0; j < 3; j++) { cc = CmpDoubles(vs[x.V[j]], vs[y.V[j]], 3, 6); if (cc != 0) return cc; }
            return 0;
        });
        int nt = T.Count;
        var vivo = new bool[nt];
        var inc = new SortedSet<int>[np];
        for (int p = 0; p < np; p++) inc[p] = new SortedSet<int>();
        for (int i = 0; i < nt; i++) { vivo[i] = true; for (int j = 0; j < 3; j++) inc[T[i].P[j]].Add(i); }
        Func<int, int, bool> attrIgual = (x, y) => CmpDoubles(vs[x], vs[y], 3, 6) == 0;
        // cuádricas
        var Q = new double[np][];
        for (int p = 0; p < np; p++) Q[p] = new double[10];
        foreach (var r in T)
        {
            var q = CuadricaS(P[r.P[0]], P[r.P[1]], P[r.P[2]]);
            if (q == null) continue;
            for (int j = 0; j < 3; j++) { var acc = Q[r.P[j]]; for (int k = 0; k < 10; k++) acc[k] += q[k]; }
        }
        // bloqueadas
        var bloq = new bool[np];
        foreach (int i in bloqueados) bloq[pid(vs[i])] = true;
        for (int p = 0; p < np; p++)
        {
            if (bloq[p]) continue;
            var atrs = new Dictionary<long, int>();
            foreach (int i in inc[p])
            {
                var r = T[i]; long cl = ((long)r.G << 32) | (uint)r.T;
                int j = Array.IndexOf(r.P, p); int at = r.V[j];
                int prev;
                if (!atrs.TryGetValue(cl, out prev)) atrs[cl] = at;
                else if (!attrIgual(prev, at)) bloq[p] = true;
            }
            if (inc[p].Count == 0) bloq[p] = true;
        }
        var absorbidos = new List<double[]>[np];
        for (int p = 0; p < np; p++) absorbidos[p] = new List<double[]>();
        var ver = new int[np];
        double err2 = errMax * errMax;
        Func<int, SortedSet<int>> vecinos = v =>
        {
            var o = new SortedSet<int>();
            foreach (int i in inc[v]) for (int j = 0; j < 3; j++) o.Add(T[i].P[j]);
            o.Remove(v);
            return o;
        };
        var heap = new MonticuloS();
        Action<int, int> empujar = (a, b) =>
        {
            if (bloq[a]) return;
            var q = new double[10];
            for (int k = 0; k < 10; k++) q[k] = Q[a][k] + Q[b][k];
            heap.Meter(new CandS { Coste = EvaluarS(q, P[b]), A = a, B = b, VA = ver[a], VB = ver[b] });
        };
        for (int a = 0; a < np; a++) foreach (int b in vecinos(a)) empujar(a, b);

        while (heap.Count > 0)
        {
            var e = heap.Sacar();
            int a = e.A, b = e.B;
            if (e.VA != ver[a] || e.VB != ver[b] || inc[a].Count == 0 || inc[b].Count == 0) continue;
            // probar
            var ta = inc[a].ToList();
            var comunes = ta.Where(i => Array.IndexOf(T[i].P, b) >= 0).ToList();
            var otros = ta.Where(i => Array.IndexOf(T[i].P, b) < 0).ToList();
            if (comunes.Count == 0) continue;
            var atrB = new Dictionary<long, int>();
            var clases = new SortedSet<long>(ta.Select(i => ((long)T[i].G << 32) | (uint)T[i].T));
            bool vale = true;
            foreach (long cl in clases)
            {
                var vbL = comunes.Where(i => (((long)T[i].G << 32) | (uint)T[i].T) == cl)
                    .Select(i => T[i].V[Array.IndexOf(T[i].P, b)]).ToList();
                if (vbL.Count == 0 || vbL.Any(x => !attrIgual(x, vbL[0]))) { vale = false; break; }
                atrB[cl] = vbL.Min();
                var cuenta = new SortedDictionary<int, int>();
                foreach (int i in ta)
                {
                    var r = T[i];
                    if ((((long)r.G << 32) | (uint)r.T) != cl) continue;
                    foreach (int x in r.P) if (x != a) { int n; cuenta.TryGetValue(x, out n); cuenta[x] = n + 1; }
                }
                var borde = cuenta.Where(kv => kv.Value == 1).Select(kv => kv.Key).ToList();
                if (cuenta.Values.Any(n => n > 2) || (borde.Count > 0 && (borde.Count != 2 || !borde.Contains(b)))) { vale = false; break; }
            }
            if (!vale) continue;
            // borde libre de cada grupo (junta todas sus texturas): solo se desliza en línea recta (simplificar_mapa.py)
            foreach (int g in new SortedSet<int>(ta.Select(i => (int)T[i].G)))
            {
                var cuenta = new SortedDictionary<int, int>();
                foreach (int i in ta)
                {
                    if ((int)T[i].G != g) continue;
                    foreach (int x in T[i].P) if (x != a) { int n; cuenta.TryGetValue(x, out n); cuenta[x] = n + 1; }
                }
                var libre = cuenta.Where(kv => kv.Value == 1).Select(kv => kv.Key).ToList();
                if (libre.Count == 0) continue;
                if (libre.Count != 2 || !libre.Contains(b)) { vale = false; break; }
                int c = libre[1] == b ? libre[0] : libre[1];
                if (Dist2SegS(P[a], P[b], P[c]) > TOL_BORDE_SIMPL * TOL_BORDE_SIMPL) { vale = false; break; }
            }
            if (!vale) continue;
            var na = vecinos(a); var nb = vecinos(b);
            var opuestos = new SortedSet<int>();
            foreach (int i in comunes) foreach (int x in T[i].P) if (x != a && x != b) opuestos.Add(x);
            var comun = new SortedSet<int>(na); comun.IntersectWith(nb);
            if (!comun.SetEquals(opuestos)) continue;
            double[] pb = P[b];
            foreach (int i in otros)
            {
                var r = T[i];
                var viejo = new[] { P[r.P[0]], P[r.P[1]], P[r.P[2]] };
                var nuevo = new double[3][];
                for (int j = 0; j < 3; j++) nuevo[j] = r.P[j] == a ? pb : viejo[j];
                var n0 = CruzS(RestaS(viejo[1], viejo[0]), RestaS(viejo[2], viejo[0]));
                var n1 = CruzS(RestaS(nuevo[1], nuevo[0]), RestaS(nuevo[2], nuevo[0]));
                if (PuntoS(n1, n1) <= EPS_AREA_SIMPL || PuntoS(n0, n1) <= 0.0) { vale = false; break; }
            }
            if (!vale) continue;
            foreach (int x in na)
            {
                if (nb.Contains(x) || x == b) continue;
                var dd = RestaS(pb, P[x]);
                if (Math.Sqrt(PuntoS(dd, dd)) > lim(pb, P[x])) { vale = false; break; }
            }
            if (!vale) continue;
            var quitados = new HashSet<int>(comunes);
            var otrosS = new HashSet<int>(otros);
            var revisar = new List<int> { b }; foreach (int x in na) if (x != b) revisar.Add(x);
            foreach (int v in revisar)
            {
                var fan = new List<double[][]>();
                var ids = new SortedSet<int>(inc[v]); if (v == b) ids.UnionWith(otrosS);
                foreach (int i in ids)
                {
                    if (quitados.Contains(i)) continue;
                    var r = T[i];
                    fan.Add(new[] { r.P[0] == a ? pb : P[r.P[0]], r.P[1] == a ? pb : P[r.P[1]], r.P[2] == a ? pb : P[r.P[2]] });
                }
                var pts = new List<double[]>(absorbidos[v]);
                if (v == b) { pts.AddRange(absorbidos[a]); pts.Add(P[a]); }
                foreach (var pt in pts)
                    if (!fan.Any(f => Dist2TriS(pt, f[0], f[1], f[2]) <= err2)) { vale = false; break; }
                if (!vale) break;
            }
            if (!vale) continue;
            // aplicar
            foreach (int i in comunes)
            {
                vivo[i] = false;
                foreach (int x in T[i].P) inc[x].Remove(i);
            }
            foreach (int i in otros)
            {
                var r = T[i];
                int j = Array.IndexOf(r.P, a);
                r.P[j] = b;
                r.V[j] = atrB[((long)r.G << 32) | (uint)r.T];
                inc[a].Remove(i);
                inc[b].Add(i);
            }
            absorbidos[b].AddRange(absorbidos[a]); absorbidos[b].Add(P[a]);
            absorbidos[a] = new List<double[]>();
            var qn = new double[10];
            for (int k = 0; k < 10; k++) qn[k] = Q[a][k] + Q[b][k];
            Q[b] = qn;
            var afectados = new SortedSet<int>(na); afectados.Add(b); afectados.Remove(a);
            ver[a]++;
            foreach (int v in afectados) ver[v]++;
            foreach (int v in afectados)
                foreach (int x in vecinos(v)) { empujar(v, x); empujar(x, v); }
        }
        // error final
        double err = 0.0;
        for (int v = 0; v < np; v++)
        {
            if (absorbidos[v].Count == 0) continue;
            var fan = inc[v].Select(i => new[] { P[T[i].P[0]], P[T[i].P[1]], P[T[i].P[2]] }).ToList();
            foreach (var pt in absorbidos[v])
            {
                double d2 = fan.Min(f => Dist2TriS(pt, f[0], f[1], f[2]));
                err = Math.Max(err, Math.Sqrt(d2));
            }
        }
        errOut = err;
        var res = new List<int[]>();
        for (int i = 0; i < nt; i++) if (vivo[i]) res.Add(new[] { T[i].V[0], T[i].V[1], T[i].V[2], T[i].G, T[i].T });
        return res;
    }

    static double Lim1Mapa(double[] a, double[] b)
    {
        double ra = Math.Sqrt(a[0] * a[0] + a[2] * a[2]);
        double rb = Math.Sqrt(b[0] * b[0] + b[2] * b[2]);
        return Math.Max(L1_MAPA, (Math.Min(ra, rb) - RC_MAPA) / 3.5);
    }

    static double PresupuestoMapa(float[] cen, float r, float prueba)
    {
        double rho = Math.Sqrt((double)cen[0] * cen[0] + (double)cen[2] * cen[2]);
        double d = rho - RC_M_MAPA - r;
        if (prueba > 0.0f) d = Math.Max(d, K_LADO_MAPA * prueba + C_LADO_MAPA);
        if (d <= 0.0) return 0.0;
        return Math.Min(ERR_MAX_M_MAPA, 0.95 * UMBRAL_PX_MAPA * d / K_PX_MAPA);
    }

    static void ExportarMapa(Afs afs, int esc, out byte[] mallas, out byte[] texturas)
    {
        var d = afs.Leer(0x171 + esc);
        int mb = (int)(U32(d, 4) & ~3u);
        var m = Sub(d, mb, d.Length - mb);
        int texfile = (int)U32(m, 0x54) * 4, grp = (int)U32(m, 0x1C) * 4, tabla = (int)U32(m, texfile + 4) * 4;
        var texCielo = new HashSet<int>();
        for (int k = 0; k < U16(m, grp + 2); k++) texCielo.Add(U16(m, (int)U32(m, grp + 4) * 4 + k * 16));
        // triángulos del juego, partidos al LOD2
        var piezas2 = new List<PiezaMapa>();
        foreach (int g in new[] { 2, 3, 4, 5 })
        {
            int G = grp + g * 8, nm = U16(m, G + 2), at = (int)U32(m, G + 4) * 4;
            for (int k = 0; k < nm; k++)
            {
                int M = at + k * 16, t = U16(m, M), nmallas = U16(m, M + 2), ms = (int)U32(m, M + 4) * 4;
                if (g == 2 && texCielo.Contains(t)) continue;
                for (int j = 0; j < nmallas; j++)
                {
                    if (m[ms + j * 16 + 3] != 0) continue;
                    List<int> prims;
                    var ls = LotesCadenaCielo(m, (int)U32(m, ms + j * 16 + 8) * 4, out prims);
                    for (int li = 0; li < ls.Count; li++)
                    {
                        var vs = ls[li];
                        foreach (var ix in TriangulosCielo(prims[li], vs.Length))
                        {
                            if (ix[0] == ix[1] || ix[0] == ix[2] || ix[1] == ix[2]) continue;
                            var tri = new[] { VertCielo(vs[ix[0]]), VertCielo(vs[ix[1]]), VertCielo(vs[ix[2]]) };
                            Func<double[], double[], bool> mismo = (a, b) => a[0] == b[0] && a[1] == b[1] && a[2] == b[2];
                            if (mismo(tri[0], tri[1]) || mismo(tri[0], tri[2]) || mismo(tri[1], tri[2])) continue;
                            var trozos = new List<double[][]>();
                            SubdividirMapa(tri, Lim2Mapa, trozos);
                            foreach (var tr in trozos) piezas2.Add(new PiezaMapa { G = g, T = t, Tri = tr });
                        }
                    }
                }
            }
        }
        var texs = piezas2.Select(p => p.T).Distinct().OrderBy(t => t).ToList();
        var entrada = new Dictionary<int, int>();
        for (int i = 0; i < texs.Count; i++) entrada[texs[i]] = i;
        {
            int bas = 16 + texs.Count * 16;
            // BT3T versión 2: con mipmaps (formato en la cabecera de export_psp_mapa.py)
            var ent = new MemoryStream(); var bw = new BinaryWriter(ent); var datos = new MemoryStream();
            var tmips = new MemoryStream(); var twm = new BinaryWriter(tmips);
            Func<byte[], int, byte[]> empaquetar = (ix, b) =>
            {
                if (b == 8) return ix;
                var q = new byte[ix.Length / 2];
                for (int k = 0; k < q.Length; k++) q[k] = (byte)(ix[2 * k] | (ix[2 * k + 1] << 4));
                return q;
            };
            foreach (int t in texs)
            {
                var tx = DecodificarTextura(m, t, tabla, 1024);
                if (tx == null) throw new Exception("mapa: textura " + t + " no se pudo leer");
                if (tx.W > 512) throw new Exception("mapa: textura " + t + " de más de 512");
                int bits = tx.Psm == 19 ? 8 : 4;
                var pal = PaletaPsp(m, tx.PalAt, bits == 8 ? 256 : 16);
                int pixOff = bas + (int)datos.Length; EscribirA16(datos, empaquetar(tx.Idx, bits));
                int palOff = bas + (int)datos.Length; EscribirA16(datos, pal);
                bw.Write((ushort)tx.W); bw.Write((ushort)tx.H); bw.Write((byte)bits); bw.Write((byte)0);
                bw.Write((ushort)(pal.Length / 4)); bw.Write((uint)pixOff); bw.Write((uint)palOff);
                var mipsTex = MipmapsPsp(tx.Idx, tx.W, tx.H, bits, pal);
                var offs = new uint[7];
                for (int k = 0; k < mipsTex.Count; k++) { offs[k] = (uint)(bas + datos.Length); EscribirA16(datos, empaquetar(mipsTex[k], bits)); }
                twm.Write((uint)mipsTex.Count); foreach (uint x in offs) twm.Write(x);
            }
            bw.Flush(); twm.Flush();
            var o = new MemoryStream();
            o.Write(Encoding.ASCII.GetBytes("BT3T"), 0, 4);
            var hw = new BinaryWriter(o); hw.Write(2u); hw.Write((uint)texs.Count); hw.Write((uint)(bas + datos.Length)); hw.Flush();
            var eb = ent.ToArray(); o.Write(eb, 0, eb.Length);
            var db = datos.ToArray(); o.Write(db, 0, db.Length);
            var mb2 = tmips.ToArray(); o.Write(mb2, 0, mb2.Length);
            texturas = o.ToArray();
        }
        // árbol: raíces (LOD 1, 128 m) y sus hijas (LOD 0, 32 m con trozos de 8 m)
        var niveles = new List<List<TeselaMapa>>();
        var grupos1 = AgruparMapa(piezas2, TESELA_MAPA[1]);
        niveles.Add(grupos1.Select(x => HacerTeselaMapa(x.Item2, 1, entrada)).ToList());
        // LOD 1 simplificado (sus hijas se siguen haciendo de los trozos sin simplificar); fijas = posiciones de más
        // de una raíz
        {
            var cuantas = new Dictionary<string, int>();
            Func<double[], string> clavePos = v => BitConverter.ToString(BitConverter.GetBytes(v[0]))
                + BitConverter.ToString(BitConverter.GetBytes(v[1])) + BitConverter.ToString(BitConverter.GetBytes(v[2]));
            foreach (var gr in grupos1)
            {
                var vistas = new HashSet<string>();
                foreach (var p in gr.Item2) foreach (var v in p.Tri) vistas.Add(clavePos(v));
                foreach (var k in vistas) { int n; cuantas.TryGetValue(k, out n); cuantas[k] = n + 1; }
            }
            for (int i = 0; i < niveles[0].Count; i++)
            {
                var raiz = niveles[0][i];
                double pres = PresupuestoMapa(raiz.C, raiz.R, raiz.Prueba);
                if (pres <= 0.0) continue;
                // vértices distintos en orden lexicográfico (sorted({tuple(v)}) de Python)
                var todos = new List<double[]>();
                foreach (var p in raiz.Piezas) todos.AddRange(p.Tri);
                todos.Sort((x, y) => CmpDoubles(x, y, 0, 9));
                var vsU = new List<double[]>();
                foreach (var v in todos) if (vsU.Count == 0 || CmpDoubles(vsU[vsU.Count - 1], v, 0, 9) != 0) vsU.Add(v);
                Func<double[], int> num9 = x =>
                {
                    int lo = 0, hi = vsU.Count - 1;
                    while (lo <= hi) { int mid = (lo + hi) / 2; int c = CmpDoubles(vsU[mid], x, 0, 9); if (c == 0) return mid; if (c < 0) lo = mid + 1; else hi = mid - 1; }
                    throw new Exception("mapa: vértice perdido");
                };
                var trisS = raiz.Piezas.Select(p => new[] { num9(p.Tri[0]), num9(p.Tri[1]), num9(p.Tri[2]), p.G, p.T }).ToList();
                var bloqS = new HashSet<int>();
                for (int k = 0; k < vsU.Count; k++) if (cuantas[clavePos(vsU[k])] > 1) bloqS.Add(k);
                double errS;
                var nuevos = SimplificarMapa(vsU, trisS, bloqS, pres * 10.0, Lim2Mapa, out errS);
                var piezasS = nuevos.Select(t => new PiezaMapa { G = t[3], T = t[4],
                    Tri = new[] { (double[])vsU[t[0]].Clone(), (double[])vsU[t[1]].Clone(), (double[])vsU[t[2]].Clone() } }).ToList();
                var nueva = HacerTeselaMapa(piezasS, 1, entrada);
                nueva.Piezas = raiz.Piezas;
                nueva.Error = (float)(errS * 0.1);
                niveles[0][i] = nueva;
            }
        }
        for (int nivel = 0; nivel >= 0; nivel--)
        {
            Func<double[], double[], double> lim = Lim1Mapa;
            var sig = new List<TeselaMapa>();
            foreach (var padre in niveles[niveles.Count - 1])
            {
                if (padre.Prueba == 0.0f) continue;
                var trozos = new List<PiezaMapa>();
                foreach (var p in padre.Piezas)
                {
                    var outT = new List<double[][]>();
                    SubdividirMapa(p.Tri, lim, outT);
                    foreach (var x in outT) trozos.Add(new PiezaMapa { G = p.G, T = p.T, Tri = x });
                }
                padre.Hijas = AgruparMapa(trozos, TESELA_MAPA[nivel]).Select(x => HacerTeselaMapa(x.Item2, nivel, entrada)).ToList();
                sig.AddRange(padre.Hijas);
            }
            niveles.Add(sig);
        }
        var teselas = niveles[0].Concat(niveles[1]).ToList();
        if (teselas.Count > 65535) throw new Exception("mapa: demasiadas teselas");
        var num = new Dictionary<TeselaMapa, int>();
        for (int i = 0; i < teselas.Count; i++) num[teselas[i]] = i;
        var tabT = new MemoryStream(); var tw = new BinaryWriter(tabT);
        var lotes = new List<Tuple<int, int, List<byte[]>, List<int>, float, float[]>>();
        foreach (var t in teselas)
        {
            int hijo0 = t.Hijas.Count > 0 ? num[t.Hijas[0]] : 0;
            int nop = t.Lotes.Count(l => l.Item1 == 2);
            tw.Write(t.C[0]); tw.Write(t.C[1]); tw.Write(t.C[2]); tw.Write(t.R); tw.Write(t.Lado);
            tw.Write((uint)hijo0); tw.Write((ushort)t.Hijas.Count); tw.Write((ushort)t.Lotes.Count); tw.Write((uint)lotes.Count);
            tw.Write((ushort)nop); tw.Write((ushort)t.Nivel); tw.Write(t.Prueba); tw.Write(t.Error); tw.Write(0u);
            lotes.AddRange(t.Lotes);
        }
        tw.Flush();
        {
            int off = (32 + (int)tabT.Length + lotes.Count * 40 + 15) / 16 * 16; // el cuerpo empieza alineado a 16
            var tablaB = new MemoryStream(); var lw = new BinaryWriter(tablaB);
            var cuerpo = new MemoryStream();
            foreach (var l in lotes)
            {
                int ov = off + (int)cuerpo.Length;
                var vb = new MemoryStream(); foreach (var b in l.Item3) vb.Write(b, 0, b.Length);
                EscribirA16(cuerpo, vb.ToArray());
                int oi = off + (int)cuerpo.Length;
                var ib = new byte[l.Item4.Count * 2];
                for (int k = 0; k < l.Item4.Count; k++) { ib[2 * k] = (byte)l.Item4[k]; ib[2 * k + 1] = (byte)(l.Item4[k] >> 8); }
                EscribirA16(cuerpo, ib);
                lw.Write((byte)l.Item1); lw.Write((byte)l.Item2); lw.Write((ushort)0);
                lw.Write((uint)l.Item3.Count); lw.Write((uint)ov); lw.Write((uint)l.Item4.Count); lw.Write((uint)oi);
                lw.Write(l.Item5);
                foreach (float x in l.Item6) lw.Write(x);
            }
            lw.Flush();
            var o = new MemoryStream();
            o.Write(Encoding.ASCII.GetBytes("BT3M"), 0, 4);
            var hw = new BinaryWriter(o);
            hw.Write(3u); hw.Write((uint)teselas.Count); hw.Write((uint)lotes.Count);
            hw.Write((uint)niveles[0].Count); hw.Write((uint)niveles[1].Count); hw.Write(0u); hw.Write(0u);
            hw.Flush();
            var tb = tabT.ToArray(); o.Write(tb, 0, tb.Length);
            var lb = tablaB.ToArray(); o.Write(lb, 0, lb.Length);
            while (o.Length < off) o.WriteByte(0);
            var bb = cuerpo.ToArray(); o.Write(bb, 0, bb.Length);
            mallas = o.ToArray();
        }
    }

    static void ExportarCielo(Afs afs, int esc, out byte[] mallas, out byte[] texturas)
    {
        var d = afs.Leer(0x171 + esc);
        int mb = (int)(U32(d, 4) & ~3u);
        var m = Sub(d, mb, d.Length - mb);
        int texfile = (int)U32(m, 0x54) * 4, grp = (int)U32(m, 0x1C) * 4, tabla = (int)U32(m, texfile + 4) * 4;
        var mats = new List<Tuple<int, int, List<int>>>();
        var texCielo = new HashSet<int>();
        for (int g = 0; g < 3; g++)
        {
            int G = grp + g * 8, nm = U16(m, G + 2), at = (int)U32(m, G + 4) * 4;
            for (int k = 0; k < nm; k++)
            {
                int M = at + k * 16, t = U16(m, M), nmallas = U16(m, M + 2), ms = (int)U32(m, M + 4) * 4;
                if (g == 0) texCielo.Add(t);
                if (g < 2 || texCielo.Contains(t))
                {
                    var cad = new List<int>();
                    for (int j = 0; j < nmallas; j++) cad.Add((int)U32(m, ms + j * 16 + 8) * 4);
                    mats.Add(Tuple.Create(g, t, cad));
                }
            }
        }
        var texs = mats.Select(x => x.Item2).Distinct().OrderBy(t => texCielo.Contains(t) ? 0 : 1).ThenBy(t => t).ToList();
        // texturas
        var destino = new Dictionary<int, int[]>();
        var imgs = new List<Tuple<byte[], int, int, int, byte[]>>(); // índices, ancho, alto, bits, paleta (null = sin)
        foreach (int t in texs)
        {
            var tx = DecodificarTextura(m, t, tabla, 1024);
            if (tx == null) throw new Exception("cielo: textura " + t + " no se pudo leer");
            int bits = tx.Psm == 19 ? 8 : 4, ncol = bits == 8 ? 256 : 16;
            var pal = PaletaPsp(m, tx.PalAt, ncol);
            int partes = Math.Max(1, tx.W / 512), wp = tx.W / partes;
            destino[t] = new[] { imgs.Count, partes };
            for (int p = 0; p < partes; p++)
            {
                var sub = new byte[wp * tx.H];
                for (int y = 0; y < tx.H; y++) Buffer.BlockCopy(tx.Idx, y * tx.W + p * wp, sub, y * wp, wp);
                imgs.Add(Tuple.Create(sub, wp, tx.H, bits, p == 0 ? pal : null));
            }
        }
        // capa de nubes que se desplaza (EftStageScroll_Load): parámetros y malla en la palabra +0x1C del archivo del
        // escenario, su paquete de texturas en la +0x18 (capa_nubes de export_psp_cielo.py)
        int[] prmNubes = null; List<double[][]> trisNubes = null; int entNubes = -1;
        {
            int pp = (int)(U32(d, 0x1C) / 4 * 4), tp = (int)(U32(d, 0x18) / 4 * 4);
            if (pp != 0 && tp != 0 && tp < pp)
            {
                prmNubes = new int[4];
                for (int i = 0; i < 4; i++) prmNubes[i] = BitConverter.ToInt32(d, pp + i * 4);
                int mesh = pp + 16, ngr = (int)U32(d, mesh + 4), trisOfs = (int)U32(d, mesh + 8), vtxOfs = (int)U32(d, mesh + 12);
                trisNubes = new List<double[][]>();
                int texUsada = int.MinValue;
                for (int g = 0; g < ngr; g++)
                {
                    int G = mesh + 16 + g * 16, nt = (int)U32(d, G), first = (int)U32(d, G + 8);
                    for (int i = first; i < first + nt; i++)
                    {
                        int T = mesh + trisOfs + i * 16, tx = BitConverter.ToInt32(d, T + 12);
                        if (texUsada == int.MinValue) texUsada = tx;
                        if (tx != texUsada || tx < 0) throw new Exception("nubes: triángulos con texturas distintas");
                        var tri = new double[3][];
                        for (int k = 0; k < 3; k++)
                        {
                            int V = mesh + vtxOfs + BitConverter.ToInt32(d, T + k * 4) * 48;
                            tri[k] = new double[12];
                            for (int j = 0; j < 12; j++) tri[k][j] = F32(U32(d, V + j * 4));
                        }
                        trisNubes.Add(tri);
                    }
                }
                var paq = Sub(d, tp, pp - tp);
                var tn = DecodificarTextura(paq, texUsada);
                if (tn == null) throw new Exception("nubes: la textura no se pudo leer");
                int bitsN = tn.Psm == 19 ? 8 : 4;
                entNubes = imgs.Count;
                imgs.Add(Tuple.Create(tn.Idx, tn.W, tn.H, bitsN, PaletaPsp(paq, tn.PalAt, bitsN == 8 ? 256 : 16)));
            }
        }
        {
            int nEnt = imgs.Count, bas = 16 + nEnt * 16;
            var ent = new MemoryStream(); var bw = new BinaryWriter(ent); var datos = new MemoryStream();
            foreach (var im in imgs)
            {
                byte[] px = im.Item1;
                if (im.Item4 == 4) { var q = new byte[px.Length / 2]; for (int k = 0; k < q.Length; k++) q[k] = (byte)(px[2 * k] | (px[2 * k + 1] << 4)); px = q; }
                int pixOff = bas + (int)datos.Length; EscribirA16(datos, px);
                int palOff = 0;
                if (im.Item5 != null) { palOff = bas + (int)datos.Length; EscribirA16(datos, im.Item5); }
                bw.Write((ushort)im.Item2); bw.Write((ushort)im.Item3); bw.Write((byte)im.Item4); bw.Write((byte)0);
                bw.Write((ushort)(im.Item5 != null ? im.Item5.Length / 4 : 0)); bw.Write((uint)pixOff); bw.Write((uint)palOff);
            }
            var o = new MemoryStream();
            o.Write(Encoding.ASCII.GetBytes("BT3T"), 0, 4);
            var hw = new BinaryWriter(o); hw.Write(1u); hw.Write((uint)nEnt); hw.Write(0u);
            var eb = ent.ToArray(); o.Write(eb, 0, eb.Length);
            var db = datos.ToArray(); o.Write(db, 0, db.Length);
            texturas = o.ToArray();
        }
        // mallas
        var lotes = new List<Tuple<int, int, MemoryStream, int>>(); // grupo, entrada, vértices, cantidad
        foreach (var mt in mats)
        {
            int g = mt.Item1, t = mt.Item2, ent0 = destino[t][0], partes = destino[t][1];
            var porEnt = new MemoryStream[partes]; var cuenta = new int[partes];
            var ws = new BinaryWriter[partes];
            for (int e = 0; e < partes; e++) { porEnt[e] = new MemoryStream(); ws[e] = new BinaryWriter(porEnt[e]); }
            foreach (int c0 in mt.Item3)
            {
                List<int> prims;
                var ls = LotesCadenaCielo(m, c0, out prims);
                for (int li = 0; li < ls.Count; li++)
                {
                    var vs = ls[li];
                    foreach (var ix in TriangulosCielo(prims[li], vs.Length))
                    {
                        if (ix[0] == ix[1] || ix[0] == ix[2] || ix[1] == ix[2]) continue;
                        var tri = new[] { VertCielo(vs[ix[0]]), VertCielo(vs[ix[1]]), VertCielo(vs[ix[2]]) };
                        Func<double[], double[], bool> mismo = (a, b) => a[0] == b[0] && a[1] == b[1] && a[2] == b[2];
                        if (mismo(tri[0], tri[1]) || mismo(tri[0], tri[2]) || mismo(tri[1], tri[2])) continue;
                        if (partes == 1)
                        {
                            foreach (var v in SubdivididoCielo(tri)) { VerticePsp(ws[0], v, v[7], v[8] + 1.0); cuenta[0]++; }
                            continue;
                        }
                        double smin = Math.Min(tri[0][7], Math.Min(tri[1][7], tri[2][7]));
                        double smax = Math.Max(tri[0][7], Math.Max(tri[1][7], tri[2][7]));
                        var resto = new List<List<double[]>> { tri.ToList() };
                        long k = (long)Math.Floor(smin * partes), kfin = (long)Math.Floor(smax * partes);
                        while (resto.Count > 0 && k <= kfin)
                        {
                            var trozos = new List<List<double[]>>();
                            foreach (var poli in resto)
                            {
                                var izq = new List<double[]>(); var der = new List<double[]>();
                                CortarCielo(poli, (double)(k + 1) / partes, izq, der);
                                if (izq.Count >= 3)
                                {
                                    int e = (int)(((k % partes) + partes) % partes);
                                    for (int j = 1; j < izq.Count - 1; j++)
                                        foreach (var v in SubdivididoCielo(new[] { izq[0], izq[j], izq[j + 1] }))
                                        { VerticePsp(ws[e], v, v[7] * partes - k, v[8] + 1.0); cuenta[e]++; }
                                }
                                if (der.Count >= 3) trozos.Add(der);
                            }
                            resto = trozos;
                            k++;
                        }
                    }
                }
            }
            for (int e = 0; e < partes; e++)
                if (cuenta[e] > 0) lotes.Add(Tuple.Create(g, ent0 + e, porEnt[e], cuenta[e]));
        }
        if (trisNubes != null)
        {
            var ms = new MemoryStream(); var w = new BinaryWriter(ms);
            int nvNubes = 0;
            foreach (var tri in trisNubes)
                foreach (var v in SubdivididoCielo(tri))
                {
                    nvNubes++;
                    // color como EftMesh_SendTri (float -> u8 truncado), de "128 = 1.0" a "255 = 1.0"; UV sin escalar
                    uint col = 0;
                    for (int c = 0; c < 4; c++) col |= (uint)Math.Min(255, (int)Math.Floor((double)(int)v[4 + c] * 255.0 / 128.0 + 0.5)) << (8 * c);
                    w.Write((float)v[8]); w.Write((float)v[9]); w.Write(col);
                    w.Write((float)(v[0] * 0.1)); w.Write((float)(-v[1] * 0.1)); w.Write((float)(-v[2] * 0.1));
                }
            w.Flush();
            lotes.Add(Tuple.Create(3, entNubes, ms, nvNubes));
        }
        {
            var o = new MemoryStream();
            var cuerpo = new MemoryStream();
            int off = 16 + lotes.Count * 16;
            var tablaB = new MemoryStream(); var tw = new BinaryWriter(tablaB);
            foreach (var l in lotes)
            {
                tw.Write((byte)l.Item1); tw.Write((byte)l.Item2); tw.Write((ushort)0);
                tw.Write((uint)l.Item4); tw.Write((uint)(off + cuerpo.Length)); tw.Write(0u);
                EscribirA16(cuerpo, l.Item3.ToArray());
            }
            tw.Flush();
            int prmOff = 0;
            if (prmNubes != null)
            {
                prmOff = off + (int)cuerpo.Length;
                var pw = new BinaryWriter(cuerpo); foreach (int x in prmNubes) pw.Write(x); pw.Flush();
            }
            o.Write(Encoding.ASCII.GetBytes("BT3C"), 0, 4);
            var hw = new BinaryWriter(o); hw.Write(3u); hw.Write((uint)lotes.Count); hw.Write((uint)prmOff);
            hw.Flush();
            var tb = tablaB.ToArray(); o.Write(tb, 0, tb.Length);
            var cb = cuerpo.ToArray(); o.Write(cb, 0, cb.Length);
            mallas = o.ToArray();
        }
    }

    // ------------------------------------------------------------------ export_psp_carga.py
    // Conjunto de emisores del aura de carga (EftChargeMgr_Init): entrada 2 del paquete de efectos del personaje
    // (miembro 5 del archivo de técnicas), en formato "BT3C" con los paquetes de texturas de los grupos en "BT3T".
    // ------------------------------------------------------------------ colisiones (export_psp_colision.py)
    // La malla de colisión del escenario en coordenadas del port, con rejilla de celdas de 8 m ("BT3C" v1). Mismo
    // algoritmo y mismas operaciones (en double, redondeo a float donde lo hace el script) que export_psp_colision.py.
    struct VK : IEquatable<VK>
    {
        // clave de vértice: como una tupla de Python (0.0 == -0.0 y mismo hash)
        public readonly float X, Y, Z;
        public VK(float x, float y, float z) { X = x + 0f; Y = y + 0f; Z = z + 0f; }
        public bool Equals(VK o) { return X == o.X && Y == o.Y && Z == o.Z; }
        public override bool Equals(object o) { return o is VK && Equals((VK)o); }
        public override int GetHashCode() { return X.GetHashCode() * 31 * 31 + Y.GetHashCode() * 31 + Z.GetHashCode(); }
        public int CompareTo(VK o) { int c = X.CompareTo(o.X); if (c != 0) return c; c = Y.CompareTo(o.Y); return c != 0 ? c : Z.CompareTo(o.Z); }
    }
    static double[] ColNormal(double[][] t)
    {
        double ax = t[1][0] - t[0][0], ay = t[1][1] - t[0][1], az = t[1][2] - t[0][2];
        double bx = t[2][0] - t[0][0], by = t[2][1] - t[0][1], bz = t[2][2] - t[0][2];
        double nx = ay * bz - az * by, ny = az * bx - ax * bz, nz = ax * by - ay * bx;
        double l = Math.Sqrt(nx * nx + ny * ny + nz * nz);
        if (l < 1e-9) return null;
        return new[] { nx / l, ny / l, nz / l };
    }
    static byte[] ExportarColision(Afs afs, int esc)
    {
        const double CELDA = 8.0, MARGEN = 10.0; const uint NO_SOLIDO = 0x08000000;
        var d = afs.Leer(0x171 + esc);
        int m = (int)(U32(d, 4) & ~3u);
        Func<int, uint> mu = o => U32(d, m + o);
        Func<int, double> mf = o => (double)BitConverter.ToSingle(d, m + o);
        int nzon = (int)mu(0x38), zo = (int)mu(0x3C) * 4, bo = (int)mu(0x40) * 4;
        double radio = mf(bo) * 0.1, techo = -mf(bo + 4) * 0.1, suelo = -mf(bo + 8) * 0.1;
        double lim = radio + MARGEN;
        var tris = new List<KeyValuePair<double[][], uint>>();
        for (int i = 0; i < nzon; i++)
        {
            // la malla de la zona y, de los objetos que se rompen (StgColRec), lo que queda al romperse (roto != 0)
            var mallas = new List<int> { (int)mu(zo + i * 0x40 + 4) * 4 };
            int nr = (int)mu(zo + i * 0x40 + 0x14), ro = (int)mu(zo + i * 0x40 + 0x18) * 4;
            for (int k = 0; k < nr; k++) if (mu(ro + k * 16) != 0) mallas.Add((int)mu(ro + k * 16 + 8) * 4);
            foreach (int malla in mallas) {
            if (malla == 0 || m + malla + 0x18 > d.Length) continue;
            int nn = (int)mu(malla);
            if (nn <= 0) continue;
            int no = (int)mu(malla + 0xC) * 4, po = (int)mu(malla + 0x10) * 4, vo = (int)mu(malla + 0x14) * 4;
            for (int k = 0; k < nn; k++)
            {
                int left = (int)mu(no + k * 32 + 0x18), right = (int)mu(no + k * 32 + 0x1C);
                if (right != -1 || left < 0) continue;
                int p = po + left * 32;
                var t = new double[3][];
                for (int j = 0; j < 3; j++)
                {
                    int v = vo + (int)mu(p + 4 + j * 4) * 16;
                    // a_port: x 0.1, y y z cambiadas de signo 0.1, redondeadas a float
                    t[j] = new double[] { (float)(mf(v) * 0.1), (float)(-mf(v + 4) * 0.1), (float)(-mf(v + 8) * 0.1) };
                }
                double[] nj = { mf(p + 0x10), -mf(p + 0x14), -mf(p + 0x18) };
                var n0 = ColNormal(t);
                if (n0 != null && n0[0] * nj[0] + n0[1] * nj[1] + n0[2] * nj[2] < 0) t = new[] { t[0], t[2], t[1] };
                tris.Add(new KeyValuePair<double[][], uint>(t, mu(p)));
            }
            }
        }
        // empaquetar
        var verts = new List<float[]>(); var idxV = new Dictionary<VK, int>();
        var salida = new List<Tuple<int[], uint, double[], double, double, double[][]>>();
        var vistos = new HashSet<string>();
        foreach (var kv in tris)
        {
            var t = kv.Key; uint fl = kv.Value;
            if ((fl & NO_SOLIDO) != 0) continue;
            double x0 = Math.Min(t[0][0], Math.Min(t[1][0], t[2][0])), x1 = Math.Max(t[0][0], Math.Max(t[1][0], t[2][0]));
            double z0 = Math.Min(t[0][2], Math.Min(t[1][2], t[2][2])), z1 = Math.Max(t[0][2], Math.Max(t[1][2], t[2][2]));
            double dx = (x0 <= 0.0 && 0.0 <= x1) ? 0.0 : Math.Min(Math.Abs(x0), Math.Abs(x1));
            double dz = (z0 <= 0.0 && 0.0 <= z1) ? 0.0 : Math.Min(Math.Abs(z0), Math.Abs(z1));
            if (!(dx * dx + dz * dz <= lim * lim)) continue;
            var n = ColNormal(t);
            if (n == null) continue;
            var ks = new[] { new VK((float)t[0][0], (float)t[0][1], (float)t[0][2]), new VK((float)t[1][0], (float)t[1][1], (float)t[1][2]),
                             new VK((float)t[2][0], (float)t[2][1], (float)t[2][2]) };
            // repetido = mismos vértices con el mismo giro, desde el menor (como t.index(min(t)) en Python); con el
            // giro contrario es la otra cara y se queda
            int im = 0; for (int j = 1; j < 3; j++) if (ks[j].CompareTo(ks[im]) < 0) im = j;
            var orden = new[] { ks[im], ks[(im + 1) % 3], ks[(im + 2) % 3] };
            string clave = string.Join(";", orden.Select(k => k.X.ToString("R", System.Globalization.CultureInfo.InvariantCulture) + " " + k.Y.ToString("R", System.Globalization.CultureInfo.InvariantCulture) + " " + k.Z.ToString("R", System.Globalization.CultureInfo.InvariantCulture))) + "|" + fl;
            if (!vistos.Add(clave)) continue;
            var ids = new int[3];
            for (int j = 0; j < 3; j++)
            {
                int id;
                if (!idxV.TryGetValue(ks[j], out id)) { id = verts.Count; idxV[ks[j]] = id; verts.Add(new[] { (float)t[j][0], (float)t[j][1], (float)t[j][2] }); }
                ids[j] = id;
            }
            double dd = n[0] * t[0][0] + n[1] * t[0][1] + n[2] * t[0][2];
            double ymin = t[0][1]; if (t[1][1] < ymin) ymin = t[1][1]; if (t[2][1] < ymin) ymin = t[2][1]; // como min() de Python: en un empate (0 y -0) se queda el primero
            salida.Add(Tuple.Create(ids, fl, n, dd, ymin, t));
        }
        if (verts.Count > 0xFFFF || salida.Count > 0xFFFF) throw new Exception("demasiados vértices o triángulos para u16");
        int nc = Math.Max(1, (int)Math.Ceiling(2.0 * lim / CELDA));
        double ox = -nc * CELDA / 2.0, oz = ox;
        var listas = new List<int>[nc * nc];
        for (int c = 0; c < listas.Length; c++) listas[c] = new List<int>();
        for (int k = 0; k < salida.Count; k++)
        {
            var t = salida[k].Item6;
            double x0 = Math.Min(t[0][0], Math.Min(t[1][0], t[2][0])), x1 = Math.Max(t[0][0], Math.Max(t[1][0], t[2][0]));
            double z0 = Math.Min(t[0][2], Math.Min(t[1][2], t[2][2])), z1 = Math.Max(t[0][2], Math.Max(t[1][2], t[2][2]));
            int i0 = Math.Max(0, (int)Math.Floor((x0 - ox) / CELDA)), i1 = Math.Min(nc - 1, (int)Math.Floor((x1 - ox) / CELDA));
            int j0 = Math.Max(0, (int)Math.Floor((z0 - oz) / CELDA)), j1 = Math.Min(nc - 1, (int)Math.Floor((z1 - oz) / CELDA));
            for (int j = j0; j <= j1; j++) for (int i = i0; i <= i1; i++) listas[j * nc + i].Add(k);
        }
        using (var ms = new MemoryStream())
        using (var w = new BinaryWriter(ms))
        {
            int ni = listas.Sum(l => l.Count);
            w.Write(Encoding.ASCII.GetBytes("BT3C"));
            w.Write(1u); w.Write((uint)verts.Count); w.Write((uint)salida.Count); w.Write((uint)nc); w.Write((uint)nc); w.Write((uint)ni);
            w.Write((float)CELDA); w.Write((float)ox); w.Write((float)oz); w.Write((float)radio); w.Write((float)techo); w.Write((float)suelo);
            w.Write(new byte[12]);
            foreach (var v in verts) { w.Write(v[0]); w.Write(v[1]); w.Write(v[2]); }
            foreach (var s in salida)
            {
                w.Write((ushort)s.Item1[0]); w.Write((ushort)s.Item1[1]); w.Write((ushort)s.Item1[2]); w.Write((ushort)0);
                w.Write(s.Item2);
                w.Write((float)s.Item3[0]); w.Write((float)s.Item3[1]); w.Write((float)s.Item3[2]); w.Write((float)s.Item4); w.Write((float)s.Item5);
            }
            int primero = 0;
            foreach (var l in listas)
            {
                if (l.Count > 0xFFFF) throw new Exception("celda con demasiados triángulos");
                w.Write((uint)primero); w.Write((ushort)l.Count); w.Write((ushort)0);
                primero += l.Count;
            }
            foreach (var l in listas) foreach (int k in l) w.Write((ushort)k);
            while (ms.Length % 4 != 0) w.Write((byte)0);
            w.Flush();
            return ms.ToArray();
        }
    }

    static byte[] ExportarCarga(Afs afs, int chara)
    {
        var sub = EntradaComun(Miembros(afs.Leer(0x590 + chara * 10 + 9))[5], 2);
        int n = (int)U32(sub, 0);
        var h = EntradaComun(sub, 1);
        var res = new HashSet<int>();
        int nxt = 2;
        for (int g = 0; g < h[4]; g++)
        {
            int kind = h[0x40 + g * 0x20], nparts = h[0x41 + g * 0x20], nres = h[0x42 + g * 0x20];
            if (kind == 0) continue;
            for (int k = 0; k < nres; k++) res.Add(nxt + k);
            nxt += nres + nparts * (kind == 2 || kind == 14 ? 1 : 2);
        }
        var tablaB = new MemoryStream(); var tw = new BinaryWriter(tablaB);
        var datos = new MemoryStream();
        int bas = 16 + n * 16;
        for (int i = 0; i < n; i++)
        {
            if (i == 0) { tw.Write(0u); tw.Write(0u); tw.Write(0u); tw.Write(0u); continue; }
            var b = EntradaComun(sub, i); uint tipo = 0;
            if (res.Contains(i)) { b = PaqueteBT3T(b); tipo = 1; }
            tw.Write((uint)(bas + datos.Length)); tw.Write((uint)b.Length); tw.Write(tipo); tw.Write(0u);
            EscribirA16(datos, b);
        }
        var o = new MemoryStream();
        o.Write(Encoding.ASCII.GetBytes("BT3C"), 0, 4);
        var hw = new BinaryWriter(o); hw.Write(1u); hw.Write((uint)n); hw.Write(0u);
        var tb = tablaB.ToArray(); o.Write(tb, 0, tb.Length);
        var db = datos.ToArray(); o.Write(db, 0, db.Length);
        return o.ToArray();
    }

    // ------------------------------------------------------------------ efectos de las habilidades
    // = Scripts/extraccion/export_psp_efectos.py (mismos bytes; Docs/habilidades/EFECTOS_DISENO.md). El archivo de
    // técnicas (0x599 + pers * 10) tiene 6 miembros: r0..r4 ranuras (EftShot_GetCharPack), r5 el paquete común.

    // EftImpactMgr_Init (eft_v_b.c): 6 conjuntos de golpe y 8 de explosión del archivo común 3
    static readonly int[] CONJUNTOS_IMPACTO = { 0xC, 0x20, 0x25, 0x4C, 0x66, 0x73, 0x88, 0x91, 0xA4, 0xB9, 0xF2, 0x11A, 0x137, 0x158 };
    // EftTransformMgr_Init (battle/eft_ab_b.c): los 8 conjuntos de la transformación del archivo común 3
    static readonly int[] CONJUNTOS_TRANSFORMACION = { 0x192, 0x1AA, 0x1C0, 0x1C1, 0x1CB, 0x1E6, 0x1FC, 0x217 };

    class EntBt3c { public byte[] B; public uint T; public EntBt3c(byte[] b, uint t) { B = b; T = t; } }

    // El recorrido de EftEmit_LoadSet (eft_h.c) con la cabecera en la entrada cab: grupos, entradas que son recursos
    // (paquetes de texturas) y última entrada recorrida.
    static int RecorrerEft(byte[] paq, int cab, HashSet<int> res, out int grupos)
    {
        var h = EntradaComun(paq, cab);
        grupos = h[4];
        int nxt = cab + 1;
        for (int g = 0; g < grupos; g++)
        {
            int kind = h[0x40 + g * 0x20], nparts = h[0x41 + g * 0x20], nres = h[0x42 + g * 0x20];
            if (kind == 0) continue;
            for (int k = 0; k < nres; k++) res.Add(nxt + k);
            // tipos 2 y 14: una sola definición por emisor (EftEmit_LoadSet: two = 0)
            nxt += nres + nparts * (kind == 2 || kind == 14 ? 1 : 2);
        }
        return nxt - 1;
    }

    // BT3C v1 de una lista indexada desde 0 (la 0 va vacía); entrada vacía: tamaño 0 en la posición actual.
    static byte[] Bt3c(List<EntBt3c> ent)
    {
        int n = ent.Count, bas = 16 + n * 16;
        var o = new MemoryStream(); var w = new BinaryWriter(o);
        var datos = new MemoryStream();
        w.Write(Encoding.ASCII.GetBytes("BT3C")); w.Write(1u); w.Write((uint)n); w.Write(0u);
        for (int i = 0; i < n; i++)
        {
            if (i == 0) { w.Write(0u); w.Write(0u); w.Write(0u); w.Write(0u); continue; }
            var b = ent[i].B;
            w.Write((uint)(bas + datos.Length)); w.Write((uint)b.Length); w.Write(ent[i].T); w.Write(0u);
            if (b.Length > 0) EscribirA16(datos, b);
        }
        w.Flush();
        var db = datos.ToArray(); o.Write(db, 0, db.Length);
        return o.ToArray();
    }

    // Entradas 0..count del paquete con los recursos convertidos a BT3T; con usar, solo esas (las demás vacías).
    static List<EntBt3c> ConvertirEft(byte[] paq, HashSet<int> res, HashSet<int> usar)
    {
        var r = new List<EntBt3c>();
        int count = (int)U32(paq, 0);
        for (int i = 0; i <= count; i++)
        {
            if (i == 0 || (usar != null && !usar.Contains(i))) r.Add(new EntBt3c(new byte[0], 0));
            else if (res.Contains(i)) r.Add(new EntBt3c(PaqueteBT3T(EntradaComun(paq, i)), 1));
            else r.Add(new EntBt3c(EntradaComun(paq, i), 0));
        }
        return r;
    }

    static byte[][] TecnicasEft(Afs afs, int chara) { return Miembros(afs.Leer(0x599 + chara * 10)); }

    // c<pers>_r<n>.bin: el paquete de la ranura n con la cabecera del conjunto en la entrada 4 (eft_j.c / eft_k.c);
    // null si no tiene grupos.
    static byte[] ExportarRanuraEft(Afs afs, int chara, int n)
    {
        var paq = TecnicasEft(afs, chara)[n];
        if (U32(paq, 0) < 5 || EntradaComun(paq, 4)[4] == 0) return null;
        var res = new HashSet<int>(); int g;
        RecorrerEft(paq, 4, res, out g);
        return Bt3c(ConvertirEft(paq, res, null));
    }

    // c<pers>_kb.bin: 2 BT3C anidados, r5[3] (clase 1) y r5[4] (las demás), cabecera en la entrada 1 (EftKiBlastMgr_Init, eft_r.c)
    static byte[] ExportarKbEft(Afs afs, int chara)
    {
        var r5 = TecnicasEft(afs, chara)[5];
        var subs = new List<EntBt3c> { new EntBt3c(new byte[0], 0) };
        foreach (int k in new[] { 3, 4 })
        {
            var sub = EntradaComun(r5, k);
            var res = new HashSet<int>(); int g;
            RecorrerEft(sub, 1, res, out g);
            subs.Add(new EntBt3c(Bt3c(ConvertirEft(sub, res, null)), 2));
        }
        return Bt3c(subs);
    }

    // comun_eft.bin: el archivo común 3 con solo los 14 conjuntos de impacto y sus recursos y definiciones
    static byte[] ExportarComunEft(Afs afs)
    {
        var c3 = afs.Leer(3);
        var res = new HashSet<int>(); var usar = new HashSet<int>();
        foreach (int k in CONJUNTOS_IMPACTO)
        {
            int g;
            int ultima = RecorrerEft(c3, k, res, out g);
            for (int i = k; i <= ultima; i++) usar.Add(i);
        }
        return Bt3c(ConvertirEft(c3, res, usar));
    }

    // trazos_eft.bin: el archivo común 3 con solo las entradas de EftStreakMgr_Init (export_psp_trazos.py): 0x24D (texturas,
    // a BT3T), 0x24E (colores) y 0x24F..0x258 (los 10 tipos)
    static byte[] ExportarTrazosEft(Afs afs)
    {
        var c3 = afs.Leer(3);
        var res = new HashSet<int> { 0x24D };
        var usar = new HashSet<int>();
        for (int i = 0x24D; i <= 0x258; i++) usar.Add(i);
        return Bt3c(ConvertirEft(c3, res, usar));
    }

    // tr_eft.bin: el archivo común 3 con solo los 8 conjuntos de la transformación y sus recursos (export_psp_efectos.py
    // --transformacion)
    static byte[] ExportarTrEft(Afs afs)
    {
        var c3 = afs.Leer(3);
        var res = new HashSet<int>(); var usar = new HashSet<int>();
        foreach (int k in CONJUNTOS_TRANSFORMACION)
        {
            int g;
            int ultima = RecorrerEft(c3, k, res, out g);
            for (int i = k; i <= ultima; i++) usar.Add(i);
        }
        return Bt3c(ConvertirEft(c3, res, usar));
    }

    // ------------------------------------------------------------------ plantel.py (selector de personajes del juego)
    // Límites del port (Scripts/extraccion/limites_psp.py, los mismos que Logic/src).
    const int ARENA_MODELO = 1024 * 1024, ARENA_ANIM = 1200 * 1024, TEC_BUF = 226 * 1024, KB_BUF = 80 * 1024;
    const int ARENA_PARTNER = 1280 * 1024;   // limites_psp.py ARENA_PARTNER (graficos/modelo.rs)
    const int ARCHIVO_MENU_VERSUS = 0x1C1, SECCION_SELECTOR = 2, MARCA_MIN = 0xA1;

    class FormaP { public string Nombre; public int Chara, Trajes, Stocks; }
    class PersP { public string Nombre; public List<FormaP> Formas = new List<FormaP>(); }

    static byte[] Seccion(byte[] d, int k) { int o = (int)(U32(d, k * 4) & ~3u); return Sub(d, o, d.Length - o); }

    // _textos: línea i (1..cuenta-1) = UTF-16 de 62 bytes desde +2, hasta el primer 0, solo ASCII y sin espacios a los lados
    static List<string> Textos(byte[] s)
    {
        var r = new List<string>();
        for (int i = 1; i < (int)U32(s, 0); i++)
        {
            int o = (int)U32(s, 4 * i);
            int n = Math.Max(0, Math.Min(62, s.Length - (o + 2)));
            string t = Encoding.Unicode.GetString(s, o + 2, n & ~1);
            int z = t.IndexOf('\0'); if (z >= 0) t = t.Substring(0, z);
            r.Add(new string(t.Where(ch => ch < 128).ToArray()).Trim(' ', '\t', '\n', '\r', '\x0b', '\x0c', '\x1c', '\x1d', '\x1e', '\x1f'));
        }
        return r;
    }

    // plantel(): una entrada por celda del selector (sin marcas), con sus formas; stocks de la transformación según el
    // modelo de la forma base (miembro 0x11, +0x98 destinos, +0x9C costes, inventario_personaje.py).
    static List<PersP> Plantel(Afs afs)
    {
        var res = Bpe(Seccion(afs.Leer(ARCHIVO_MENU_VERSUS), SECCION_SELECTOR));
        var npers = Textos(Seccion(res, 43)); var nformas = Textos(Seccion(res, 44));
        int o = (int)(U32(res, 42 * 4) & ~3u);
        var r = new List<PersP>();
        for (int i = 0; i < BitConverter.ToInt32(res, o); i++)
        {
            int b = o + 0x10 + i * 0x24;
            if (BitConverter.ToInt32(res, b) >= MARCA_MIN) continue;
            int nf = Math.Max(1, BitConverter.ToInt32(res, b + 4));
            var formas = new List<int>();
            for (int j = 0; j < nf; j++) formas.Add(BitConverter.ToInt32(res, b + 8 + j * 4));
            var trans = new List<int>(); var costes = new List<int>();
            try
            {
                var p = Miembros(afs.Leer(0x590 + formas[0] * 10))[0x11];
                trans = Enumerable.Range(0x98, 4).Where(k => k < p.Length && p[k] != 0xFF).Select(k => (int)p[k]).ToList();
                costes = Enumerable.Range(0x9C, 4).Where(k => k < p.Length).Select(k => (int)p[k]).ToList();
            }
            catch (Exception) { costes = new List<int>(); }
            Func<int, string> nom = c => c < npers.Count ? npers[c] : "";
            var pe = new PersP { Nombre = nom(formas[0]) != "" ? nom(formas[0]) : "Personaje " + formas[0] };
            foreach (int c in formas)
            {
                int ti = trans.IndexOf(c);
                pe.Formas.Add(new FormaP { Chara = c, Stocks = ti >= 0 && ti < costes.Count ? costes[ti] : 0,
                    Nombre = c < nformas.Count && nformas[c] != "" ? nformas[c] : nom(c) });
            }
            r.Add(pe);
        }
        return r;
    }

    // indices_psp.escribir_roster: "BT3R" v1, registros de 48 bytes, nombres ASCII de 44 con 0 al final
    static byte[] EscribirRoster(List<PersP> pers)
    {
        var cab = new MemoryStream(); var fs = new MemoryStream();
        var wc = new BinaryWriter(cab); var wf = new BinaryWriter(fs);
        Action<BinaryWriter, string> nombre = (w, s) =>
        {
            var b = new byte[44];
            var a = s.Select(ch => ch < 128 ? (byte)ch : (byte)'?').Take(43).ToArray();
            Array.Copy(a, b, a.Length); w.Write(b);
        };
        int n = 0;
        foreach (var p in pers)
        {
            wc.Write((ushort)n); wc.Write((byte)p.Formas.Count); wc.Write((byte)0); nombre(wc, p.Nombre);
            foreach (var f in p.Formas) { wf.Write((ushort)f.Chara); wf.Write((byte)f.Trajes); wf.Write((byte)f.Stocks); nombre(wf, f.Nombre); n++; }
        }
        var o = new MemoryStream(); var wo = new BinaryWriter(o);
        wo.Write(Encoding.ASCII.GetBytes("BT3R")); wo.Write(1u); wo.Write((uint)pers.Count); wo.Write((uint)n);
        wo.Write(cab.ToArray()); wo.Write(fs.ToArray());
        return o.ToArray();
    }

    // ------------------------------------------------------------------ huellas de la salida (Scripts/extractor_windows/huellas.txt)
    static Dictionary<string, string> LeerHuellas(string ruta)
    {
        var h = new Dictionary<string, string>();
        if (!File.Exists(ruta)) return h;
        foreach (var l in File.ReadAllLines(ruta))
        {
            var p = l.Trim().Split(new[] { ' ' }, 2, StringSplitOptions.RemoveEmptyEntries);
            if (p.Length == 2 && !p[0].StartsWith("#")) h[p[1].Trim()] = p[0].ToLowerInvariant();
        }
        return h;
    }

    static string Sha(byte[] b) { using (var s = SHA256.Create()) return BitConverter.ToString(s.ComputeHash(b)).Replace("-", "").ToLowerInvariant(); }

    static string RaizProyecto(string desde)
    {
        var d = new DirectoryInfo(desde);
        while (d != null)
        {
            if (Directory.Exists(Path.Combine(d.FullName, "Logic")) && Directory.Exists(Path.Combine(d.FullName, "Scripts"))) return d.FullName;
            d = d.Parent;
        }
        return null;
    }

    [STAThread]
    static int Main(string[] args)
    {
        string rutaAfs = null, salida = null, huellas = null; bool pausa = true, generarHuellas = false;
        for (int i = 0; i < args.Length; i++)
        {
            if (args[i] == "--afs" && i + 1 < args.Length) rutaAfs = args[++i];
            else if (args[i] == "--salida" && i + 1 < args.Length) salida = args[++i];
            else if (args[i] == "--huellas" && i + 1 < args.Length) huellas = args[++i];
            else if (args[i] == "--generar-huellas") generarHuellas = true;
            else if (args[i] == "--sin-pausa") pausa = false;
        }
        int codigo = 0;
        try { codigo = Ejecutar(rutaAfs, salida, huellas, generarHuellas); }
        catch (Exception ex) { Console.WriteLine("ERROR: " + ex.Message); codigo = 1; }
        // sin consola de verdad (entrada redirigida, p. ej. desde un script) ReadKey lanza una excepción: no se espera
        if (pausa && !Console.IsInputRedirected) { Console.WriteLine(); Console.WriteLine("Pulsa una tecla para salir."); Console.ReadKey(true); }
        return codigo;
    }

    static int Ejecutar(string rutaAfs, string salida, string huellas, bool generarHuellas)
    {
        Console.OutputEncoding = Encoding.UTF8;
        Console.WriteLine("BT3Extractor - datos del disco original para el port de PSP (RemakePSPAlpha)");
        Console.WriteLine("Los datos extraídos son del propietario del juego: van a BT3Assets y NO se comparten.");
        Console.WriteLine();
        string exeDir = AppDomain.CurrentDomain.BaseDirectory;
        string raiz = RaizProyecto(exeDir) ?? RaizProyecto(Environment.CurrentDirectory);
        if (rutaAfs == null)
        {
            using (var dlg = new OpenFileDialog())
            {
                dlg.Title = "Elige PZS3US1.AFS de tu copia de Budokai Tenkaichi 3 (PS2 USA, SLUS-21678)";
                dlg.Filter = "PZS3US1.AFS|PZS3US1.AFS*|Archivos AFS|*.AFS*|Todos|*.*";
                if (dlg.ShowDialog() != DialogResult.OK) { Console.WriteLine("Cancelado."); return 1; }
                rutaAfs = dlg.FileName;
            }
        }
        if (salida == null)
        {
            if (raiz == null) throw new Exception("no encuentro la raíz del proyecto (carpeta con Logic y Scripts); usa --salida");
            salida = Path.Combine(raiz, "BT3Assets", "psp", "assets");
        }
        if (huellas == null) huellas = Path.Combine(exeDir, "huellas.txt");
        var afs = new Afs(rutaAfs);
        Console.WriteLine("AFS: " + rutaAfs + " (" + afs.Off.Length + " entradas)");
        if (afs.Off.Length != VERSION_AFS_ENTRADAS)
            throw new Exception("este AFS tiene " + afs.Off.Length + " entradas; el de SLUS-21678 tiene " + VERSION_AFS_ENTRADAS);
        Directory.CreateDirectory(salida);
        Console.WriteLine("Salida: " + salida);
        Console.WriteLine();
        var esperadas = LeerHuellas(huellas);
        var obtenidas = new SortedDictionary<string, string>(StringComparer.Ordinal);
        int distintos = 0, sinHuella = 0;
        Action<string, byte[]> guardar = (nombre, b) =>
        {
            File.WriteAllBytes(Path.Combine(salida, nombre), b);
            string h = Sha(b); obtenidas[nombre] = h;
            string e; string estado;
            if (!esperadas.TryGetValue(nombre, out e)) { estado = "sin huella"; sinHuella++; }
            else if (e == h) estado = "OK";
            else { estado = "DISTINTO"; distintos++; }
            Console.WriteLine(string.Format("  {0,-16} {1,9} bytes  {2}", nombre, b.Length, estado));
        };
        // todo el plantel del juego, con las reglas de Scripts/extraccion/exportar_todo.py: un fallo de una forma no para
        // el resto; forma base que falla -> fuera el personaje; transformación que falla o no cabe -> fuera esa forma;
        // paquete de efectos que no cabe (TEC_BUF / KB_BUF) o listado en efectos_omitidos.txt -> se borra
        var omitir = new HashSet<string>();
        string rutaOmit = raiz != null ? Path.Combine(raiz, "Scripts", "extraccion", "efectos_omitidos.txt") : null;
        if (rutaOmit != null && File.Exists(rutaOmit))
            foreach (var l in File.ReadAllLines(rutaOmit)) { var t = l.Split('#')[0].Trim(); if (t != "") omitir.Add(t); }
        var plantel = Plantel(afs);
        var formasOk = new Dictionary<int, int>(); // chara -> máscara de trajes, solo las formas que entran
        var partners = new SortedSet<int>();     // ids de partner de las técnicas (export_psp_partner.py)
        foreach (int c in plantel.SelectMany(p => p.Formas).Select(f => f.Chara).Distinct().OrderBy(x => x))
        {
            Console.WriteLine("Forma " + c + ":");
            try
            {
                var anim = ExportarAnimaciones(afs, c);
                guardar("c" + c + "_anim.bin", anim);
                var param = ExportarParams(afs, c);
                guardar("c" + c + "_param.bin", param);
                partners.UnionWith(ReferenciasPartner(param));
                Action<string, Func<byte[]>> opcional = (nombre, f) =>
                {
                    try { guardar(nombre, f()); } catch (Exception ex) { Console.WriteLine("  " + nombre + ": " + ex.Message); }
                };
                opcional("c" + c + "_camtec.bin", () => ExportarCamTec(afs, c));
                opcional("c" + c + "_lugar.bin", () => ExportarLugar(afs, c));
                opcional("c" + c + "_cuerpo.bin", () => ExportarCuerpo(afs, c));
                opcional("c" + c + "_carga.bin", () => ExportarCarga(afs, c));
                // como export_psp_efectos.py: r0..r4 y kb en orden; un fallo deja de escribir los siguientes
                try
                {
                    for (int n = 0; n < 5; n++)
                    {
                        var b = ExportarRanuraEft(afs, c, n);
                        string nombre = "c" + c + "_r" + n + ".bin";
                        if (b != null && b.Length <= TEC_BUF && !omitir.Contains(nombre)) guardar(nombre, b);
                        else
                        {
                            if (b != null) Console.WriteLine("  " + nombre + ": omitido (" + (omitir.Contains(nombre) ? "listado" : b.Length + " > TEC_BUF") + ")");
                            if (File.Exists(Path.Combine(salida, nombre))) File.Delete(Path.Combine(salida, nombre));
                        }
                    }
                    var kb = ExportarKbEft(afs, c);
                    string nkb = "c" + c + "_kb.bin";
                    if (kb.Length <= KB_BUF && !omitir.Contains(nkb)) guardar(nkb, kb);
                    else
                    {
                        Console.WriteLine("  " + nkb + ": omitido");
                        if (File.Exists(Path.Combine(salida, nkb))) File.Delete(Path.Combine(salida, nkb));
                    }
                }
                catch (Exception ex) { Console.WriteLine("  efectos: " + ex.Message); }
                opcional("c" + c + "_cara.bin", () => ExportarCara(afs, c));
                int trajes = 0;
                for (int n = 0; n < 8; n++)
                {
                    byte[] b = null;
                    try { b = ExportarModelo(afs, c, n); } catch (Exception ex) { Console.WriteLine("  traje " + n + ": " + ex.Message); }
                    if (b == null) continue;
                    if (b.Length > ARENA_MODELO) { Console.WriteLine("  traje " + n + ": no cabe (" + b.Length + ")"); continue; }
                    guardar("c" + c + "_n" + n + ".bin", b);
                    int trajeBoca = n;
                    opcional("c" + c + "_n" + n + "_boca.bin", () => ExportarBoca(afs, c, trajeBoca));
                    trajes |= 1 << n;
                }
                if ((trajes & 1) == 0) Console.WriteLine("  fuera: modelo traje 0");
                else if (anim.Length > ARENA_ANIM) Console.WriteLine("  fuera: animaciones " + anim.Length + " > ARENA_ANIM");
                else formasOk[c] = trajes;
            }
            catch (Exception ex) { Console.WriteLine("  fuera: " + ex.Message); }
        }
        // partners de las técnicas (export_psp_partner.py; las sombras de los objetos solo las escribe el script)
        Console.WriteLine("Partners de técnicas:");
        foreach (int v in partners)
        {
            try
            {
                if (v >= 0x100)
                {
                    int fid = 0xC1C + v;
                    var d = afs.Leer(fid);
                    if (d.Length <= 64) { Console.WriteLine("  o" + v + ": archivo vacío"); continue; }
                    var mod = ExportarModelo(afs, 0, 0, 0.1, fid);
                    if (mod == null) continue;
                    if (mod.Length > ARENA_PARTNER) { Console.WriteLine("  o" + v + ": no cabe (" + mod.Length + ")"); continue; }
                    guardar("o" + v + ".bin", mod);
                    var p = ExportarPartnerAnims(d);
                    if (p != null) guardar("o" + v + "_anim.bin", p);
                }
                else
                {
                    for (int t = 0; t < 8; t++)
                    {
                        var d = afs.Leer(0x590 + v * 10 + t);
                        if (d.Length <= 64) continue;
                        var p = ExportarPartnerAnims(d);
                        if (p != null) guardar("c" + v + "_n" + t + "_pmov.bin", p);
                    }
                }
            }
            catch (Exception ex) { Console.WriteLine("  partner " + v + ": " + ex.Message); }
        }
        // índice del plantel (roster.bin): personajes cuya forma base entra, con sus formas que entran
        var indice = new List<PersP>();
        foreach (var p in plantel)
        {
            if (!formasOk.ContainsKey(p.Formas[0].Chara)) continue;
            var q = new PersP { Nombre = p.Nombre };
            foreach (var f in p.Formas.Where(f => formasOk.ContainsKey(f.Chara)))
                q.Formas.Add(new FormaP { Nombre = f.Nombre, Chara = f.Chara, Stocks = f.Stocks, Trajes = formasOk[f.Chara] });
            indice.Add(q);
        }
        Console.WriteLine("Plantel: " + indice.Count + " personajes, " + indice.Sum(p => p.Formas.Count) + " formas");
        if (indice.Count > 0) guardar("roster.bin", EscribirRoster(indice));
        Console.WriteLine("Común:");
        guardar("comun_cortes.bin", ExportarComunCortes(afs));
        guardar("comun_animflags.bin", ExportarAnimFlags(afs));
        guardar("comun_eft.bin", ExportarComunEft(afs));
        guardar("tr_eft.bin", ExportarTrEft(afs));
        guardar("trazos_eft.bin", ExportarTrazosEft(afs));
        guardar("combate_fx.bin", ExportarCombateFx(afs));
        guardar("comun_ataques.bin", ExportarAtaques(afs));
        guardar("escenarios_lugar.bin", ExportarEscenariosLugar(afs));
        guardar("escenarios_inicio.bin", ExportarEscenariosInicio(afs));
        guardar("cadenas.bin", ExportarCadenas(afs));
        guardar("rayos.bin", ExportarRayos(afs));
        guardar("clases_modelo.bin", ExportarClasesModelo(afs));
        Console.WriteLine("Interfaz y aura:");
        guardar("hud_tex.bin", ExportarHudTex(afs));
        guardar("hud_combo_tex.bin", ExportarHudComboTex(afs));
        guardar("hud_aviso_tex.bin", ExportarHudAvisoTex(afs));
        guardar("aura_tex.bin", ExportarAuraTex(afs));
        guardar("aura_prm.bin", ExportarAuraPrm(afs));
        Console.WriteLine("Cielos de escenarios:");
        foreach (int esc in CIELOS)
        {
            byte[] mallas, texturas;
            ExportarCielo(afs, esc, out mallas, out texturas);
            string nn = esc.ToString("00");
            guardar("e" + nn + "_cielo.bin", mallas);
            guardar("e" + nn + "_cielo_tex.bin", texturas);
            ExportarMapa(afs, esc, out mallas, out texturas);
            guardar("e" + nn + "_mapa.bin", mallas);
            guardar("e" + nn + "_mapa_tex.bin", texturas);
            guardar("e" + nn + "_col.bin", ExportarColision(afs, esc));
            var pared = ExportarPared(afs, esc);
            if (pared != null) guardar("e" + nn + "_pared.bin", pared);
        }
        // paredes de los demás escenarios (el terreno y el cielo de esos salen de los scripts del mapa)
        for (int esc = 0; esc < 35; esc++)
        {
            if (CIELOS.Contains(esc)) continue;
            var pared = ExportarPared(afs, esc);
            if (pared != null) guardar("e" + esc.ToString("00") + "_pared.bin", pared);
        }
        // aviso de propiedad junto a los datos
        if (raiz != null)
        {
            string aviso = Path.Combine(raiz, "BT3Assets", "NO_COMPARTIR.txt");
            File.WriteAllText(aviso, "Esta carpeta contiene datos extraídos de Dragon Ball Z: Budokai Tenkaichi 3 (SLUS-21678).\r\n" +
                "Son propiedad de sus titulares. No la subas a ningún repositorio ni la compartas: cada desarrollador la genera\r\n" +
                "desde su propia copia del juego con Scripts/extractor_windows/BT3Extractor.exe (ver REGLAS_DEL_PROYECTO.md).\r\n", Encoding.UTF8);
        }
        if (generarHuellas)
        {
            File.WriteAllLines(huellas, new[] { "# SHA-256 de la salida de BT3Extractor para SLUS-21678 (no son datos del juego)" }
                .Concat(obtenidas.Select(kv => kv.Value + "  " + kv.Key)), new UTF8Encoding(false));
            Console.WriteLine("Huellas escritas en " + huellas);
        }
        Console.WriteLine();
        Console.WriteLine(string.Format("{0} archivos; {1} distintos de las huellas, {2} sin huella.", obtenidas.Count, distintos, sinHuella));
        if (distintos > 0) { Console.WriteLine("La extracción NO coincide con la de referencia: revisa el disco (¿es SLUS-21678 sin modificar?)."); return 2; }
        Console.WriteLine("Listo. Compila Logic (Logic/build.sh) y copia BT3Assets/psp a ms0:/PSP/GAME/<carpeta>.");
        return 0;
    }
}
