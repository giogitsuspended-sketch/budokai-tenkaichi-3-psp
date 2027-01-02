/* El programa python del APK. Android solo deja ejecutar lo que está en la carpeta de bibliotecas de la aplicación, así que va ahí como libbt3python.so. */
int Py_BytesMain(int argc, char **argv);
int main(int argc, char **argv) { return Py_BytesMain(argc, argv); }
