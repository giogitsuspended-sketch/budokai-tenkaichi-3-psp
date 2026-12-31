typedef unsigned int u32; typedef int s32; typedef unsigned char u8; typedef unsigned short u16;
#define LOG   0x01C00000u   /* registro: cabecera de 16 bytes y cuadros */
#define SCR   0x0009A000u   /* guiones: modo[2], n[2], entradas */
typedef struct { u16 de, a; u32 bot; u32 x, y; } Ent;
typedef struct { s32 modo[2]; s32 n[2]; s32 max; s32 r[3]; Ent e[2][64]; } Guion;
#define CHR 0x1600
#define REG 0x208
static void copia(u32 *d, u32 s, s32 n) { volatile u32 *p = (volatile u32 *)s; for (s32 i = 0; i < n; i++) d[i] = p[i]; }
void stub(void) {
    u32 mgr = *(volatile u32 *)0x2FEB14;
    volatile s32 *cab = (volatile s32 *)LOG;
    Guion *g = (Guion *)SCR;
    if (mgr) {
        u32 base = *(volatile u32 *)(mgr + 4);
        s32 t = cab[0];
        for (s32 i = 0; i < 2; i++) {
            u32 c = base + i * CHR;
            if (g->modo[i]) {
                u32 b = 0, x = 0, y = 0;
                for (s32 k = 0; k < g->n[i]; k++) {
                    Ent *e = &g->e[i][k];
                    if (t >= e->de && t < e->a) { b |= e->bot; if (e->x) x = e->x; if (e->y) y = e->y; }
                }
                *(volatile s32 *)(c + 0x1278) = 1;
                *(volatile u32 *)(c + 0x127C) = b;
                *(volatile u32 *)(c + 0x1280) = x;
                *(volatile u32 *)(c + 0x1284) = y;
            }
            if (t < g->max) {
                u32 *d = (u32 *)(LOG + 16 + (t * 2 + i) * REG);
                copia(d, c + 0x10, 48);                 /* pose, 0xC0 */
                copia(d + 48, c + 0x940, 16);           /* accion y anim, 0x40 */
                copia(d + 64, c + 0x1084, 22);          /* flags, 0x58 */
                s32 mem = *(volatile s32 *)(c + 0x994);
                copia(d + 86, c + 0x9A4 + mem * 0xA4, 41); /* miembro, 0xA4 */
                u32 obj = *(volatile u32 *)(0x31C640 + 4 * *(volatile s32 *)(c + 0xC));
                d[127] = obj ? *(volatile u32 *)(obj + 0xC78) : 0;
                d[128] = obj ? *(volatile u32 *)(obj + 0xB44) : 0;
                d[129] = *(volatile u32 *)(c + 0x127C);
            }
        }
        /* los sonidos pedidos en la actualizacion t - 1: la lista de cuatro (roster + 0xA0, cuantos en + 0x120), que el
           juego vacia justo despues de este punto; y el contador de cuadros (+0x14), que decide las variantes */
        if (t < g->max) {
            u32 *q = (u32 *)(LOG + 16 + g->max * 2 * REG + t * 64);
            s32 n = *(volatile s32 *)(mgr + 0x120);
            q[0] = n;
            for (s32 k = 0; k < 4; k++) {
                u32 r = mgr + 0xA0 + k * 0x20;
                q[1 + k * 2] = *(volatile u16 *)(r + 0x1C);
                q[2 + k * 2] = *(volatile u32 *)(r + 0x18);
            }
            q[9] = *(volatile u32 *)(mgr + 0x14);
        }
        cab[0] = t + 1;
    }
    ((void (*)(void))0x1C2A28)();
}
