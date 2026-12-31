# Fase 0: prueba en tu PSP

Comprueba que el menú y el combate pueden abrirse el uno al otro. Son dos programas mínimos, sin nada del juego. Tarda unos 3 minutos.

## 1. Copiar

De `MenuPSP/BT3Assets/psp_salto/` copia estas dos carpetas a `ms0:/PSP/GAME/`, sin cambiarles el nombre:

- `BT3MENU`
- `BT3COMBATE`

Tienen que quedar una al lado de la otra. La PSP necesita el custom firmware activo.

## 2. Probar

1. Abre **BT3 menu (prueba de salto)**. «BT3 combate» no se abre a mano.
2. Pulsa **START** una vez y no toques nada más. La pantalla cambiará sola entre azul (menú) y granate (combate), con un momento en negro en cada cambio.
3. Espera a que la pantalla se ponga **verde** y diga `20 de 20, maximo N ms`.
4. Sal con HOME.

Si la pantalla se pone **roja** con un mensaje de `FALLO`, la prueba ha terminado: hazle una foto y sal con HOME.

## 3. Devolver

Envía `ms0:/PSP/GAME/BT3MENU/registro.txt`, salga bien o mal (pantalla verde, roja o negra).

**No vuelvas a abrir el programa hasta haber copiado `registro.txt`**: al abrirlo empieza un registro nuevo. Si ya lo habías abierto otra vez, envía también `registro_anterior.txt`, que está en la misma carpeta.

## Si la pantalla se queda en negro

1. Espera **un minuto entero**.
2. Si sigue en negro, apaga la PSP manteniendo el interruptor de encendido unos 10 segundos.
3. Copia `registro.txt` y envíalo como dice el apartado 3. Su última línea dice en qué punto se quedó.
