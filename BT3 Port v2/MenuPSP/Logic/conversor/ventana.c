/* El conversor de Windows: la ventana, el sonido, los diálogos y el proceso que convierte (Conversor/convertir.py). Lo que se ve es la escena
 * (escena.c), con los gráficos del disco de cada uno; hasta que hay un disco, una pantalla negra con un botón.
 *
 * Junto al .exe va la carpeta `app`: python, los guiones y los programas de la PSP. Lo que saca del disco queda en %LOCALAPPDATA%\BT3 PSP Converter.
 * Escrito por Claude para mofazz. */
#define COBJMACROS
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <mmsystem.h>
#include <ole2.h>
#include <shellapi.h>
#include <shlobj.h>
#include <shobjidl.h>
#include <windowsx.h>
#include <wlanapi.h>

#include <math.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <wchar.h>

#include "../psp/programa.h"
#include "../psp/sonido.h"
#include "etiquetas.h"
#include "gl.h"
#include "lengua.h"
#include "rotulos.h"
#include "pinta.h"
#include "sys/pad.h"

#define NOMBRE L"Dragon Ball Z: Budokai Tenkaichi 3 Definitive"
#define CARPETA L"BT3 PSP Converter"      /* la de %LOCALAPPDATA%: la de siempre, para no perder los ajustes */
#define RUTA 1200
#define BLOQUES 5
#define M_ZIP 1
#define M_MUSICA 2
#define M_EFECTOS 3
#define M_TRABAJO 4
#define M_CERO 5
#define M_QUITAR_PSP 6
#define M_LLENA 7
#define M_ONLINE 8
#define M_ISO 9
#define M_IDIOMA 20             /* y los siete siguientes */
#define M_ARTE 40               /* tres por cada cosa: la del juego, un archivo o nada */
#define ARTES 5

static HWND sV;
static wchar_t sApp[RUTA], sLocal[RUTA], sIni[RUTA], sCache[RUTA];
static wchar_t sDisco[RUTA], sSalida[RUTA], sPsp[RUTA], sTrabajo[RUTA], sFin[RUTA];
static s32 sSinPsp;                         /* the user turned off the copy to the PSP */
static wchar_t sArte[ARTES][RUTA];          /* lo que enseña la PSP en su menú: vacío, lo del juego; «no», nada; o un archivo */
static const wchar_t *const ARTE_CLAVE[ARTES] = { L"icon", L"splash", L"background", L"xmb_music", L"xmb_video" };
static s32 sIso, sZip, sSinMusica, sDeCero, sLlena, sHayGl, sEscena, sPuesta, sAcabado;
static CRITICAL_SECTION sCerrojo;           /* el sonido */
static volatile LONG sDialogo, sTrabajando, sBuscando, sBuscado; /* un diálogo abierto; 1 el menú, 2 el juego, 3 aemu; se busca el disco */
static HANDLE sProceso, sTarea;
static u32 sPad;
static LARGE_INTEGER sFrecuencia;
static char sUltimo[1200];
static volatile s32 sPagina;                /* la página «Online» está abierta */
static f32 sRatonX = -1, sRatonY = -1;      /* en 480 x 272 */
static wchar_t sServidor[100] = L"socom.cc", sFaltaWifi[RUTA], sWifi[40];
static volatile s32 sMil;                   /* el progreso, en tantos por mil */
static volatile s32 sListo;                 /* el menú del juego ya está sacado */

/* ---- Texto y registro ---- */

void Registro(const char *f, ...)
{
    (void)f;
}

/* `f`, en inglés: sale en el idioma elegido. El texto lo dibuja Rotulo_Mensaje; el del juego solo tiene ASCII y se deja vacío. */
static void decir(const char *f, ...)
{
    char t[sizeof sUltimo];
    va_list a;

    va_start(a, f);
    vsnprintf(t, sizeof t, T(f), a);
    va_end(a);
    t[sizeof t - 1] = 0;
    memcpy(sUltimo, t, sizeof t);
}

void Error_Archivo(const char *nombre)
{
    wchar_t t[600], n[200];

    /* la copia del menú está mal: se vuelve a sacar la próxima vez */
    swprintf(t, 400, L"%ls\\listo.txt", sCache);
    DeleteFileW(t);
    MultiByteToWideChar(CP_UTF8, 0, nombre, -1, n, 200);
    swprintf(t, 600, TW("A file is missing: %ls\n\nClose the converter and open it again."), n);
    MessageBoxW(sV, t, NOMBRE, MB_ICONERROR);
    ExitProcess(1);
}

/* El final de una ruta, para enseñarla: lo que quepa, en ASCII. */
static const char *corta(const wchar_t *ruta)
{
    static char sal[4][40];
    static s32 k;
    char *d = sal[k = (k + 1) & 3];
    s32 n = wcslen(ruta), i, j = 0;

    if (n > 34) {
        ruta += n - 31;
        strcpy(d, "...");
        j = 3;
    }
    for (i = 0; ruta[i] != 0 && j < 38; i++)
        d[j++] = ruta[i] >= 32 && ruta[i] < 127 ? ruta[i] : '?';
    d[j] = 0;
    return d;
}

/* ---- Ajustes ---- */

static void guardar(const wchar_t *clave, const wchar_t *valor)
{
    WritePrivateProfileStringW(L"BT3", clave, valor, sIni);
}

static void guardar_si(const wchar_t *clave, s32 si)
{
    guardar(clave, si ? L"1" : L"0");
}

/* A path on a memory card or a USB drive: slow, and the PSP card has no room for anything but the game. */
static s32 en_tarjeta(const wchar_t *ruta)
{
    wchar_t r[4] = { ruta[0], L':', L'\\', 0 };

    return ruta[0] != 0 && ruta[1] == L':' && GetDriveTypeW(r) != DRIVE_FIXED;
}

static u64 libre(const wchar_t *carpeta)
{
    ULARGE_INTEGER n = { { 0 } };

    return GetDiskFreeSpaceExW(carpeta, &n, NULL, NULL) ? n.QuadPart : 0;
}

/* Where the game goes on the PC, without asking: next to the converter if there is room, or on the drive with the most. Not on the Desktop or in
 * Documents, which many people have synced to the cloud. */
static void elegir_salida(void)
{
    const DWORD unidades = GetLogicalDrives();
    wchar_t t[RUTA], r[4] = L"?:\\";
    u64 mas = 0;
    s32 i;

    wcscpy(t, sApp);
    *wcsrchr(t, L'\\') = 0;
    if (!en_tarjeta(t) && wcsstr(t, L"OneDrive") == NULL && wcslen(t) < 120 && libre(t) > 7000000000ull) {
        swprintf(sSalida, RUTA, L"%ls\\Finished game", t);
        return;
    }
    for (i = 2; i < 26; i++) {
        r[0] = (wchar_t)(L'A' + i);
        if ((unidades >> i & 1) && GetDriveTypeW(r) == DRIVE_FIXED && libre(r) > mas) {
            mas = libre(r);
            swprintf(sSalida, RUTA, L"%lc:\\Dragon Ball Z - Budokai Tenkaichi 3 Definitive", r[0]);
        }
    }
}

/* The PSP, or its card in a reader: the first removable drive with a PSP\GAME folder. */
static s32 buscar_psp(void)
{
    const DWORD unidades = GetLogicalDrives();
    const UINT antes = SetErrorMode(SEM_FAILCRITICALERRORS);
    wchar_t t[20];
    s32 i;

    sPsp[0] = 0;
    for (i = 2; i < 26 && sPsp[0] == 0 && !sSinPsp; i++) {
        DWORD a;

        swprintf(t, 20, L"%lc:\\", (wchar_t)(L'A' + i));
        if (!(unidades >> i & 1) || GetDriveTypeW(t) != DRIVE_REMOVABLE)
            continue;
        swprintf(t, 20, L"%lc:\\PSP\\GAME", (wchar_t)(L'A' + i));
        a = GetFileAttributesW(t);
        if (a != INVALID_FILE_ATTRIBUTES && (a & FILE_ATTRIBUTE_DIRECTORY))
            wcscpy(sPsp, t);
    }
    SetErrorMode(antes);
    return sPsp[0] != 0;
}

static void leer_ajustes(void)
{
    HANDLE f;
    DWORD n;

    /* con la marca, el archivo es Unicode: las rutas pueden llevar cualquier letra */
    f = CreateFileW(sIni, GENERIC_WRITE, 0, NULL, CREATE_NEW, 0, NULL);
    if (f != INVALID_HANDLE_VALUE) {
        WriteFile(f, "\xFF\xFE", 2, &n, NULL);
        CloseHandle(f);
    }
    GetPrivateProfileStringW(L"BT3", L"disc", L"", sDisco, RUTA, sIni);
    /* "save_to" and not "output": older versions let the PSP card itself be chosen there */
    GetPrivateProfileStringW(L"BT3", L"save_to", L"", sSalida, RUTA, sIni);
    GetPrivateProfileStringW(L"BT3", L"working", L"", sTrabajo, RUTA, sIni);
    sSinPsp = GetPrivateProfileIntW(L"BT3", L"no_psp", 0, sIni);
    if (en_tarjeta(sTrabajo))
        sTrabajo[0] = 0;
    sZip = GetPrivateProfileIntW(L"BT3", L"zip", 0, sIni);
    sIso = GetPrivateProfileIntW(L"BT3", L"iso", 0, sIni);
    for (n = 0; n < ARTES; n++) {
        GetPrivateProfileStringW(L"BT3", ARTE_CLAVE[n], L"", sArte[n], RUTA, sIni);
        if (wcscmp(sArte[n], L"no") != 0 && GetFileAttributesW(sArte[n]) == INVALID_FILE_ATTRIBUTES)
            sArte[n][0] = 0;
    }
    sSinMusica = GetPrivateProfileIntW(L"BT3", L"mute_music", 0, sIni);
    if (sDisco[0] != 0 && GetFileAttributesW(sDisco) == INVALID_FILE_ATTRIBUTES)
        sDisco[0] = 0;
    if (sSalida[0] == 0 || en_tarjeta(sSalida) || GetFileAttributesW(sSalida) == INVALID_FILE_ATTRIBUTES)
        elegir_salida();
    buscar_psp();
}

