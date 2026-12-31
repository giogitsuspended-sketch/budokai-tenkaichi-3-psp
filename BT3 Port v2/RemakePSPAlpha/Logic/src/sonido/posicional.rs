//! Volumen y panorama de un sonido del mundo (BtlCharSnd_CalcVolPan, src/battle/btl_char_flag_snd.c): el volumen baja en línea
//! recta de `cerca` a `lejos` desde la cámara y el panorama es el seno del ángulo respecto a donde mira.

/// Banco del escenario: gBtlSndBankMask[1] (Snd_LoadBank(8, sndStage), src/battle/battle_load.c; archivo 0x14E + escenario).
pub const BANCO_ESCENARIO: u32 = 8;
/// El sonido de un objeto que se rompe (BtlStage_DestroyObj: tipo 1, número 8).
pub const ROTURA: i32 = 8;

/// (volumen, panorama) para `Snd_PlaySeEx`; None si no se oye. Metros y ejes del port. El juego llega a 0x80 y 0x40; aquí
/// 0x7F y 0x3F, lo más que admite `mezclador::tocar_ex`.
pub fn vol_pan(ojo: [f32; 3], mira: [f32; 3], p: [f32; 3], cerca: f32, lejos: f32) -> Option<(i32, i32)> {
    let d = [p[0] - ojo[0], p[1] - ojo[1], p[2] - ojo[2]];
    let f = [mira[0] - ojo[0], mira[2] - ojo[2]];
    let dist = crate::sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
    let vol = (((1.0 - (dist - cerca) / (lejos - cerca)) * 128.0) as i32).clamp(0, 0x7f);
    let l = crate::sqrt((d[0] * d[0] + d[2] * d[2]) * (f[0] * f[0] + f[1] * f[1]));
    let pan = if l > 1e-6 { ((d[2] * f[0] - d[0] * f[1]) / l * 64.0) as i32 } else { 0 };
    (vol > 0).then_some((vol, pan.clamp(-0x40, 0x3f)))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn baja_con_la_distancia_y_va_a_su_lado() {
        let v = |p| vol_pan([0.0; 3], [0.0, 0.0, -5.0], p, 20.0, 150.0);
        assert_eq!(v([0.0, 0.0, -10.0]), Some((0x7f, 0)));
        assert_eq!(v([10.0, 0.0, 0.0]), Some((0x7f, 0x3f))); // mirando a -z, +x queda a la derecha
        assert_eq!(v([-10.0, 0.0, 0.0]), Some((0x7f, -0x40)));
        assert_eq!(v([0.0, 0.0, -85.0]), Some((64, 0)));
        assert_eq!(v([0.0, 0.0, -151.0]), None);
        assert_eq!(v([0.0; 3]), Some((0x7f, 0)));
    }
}
