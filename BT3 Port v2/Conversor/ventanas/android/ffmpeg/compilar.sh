#!/bin/bash
# El FFmpeg del APK: un solo programa, sin bibliotecas aparte (musl) y sin nada de Google. Con x264 (el vídeo de presentación) y sin red. En Linux o WSL:
#   bash compilar.sh <aarch64|x86_64> <zig 0.17.1> <ffmpeg-8.1.4.tar.xz> <x264_0.164.3108+git31e19f9.orig.tar.gz> <salida>       hacen falta make, perl y xz
# Los archivos que se reparten (ffmpeg-arm64-v8a.zip y ffmpeg-x86_64.zip) se han hecho así.
set -e
A=$1; Z=$(realpath "$2"); F=$(realpath "$3"); X=$(realpath "$4"); O=$(realpath -m "$5"); W=$(mktemp -d); cd "$W"; mkdir bin x264 ffmpeg
N=; M=
if [ "$A" = x86_64 ]; then N=--disable-inline-asm; M=--disable-asm; fi        # con el ensamblador en línea de x86, los colores al escalar salen mal; x264 pide nasm
export ZIG_GLOBAL_CACHE_DIR="$W/zig" ZIG_LOCAL_CACHE_DIR="$W/zig"
for x in cc ar ranlib; do printf '#!/bin/sh\nexec "%s" %s "$@"\n' "$Z" "$x" > bin/$x; done
printf '#!/bin/sh\nexec "%s" cc -target %s-linux-musl "$@"\n' "$Z" "$A" > bin/tcc
# el único que pregunta por pkg-config es x264
printf '#!/bin/sh\ncase "$*" in *--version*) echo 1;; *--cflags*) echo "-I%s/x/include";; *--libs*) echo "-L%s/x/lib -lx264 -lm";; esac\n' "$W" "$W" > bin/pkg-config
chmod +x bin/*
tar -xf "$X" -C x264 --strip-components=1
tar -xJf "$F" -C ffmpeg --strip-components=1
(cd x264; CC="$W/bin/tcc" AR="$W/bin/ar" RANLIB="$W/bin/ranlib" STRIP=true ./configure --host="$A-linux-musl" --prefix="$W/x" --enable-static --disable-cli --disable-opencl $M
 make -j"$(nproc)"; make install)
cd ffmpeg
./configure --enable-cross-compile --target-os=linux --arch="$A" --cc="$W/bin/tcc" --host-cc="$W/bin/cc" --ar="$W/bin/ar" --ranlib="$W/bin/ranlib" --disable-stripping \
  --disable-x86asm $N --disable-doc --disable-debug --disable-ffplay --disable-ffprobe --disable-network --disable-autodetect --disable-devices --enable-indev=lavfi \
  --enable-gpl --enable-libx264 --disable-shared --enable-static --extra-ldflags="-static -s" --pkg-config="$W/bin/pkg-config"
make -j"$(nproc)" ffmpeg
cp ffmpeg_g "$O"
rm -rf "$W"