static s32 existe(const wchar_t *carpeta, const wchar_t *nombre)
{
    wchar_t t[RUTA + 100];

    swprintf(t, RUTA + 100, L"%ls\\%ls", carpeta, nombre);
    return GetFileAttributesW(t) != INVALID_FILE_ATTRIBUTES;
}

/* ---- Sonido ---- */

static u32 sDentro;

u32 Sonido_Bloquear(void)
{
    EnterCriticalSection(&sCerrojo);
    return ++sDentro;
}

void Sonido_Soltar(u32 antes)
{
    (void)antes;
    sDentro--;
    LeaveCriticalSection(&sCerrojo);
}

void Sonido_Esperar(s32 us)
{
    Sleep(us / 1000 + 1);
}

static FILE *sSon[8];

s32 Sonido_ArchivoAbrir(const char *ruta, s32 *tam)
{
    s32 i;

    for (i = 0; i < 8 && sSon[i] != NULL; i++)
        ;
    if (i == 8 || (sSon[i] = fopen(ruta, "rb")) == NULL)
        return SONIDO_NO_EXISTE;
    fseek(sSon[i], 0, SEEK_END);
    *tam = ftell(sSon[i]);
    return i;
}

s32 Sonido_ArchivoLeer(s32 a, s32 pos, void *d, s32 n)
{
    return fseek(sSon[a], pos, SEEK_SET) != 0 ? -1 : (s32)fread(d, 1, n, sSon[a]);
}

void Sonido_ArchivoCerrar(s32 a)
{
    fclose(sSon[a]);
    sSon[a] = NULL;
}

static DWORD WINAPI lector(void *x)
{
    for (;;) {
        while (Sonido_Leer())
            ;
        Sleep(4);
    }
    return 0;
}

static DWORD WINAPI altavoz(void *x)
{
    static s16 muestras[BLOQUES][2 * SONIDO_BLOQUE];
    static WAVEHDR cab[BLOQUES];
    WAVEFORMATEX f = { WAVE_FORMAT_PCM, 2, SONIDO_HZ, SONIDO_HZ * 4, 4, 16, 0 };
    HANDLE aviso = CreateEventW(NULL, FALSE, FALSE, NULL);
    HWAVEOUT w;
    s32 i;

    if (waveOutOpen(&w, WAVE_MAPPER, &f, (DWORD_PTR)aviso, 0, CALLBACK_EVENT) != MMSYSERR_NOERROR) {
        Sonido_SinAltavoz();
        return 0;
    }
    for (i = 0; i < BLOQUES; i++) {
        cab[i].lpData = (char *)muestras[i];
        cab[i].dwBufferLength = sizeof muestras[i];
        waveOutPrepareHeader(w, &cab[i], sizeof cab[i]);
        cab[i].dwFlags |= WHDR_DONE;
    }
    for (;;) {
        for (i = 0; i < BLOQUES; i++) {
            if (!(cab[i].dwFlags & WHDR_DONE))
                continue;
            EnterCriticalSection(&sCerrojo);
            Sonido_Mezclar(muestras[i], SONIDO_BLOQUE);
            LeaveCriticalSection(&sCerrojo);
            cab[i].dwFlags &= ~WHDR_DONE;
            waveOutWrite(w, &cab[i], sizeof cab[i]);
        }
        WaitForSingleObject(aviso, 100);
    }
    return 0;
}

/* ---- El proceso que convierte ---- */

/* Un argumento entre comillas; la barra del final (una unidad, «E:\») se dobla. */
static void poner(wchar_t *orden, const wchar_t *arg)
{
    size_t n = wcslen(arg);

    wcscat(orden, L" \"");
    wcscat(orden, arg);
    if (n > 0 && arg[n - 1] == L'\\')
        wcscat(orden, L"\\");
    wcscat(orden, L"\"");
}

static void linea(char *l, HANDLE diario)
{
    DWORD n;
    char *p;

    if (diario != INVALID_HANDLE_VALUE) {
        WriteFile(diario, l, strlen(l), &n, NULL);
        WriteFile(diario, "\r\n", 2, &n, NULL);
    }
    if (l[0] != '@')
        return;
    if (strncmp(l, "@P ", 3) == 0) {
        sMil = strtol(l + 3, &p, 10);
        while (*p == ' ')
            p++;
        for (l = p; *l != 0; l++)
            if (*l == '|')
                *l = '\n';
        decir("%s", p);         /* ya viene en el idioma */
    } else if (strncmp(l, "@ERROR ", 7) == 0) {
        decir("%s", l + 7);
        sAcabado = -1;
    } else if (strncmp(l, "@WIFI ", 6) == 0) {
        MultiByteToWideChar(CP_UTF8, 0, l + 6, -1, sFaltaWifi, RUTA);
    } else if (strncmp(l, "@FIN ", 5) == 0) {
        MultiByteToWideChar(CP_UTF8, 0, l + 5, -1, sFin, RUTA);
        sAcabado = 1;
    }
}

static DWORD WINAPI convertir(void *orden)
{
    SECURITY_ATTRIBUTES sa = { sizeof sa, NULL, TRUE };
    STARTUPINFOW si = { sizeof si };
    PROCESS_INFORMATION pi;
    HANDLE lee, escribe, diario;
    wchar_t t[RUTA];
    char buf[4096], l[2000];
    DWORD n, i;
    s32 k = 0, que = sTrabajando;

    sAcabado = 0;
    swprintf(t, RUTA, L"%ls\\log.txt", sLocal);
    diario = CreateFileW(t, GENERIC_WRITE, FILE_SHARE_READ, NULL, CREATE_ALWAYS, 0, NULL);
    CreatePipe(&lee, &escribe, &sa, 0);
    SetHandleInformation(lee, HANDLE_FLAG_INHERIT, 0);
    si.dwFlags = STARTF_USESTDHANDLES;
    si.hStdOutput = si.hStdError = escribe;
    /* en una tarea: al cancelar o al cerrar la ventana acaban también los procesos que haya abierto */
    sTarea = CreateJobObjectW(NULL, NULL);
    if (sTarea != NULL) {
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION j = { 0 };

        j.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(sTarea, JobObjectExtendedLimitInformation, &j, sizeof j);
    }
    swprintf(t, RUTA, L"%ls\\python", sApp);
    if (CreateProcessW(NULL, orden, NULL, NULL, TRUE, CREATE_NO_WINDOW | CREATE_SUSPENDED | BELOW_NORMAL_PRIORITY_CLASS, NULL, t, &si, &pi)) {
        if (sTarea != NULL)
            AssignProcessToJobObject(sTarea, pi.hProcess);
        sProceso = pi.hProcess;
        ResumeThread(pi.hThread);
        CloseHandle(escribe);
        while (ReadFile(lee, buf, sizeof buf, &n, NULL) && n > 0)
            for (i = 0; i < n; i++)
                if (buf[i] == '\n' || k == (s32)sizeof l - 1) {
                    l[k] = 0;
                    linea(l, diario);
                    k = 0;
                } else if (buf[i] != '\r') {
                    l[k++] = buf[i];
                }
        WaitForSingleObject(pi.hProcess, INFINITE);
        sProceso = NULL;
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
    } else {
        CloseHandle(escribe);
        decir("I can't start the converter's engine.\nExtract the whole ZIP first, then open the .exe.");
        sAcabado = -1;
    }
    CloseHandle(lee);
    if (diario != INVALID_HANDLE_VALUE)
        CloseHandle(diario);
    if (sTarea != NULL)
        CloseHandle(sTarea);
    sTarea = NULL;
    if (sAcabado == 0) {
        decir("Stopped. Nothing is lost: choose Convert\nand it will carry on from here.");
        sAcabado = -1;
    }
    free(orden);
    if (que == 1) {
        if (sAcabado == 1)
            sListo = 1;
        else
            sDisco[0] = 0;
    } else if (que == 3) {
        sMil = 0;
        if (sAcabado == 1 && sFaltaWifi[0] != 0)
            ShellExecuteW(sV, L"open", L"notepad.exe", sFaltaWifi, NULL, SW_SHOWNORMAL);
    } else {
        Escena_Ocupado(0);
        if (sAcabado == 1) {
            Escena_Fanfarria();
            sDeCero = 0;
            guardar(L"result", sFin);
        } else {
            sMil = 0;
        }
    }
    FlashWindow(sV, TRUE);
    InterlockedExchange(&sTrabajando, 0);
    return 0;
}

