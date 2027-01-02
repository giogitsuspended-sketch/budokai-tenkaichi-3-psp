# Publicar una versión para el actualizador

1. Compila los programas y monta el conversor como siempre.
2. Haz el paquete a partir de ese conversor (su carpeta `app` o su zip):

       python -B Actualizador/hacer_paquete.py "<conversor>.zip" BT3-PSP-Update.zip --version 2027.01.15 --es "Qué cambia" --en "What changes"

   Para los demás idiomas: `--nota pt="..."`, `--nota de="..."`... Sin ellas se enseña la inglesa.

   Si ha cambiado algo de lo que hace los datos, se para y enseña qué archivos son. Hay que decidir:
   - `--datos iguales`: del disco sale lo mismo. Basta con cambiar los programas.
   - `--datos nuevos`: hay archivos nuevos o cambiados. El actualizador pedirá convertir otra vez.
   En caso de duda, `nuevos`.
3. Para la aplicación de Android, mete ese mismo paquete en el APK: es el que usa sin conexión. Con `--actualizacion BT3-PSP-Update.zip` en
   `Conversor/ventanas/empaquetar_apps.py` o en `Conversor/ventanas/android/montar_apk.py`. Si no rehaces el APK, el que ya tiene la gente bajará el de la release igualmente.
4. Sube `BT3-PSP-Update.zip` a la release de GitHub, **con ese mismo nombre**. No puede ser borrador ni prerelease.
   Los actualizadores de Windows y de Android usan la release más reciente que lo lleve.
5. Guarda `versiones.json` en el repositorio: con él se reconocen las versiones que ya tiene la gente.

El paquete no lleva datos del juego: las imágenes de carga salen de la copia de cada usuario.
El motor de Android (`Conversor/ventanas/android/java/psp/bt3/conversor/Actualizador.java` y `Descarga.java`) sigue las mismas reglas que `actualizador.cs`. Si cambias uno, cambia
el otro y pasa `Conversor/ventanas/android/pruebas/probar_actualizador.py`, que los compara. Un texto nuevo va en `idiomas/` y en `Conversor/ventanas/interfaz/textos.js`.
`compilar.ps1` hace el `.exe`; solo hay que repetirlo si cambia `actualizador.cs` o `idiomas/`.
