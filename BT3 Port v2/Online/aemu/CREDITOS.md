# aemu (PRO Online): créditos

Este proyecto usa **aemu**, sin modificar, para jugar por internet desde una PSP. No es obra nuestra. aemu lleva el modo ad hoc de la consola por
internet, y su repetidor, **aemu_postoffice**, evita tener que abrir puertos. Gracias a sus autores.

| Quién | Qué |
|---|---|
| Coldbird (MrColdbird) y el equipo de PRO Online | aemu, el original: https://github.com/MrColdbird/aemu |
| Kethen | La versión mantenida que va aquí, https://github.com/Kethen/aemu, y el repetidor, https://github.com/Kethen/aemu_postoffice |
| belldandu, hrimfaxi, herobeniyoutube | Colaboradores de aemu |
| hrydgard (autor de PPSSPP), Linblow, SilverJolteon, WizzardSK, CarlicZ | Colaboradores de aemu_postoffice |
| Quienes mantienen los servidores ad hoc públicos | El sitio donde se encuentran los jugadores. Son voluntarios |

La lista de colaboradores es la de GitHub a 30-12-2026.

## Licencia

aemu: **GPL-3.0 o posterior**, según el aviso de sus archivos de código. aemu_postoffice: **GPL-3.0**. El texto está en `LICENSE`. Sin garantía de ningún tipo.

- Versión: **2026-11-15** (`aemu_f6bc457e.zip`, SHA-256 `81c9ea06896af1c69cc4e9b90965b1428629dad21338ceb9ad91b827570222da`), de
  https://github.com/Kethen/aemu/releases/tag/2026-11-15
- De ahí salen, sin cambios, los archivos de `kd/` y `seplugins/` (carpeta `dist_660_release`).
- Su código fuente está en `fuentes/`: aemu en el commit `f6bc457eca56c4f08cad39aeac80fcc6dce6db6a` y aemu_postoffice en el
  `d0787f1a3329a9fd3146a5b3ecc631200e91b00a`, que es el que usa. **Quien comparta estos programas tiene que compartir también `fuentes/`, `LICENSE` y este archivo.**

El juego y aemu son programas separados: aemu lo carga el firmware de la PSP, y el juego solo usa las funciones ad hoc de la consola.