static void lanzar(s32 que)
{
    static const wchar_t *const ORDEN[ARTES] = { L" --icono", L" --splash", L" --fondo", L" --musica", L" --video" };
    wchar_t *o;
    s32 i;

    if (InterlockedCompareExchange(&sTrabajando, que, 0) != 0)
        return;
    o = calloc(RUTA * 12, sizeof *o);
    swprintf(o, RUTA, L"\"%ls\\python\\python.exe\" -B -X utf8 \"%ls\\Conversor\\convertir.py\" %ls", sApp, sApp, que == 1 ? L"menu" : que == 2 ? L"juego" : L"online");
    wcscat(o, L" --idioma ");
    wcscat(o, Lengua_Codigo(Lengua_Cual()));
    if (que != 3) {
        wcscat(o, L" --disco");
        poner(o, sDisco);
    }
    if (que == 1) {
        wcscat(o, L" --cache");
        poner(o, sCache);
    } else if (que == 3) {
        sFaltaWifi[0] = 0;
        wcscat(o, L" --psp");
        poner(o, sPsp);
        if (sWifi[0] != 0) {
            wcscat(o, L" --wifi");
            poner(o, sWifi);
        }
    } else {
        wcscat(o, L" --salida");
        poner(o, sSalida);
        wcscat(o, L" --trabajo");
        if (sTrabajo[0] != 0) {
            poner(o, sTrabajo);
        } else {
            /* junto al resultado: en la misma unidad no ocupa el doble */
            wchar_t t[RUTA + 40];

            swprintf(t, RUTA + 40, L"%ls\\BT3 working files", sSalida);
            poner(o, t);
        }
        if (sPsp[0] != 0) {
            wcscat(o, L" --psp");
            poner(o, sPsp);
        }
        if (sZip)
            wcscat(o, L" --zip");
        if (sIso)
            wcscat(o, L" --iso");
        for (i = 0; i < ARTES; i++)
            if (sArte[i][0] != 0) {
                wcscat(o, ORDEN[i]);
                poner(o, sArte[i]);
            }
        if (sDeCero)
            wcscat(o, L" --de-cero");
        Escena_Ocupado(1);
    }
    sMil = 0;
    CloseHandle(CreateThread(NULL, 0, convertir, o, 0, NULL));
}

static void cancelar(void)
{
    if (sTarea != NULL)
        TerminateJobObject(sTarea, 1);
    else if (sProceso != NULL)
        TerminateProcess(sProceso, 1);
}

/* ---- Diálogos: en su propio hilo, para que el menú siga moviéndose y sonando ---- */

typedef enum { D_DISCO, D_SALIDA, D_PSP, D_TRABAJO, D_ARTE } Pregunta;        /* D_ARTE, y las cuatro siguientes: una por cada sArte */

static s32 elegir(Pregunta que, wchar_t *sal)
{
    const COMDLG_FILTERSPEC DISCOS[] = { { TW("PS2 disc (ISO, or SLUS_216.78 in its folder)"), L"*.iso;*.bin;*.img;SLUS_216.78" }, { TW("All files"), L"*.*" } };
    const COMDLG_FILTERSPEC IMAGENES[] = { { TW("Pictures"), L"*.png;*.jpg;*.jpeg;*.bmp;*.webp;*.gif;*.tif;*.tiff" }, { TW("All files"), L"*.*" } },
                            SONIDOS[] = { { TW("Music, or a video with music"), L"*.mp3;*.wav;*.ogg;*.flac;*.m4a;*.aac;*.opus;*.wma;*.at3;*.mp4;*.mkv;*.webm" }, { TW("All files"), L"*.*" } },
                            VIDEOS[] = { { TW("Videos"), L"*.mp4;*.mkv;*.webm;*.avi;*.mov;*.wmv;*.mpg;*.gif" }, { TW("All files"), L"*.*" } };
    static const char *const TITULOS[] = { "Choose your Budokai Tenkaichi 3 disc image (PS2, USA)", "Choose your work folder: the PSP game is made and kept there",
                                           "Choose your PSP or its memory card", "Choose a folder for the temporary files", "Choose the icon (144 x 80)",
                                           "Choose the splash art (310 x 180; it can be transparent)", "Choose the background (480 x 272)",
                                           "Choose the music (the first 29 seconds are used)", "Choose the video (the first 12 seconds are used)" };
    IFileOpenDialog *d;
    IShellItem *cual;
    DWORD op;
    wchar_t *ruta;
    s32 bien = 0;

    if (FAILED(CoCreateInstance(&CLSID_FileOpenDialog, NULL, CLSCTX_INPROC_SERVER, &IID_IFileOpenDialog, (void **)&d)))
        return 0;
    IFileOpenDialog_GetOptions(d, &op);
    IFileOpenDialog_SetOptions(d, op | FOS_NOCHANGEDIR | FOS_FORCEFILESYSTEM | (que == D_DISCO || que >= D_ARTE ? FOS_FILEMUSTEXIST : FOS_PICKFOLDERS));
    IFileOpenDialog_SetTitle(d, TW(TITULOS[que]));
    if (que == D_DISCO)
        IFileOpenDialog_SetFileTypes(d, 2, DISCOS);
    else if (que >= D_ARTE)
        IFileOpenDialog_SetFileTypes(d, 2, que < D_ARTE + 3 ? IMAGENES : que == D_ARTE + 3 ? SONIDOS : VIDEOS);
    if (SUCCEEDED(IFileOpenDialog_Show(d, sV)) && SUCCEEDED(IFileOpenDialog_GetResult(d, &cual))) {
        if (SUCCEEDED(IShellItem_GetDisplayName(cual, SIGDN_FILESYSPATH, &ruta))) {
            if (wcslen(ruta) < RUTA - 100) {
                wcscpy(sal, ruta);
                bien = 1;
            }
            CoTaskMemFree(ruta);
        }
        IShellItem_Release(cual);
    }
    IFileOpenDialog_Release(d);
    return bien;
}

static void siguiente(void)
{
    if (sDisco[0] == 0)
        decir("Choose your PS2 disc image, or drop it here.");
    else if (buscar_psp())
        decir("Ready! Choose Convert.\nPSP found: it will be copied to %s", corta(sPsp));
    else if (sSinPsp)
        decir("Ready! Choose Convert.\nIt will be saved on this PC.");
    else
        decir("Ready! Choose Convert.\nConnect your PSP now to copy it there too.");
}

static DWORD WINAPI buscar(void *x);

static DWORD WINAPI preguntar(void *x)
{
    Pregunta que = (Pregunta)(INT_PTR)x;
    static wchar_t r[RUTA];

    CoInitializeEx(NULL, COINIT_APARTMENTTHREADED);
    if (elegir(que, r)) {
        if (que == D_SALIDA) {
            if (en_tarjeta(r)) {
                decir("That's a memory card. Choose a folder on your PC:\nthe game is copied to the PSP by itself.");
            } else {
                wcscpy(sSalida, r);
                guardar(L"save_to", r);
                decir("The game will be saved to\n%s", corta(sSalida));
            }
        } else if (que == D_PSP) {
            (void)r;
        } else if (que >= D_ARTE) {
            wcscpy(sArte[que - D_ARTE], r);
            guardar(ARTE_CLAVE[que - D_ARTE], r);
            decir("This file will be used. Choose Convert to make the game with it:\n%s", corta(r));
        } else if (que == D_TRABAJO) {
            if (en_tarjeta(r)) {
                decir("Choose a folder on your PC, not on a card.");
            } else {
                wcscpy(sTrabajo, r);
                guardar(L"working", r);
                decir("Temporary files will go to\n%s", corta(sTrabajo));
            }
        } else {
            wcscpy(sDisco, r);
            guardar(L"disc", r);
            if (sEscena)
                siguiente();
            else {
                decir("Loading the menu from your disc...\n%s", corta(sDisco));
                lanzar(1);
            }
        }
    }
    CoUninitialize();
    InterlockedExchange(&sDialogo, 0);
    /* al empezar se pregunta por la ISO; si se cierra sin elegir ninguna, se busca, una sola vez */
    if (que == D_DISCO && sDisco[0] == 0 && !sEscena && InterlockedCompareExchange(&sBuscado, 1, 0) == 0) {
        decir("Looking for your Budokai Tenkaichi 3 ISO...\nYou can also click to choose it.");
        sBuscando = 1;
        CloseHandle(CreateThread(NULL, 0, buscar, NULL, 0, NULL));
    }
    return 0;
}

static void abrir_dialogo(Pregunta que)
{
    if (InterlockedCompareExchange(&sDialogo, 1, 0) == 0)
        CloseHandle(CreateThread(NULL, 0, preguntar, (void *)(INT_PTR)que, 0, NULL));
}

/* ---- Las opciones ---- */

const Imagen *Programa_Etiqueta(s32 opcion, s32 encendida)
{
    static const char *const NOMBRES[] = { "Work Folder", "PS2 Disc Image", "Find PSP", "Convert", NULL, "Open Result" };

    if (opcion == ETI_TITULO)
        return Etiquetas_Buscar(opcion, encendida);
    if (opcion == OPC_CONVERTIR && sTrabajando == 2)
        return Rotulo_Etiqueta(30, TW("Cancel"), encendida);
    return opcion >= 0 && opcion <= OPC_ABRIR && NOMBRES[opcion] != NULL ? Rotulo_Etiqueta(opcion, TW(NOMBRES[opcion]), encendida) : NULL;
}

