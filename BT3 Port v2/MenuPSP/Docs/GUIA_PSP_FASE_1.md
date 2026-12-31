# Fase 1: título y menú principal en tu PSP

Una sola pasada, unos 10 minutos. Sirve para medir la velocidad y para probar lo que en el PC no se puede: dormir la consola y HOME.

## 1. Copiar

De `MenuPSP/BT3Assets/psp/`, copia `EBOOT.PBP` y la carpeta `assets` a `ms0:/PSP/GAME/BT3MENU/`, encima de lo que haya. **Copia también `assets`**: ha cambiado. Las voces van ahora en un solo archivo, `voces.bin`; los `a8….adx` de antes ya no se usan y los puedes borrar.

En `ms0:/PSP/GAME/BT3MENU/` crea además un archivo vacío llamado `medir.txt`.

## 2. Probar

1. Abre **BT3 Menu**. Mira la animación del título entera, sin pulsar nada.
2. START, START, y X en «New Game».
3. En el menú hay un cuadradito **naranja** abajo a la derecha. **No toques nada hasta que se ponga verde**: tarda algo más de un minuto. Cada 5 segundos cambia por dentro la forma de dibujar; la imagen tiene que verse siempre igual. Si tocas algo, no pasa nada: espera y sigue después.
4. **Con el cuadradito verde empieza lo que cuenta.** Usa el menú **cinco minutos**: el cursor deprisa arriba y abajo unos 20 segundos, luego despacio por todas las opciones, y entra en alguna con X (se pone en negro y vuelve, porque aún no están hechas).
5. Con la música sonando, duerme la PSP con un toque del interruptor. Espera 10 segundos y despiértala. Mira **si la imagen se ve bien al despertar**, sin trozos rotos ni de otros colores, y escucha si la música sigue. Puede quedarse callada; colgarse, no.
6. Vuelve al título con triángulo y entra otra vez al menú.
7. Sal con **HOME**.

## 3. Devolver

- `ms0:/PSP/GAME/BT3MENU/registro.txt`, antes de volver a abrir el programa.
- Si la imagen se vio bien al despertar, y si siguió la música.
- Lo que hayas visto u oído: tirones, algo que cambie de aspecto en el paso 3, chasquidos, el volumen de los efectos frente a la música.
- Si te gusta cómo queda repartido, o qué moverías.

Cuando acabes, borra `medir.txt`: sin él no hay cuadradito ni comparación.
