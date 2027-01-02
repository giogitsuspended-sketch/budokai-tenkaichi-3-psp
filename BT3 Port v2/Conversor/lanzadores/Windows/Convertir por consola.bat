@echo off
rem El conversor sin ventana, para los PC donde la ventana se queda en blanco
chcp 65001 >nul
"%~dp0app\python\python.exe" -B -X utf8 "%~dp0app\Conversor\lanzador.py" %*
set R=%errorlevel%
pause
exit /b %R%