static void explicar(s32 opcion)
{
    switch (opcion) {
    case OPC_SALIDA:
        decir("The game is made and kept on your PC here (you can change it):\n%s", corta(sSalida));
        break;
    case OPC_DISCO:
        if (sDisco[0] == 0)
            decir("Choose your own Budokai Tenkaichi 3 disc\n(PS2, USA), as an ISO or a folder.");
        else
            decir("Your PS2 disc:\n%s", corta(sDisco));
        break;
    case OPC_PSP:
        if (sSinPsp)
            decir("Not copying to the PSP.\nChoose this to turn it back on.");
        else if (buscar_psp())
            decir("PSP found! The game will be copied to\n%s", corta(sPsp));
        else
            decir("No PSP found. Connect it by USB, or put its\ncard in a reader, and it's detected by itself.");
        break;
    case OPC_CONVERTIR:
        siguiente();
        break;
    case OPC_ABRIR:
        decir("Open the folder with the finished game.\nRight-click anywhere for more options.");
        break;
    }
}

void Programa_Opcion(s32 opcion)
{
    if (sTrabajando == 3)
        return;
    if (sTrabajando == 2) {
        if (opcion == OPC_CONVERTIR && MessageBoxW(sV, TW("Stop converting? What's already done is kept, and it will carry on from there next time."), NOMBRE,
                                                   MB_YESNO | MB_ICONQUESTION) == IDYES)
            cancelar();
        return;
    }
    switch (opcion) {
    case OPC_SALIDA: abrir_dialogo(D_SALIDA); break;
    case OPC_DISCO: abrir_dialogo(D_DISCO); break;
    case OPC_PSP:
        if (sSinPsp)
            guardar_si(L"no_psp", sSinPsp = 0);
        explicar(OPC_PSP);
        break;
    case OPC_CONVERTIR:
        if (sDisco[0] == 0) {
            abrir_dialogo(D_DISCO);
        } else {
            buscar_psp();
            CreateDirectoryW(sSalida, NULL);
            lanzar(2);
        }
        break;
    case OPC_ABRIR:
        if (sFin[0] == 0)
            GetPrivateProfileStringW(L"BT3", L"result", L"", sFin, RUTA, sIni);
        if (sFin[0] == 0 || GetFileAttributesW(sFin) == INVALID_FILE_ATTRIBUTES) {
            decir("There's nothing to open yet.\nChoose Convert first.");
        } else {
            wchar_t t[RUTA + 20];

            swprintf(t, RUTA + 20, L"/select,\"%ls\"", sFin);
            ShellExecuteW(sV, L"open", L"explorer.exe", t, NULL, SW_SHOWNORMAL);
        }
        break;
    }
}

static void pantalla_llena(void)
{
    static RECT antes;
    MONITORINFO m = { sizeof m };

    sLlena = !sLlena;
    if (sLlena) {
        GetWindowRect(sV, &antes);
        GetMonitorInfoW(MonitorFromWindow(sV, MONITOR_DEFAULTTONEAREST), &m);
        SetWindowLongW(sV, GWL_STYLE, WS_POPUP | WS_VISIBLE);
        SetWindowPos(sV, HWND_TOP, m.rcMonitor.left, m.rcMonitor.top, m.rcMonitor.right - m.rcMonitor.left, m.rcMonitor.bottom - m.rcMonitor.top,
                     SWP_FRAMECHANGED);
    } else {
        SetWindowLongW(sV, GWL_STYLE, WS_OVERLAPPEDWINDOW | WS_VISIBLE);
        SetWindowPos(sV, NULL, antes.left, antes.top, antes.right - antes.left, antes.bottom - antes.top, SWP_FRAMECHANGED | SWP_NOZORDER);
    }
}

/* ---- Online: los pasos, y aemu a la tarjeta (Online/instalar_aemu.py) ---- */

static void abrir_pagina(s32 si)
{
    sPagina = si;
    if (si) {
        if (sTrabajando == 0)
            decir("Connect your PSP by USB and choose Install aemu.");
    } else if (sTrabajando == 0) {
        explicar(Escena_Opcion());
    }
}

/* El nombre del wifi de este PC, si Windows lo dice. */
static s32 wifi_del_pc(wchar_t *sal, s32 cabe)
{
    WLAN_INTERFACE_INFO_LIST *lista = NULL;
    HANDLE h;
    DWORD v, n;
    s32 bien = 0;

    if (WlanOpenHandle(2, NULL, &v, &h) != ERROR_SUCCESS)
        return 0;
    if (WlanEnumInterfaces(h, NULL, &lista) == ERROR_SUCCESS && lista != NULL) {
        DWORD i;

        for (i = 0; i < lista->dwNumberOfItems && !bien; i++) {
            WLAN_CONNECTION_ATTRIBUTES *c = NULL;

            if (lista->InterfaceInfo[i].isState != wlan_interface_state_connected ||
                WlanQueryInterface(h, &lista->InterfaceInfo[i].InterfaceGuid, wlan_intf_opcode_current_connection, NULL, &n, (void **)&c, NULL) != ERROR_SUCCESS)
                continue;
            n = c->wlanAssociationAttributes.dot11Ssid.uSSIDLength;
            if (n > 0 && n <= 32) {
                v = MultiByteToWideChar(CP_UTF8, 0, (char *)c->wlanAssociationAttributes.dot11Ssid.ucSSID, n, sal, cabe - 1);
                sal[v] = 0;
                bien = v > 0;
            }
            WlanFreeMemory(c);
        }
        WlanFreeMemory(lista);
    }
    WlanCloseHandle(h, NULL);
    return bien;
}

static void instalar_aemu(void)
{
    const s32 antes = sSinPsp;
    wchar_t t[1200], f[60];
    WIN32_FILE_ATTRIBUTE_DATA a;
    s32 hay;

    if (sTrabajando != 0)
        return;
    sSinPsp = 0;                        /* aquí la PSP hace falta aunque el juego no se copie */
    hay = buscar_psp();
    sSinPsp = antes;
    if (!hay) {
        decir("No PSP found. Connect it by USB, or put its\ncard in a reader, and it's detected by itself.");
        return;
    }
    sWifi[0] = 0;
    swprintf(f, 60, L"%lc:\\seplugins\\hotspot.txt", sPsp[0]);
    /* si la tarjeta ya lo tiene puesto no se pregunta */
    if ((!GetFileAttributesExW(f, GetFileExInfoStandard, &a) || a.nFileSizeLow == 0) && wifi_del_pc(sWifi, 40)) {
        s32 r;

        swprintf(t, 1200, TW("This PC uses the Wi-Fi \"%ls\". Is it the one your PSP uses?\n\nIt has to be a 2.4 GHz network."), sWifi);
        r = MessageBoxW(sV, t, NOMBRE, MB_YESNOCANCEL | MB_ICONQUESTION);
        if (r == IDCANCEL)
            return;
        if (r != IDYES)
            sWifi[0] = 0;
    }
    lanzar(3);
}

static void poner_idioma(s32 cual)
{
    Lengua_Poner(cual);
    guardar(L"language", Lengua_Codigo(cual));
    Rotulo_Olvidar();
    if (sTrabajando != 0)
        return;                         /* lo que diga el proceso sigue en el de antes hasta que acabe */
    if (sPagina)
        abrir_pagina(1);
    else if (sEscena)
        explicar(Escena_Opcion());
    else
        decir("Budokai Tenkaichi 3 for PS2, USA version.\nYou can also drop the file here.");
}

static HMENU lista_de_idiomas(void)
{
    HMENU m = CreatePopupMenu();
    s32 i;

    for (i = 0; i < IDIOMAS; i++)
        AppendMenuW(m, MF_STRING | (i == Lengua_Cual() ? MF_CHECKED : 0), M_IDIOMA + i, Lengua_Nombre(i));
    return m;
}

static void elegir_idioma(void)
{
    HMENU m = lista_de_idiomas();
    POINT p;
    s32 cual;

    GetCursorPos(&p);
    cual = TrackPopupMenu(m, TPM_RETURNCMD, p.x, p.y, 0, sV, NULL);
    DestroyMenu(m);
    if (cual >= M_IDIOMA)
        poner_idioma(cual - M_IDIOMA);
}

/* ---- Lo que va encima de la escena, en 480 x 272: el mensaje, los dos botones de arriba y la página «Online» ---- */

typedef struct { f32 x, y, w, h; } Caja;
static const Caja C_MENSAJE = { 14, 204, 392, 62 }, C_IDIOMA = { 236, 6, 118, 21 }, C_ONLINE = { 236, 32, 118, 21 }, C_PERSONAL = { 236, 58, 118, 21 }, C_PAGINA = { 8, 6, 464, 260 },
                  C_INSTALAR = { 22, 222, 214, 21 }, C_ATRAS = { 340, 222, 118, 21 };

static s32 dentro_de(const Caja *c)
{
    return sRatonX >= c->x && sRatonX < c->x + c->w && sRatonY >= c->y && sRatonY < c->y + c->h;
}

