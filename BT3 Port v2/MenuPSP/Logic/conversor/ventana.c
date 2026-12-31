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

#include <math.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <wchar.h>

#include "../psp/programa.h"
#include "../psp/sonido.h"
#include "etiquetas.h"
#include "gl.h"
#include "pinta.h"
#include "sys/pad.h"

#define NOMBRE L"BT3 PSP Converter"
#define RUTA 1200
#define BLOQUES 5
#define M_ZIP 1
#define M_MUSICA 2
#define M_EFECTOS 3
#define M_TRABAJO 4
#define M_CERO 5
#define M_QUITAR_PSP 6
#define M_LLENA 7

static HWND sV;
static wchar_t sApp[RUTA], sLocal[RUTA], sIni[RUTA], sCache[RUTA];
static wchar_t sDisco[RUTA], sSalida[RUTA], sPsp[RUTA], sTrabajo[RUTA], sFin[RUTA];
static s32 sSinPsp;                         /* the user turned off the copy to the PSP */
static s32 sZip, sSinMusica, sDeCero, sLlena, sHayGl, sEscena, sPuesta, sAcabado;
static CRITICAL_SECTION sCerrojo;           /* el sonido */
static volatile LONG sDialogo, sTrabajando, sBuscando; /* un diálogo abierto; 1 el menú, 2 el juego; se busca el disco */
static HANDLE sProceso, sTarea;
static u32 sPad;
static LARGE_INTEGER sFrecuencia;
static char sUltimo[400];
static volatile s32 sMil;                   /* el progreso, en tantos por mil */
static volatile s32 sListo;                 /* el menú del juego ya está sacado */

/* ---- Texto y registro ---- */

void Registro(const char *f, ...)
{
    (void)f;
}

static void decir(const char *f, ...)
{
    va_list a;

    va_start(a, f);
    vsnprintf(sUltimo, sizeof sUltimo, f, a);
    va_end(a);
    Escena_Texto(sUltimo);
}

