/* El programa de la aplicación de Mac: arranca el Python que va dentro con ventana.py. Es un programa de verdad y no un guion, para que el Mac la trate como
 * una aplicación (nombre, icono y barra de menús) y no como «python3». */
#include <dlfcn.h>
#include <limits.h>
#include <mach-o/dyld.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(int argc, char **argv)
{
    char yo[PATH_MAX], real[PATH_MAX], r[PATH_MAX + 64], guion[PATH_MAX + 64], **a = calloc(argc + 3, sizeof *a);
    uint32_t n = sizeof yo;
    int (*correr)(int, char **);
    void *b;
    int i, k = 0;

    if (a == NULL || _NSGetExecutablePath(yo, &n) != 0 || realpath(yo, real) == NULL)
        return 1;
    for (i = 0; i < 2; i++)                     /* de Contents/MacOS/programa a Contents */
        *strrchr(real, '/') = 0;
    snprintf(r, sizeof r, "%s/Resources/python", real);
    setenv("PYTHONHOME", r, 1);
    unsetenv("PYTHONPATH");
    snprintf(r, sizeof r, "%s/Resources/python/bin/python3.12", real);
    setenv("BT3_PYTHON", r, 1);                 /* el que convierte, en otro proceso */
    snprintf(r, sizeof r, "%s/Resources/python/lib/libpython3.12.dylib", real);
    b = dlopen(r, RTLD_NOW | RTLD_GLOBAL);
    correr = b == NULL ? NULL : (int (*)(int, char **))dlsym(b, "Py_BytesMain");
    if (correr == NULL) {
        fprintf(stderr, "%s\n", dlerror());
        return 1;
    }
    snprintf(guion, sizeof guion, "%s/Resources/ventana.py", real);
    a[k++] = yo;
    a[k++] = "-B";                              /* nada se escribe dentro de la aplicación: rompería la firma */
    a[k++] = guion;
    for (i = 1; i < argc; i++)
        if (strncmp(argv[i], "-psn_", 5) != 0)
            a[k++] = argv[i];
    return correr(k, a);
}