s32 Programa_Extras(void)
{
    return sPagina ? 8 : 4;
}

static void poner_caja(Dibujo *d, const Imagen *im, const Caja *c)
{
    s32 i;

    if (im == NULL)
        return;
    d->piezas = 1;
    d->im = im;
    for (i = 0; i < 4; i++) {
        d->v[0][i].x = c->x + (i & 1 ? c->w : 0);
        d->v[0][i].y = c->y + (i & 2 ? c->h : 0);
        d->v[0][i].u = i & 1 ? 1 : 0;
        d->v[0][i].v = i & 2 ? 1 : 0;
    }
    d->caja[0] = d->caja[1] = 0;
    d->caja[2] = REC_ANCHO;
    d->caja[3] = REC_ALTO;
}

static const Imagen *pagina(void)
{
    static wchar_t paso3[700];
    const wchar_t *pasos[5];

    swprintf(paso3, 700, TW("On the PC, open PPSSPP 1.20.1 or later. In Settings > Networking, turn on networking and choose this ad hoc server: %ls"), sServidor);
    pasos[0] = TW("PSP: you need custom firmware (ARK or PRO) and a 2.4 GHz Wi-Fi network. In Settings > Network Settings > Infrastructure Mode, create the connection and "
                  "test it. If your Wi-Fi uses WPA2, turn on WPA2 Support in ARK first.");
    pasos[1] = TW("Connect the PSP by USB and choose Install aemu. It takes the PSP's ad hoc mode over the internet. Then restart the PSP.");
    pasos[2] = paso3;
    pasos[3] = TW("In the game: 1P VS 2P > Online. One player chooses Create Room and tells the code to the other, who writes it in Room and chooses Join Room.");
    pasos[4] = TW("Both players need the same version of the game and the same server. The closer it is to both, the better.");
    return Rotulo_Pagina(TW("Play online: PSP and PPSSPP"), pasos, 5, TW("aemu is by Coldbird, Kethen and contributors (GPL-3.0 or later). Thank you!"), C_PAGINA.w, C_PAGINA.h, 180);
}

void Programa_Extra(s32 i, Dibujo *d)
{
    static wchar_t texto[1300];
    static const Caja AVISO = { 22, 186, 436, 34 };

    switch (i) {
    case 0:
        if (!sPagina) {
            MultiByteToWideChar(CP_UTF8, 0, sUltimo, -1, texto, 1300);
            poner_caja(d, Rotulo_Mensaje(texto, C_MENSAJE.w, C_MENSAJE.h), &C_MENSAJE);
        }
        break;
    case 1: poner_caja(d, Rotulo_Boton(0, Lengua_Nombre(Lengua_Cual()), C_IDIOMA.w, C_IDIOMA.h, !sPagina && dentro_de(&C_IDIOMA)), &C_IDIOMA); break;
    case 2: poner_caja(d, Rotulo_Boton(1, TW("Online"), C_ONLINE.w, C_ONLINE.h, !sPagina && dentro_de(&C_ONLINE)), &C_ONLINE); break;
    case 3: poner_caja(d, Rotulo_Boton(4, TW("Customize"), C_PERSONAL.w, C_PERSONAL.h, !sPagina && dentro_de(&C_PERSONAL)), &C_PERSONAL); break;
    case 4: poner_caja(d, pagina(), &C_PAGINA); break;
    case 5:
        MultiByteToWideChar(CP_UTF8, 0, sUltimo, -1, texto, 1300);
        poner_caja(d, Rotulo_Mensaje(texto, AVISO.w, AVISO.h), &AVISO);
        break;
    case 6: poner_caja(d, Rotulo_Boton(2, TW("Install aemu"), C_INSTALAR.w, C_INSTALAR.h, dentro_de(&C_INSTALAR)), &C_INSTALAR); break;
    case 7: poner_caja(d, Rotulo_Boton(3, TW("Back"), C_ATRAS.w, C_ATRAS.h, dentro_de(&C_ATRAS)), &C_ATRAS); break;
    }
}

void Bgm_Play(s32 id);
void Adx_StopAll(void);

/* Lo que enseña la PSP al ponerse sobre el juego (Conversor/presentacion.py). */
static HMENU lista_de_arte(s32 quieto)
{
    static const char *const NOMBRES[] = { "Icon", "Splash art", "Background", "Menu music", "Menu video" };
    HMENU m = CreatePopupMenu();
    s32 i;

    for (i = 0; i < ARTES; i++) {
        const s32 cual = sArte[i][0] == 0 ? 0 : wcscmp(sArte[i], L"no") == 0 ? 2 : 1;
        HMENU s = CreatePopupMenu();
        wchar_t t[RUTA + 100];

        AppendMenuW(s, MF_STRING, M_ARTE + 3 * i, TW("The game's own"));
        if (cual == 1)
            swprintf(t, RUTA + 100, L"%ls  (%ls)", TW("My own file..."), wcsrchr(sArte[i], L'\\') != NULL ? wcsrchr(sArte[i], L'\\') + 1 : sArte[i]);
        AppendMenuW(s, MF_STRING, M_ARTE + 3 * i + 1, cual == 1 ? t : TW("My own file..."));
        AppendMenuW(s, MF_STRING, M_ARTE + 3 * i + 2, TW("None"));
        CheckMenuRadioItem(s, M_ARTE + 3 * i, M_ARTE + 3 * i + 2, M_ARTE + 3 * i + cual, MF_BYCOMMAND);
        AppendMenuW(m, MF_POPUP | quieto, (UINT_PTR)s, TW(NOMBRES[i]));
    }
    return m;
}

static void poner_arte(s32 cual)
{
    const s32 i = cual / 3;

    if (cual % 3 == 1) {
        abrir_dialogo((Pregunta)(D_ARTE + i));
        return;
    }
    wcscpy(sArte[i], cual % 3 == 2 ? L"no" : L"");
    guardar(ARTE_CLAVE[i], sArte[i]);
    if (cual % 3 == 2)
        decir("The PSP will show nothing there.\nChoose Convert to make the game like this.");
    else
        decir("The game's own will be used.\nChoose Convert to make the game like this.");
}

static void personalizar(void)
{
    const s32 quieto = sTrabajando == 0 ? 0 : MF_GRAYED;
    HMENU m = lista_de_arte(quieto);
    POINT p;
    s32 cual;

    AppendMenuW(m, MF_SEPARATOR, 0, NULL);
    AppendMenuW(m, MF_STRING | (sIso ? MF_CHECKED : 0) | quieto, M_ISO, TW("Also make an ISO file"));
    GetCursorPos(&p);
    cual = TrackPopupMenu(m, TPM_RETURNCMD, p.x, p.y, 0, sV, NULL);
    DestroyMenu(m);
    if (cual == M_ISO)
        guardar_si(L"iso", sIso = !sIso);
    else if (cual >= M_ARTE)
        poner_arte(cual - M_ARTE);
}

static void mas_opciones(void)
{
    HMENU m = CreatePopupMenu();
    POINT p;
    s32 cual, quieto = sTrabajando == 0 ? 0 : MF_GRAYED;
    wchar_t t[200];

    AppendMenuW(m, MF_STRING | (sZip ? MF_CHECKED : 0) | quieto, M_ZIP, TW("Also make a ZIP file"));
    AppendMenuW(m, MF_STRING | (sIso ? MF_CHECKED : 0) | quieto, M_ISO, TW("Also make an ISO file"));
    AppendMenuW(m, MF_POPUP, (UINT_PTR)lista_de_arte(quieto), TW("Customize"));
    AppendMenuW(m, MF_STRING | (sDeCero ? MF_CHECKED : 0) | quieto, M_CERO, TW("Start over (redo everything next time)"));
    AppendMenuW(m, MF_STRING | quieto, M_TRABAJO, TW("Folder for temporary files..."));
    AppendMenuW(m, MF_STRING | quieto | (sSinPsp ? 0 : MF_CHECKED), M_QUITAR_PSP, TW("Copy to the PSP when it's connected"));
    AppendMenuW(m, MF_SEPARATOR, 0, NULL);
    AppendMenuW(m, MF_STRING | (sSinMusica ? 0 : MF_CHECKED), M_MUSICA, TW("Music"));
    swprintf(t, 200, L"%ls\tF11", TW("Full screen"));
    AppendMenuW(m, MF_STRING | (sLlena ? MF_CHECKED : 0), M_LLENA, t);
    AppendMenuW(m, MF_SEPARATOR, 0, NULL);
    swprintf(t, 200, L"%ls\tO", TW("Online"));
    AppendMenuW(m, MF_STRING | (sEscena ? 0 : MF_GRAYED), M_ONLINE, t);
    swprintf(t, 200, Lengua_Cual() == ID_EN ? L"%ls" : L"%ls (Language)", TW("Language"));
    AppendMenuW(m, MF_POPUP, (UINT_PTR)lista_de_idiomas(), t);
    GetCursorPos(&p);
    cual = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, 0, sV, NULL);
    DestroyMenu(m);
    switch (cual) {
    case M_ZIP: guardar_si(L"zip", sZip = !sZip); break;
    case M_ISO: guardar_si(L"iso", sIso = !sIso); break;
    case M_CERO: sDeCero = !sDeCero; break;
    case M_TRABAJO: abrir_dialogo(D_TRABAJO); break;
    case M_QUITAR_PSP: guardar_si(L"no_psp", sSinPsp = !sSinPsp); explicar(OPC_PSP); break;
    case M_LLENA: pantalla_llena(); break;
    case M_ONLINE: abrir_pagina(1); break;
    case M_MUSICA:
        guardar_si(L"mute_music", sSinMusica = !sSinMusica);
        if (sEscena) {
            if (sSinMusica)
                Adx_StopAll();
            else
                Bgm_Play(0x10B16);
        }
        break;
    default:
        if (cual >= M_ARTE)
            poner_arte(cual - M_ARTE);
        else if (cual >= M_IDIOMA)
            poner_idioma(cual - M_IDIOMA);
        break;
    }
}

