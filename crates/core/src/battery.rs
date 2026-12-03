//! Turning a single-cell LiPo's voltage into a charge estimate.
//!
//! The voltage comes from [`crate::platform::analog::Analog::battery_mv`].
//! LiPo voltage isn't linear in charge: it falls fast from 4.2 V, sits
//! around 3.7-3.9 V for most of the discharge, then drops off a cliff below
//! about 3.6 V. So the percentage comes from a table, not a straight line.
//!
//! The table is for a resting cell. Under load (radio on, screen bright)
//! the voltage sags and the estimate reads a little low; on USB the charger
//! holds the cell near 4.2 V, so it reads full whatever the real charge is.

/// (millivolts, percent) for a resting single-cell LiPo, highest first.
const LIPO_CURVE: [(u16, u8); 12] = [
    (4200, 100),
    (4110, 90),
    (4020, 80),
    (3950, 70),
    (3870, 60),
    (3840, 50),
    (3800, 40),
    (3770, 30),
    (3730, 20),
    (3690, 10),
    (3610, 5),
    (3270, 0),
];

/// Estimated charge, 0-100, for a LiPo at `mv` millivolts. Linear between
/// the table's points, clamped outside them.
pub fn lipo_percent(mv: u16) -> u8 {
    let (top_mv, top_pct) = LIPO_CURVE[0];
    if mv >= top_mv {
        return top_pct;
    }
    for pair in LIPO_CURVE.windows(2) {
        let (hi_mv, hi_pct) = pair[0];
        let (lo_mv, lo_pct) = pair[1];
        if mv >= lo_mv {
            let span = u32::from(hi_mv - lo_mv);
            let into = u32::from(mv - lo_mv);
            let pct = u32::from(hi_pct - lo_pct);
            return lo_pct + ((into * pct + span / 2) / span) as u8;
        }
    }
    LIPO_CURVE[LIPO_CURVE.len() - 1].1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curve_is_strictly_descending() {
        for pair in LIPO_CURVE.windows(2) {
            assert!(pair[0].0 > pair[1].0, "{:?}", pair);
            assert!(pair[0].1 > pair[1].1, "{:?}", pair);
        }
    }

    #[test]
    fn clamps_outside_the_curve() {
        assert_eq!(lipo_percent(u16::MAX), 100);
        assert_eq!(lipo_percent(LIPO_CURVE[0].0), 100);
        assert_eq!(lipo_percent(LIPO_CURVE[LIPO_CURVE.len() - 1].0), 0);
        assert_eq!(lipo_percent(0), 0);
    }

    #[test]
    fn hits_every_table_point() {
        for &(mv, pct) in &LIPO_CURVE {
            assert_eq!(lipo_percent(mv), pct, "at {mv} mV");
        }
    }

    #[test]
    fn never_rises_as_voltage_falls() {
        let mut last = lipo_percent(4300);
        for mv in (3000..4300).rev() {
            let pct = lipo_percent(mv);
            assert!(pct <= last, "{mv} mV gave {pct}% after {last}%");
            last = pct;
        }
    }
}
