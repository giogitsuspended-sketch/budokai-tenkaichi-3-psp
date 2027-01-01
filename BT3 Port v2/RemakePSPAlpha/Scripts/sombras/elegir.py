#!/usr/bin/env python3
"""El final de sombras.sh: la mejor vuelta de cada modelo (vueltas.txt), copiada también a los trajes con su misma forma (todos.txt).

    python3 elegir.py <assets> <trabajo>

Escrito por Claude a petición del usuario."""
import os, re, struct, sys

assets, trabajo = sys.argv[1:3]
de = lambda n: os.path.join(trabajo, n)  # noqa: E731
mejor = {}
for x in open(de("vueltas.txt")):
    n, ok = x.split()[:2]
    q = [float(y) for y in re.findall(r"(?<= )[0-9.]+(?= |$)", x)]
    # antes, ahora, error (antes, ahora), peor (antes, ahora), encerrados (antes, ahora), agujeros (antes, ahora), vistos (encerrados, todos), vuelta
    if ok == "ok" and len(q) == 13 and (n not in mejor or (q[10], q[11], q[3]) < mejor[n][0]):
        mejor[n] = (q[10], q[11], q[3]), q, x
todos = [x.split() for x in open(de("todos.txt"))]
forma = {x[3]: x[0] for x in todos if x[0] in mejor}
hechos, faltan, quedan, a, b, peor, res = 0, [], [], 0, 0, 0, []
for n, _, _, h in todos:
    m = forma.get(h)
    if not m:
        faltan.append(n)
        continue
    q = mejor[m][1]
    if q[11] > q[8] or q[3] > q[2]:     # más agujeros o menos parecida que la de antes: sin archivo, el juego sigue calculando esa
        quedan.append(n)
        if os.path.exists(os.path.join(assets, n + "_suelo.bin")):
            os.remove(os.path.join(assets, n + "_suelo.bin"))
        continue
    s = bytearray(open(de("vuelta%d/%s_suelo.bin" % (q[12], m)), "rb").read())
    struct.pack_into("<I", s, 12, os.path.getsize(os.path.join(assets, n + ".bin")))     # por él sabe el juego de qué modelo es
    with open(os.path.join(assets, n + "_suelo.bin"), "wb") as f:
        f.write(s)
    hechos, a, b, peor = hechos + 1, a + q[0], b + q[1], max(peor, q[1] / q[0])
    res.append((n, q))
with open(de("resumen.txt"), "w") as f:
    f.writelines("%s triángulos %d -> %d, error %.2f -> %.2f %%, agujeros %d -> %d, vistos %d (encerrados %d), vuelta %d\n"
                 % (n, q[0], q[1], q[2], q[3], q[8], q[9], q[11], q[10], q[12]) for n, q in res)
t = lambda i: sum(q[i] for _, q in res)  # noqa: E731
k = max(1, hechos)
print("%d sombras de %d formas; triángulos %d -> %d (%+.1f %%, la que más %+.1f %%); error medio de la silueta %.2f %% -> %.2f %%, no mejoran %d"
      % (hechos, len(forma), a, b, (b / a - 1) * 100, (peor - 1) * 100, t(2) / k, t(3) / k, sum(q[3] > q[2] for _, q in res)))
print("píxeles de agujeros por silueta: %.2f -> %.2f; ya en el suelo, encerrados %.2f (el peor modelo, %.1f)"
      % (t(8) / k / 24, t(9) / k / 24, t(10) / k / 24, max(q[10] for _, q in res) / 24))
print("siguen con la de antes, que es mejor: " + (" ".join(quedan) or "ninguna"))
if faltan:
    sys.exit("sin hacer: " + " ".join(faltan))