/* ---- La ventana ---- */

/* El rectángulo de 16:9 de la imagen dentro de la ventana. */
static void marco(RECT *r)
{
    s32 w, h, a, b;

    GetClientRect(sV, r);
    w = r->right;
    h = r->bottom;
    a = w * 272 <= h * 480 ? w : h * 480 / 272;
    b = a * 272 / 480;
    SetRect(r, (w - a) / 2, (h - b) / 2, (w - a) / 2 + a, (h - b) / 2 + b);
}

static void raton(LPARAM l, s32 pulsado)
{
    RECT r;

    marco(&r);
    if (r.right <= r.left)
        return;
    sRatonX = (GET_X_LPARAM(l) - r.left) * 480.0f / (r.right - r.left);
    sRatonY = (GET_Y_LPARAM(l) - r.top) * 272.0f / (r.bottom - r.top);
    if (sPagina) {
        if (pulsado && dentro_de(&C_ATRAS))
            abrir_pagina(0);
        else if (pulsado && dentro_de(&C_INSTALAR))
            instalar_aemu();
    } else if (dentro_de(&C_IDIOMA) || (sEscena && (dentro_de(&C_ONLINE) || dentro_de(&C_PERSONAL)))) {
        if (pulsado && dentro_de(&C_IDIOMA))
            elegir_idioma();
        else if (pulsado && dentro_de(&C_PERSONAL))
            personalizar();
        else if (pulsado)
            abrir_pagina(1);
    } else if (sEscena) {
        Escena_Raton(sRatonX, sRatonY, pulsado);
    } else if (pulsado && sTrabajando == 0) {
        abrir_dialogo(D_DISCO);
    }
}

static u32 boton(WPARAM k)
{
    switch (k) {
    case VK_UP: case 'W': return PAD_UP;
    case VK_DOWN: case 'S': return PAD_DOWN;
    case VK_RETURN: case VK_SPACE: return PAD_CROSS;
    }
    return 0;
}

static void soltada(HDROP h);

static LRESULT CALLBACK ventana(HWND v, UINT m, WPARAM w, LPARAM l)
{
    switch (m) {
    case WM_KEYDOWN:
        if (w == VK_F11)
            pantalla_llena();
        else if ((w == VK_ESCAPE || w == VK_BACK) && sPagina)
            abrir_pagina(0);
        else if (w == VK_ESCAPE && sLlena)
            pantalla_llena();
        else if (w == 'L')
            elegir_idioma();
        else if (w == 'P' && sEscena && !sPagina)
            personalizar();
        else if (w == 'O' && sEscena)
            abrir_pagina(!sPagina);
        else if (w == VK_RETURN && sPagina && !(l & 1 << 30))
            instalar_aemu();
        if (!sPagina)
            sPad |= boton(w);
        return 0;
    case WM_KEYUP: sPad &= ~boton(w); return 0;
    case WM_KILLFOCUS: sPad = 0; return 0;
    case WM_MOUSEMOVE: raton(l, 0); return 0;
    case WM_LBUTTONDOWN:
        raton(l, 1);
        return 0;
    case WM_RBUTTONUP: mas_opciones(); return 0;
    case WM_GETMINMAXINFO: ((MINMAXINFO *)l)->ptMinTrackSize = (POINT){ 500, 320 }; return 0;
    case WM_ERASEBKGND: return 1;
    case WM_DROPFILES: soltada((HDROP)w); return 0;
    case WM_CLOSE:
        if (sTrabajando == 2 && MessageBoxW(v, TW("It's still converting. Close anyway? What's already done is kept."), NOMBRE, MB_YESNO | MB_ICONQUESTION) != IDYES)
            return 0;
        cancelar();
        ExitProcess(0);
    }
    return DefWindowProcW(v, m, w, l);
}

static void mensajes(void)
{
    MSG m;

    while (PeekMessageW(&m, NULL, 0, 0, PM_REMOVE)) {
        TranslateMessage(&m);
        DispatchMessageW(&m);
    }
}

/* Hasta el siguiente sesentavo de segundo. */
static void ritmo(void)
{
    static LARGE_INTEGER toca;
    LARGE_INTEGER t;
    s64 paso = sFrecuencia.QuadPart * 1001 / 60000;

    QueryPerformanceCounter(&t);
    if (toca.QuadPart == 0 || t.QuadPart - toca.QuadPart > paso * 6)
        toca = t;
    toca.QuadPart += paso;
    while (toca.QuadPart - t.QuadPart > sFrecuencia.QuadPart / 500) {
        Sleep(1);
        QueryPerformanceCounter(&t);
    }
}

static void mostrar(const u32 *px, s32 w, s32 h)
{
    BITMAPINFO b = { { sizeof b.bmiHeader, w, -h, 1, 32, BI_RGB } };
    HDC d = GetDC(sV);
    RECT r, c;

    marco(&r);
    GetClientRect(sV, &c);
    SelectClipRgn(d, NULL);             /* con CS_OWNDC el recorte del cuadro anterior sigue puesto, y tapaba todos los demás */
    SetStretchBltMode(d, HALFTONE);
    StretchDIBits(d, r.left, r.top, r.right - r.left, r.bottom - r.top, 0, 0, w, h, px, &b, DIB_RGB_COLORS, SRCCOPY);
    ExcludeClipRect(d, r.left, r.top, r.right, r.bottom);
    FillRect(d, &c, GetStockObject(BLACK_BRUSH));
    ReleaseDC(sV, d);
}

