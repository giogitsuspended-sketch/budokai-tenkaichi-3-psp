BT3 PSP CONVERTER
=================
Turns your own PS2 disc of Dragon Ball Z: Budokai Tenkaichi 3 (USA, SLUS-21678) into the PSP version.

This is an unofficial fan project. It is not made or approved by Bandai Namco, Atari, Spike, Bird Studio/Shueisha, Toei
Animation or Sony. No game data comes with it: the menu, the music and everything else are read from your disc.


HOW TO USE IT
-------------
1. Extract the whole ZIP into a folder. Don't run the .exe from inside the ZIP.
2. Open "BT3 PSP Converter.exe". It looks for your PS2 disc by itself: an ISO, an extracted disc folder, or the disc in a
   drive. If it can't find it, a black screen asks you to select the ISO (or SLUS_216.78 in the disc's folder). You can also
   drop the file on the window. Then the game's real main menu loads from your disc. This is only needed the first time.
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

Mouse, or arrow keys and Enter. F11 is full screen. Right-click anywhere for more options: ZIP file, copy to the PSP, music,
folder for temporary files, start over.

If you stop it or the computer turns off, open it again and choose Convert: it carries on from where it was.


HOW LONG IT TAKES
-----------------
Converting took 7 minutes on a computer with four cores. The game is 2.9 GB, and what takes longest is writing it to the
memory card: it's copied while it converts, but through the PSP's USB cable (4 or 5 MB per second) that alone is about 10 minutes.
With the memory card in a USB card reader it's much faster. A work folder outside OneDrive also helps.


WHAT YOU NEED
-------------
- Windows 10 or 11, 64 bits.
- Free space on the PC: about 7 GB if you use an ISO, 3 GB if you use the disc's folder. About 3 GB on the memory card.
- A PSP with custom firmware.


PLEASE DON'T SHARE
------------------
The converted game, the ZIP it makes and the "BT3 working files" folder contain data from your disc. Keep them to yourself.
You can share this converter.


IF SOMETHING GOES WRONG
-----------------------
The details are in  %LOCALAPPDATA%\BT3 PSP Converter\log.txt
Deleting that folder makes the converter forget everything and ask for the disc again.
Windows may say it doesn't know this program, because it isn't signed.


INSIDE
------
Python 3.12 (PSF License), NumPy (BSD), Pillow (MIT-CMU) and FFmpeg (GPL v3, https://ffmpeg.org, unmodified build from
https://www.gyan.dev/ffmpeg/builds, whose page has the source code). The menu lettering uses DejaVu Sans.
Written by Claude (Anthropic) for the BT3 PSP project.
