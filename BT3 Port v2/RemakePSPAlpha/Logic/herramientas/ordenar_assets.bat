@echo off
setlocal
rem Reparte assets\ en carpetas, como las busca el programa (Logic\src\datos\orden.rs):
rem   assets\p\<N>\  personajes    assets\e\<NN>\  escenarios    assets\m\  musica    assets\o\  objetos de las tecnicas
rem La PSP recorre la lista entera de una carpeta cada vez que abre un archivo, y esa lista NO encoge al sacar archivos de ella:
rem por eso se crea una carpeta assets nueva y se pasa todo, en vez de mover los archivos dentro de la vieja.
rem Se copia junto al EBOOT.PBP y se ejecuta ahi, en la Memory Stick. Hay que repetirlo despues de copiar archivos nuevos en
rem assets\. No borra ni copia datos: solo mueve. Si se corta a medias, se ejecuta otra vez y sigue.
cd /d "%~dp0"
set V=assets_viejo
if exist "%V%\" goto mover
if not exist "assets\" (
    echo Put this file next to EBOOT.PBP and the assets folder, then run it again.
    echo Pon este archivo junto al EBOOT.PBP y la carpeta assets, y ejecutalo otra vez.
    if not "%1"=="/s" pause
    exit /b 1
)
ren assets %V%
if errorlevel 1 (
    echo ERROR: cannot rename assets. Close any program using it. / No se puede renombrar assets. Cierra lo que la use.
    if not "%1"=="/s" pause
    exit /b 1
)
:mover
echo Sorting files / Ordenando archivos...
for %%d in (assets assets\p assets\e assets\m assets\o) do if not exist "%%d\" mkdir "%%d"
rem lo que ya estaba en carpetas; despues, los archivos sueltos, que son mas nuevos
for %%g in (p e) do if exist "%V%\%%g\" for /d %%d in ("%V%\%%g\*") do (
    if not exist "assets\%%g\%%~nxd\" mkdir "assets\%%g\%%~nxd"
    move /Y "%%d\*" "assets\%%g\%%~nxd\" >nul
    rd "%%d"
)
for %%g in (m o) do if exist "%V%\%%g\*" move /Y "%V%\%%g\*" "assets\%%g\" >nul
for %%g in (p e m o) do if exist "%V%\%%g\" rd "%V%\%%g"
for /L %%i in (0,1,399) do (
    if exist "%V%\c%%i_*" call :pasar p\%%i "c%%i_*"
    if exist "%V%\voces_c%%i.bin" call :pasar p\%%i "voces_c%%i.bin"
    if exist "%V%\snd_voz_c%%i.bin" call :pasar p\%%i "snd_voz_c%%i.bin"
    if exist "%V%\o%%i.bin" call :pasar o "o%%i.bin"
    if exist "%V%\o%%i_*" call :pasar o "o%%i_*"
    if exist "%V%\p%%i_*" call :pasar o "p%%i_*"
)
for /L %%i in (100,1,199) do call :escenario %%i
if exist "%V%\bgm_*.adx" call :pasar m "bgm_*.adx"
if exist "%V%\*" move /Y "%V%\*" "assets\" >nul
rd "%V%"
if exist "%V%\" (
    echo ERROR: some files are still in %V%. Run this again. / Quedan archivos en %V%. Ejecuta esto otra vez.
    if not "%1"=="/s" pause
    exit /b 1
)
echo Done / Listo.
if not "%1"=="/s" pause
exit /b 0

:escenario
set E=%1
set E=%E:~1%
if exist "%V%\e%E%_*" call :pasar e\%E% "e%E%_*"
if exist "%V%\snd_e%E%.bin" call :pasar e\%E% "snd_e%E%.bin"
exit /b

:pasar
if not exist "assets\%~1\" mkdir "assets\%~1"
move /Y "%V%\%~2" "assets\%~1\" >nul
exit /b
