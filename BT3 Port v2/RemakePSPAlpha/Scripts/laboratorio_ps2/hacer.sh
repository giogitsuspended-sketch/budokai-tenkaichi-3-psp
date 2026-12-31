set -e
clang --target=mips64el-elf -mabi=n32 -march=mips3 -msoft-float -mno-abicalls -fno-pic -G0 -O2 -ffreestanding -fno-builtin -fno-jump-tables -c stub.c -o stub.o
ld.lld -m elf32btsmipn32 -Ttext=0x98000 -e stub stub.o -o stub.elf 2>/dev/null || ld.lld -Ttext=0x98000 -e stub stub.o -o stub.elf
llvm-objcopy -O binary -j .text stub.elf stub.bin
