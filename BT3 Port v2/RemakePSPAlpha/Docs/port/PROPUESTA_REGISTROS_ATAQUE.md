# Registros de ataque: exportados (aplicado en RemakePSPAlpha_13 + cámara)

Aplicado: `c<pers>_param.bin` lleva los registros en +0x980 (10256 bytes); huellas regeneradas con el disco
de referencia. Lo de abajo queda como registro de lo que se hizo.

## Propuesta original

## Qué y por qué

Los golpes del juego salen con la velocidad de su **registro de ataque** (`BtlAtk_GetLaunchSpeed`): 0xA3 registros de
0x30 bytes por personaje, miembro 0x12 del archivo del personaje (AFS 0x590 + pers × 10), que el juego enlaza en el
objeto + 0x920 (`BtlAtkRecord`, `include/battle/btl_tech_a.h`). Hoy `c<pers>_param.bin` no los lleva y el port aproxima
el avance de cada golpe. Los registros traen además el daño, las reacciones, los empujes y las sacudidas de cámara
que harán falta cuando el rival reaccione.

El cambio **añade** 7824 bytes al final del archivo; lo anterior no cambia. Desde RemakePSPAlpha_06 el archivo ya
lleva las habilidades en +0x880 (2432 bytes), así que los registros van en **+0x980** (2432 → 10256 bytes); el port
los lee ahí (`PARAM_ATK` en `batalla.rs`). El parche de `Scripts/propuestas/` está rehecho en RemakePSPAlpha_09 sobre los exportadores actuales (con las
habilidades, `comun_cortes.bin` y `c<pers>_camtec.bin`): añade el miembro 0x12 detrás del 0x18 en los dos por igual.

## Qué cambia en el port cuando estén

Desde RemakePSPAlpha_09 el rival usa los registros para casi todo lo del golpe (BtlHit_ApplyHit): la reacción
(lanzado hacia arriba 0xCE, contra el suelo 0xCD, aturdido 0xCB / 0xCC, sale volando 0xD5 / 0xD6 / 0xDF, derribos
0xDA..0xDD...), el daño con el +20 % por la espalda, el empuje, la sacudida de cámara (flag 0x800) y la guardia
(resultado contra cada guardia, empuje, daño a la guardia, rotura 0xF5 y guardia aplastada 0xC9). **Sin ellos** todos
los golpes son un tambaleo o un retroceso aproximados y la guardia es siempre la normal.

## Por qué no está aplicado

Las reglas del proyecto (`Docs/reglas_de_extraccion.md`) piden que, si cambia un exportador, BT3Extractor.cs dé la
misma salida y que `huellas.txt` se regenere con el disco de referencia. Eso solo se puede hacer en tu PC.

## Pasos

1. Aplicar el parche (desde la raíz del proyecto): `git apply Scripts/propuestas/exportar_registros_ataque.patch`
   (cambia `Scripts/extraccion/export_psp_params.py` y `Scripts/extractor_windows/BT3Extractor.cs` igual: añaden el
   miembro 0x12 al final, rellenado con ceros hasta 0xA3 × 0x30 si fuera más corto).
2. Recompilar el extractor: `Scripts\extractor_windows\compilar.bat`.
3. Regenerar las huellas: `BT3Extractor.exe --afs <PZS3US1.AFS> --salida <carpeta temporal> --generar-huellas`.
   Solo deben cambiar las líneas de `c*_param.bin`.
4. Comprobar que Python da lo mismo (WSL): `python3 Scripts/extraccion/export_psp_params.py <AFS> <pers> /tmp/p.bin`
   y comparar su SHA-256 con la línea nueva de `huellas.txt`.
5. Extraer otra vez (o copiar los `c*_param.bin` nuevos a `BT3Assets/psp/assets/`) y probar en PPSSPP: el combo y los
   golpes cargados deben avanzar como en el juego.