void Programa_Cuadro(void)
{
    static u32 px[480 * 272];
    static s32 antes = -1;
    RECT r;

    mensajes();
    Escena_Botones(sPad);
    if (sTrabajando != 2 && !sPagina && Escena_Opcion() != antes) {
        if (antes >= 0 || !sPuesta)
            explicar(Escena_Opcion());
        antes = Escena_Opcion();
        sPuesta = 1;
    }
    Escena_Progreso(sMil / 1000.0f);
    GetClientRect(sV, &r);
    if (r.right > 0 && r.bottom > 0) {
        if (sHayGl) {
            static s32 cuadros;

            Gl_Escena(r.right, r.bottom);
            /* con algunos controladores (AMD) la ventana se queda en blanco hasta que cambia de tamaño: un punto más, y como estaba */
            if (++cuadros == 3 || cuadros == 5) {
                RECT v;

                GetWindowRect(sV, &v);
                if (!IsZoomed(sV) && !IsIconic(sV) && !sLlena)
                    SetWindowPos(sV, NULL, 0, 0, v.right - v.left, v.bottom - v.top + (cuadros == 3 ? 1 : -1), SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
            }
        } else {
            Pinta_Escena(px, 480, 272);
            mostrar(px, 480, 272);
        }
    } else {
        Sleep(15);
    }
    ritmo();
}

/* ---- Antes de tener un disco: negro, y en medio el botón para elegirlo; mientras se busca o se lee, las siete bolas ---- */

#define PW 960
#define PH 544

static u32 mezcla(u32 q, f32 r, f32 g, f32 b, f32 a)
{
    s32 c[3] = { (s32)(q >> 16 & 0xFF), (s32)(q >> 8 & 0xFF), (s32)(q & 0xFF) };

    a = fmaxf(0, fminf(1, a));
    c[0] += (s32)((r - c[0]) * a);
    c[1] += (s32)((g - c[1]) * a);
    c[2] += (s32)((b - c[2]) * a);
    return 0xFF000000 | (u32)c[0] << 16 | (u32)c[1] << 8 | (u32)c[2];
}

/* Una etiqueta sobre negro, a dos tercios de su tamaño, con lo que se ve de ella centrado en cx, cy. */
static void pegar(u32 *px, const Imagen *im, s32 cx, s32 cy, f32 luz)
{
    s32 x, y, i, j, x0, x1, y0, y1;

    if (im == NULL)
        return;
    x0 = im->ancho, x1 = 0, y0 = im->alto, y1 = 0;
    for (y = 0; y < im->alto; y++)
        for (x = 0; x < im->ancho; x++)
            if (im->px[y * im->ancho + x] >> 24 > 40) {
                x0 = x < x0 ? x : x0;
                x1 = x > x1 ? x : x1;
                y0 = y < y0 ? y : y0;
                y1 = y > y1 ? y : y1;
            }
    /* de cada 3 x 3 píxeles, 2 x 2 */
    for (y = 0; y < im->alto * 2 / 3; y++)
        for (x = 0; x < im->ancho * 2 / 3; x++) {
            s32 sx = cx + x - (x0 + x1) / 3, sy = cy + y - (y0 + y1) / 3;
            f32 a = 0, c[3] = { 0, 0, 0 };

            if (sx < 0 || sx >= PW || sy < 0 || sy >= PH)
                continue;
            for (i = 0; i < 2; i++)
                for (j = 0; j < 2; j++) {
                    s32 u = x * 3 / 2 + i, v = y * 3 / 2 + j;
                    u32 p = u < im->ancho && v < im->alto ? im->px[v * im->ancho + u] : 0;
                    f32 w = (p >> 24) / 1020.0f;

                    a += w;
                    c[0] += w * (p & 0xFF);
                    c[1] += w * (p >> 8 & 0xFF);
                    c[2] += w * (p >> 16 & 0xFF);
                }
            if (a > 0.004f)
                px[sy * PW + sx] = mezcla(px[sy * PW + sx], c[0] / a * luz, c[1] / a * luz, c[2] / a * luz, a);
        }
}

static void escribir_texto(HDC d, const wchar_t *t, s32 y, s32 tam)
{
    HFONT f = CreateFontW(-tam, 0, 0, 0, FW_NORMAL, 0, 0, 0, DEFAULT_CHARSET, 0, 0, ANTIALIASED_QUALITY, 0, Lengua_Cual() == ID_JA ? L"Yu Gothic UI" : Lengua_Cual() == ID_HI ? L"Nirmala UI" : L"Tahoma"), antes = SelectObject(d, f);
    RECT r = { 30, y, PW - 30, PH };

    SetBkMode(d, TRANSPARENT);
    SetTextColor(d, RGB(176, 176, 184));
    DrawTextW(d, t, -1, &r, DT_CENTER | DT_TOP | DT_NOPREFIX | DT_WORDBREAK);
    SelectObject(d, antes);
    DeleteObject(f);
}

static void bienvenida(void)
{
    BITMAPINFO b = { { sizeof b.bmiHeader, PW, -PH, 1, 32, BI_RGB } };
    u32 *px;
    HDC d = CreateCompatibleDC(NULL);
    HBITMAP m = CreateDIBSection(d, &b, DIB_RGB_COLORS, (void **)&px, NULL, 0);
    s32 x, y, i, n = 0;

    SelectObject(d, m);
    while (!sListo) {
        wchar_t texto[1300];

        mensajes();
        n++;
        GdiFlush();
        for (i = 0; i < PW * PH; i++)
            px[i] = 0xFF000000;
        if (sTrabajando || sBuscando) {
            for (i = 0; i < 7; i++) {
                const f32 luz = 0.3f + 0.7f * fmaxf(0, cosf(n * 0.12f - i * 0.9f));
                const s32 cx = PW / 2 + (i - 3) * 52;

                for (y = -19; y <= 19; y++)
                    for (x = -19; x <= 19; x++) {
                        f32 r = sqrtf(x * x + y * y), brillo = fmaxf(0, 1 - hypotf(x + 6, y + 7) / 13);
                        u32 *q = &px[(250 + y) * PW + cx + x];

                        *q = mezcla(*q, 246 + 9 * brillo, 150 + 90 * brillo, 20 + 190 * brillo, fminf(1, 18 - r) * luz);
                    }
            }
        } else {
            pegar(px, Rotulo_Etiqueta(31, TW("Select Your ISO"), 1), PW / 2, 250, 0.9f + 0.1f * sinf(n * 0.1f));
        }
        /* el idioma, en el mismo sitio que tendrá después */
        pegar(px, Rotulo_Boton(0, Lengua_Nombre(Lengua_Cual()), C_IDIOMA.w, C_IDIOMA.h, dentro_de(&C_IDIOMA)), (s32)(C_IDIOMA.x + C_IDIOMA.w / 2) * 2, (s32)(C_IDIOMA.y + C_IDIOMA.h / 2) * 2, 1);
        MultiByteToWideChar(CP_UTF8, 0, sUltimo, -1, texto, 1300);
        escribir_texto(d, texto, 310, 20);
        GdiFlush();
        mostrar(px, PW, PH);
        ritmo();
        ritmo();
    }
    DeleteObject(m);
    DeleteDC(d);
}

/* ---- Buscar el disco: primero cerca del programa y en los sitios de siempre, y luego más adentro ---- */

#define IMAGEN_MINIMA 1000000000u   /* por debajo no puede ser el disco: ni se abre. Lo que mida PZS3US1.AFS da igual: hay discos modificados, como el latino */

static s32 leer_sector(FILE *f, s32 sector, s32 cabeza, u32 n, u8 *b)
{
    return _fseeki64(f, (s64)n * sector + cabeza, SEEK_SET) == 0 && fread(b, 1, 2048, f) == 2048;
}

/* La entrada `nombre` de una carpeta de ISO 9660: dónde empieza y lo que mide. */
static s32 entrada_iso(FILE *f, s32 sector, s32 cabeza, u32 carpeta, const char *nombre, u32 sal[2])
{
    u8 b[2048];
    const s32 largo = strlen(nombre);
    s32 k, i;

    for (k = 0; k < 8; k++) {
        if (!leer_sector(f, sector, cabeza, carpeta + k, b))
            return 0;
        for (i = 0; i < 2048 - 33 && b[i] >= 34 && i + b[i] <= 2048; i += b[i])
            if (b[i + 32] >= largo && i + 33 + largo <= 2048 && memcmp(b + i + 33, nombre, largo) == 0 && (b[i + 32] == largo || b[i + 33 + largo] == ';')) {
                memcpy(&sal[0], b + i + 2, 4);
                memcpy(&sal[1], b + i + 10, 4);
                return 1;
            }
    }
    return 0;
}

static s32 es_la_imagen(const wchar_t *ruta)
{
    static const s32 FORMAS[3][2] = { { 2048, 0 }, { 2352, 24 }, { 2352, 16 } };
    u8 b[2048];
    u32 raiz, e[2], datos[2];
    FILE *f = _wfopen(ruta, L"rb");
    s32 si = 0, i;

    if (f == NULL)
        return 0;
    for (i = 0; i < 3 && !si; i++) {
        const s32 s = FORMAS[i][0], c = FORMAS[i][1];

        if (!leer_sector(f, s, c, 16, b) || memcmp(b + 1, "CD001", 5) != 0)
            continue;
        memcpy(&raiz, b + 156 + 2, 4);
        si = entrada_iso(f, s, c, raiz, "SLUS_216.78", e) &&
             (entrada_iso(f, s, c, raiz, "PZS3US1.AFS", e) || (entrada_iso(f, s, c, raiz, "DATA", datos) && entrada_iso(f, s, c, datos[0], "PZS3US1.AFS", e)));
        break;
    }
    fclose(f);
    return si;
}

/* El disco sacado a una carpeta, o el de verdad en su lector. */
static s32 es_la_carpeta(const wchar_t *carpeta)
{
    static const wchar_t *const SITIO[2] = { L"DATA\\PZS3US1.AFS", L"PZS3US1.AFS" };
    wchar_t t[RUTA + 40];
    WIN32_FILE_ATTRIBUTE_DATA d;
    s32 i;

    if (!existe(carpeta, L"SLUS_216.78"))
        return 0;
    for (i = 0; i < 2; i++) {
        swprintf(t, RUTA + 40, L"%ls\\%ls", carpeta, SITIO[i]);
        if (GetFileAttributesExW(t, GetFileExInfoStandard, &d) && !(d.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY))
            return 1;
    }
    return 0;
}

static s32 mirar(const wchar_t *carpeta, s32 hondo, wchar_t *sal, DWORD tope)
{
    /* lo que solo está en la nube no se toca: abrirlo lo bajaría */
    const DWORD NO = FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM | FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_REPARSE_POINT | 0x400000;
    wchar_t *t;
    WIN32_FIND_DATAW d;
    HANDLE h;
    s32 bien = 0;

    if (wcslen(carpeta) > RUTA - 300)
        return 0;
    if (es_la_carpeta(carpeta)) {
        swprintf(sal, RUTA, L"%ls\\SLUS_216.78", carpeta);
        return 1;
    }
    t = malloc((RUTA + 40) * sizeof *t);
    swprintf(t, RUTA + 40, L"%ls\\*", carpeta);
    h = FindFirstFileW(t, &d);
    if (h != INVALID_HANDLE_VALUE) {
        do {
            const wchar_t *punto = wcsrchr(d.cFileName, L'.');

            if ((d.dwFileAttributes & NO) || d.cFileName[0] == L'.' || d.cFileName[0] == L'$')
                continue;
            swprintf(t, RUTA + 40, L"%ls\\%ls", carpeta, d.cFileName);
            if (d.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) {
                if (hondo > 0 && _wcsicmp(d.cFileName, L"Windows") != 0 && _wcsnicmp(d.cFileName, L"Program", 7) != 0)
                    bien = mirar(t, hondo - 1, sal, tope);
            } else if (punto != NULL && (_wcsicmp(punto, L".iso") == 0 || _wcsicmp(punto, L".bin") == 0 || _wcsicmp(punto, L".img") == 0) &&
                       ((u64)d.nFileSizeHigh << 32 | d.nFileSizeLow) > IMAGEN_MINIMA && es_la_imagen(t)) {
                wcscpy(sal, t);
                bien = 1;
            }
        } while (!bien && sDisco[0] == 0 && (s32)(tope - GetTickCount()) > 0 && FindNextFileW(h, &d));
        FindClose(h);
    }
    free(t);
    return bien;
}

static DWORD WINAPI buscar(void *x)
{
    static const int SITIOS[] = { CSIDL_DESKTOPDIRECTORY, CSIDL_PROFILE, CSIDL_PERSONAL };
    static wchar_t r[RUTA], c[RUTA];
    const DWORD tope = GetTickCount() + 45000, unidades = GetLogicalDrives();
    s32 i, vuelta, bien = 0;

    (void)x;
    SetErrorMode(SEM_FAILCRITICALERRORS);       /* un lector vacío no pregunta nada */
    for (vuelta = 0; vuelta < 2 && !bien; vuelta++) {
        const s32 hondo = vuelta == 0 ? 1 : 5;

        wcscpy(c, sApp);
        for (i = 0; i < 2 && !bien && wcsrchr(c, L'\\') != NULL; i++) {     /* la del .exe y la que la tiene */
            *wcsrchr(c, L'\\') = 0;
            bien = wcslen(c) > 2 && mirar(c, 1, r, tope);
        }
        for (i = 0; i < 3 && !bien; i++) {      /* en la del usuario están Descargas y las demás */
            SHGetFolderPathW(NULL, SITIOS[i], NULL, 0, c);
            bien = c[0] != 0 && mirar(c, hondo, r, tope);
        }
        for (i = 2; i < 26 && !bien; i++) {
            UINT tipo;

            swprintf(c, RUTA, L"%lc:\\", (wchar_t)(L'A' + i));
            tipo = unidades >> i & 1 ? GetDriveTypeW(c) : DRIVE_NO_ROOT_DIR;
            c[2] = 0;
            if (tipo == DRIVE_FIXED || tipo == DRIVE_REMOVABLE || tipo == DRIVE_CDROM)
                bien = mirar(c, hondo, r, tope);
        }
    }
    if (InterlockedCompareExchange(&sDialogo, 1, 0) == 0) {
        if (sDisco[0] == 0 && bien) {
            wcscpy(sDisco, r);
            guardar(L"disc", r);
            decir("Found it! Loading the menu...\n%s", corta(sDisco));
            lanzar(1);
        } else if (sDisco[0] == 0) {
            decir("Budokai Tenkaichi 3 for PS2, USA version.\nYou can also drop the file here.");
        }
        InterlockedExchange(&sDialogo, 0);
    } else if (sDisco[0] == 0) {
        decir("Budokai Tenkaichi 3 for PS2, USA version.\nYou can also drop the file here.");
    }
    InterlockedExchange(&sBuscando, 0);
    return 0;
}

/* Una imagen soltada encima de la ventana. */
static void soltada(HDROP h)
{
    wchar_t t[RUTA];

    if (DragQueryFileW(h, 0, t, RUTA - 100) != 0 && sTrabajando == 0 && InterlockedCompareExchange(&sDialogo, 1, 0) == 0) {
        wcscpy(sDisco, t);
        guardar(L"disc", t);
        if (sEscena) {
            siguiente();
        } else {
            decir("Loading the menu from your disc...\n%s", corta(sDisco));
            lanzar(1);
        }
        InterlockedExchange(&sDialogo, 0);
    }
    DragFinish(h);
}

/* ---- Entrada ---- */

static LONG WINAPI caida(EXCEPTION_POINTERS *e)
{
    wchar_t t[600];

    swprintf(t, 600, TW("The converter had to close (error %lX at %p).\nOpen it again: what was converted is kept."), e->ExceptionRecord->ExceptionCode,
             (void *)((char *)e->ExceptionRecord->ExceptionAddress - (size_t)GetModuleHandleW(NULL)));
    MessageBoxW(NULL, t, NOMBRE, MB_ICONERROR);
    ExitProcess(3);
}

int WINAPI WinMain(HINSTANCE h, HINSTANCE antes, LPSTR orden, int como)
{
    WNDCLASSW c = { 0 };
    RECT r = { 0, 0, 960, 544 };
    wchar_t t[RUTA + 40];
    FILE *f;

    SetUnhandledExceptionFilter(caida);
    SetProcessDPIAware();
    timeBeginPeriod(1);
    QueryPerformanceFrequency(&sFrecuencia);
    InitializeCriticalSection(&sCerrojo);
    CoInitializeEx(NULL, COINIT_APARTMENTTHREADED);
    GetModuleFileNameW(NULL, sApp, RUTA);
    *wcsrchr(sApp, L'\\') = 0;
    wcscat(sApp, L"\\app");
    SHGetFolderPathW(NULL, CSIDL_LOCAL_APPDATA, NULL, 0, sLocal);
    wcscat(sLocal, L"\\" CARPETA);
    if (_wgetenv(L"BT3_LOCAL") != NULL)          /* para las pruebas: otra carpeta de ajustes */
        wcscpy(sLocal, _wgetenv(L"BT3_LOCAL"));
    CreateDirectoryW(sLocal, NULL);
    swprintf(sIni, RUTA, L"%ls\\settings.ini", sLocal);
    swprintf(sCache, RUTA, L"%ls\\menu", sLocal);
    leer_ajustes();
    {
        wchar_t codigo[8];

        GetPrivateProfileStringW(L"BT3", L"language", L"", codigo, 8, sIni);
        swprintf(t, RUTA + 40, L"%ls\\Conversor\\idiomas", sApp);
        Lengua_Iniciar(t, codigo);
        Rotulo_Iniciar(sApp);
        /* el servidor de Online/servidor.txt, el mismo que pone instalar_aemu.py */
        swprintf(t, RUTA + 40, L"%ls\\Online\\servidor.txt", sApp);
        f = _wfopen(t, L"r");
        if (f != NULL) {
            fwscanf(f, L"%99ls", sServidor);
            fclose(f);
        }
    }
    swprintf(t, RUTA + 40, L"%ls\\etiquetas.bin", sApp);
    f = _wfopen(t, L"rb");
    if (f == NULL || !Etiquetas_Abrir(f)) {
        MessageBoxW(NULL, TW("Some files are missing. Extract the whole ZIP into a folder, then open the .exe from there."), NOMBRE, MB_ICONERROR);
        return 1;
    }
    fclose(f);
    c.lpfnWndProc = ventana;
    c.hInstance = h;
    c.hIcon = LoadIconW(h, MAKEINTRESOURCEW(1));
    c.hCursor = LoadCursorW(NULL, (LPCWSTR)IDC_ARROW);
    c.lpszClassName = L"BT3Conversor";
    c.style = CS_OWNDC | CS_HREDRAW | CS_VREDRAW;
    RegisterClassW(&c);
    AdjustWindowRect(&r, WS_OVERLAPPEDWINDOW, FALSE);
    sV = CreateWindowExW(0, c.lpszClassName, NOMBRE, WS_OVERLAPPEDWINDOW, CW_USEDEFAULT, CW_USEDEFAULT, r.right - r.left, r.bottom - r.top, NULL, NULL, h, NULL);
    DragAcceptFiles(sV, TRUE);
    ShowWindow(sV, como);
    if (!existe(sCache, L"listo.txt")) {
        if (sDisco[0] != 0 && GetFileAttributesW(sDisco) == INVALID_FILE_ATTRIBUTES)
            sDisco[0] = 0;              /* ya no está donde estaba: se busca otra vez */
        if (sDisco[0] != 0) {
            decir("Loading the menu from your disc...");
            lanzar(1);
        } else {
            decir("Budokai Tenkaichi 3 for PS2, USA version.\nYou can also drop the file here.");
            abrir_dialogo(D_DISCO);     /* primero se elige la ISO, y con ella se carga el menú */
        }
        bienvenida();
    }
    sHayGl = getenv("BT3_SIN_GL") == NULL && Gl_Abrir(sV);
    if (!sHayGl && getenv("BT3_SIN_GL") == NULL) {
        /* una ventana en la que ya se ha dibujado con GDI (la primera pantalla) puede no valer para OpenGL: otra igual, en su sitio */
        const HWND vieja = sV;
        RECT v;

        GetWindowRect(vieja, &v);
        sV = CreateWindowExW(0, c.lpszClassName, NOMBRE, WS_OVERLAPPEDWINDOW, v.left, v.top, v.right - v.left, v.bottom - v.top, NULL, NULL, h, NULL);
        DragAcceptFiles(sV, TRUE);
        Gl_Cerrar();
        sHayGl = Gl_Abrir(sV);
        ShowWindow(sV, IsZoomed(vieja) ? SW_SHOWMAXIMIZED : SW_SHOW);
        DestroyWindow(vieja);
    }
    CloseHandle(CreateThread(NULL, 0, lector, NULL, 0, NULL));
    CloseHandle(CreateThread(NULL, 0, altavoz, NULL, 0, NULL));
    SetCurrentDirectoryW(sCache);       /* así las rutas del juego son cortas y sin letras raras */
    sEscena = 1;
    sMil = 0;
    Escena_SinMusica(sSinMusica);
    Escena_Texto(" ");
    siguiente();
    Escena_Correr(".");
    return 0;
}
