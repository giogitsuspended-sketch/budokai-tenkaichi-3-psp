DRAGON BALL Z: BUDOKAI TENKAICHI 3 DEFINITIVE - CONVERTER
=========================================================
Turns your own PS2 disc of Dragon Ball Z: Budokai Tenkaichi 3 (USA, SLUS-21678) into the PSP version.
Modified versions of that same disc, such as the one in Latin American Spanish, are accepted too.

This is an unofficial fan project. It is not made or approved by Bandai Namco, Atari, Spike, Bird Studio/Shueisha, Toei
Animation or Sony. No game data comes with it: the menu, the music and everything else are read from your disc.


HOW TO USE IT
-------------
1. Extract the whole ZIP into a folder. Don't run the .exe from inside the ZIP.
2. Open "Dragon Ball Z - Budokai Tenkaichi 3 Definitive Converter.exe". It asks for your PS2 disc: choose the ISO (or SLUS_216.78 in the folder of an extracted disc).
   You can also drop the file on the window. If you close that dialog, the converter looks for the disc by itself. Then the game's
   real main menu loads from your disc. This is only needed the first time.
3. Connect your PSP by USB, or put its memory card in a reader. It's detected by itself (optional).
4. Choose Convert. That's all: every Dragon Ball is one seventh of the way.

   The game is saved on your PC and copied to PSP/GAME on your PSP by itself. Without a PSP, choose Open Result and copy the
   "BudokaiTenkaichi 3" folder to PSP/GAME on the memory card.

   Most of the small files go together in data/packs, one file per character, so that the PSP copies and opens them faster. If
   your PSP had the loose files of an earlier version, they are removed at the end.

   Work Folder         see or change where the game is made and kept on your PC (not on the memory card)
   PS2 Disc Image      use a different disc
   Find PSP            look for the PSP again
   Open Result         opens the folder with the finished game

The game itself can be in English, Spanish, Portuguese, German, French, Russian or Japanese (PSP Settings > Text).
Languages of the converter: English, Spanish, Portuguese, Japanese, German, French, Russian and Hindi. It starts in the language of your
Windows; the button at the top (or the L key) changes it.

Mouse, or arrow keys and Enter. F11 is full screen. Right-click anywhere for more options: ZIP file, ISO file, copy to the
PSP, music, folder for temporary files, start over.

If you stop it or the computer turns off, open it again and choose Convert: it carries on from where it was.

If the window stays blank or doesn't open, use "Convertir por consola.bat" instead: it does the same without the window. It asks for the disc and the
memory card, and leaves the game in "BT3 PSP\Finished game", in your user folder (its details are in log.txt, next to it).


ISO FILE, AND YOUR OWN PICTURES, MUSIC AND VIDEO
------------------------------------------------
Choose Customize (or press P). There you can turn on "Also make an ISO file", and choose what the PSP shows in its menu when the
game is selected: icon, splash art, background, music and video. Each one can be the game's own (taken from your disc: the title
screen, its music and the intro), your own file, or nothing. It works for the ISO and for the normal folder. After changing
something, choose Convert again: only that is made again.

   Icon          144 x 80             Any usual picture. It's cropped to fit.
   Splash art    310 x 180            Goes over the background. It can be transparent. It isn't cropped.
   Background    480 x 272            Cropped to fit.
   Music         first 29 seconds     MP3, WAV, OGG, FLAC, M4A... or the sound of a video. It repeats.
   Video         first 12 seconds     MP4, MKV, AVI, GIF... It moves in the place of the icon, without sound.

The ISO is "Dragon Ball Z - Budokai Tenkaichi 3 Definitive.iso", in your work folder. Copy it to the ISO folder of the memory card yourself (the folder
version is the one that is copied by itself: you only need one of the two), or open it in PPSSPP. It takes another 3 GB on the PC.
With the ISO, settings, replays and logs are kept in the BT3PSP folder of the memory card. Mods, and the extra memory
of the PSP-2000 and later, only work with the folder version.


PLAY ONLINE
-----------
Choose Online (or press O): it has the steps, and a button that installs aemu on your PSP. In short:

1. The PSP needs custom firmware (ARK or PRO) and an Infrastructure Mode connection to a 2.4 GHz Wi-Fi network. With WPA2, turn
   on WPA2 Support in ARK first.
2. Connect the PSP by USB and choose Install aemu. Your other plugins stay, and a copy is kept of every file that changes
   (.antes_de_aemu). Then restart the PSP.
3. In PPSSPP (1.20.1 or later), turn on networking and choose the same ad hoc server that the Online page shows.
4. In the game: 1P VS 2P > Online. One player creates a room and the other joins with its code.
   On a PSP the nearest server is chosen by itself. To choose it yourself, press R there: both players need the same one, unless they use a code.

Both players need the game made by the same version of this converter. With aemu on, the ad hoc mode of every game goes over
the internet; to turn it off, change "on" to "off" in seplugins/plugins.txt (or 1 to 0 in game.txt).


HOW LONG IT TAKES
-----------------
Converting takes about 25 to 30 minutes on a computer with four cores: 6 of them are for the languages, and 10 to 15 for the light shadows and stages
(what the game uses with Shadows and Map Quality on Low). The game is 3 GB, and what takes longest is writing it to the
memory card: it's copied while it converts, but through the PSP's USB cable (4 or 5 MB per second) that alone is about 10 minutes.
With the memory card in a USB card reader it's much faster. A work folder outside OneDrive also helps.


WHAT YOU NEED
-------------
- Windows 10 or 11, 64 bits. For Japanese or Hindi, the fonts that Windows brings for them.
- Free space on the PC: about 7 GB if you use an ISO, 3 GB if you use the disc's folder, and 3 GB more to make a PSP ISO. About 3 GB on the memory card.
- A PSP with custom firmware.


PLEASE DON'T SHARE
------------------
The converted game, the ZIP and the ISO it makes, and the "BT3 working files" folder contain data from your disc. Keep them to yourself.
You can share this converter.


IF SOMETHING GOES WRONG
-----------------------
The details are in  %LOCALAPPDATA%\BT3 PSP Converter\log.txt
Deleting that folder makes the converter forget everything and ask for the disc again.
Windows may say it doesn't know this program, because it isn't signed.


INSIDE
------
Python 3.12 (PSF License), NumPy and SciPy (BSD), Pillow (MIT-CMU) and FFmpeg (GPL v3, https://ffmpeg.org, unmodified build from
https://www.gyan.dev/ffmpeg/builds, whose page has the source code). The menu lettering uses DejaVu Sans.
app/MenuPSP/Scripts/labelart/labelart.py (AGPL v3) is from the PS Vita port, by z3xox and contributors, unmodified.
The light shadows and stages are made with a cut-down Blender 5.0 (GPL v3 or later, https://www.blender.org): its files are the originals, and what this
does not use has been left out. app/blender/LEEME.txt says what and where the source code is.
aemu (GPL v3 or later) is by Coldbird, Kethen and contributors. It is included unmodified, with its source code: see
app/Online/aemu/CREDITOS.md.
Written by Claude (Anthropic) for the BT3 PSP project.
