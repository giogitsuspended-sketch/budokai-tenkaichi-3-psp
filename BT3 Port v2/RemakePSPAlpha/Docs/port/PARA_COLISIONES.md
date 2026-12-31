# Para quien lleva las colisiones: objetos que se rompen al atravesarlos

Medido contra la PS2 en el Torneo (t49/06 a t49/08: el rival sale despedido contra la puerta del estadio, objeto 8 del escenario 4). No está
aplicado: es tu área. El parche está en `Docs/port/objetos_entre_subpasos.patch`; toca `combate/colision.rs` y `combate/destructibles.rs`.

**En el juego** (`StgCol_MoveFighter`, src/battle/eft_det_b.c): la esfera del cuerpo avanza en subpasos y, después de cada uno, rompe el
primer objeto que ha tocado (`StgCol_FighterBreakObj`, `StgCol_FirstBit`). El subpaso siguiente ya no lo encuentra y prueba con su versión rota.
El luchador pierde solo un poco de avance y sigue.

**En el port**: los objetos se rompen al acabar el medio paso, y el segundo medio paso rehace el barrido con el objeto ya roto. El luchador no nota
el choque, y la malla rota tarda un paso en contar.

Con el parche, en t49/06 la puerta se rompe en la misma actualización que en la PS2 y el rival acaba en el mismo sitio (45 unidades más abajo, a
(2, -45, -456)). Sin él, el recorrido se separa en la puerta.

También hay grabaciones nuevas de la PS2 con objetos en el escenario 1 (arco de roca) y el 9 (casa redonda): `sonido_t56.tgz`, con lo que rompe cada ataque
en `sonido_NOTA.md`.

## Lo que `colision.rs` ya lleva distinto del tuyo

Son añadidos de la _58 que entraron al unir las dos líneas, no de esta versión: los flags del polígono (`suelo_con_flags`, `mover_esfera_contacto`,
`Cuerpo::suelo_flags` y `pared_flags`) para saber si se pisa el ring del Torneo, `Cuerpo::despegar`, y un aislamiento por hilo que solo existe en las
pruebas. `destructibles.rs` e `impostor.rs` son iguales a los tuyos. Si sigues desde tu copia de `colision.rs`, conserva esos añadidos: sin ellos no
hay Ring Out y `torneo.rs` y `batalla.rs` no compilan.