void Error_Archivo(const char *nombre)
{
    wchar_t t[400], n[200];

    /* la copia del menú está mal: se vuelve a sacar la próxima vez */
    swprintf(t, 400, L"%ls\\listo.txt", sCache);
    DeleteFileW(t);
    MultiByteToWideChar(CP_UTF8, 0, nombre, -1, n, 200);
    swprintf(t, 400, L"A file is missing: %ls\n\nClose the converter and open it again.", n);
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
            swprintf(sSalida, RUTA, L"%lc:\\BT3 PSP Converter - finished game", r[0]);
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
        decir("%s", p);
    } else if (strncmp(l, "@ERROR ", 7) == 0) {
        char t[400];
        s32 col = 0, i;

        /* en líneas de lo que cabe en la ventana */
        snprintf(t, sizeof t, "%s", l + 7);
        for (i = 0; t[i] != 0; i++, col++)
            if (col > 40 && t[i] == ' ') {
                t[i] = '\n';
                col = 0;
            }
        decir("%s", t);
        sAcabado = -1;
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
    wchar_t *o;

    if (InterlockedCompareExchange(&sTrabajando, que, 0) != 0)
        return;
    o = calloc(RUTA * 7, sizeof *o);
    swprintf(o, RUTA, L"\"%ls\\python\\python.exe\" -B -X utf8 \"%ls\\Conversor\\convertir.py\" %ls", sApp, sApp, que == 1 ? L"menu" : L"juego");
    wcscat(o, L" --disco");
    poner(o, sDisco);
    if (que == 1) {
        wcscat(o, L" --cache");
        poner(o, sCache);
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

typedef enum { D_DISCO, D_SALIDA, D_PSP, D_TRABAJO } Pregunta;

static s32 elegir(Pregunta que, wchar_t *sal)
{
    static const COMDLG_FILTERSPEC DISCOS[] = { { L"PS2 disc (ISO, or SLUS_216.78 in its folder)", L"*.iso;*.bin;*.img;SLUS_216.78" }, { L"All files", L"*.*" } };
    static const wchar_t *const TITULOS[] = { L"Choose your Budokai Tenkaichi 3 disc image (PS2, USA)", L"Choose your work folder: the PSP game is made and kept there",
                                              L"Choose your PSP or its memory card", L"Choose a folder for the temporary files" };
    IFileOpenDialog *d;
    IShellItem *cual;
    DWORD op;
    wchar_t *ruta;
    s32 bien = 0;

    if (FAILED(CoCreateInstance(&CLSID_FileOpenDialog, NULL, CLSCTX_INPROC_SERVER, &IID_IFileOpenDialog, (void **)&d)))
        return 0;
    IFileOpenDialog_GetOptions(d, &op);
    IFileOpenDialog_SetOptions(d, op | FOS_NOCHANGEDIR | FOS_FORCEFILESYSTEM | (que == D_DISCO ? FOS_FILEMUSTEXIST : FOS_PICKFOLDERS));
    IFileOpenDialog_SetTitle(d, TITULOS[que]);
    if (que == D_DISCO)
        IFileOpenDialog_SetFileTypes(d, 2, DISCOS);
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
    else
        decir("Ready! Choose Convert.\n%s", sSinPsp ? "It will be saved on this PC." : "Connect your PSP now to copy it there too.");
}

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
    return Etiquetas_Buscar(opcion == OPC_CONVERTIR && sTrabajando == 2 ? ETI_CANCELAR : opcion, encendida);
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
    if (sTrabajando == 2) {
        if (opcion == OPC_CONVERTIR && MessageBoxW(sV, L"Stop converting? What's already done is kept, and it will carry on from there next time.", NOMBRE,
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

void Bgm_Play(s32 id);
void Adx_StopAll(void);

static void mas_opciones(void)
{
    HMENU m = CreatePopupMenu();
    POINT p;
    s32 cual, quieto = sTrabajando == 0 ? 0 : MF_GRAYED;

    AppendMenuW(m, MF_STRING | (sZip ? MF_CHECKED : 0) | quieto, M_ZIP, L"Also make a ZIP file");
    AppendMenuW(m, MF_STRING | (sDeCero ? MF_CHECKED : 0) | quieto, M_CERO, L"Start over (redo everything next time)");
    AppendMenuW(m, MF_STRING | quieto, M_TRABAJO, L"Folder for temporary files...");
    AppendMenuW(m, MF_STRING | quieto | (sSinPsp ? 0 : MF_CHECKED), M_QUITAR_PSP, L"Copy to the PSP when it's connected");
    AppendMenuW(m, MF_SEPARATOR, 0, NULL);
    AppendMenuW(m, MF_STRING | (sSinMusica ? 0 : MF_CHECKED), M_MUSICA, L"Music");
    AppendMenuW(m, MF_STRING | (sLlena ? MF_CHECKED : 0), M_LLENA, L"Full screen\tF11");
    GetCursorPos(&p);
    cual = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, 0, sV, NULL);
    DestroyMenu(m);
    switch (cual) {
    case M_ZIP: guardar_si(L"zip", sZip = !sZip); break;
    case M_CERO: sDeCero = !sDeCero; break;
    case M_TRABAJO: abrir_dialogo(D_TRABAJO); break;
    case M_QUITAR_PSP: guardar_si(L"no_psp", sSinPsp = !sSinPsp); explicar(OPC_PSP); break;
    case M_LLENA: pantalla_llena(); break;
    case M_MUSICA:
        guardar_si(L"mute_music", sSinMusica = !sSinMusica);
        if (sEscena) {
            if (sSinMusica)
                Adx_StopAll();
            else
                Bgm_Play(0x10B16);
        }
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
    if (r.right > r.left)
        Escena_Raton((GET_X_LPARAM(l) - r.left) * 480.0f / (r.right - r.left), (GET_Y_LPARAM(l) - r.top) * 272.0f / (r.bottom - r.top), pulsado);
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
        else if (w == VK_ESCAPE && sLlena)
            pantalla_llena();
        sPad |= boton(w);
        return 0;
    case WM_KEYUP: sPad &= ~boton(w); return 0;
    case WM_KILLFOCUS: sPad = 0; return 0;
    case WM_MOUSEMOVE: raton(l, 0); return 0;
    case WM_LBUTTONDOWN:
        raton(l, 1);
        if (!sEscena && sTrabajando == 0)
            abrir_dialogo(D_DISCO);
        return 0;
    case WM_RBUTTONUP: mas_opciones(); return 0;
    case WM_GETMINMAXINFO: ((MINMAXINFO *)l)->ptMinTrackSize = (POINT){ 500, 320 }; return 0;
    case WM_ERASEBKGND: return 1;
    case WM_DROPFILES: soltada((HDROP)w); return 0;
    case WM_CLOSE:
        if (sTrabajando == 2 && MessageBoxW(v, L"It's still converting. Close anyway? What's already done is kept.", NOMBRE, MB_YESNO | MB_ICONQUESTION) != IDYES)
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
    if (sTrabajando != 2 && Escena_Opcion() != antes) {
        if (antes >= 0 || !sPuesta)
            explicar(Escena_Opcion());
        antes = Escena_Opcion();
        sPuesta = 1;
    }
    Escena_Progreso(sMil / 1000.0f);
    GetClientRect(sV, &r);
    if (r.right > 0 && r.bottom > 0) {
        if (sHayGl) {
            Gl_Escena(r.right, r.bottom);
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
    HFONT f = CreateFontW(-tam, 0, 0, 0, FW_NORMAL, 0, 0, 0, DEFAULT_CHARSET, 0, 0, ANTIALIASED_QUALITY, 0, L"Tahoma"), antes = SelectObject(d, f);
    RECT r = { 30, y, PW - 30, PH };

    SetBkMode(d, TRANSPARENT);
    SetTextColor(d, RGB(176, 176, 184));
    DrawTextW(d, t, -1, &r, DT_CENTER | DT_TOP | DT_NOPREFIX);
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
        wchar_t texto[400];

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
            pegar(px, Etiquetas_Buscar(ETI_ELEGIR, 1), PW / 2, 250, 0.9f + 0.1f * sinf(n * 0.1f));
        }
        MultiByteToWideChar(CP_UTF8, 0, sUltimo, -1, texto, 400);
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

#define TAM_AFS1 1462016000u        /* el de convertir.py: con otro tamaño es otra versión, o un disco modificado */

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
             (entrada_iso(f, s, c, raiz, "PZS3US1.AFS", e) || (entrada_iso(f, s, c, raiz, "DATA", datos) && entrada_iso(f, s, c, datos[0], "PZS3US1.AFS", e))) && e[1] == TAM_AFS1;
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
        if (GetFileAttributesExW(t, GetFileExInfoStandard, &d) && d.nFileSizeLow == TAM_AFS1)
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
                       ((u64)d.nFileSizeHigh << 32 | d.nFileSizeLow) > TAM_AFS1 && es_la_imagen(t)) {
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
            decir("Loading the menu...\n%s", corta(sDisco));
            lanzar(1);
        }
        InterlockedExchange(&sDialogo, 0);
    }
    DragFinish(h);
}

/* ---- Entrada ---- */

static LONG WINAPI caida(EXCEPTION_POINTERS *e)
{
    wchar_t t[200];

    swprintf(t, 200, L"The converter had to close (error %lX at %p).\nOpen it again: what was converted is kept.", e->ExceptionRecord->ExceptionCode,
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
    wcscat(sLocal, L"\\" NOMBRE);
    CreateDirectoryW(sLocal, NULL);
    swprintf(sIni, RUTA, L"%ls\\settings.ini", sLocal);
    swprintf(sCache, RUTA, L"%ls\\menu", sLocal);
    leer_ajustes();
    swprintf(t, RUTA + 40, L"%ls\\etiquetas.bin", sApp);
    f = _wfopen(t, L"rb");
    if (f == NULL || !Etiquetas_Abrir(f)) {
        MessageBoxW(NULL, L"Some files are missing. Extract the whole ZIP into a folder, then open the .exe from there.", NOMBRE, MB_ICONERROR);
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
            decir("Looking for your Budokai Tenkaichi 3 ISO...\nYou can also click to choose it.");
            sBuscando = 1;
            CloseHandle(CreateThread(NULL, 0, buscar, NULL, 0, NULL));
        }
        bienvenida();
    }
    sHayGl = getenv("BT3_SIN_GL") == NULL && Gl_Abrir(sV);
    CloseHandle(CreateThread(NULL, 0, lector, NULL, 0, NULL));
    CloseHandle(CreateThread(NULL, 0, altavoz, NULL, 0, NULL));
    SetCurrentDirectoryW(sCache);       /* así las rutas del juego son cortas y sin letras raras */
    sEscena = 1;
    sMil = 0;
    Escena_SinMusica(sSinMusica);
    siguiente();
    Escena_Correr(".");
    return 0;
}
