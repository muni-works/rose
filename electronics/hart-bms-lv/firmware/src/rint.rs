/// Fresh Molicel P50B 21700 DC internal resistance baseline (15.0 mOhm = 150 tenths of mOhm).
pub const P50B_FRESH_RINT_TENTHS_MOHM: u16 = 150;
/// End-of-life DC internal resistance threshold (45.0 mOhm = 450 tenths of mOhm -> 0% SoH).
pub const P50B_EOL_RINT_TENTHS_MOHM: u16 = 450;
/// Minimum current step magnitude (1.5 A = 1500 mA) to accept a DC R_int measurement.
pub const MIN_STEP_MA: i32 = 1500;
/// Minimum valid cell voltage under burst load (3.00 V = 3000 mV).
pub const BURST_CUTOFF_MV: u16 = 3000;

/// Online per-cell DC internal resistance estimator (\(R_{\text{int}} = \Delta V / \Delta I\))
/// using fixed-point integer arithmetic (`0.1 mOhm` resolution, zero FPU requirement).
#[derive(Copy, Clone, Debug)]
pub struct RintEstimator {
    /// Smoothed per-cell DC internal resistance in 0.1 mOhm (e.g. 165 = 16.5 mOhm).
    rint_tenths_mohm: [u16; 3],
    prev_cell_mv: Option<[u16; 3]>,
    prev_pack_ma: i32,
    updates: u32,
}

impl RintEstimator {
    pub const fn new() -> Self {
        Self {
            rint_tenths_mohm: [P50B_FRESH_RINT_TENTHS_MOHM; 3],
            prev_cell_mv: None,
            prev_pack_ma: 0,
            updates: 0,
        }
    }

    /// Feed a new `(cell_mv, pack_ma)` reading. Updates per-cell \(R_{\text{int}}\) via
    /// a 1/4 EWMA whenever \(|\Delta I| \ge 1.5\,\text{A}\) and \(\Delta V\) has the
    /// physically consistent sign with \(\Delta I\). Returns `true` if updated.
    pub fn update(&mut self, cell_mv: [u16; 3], pack_ma: i32) -> bool {
        let Some(prev_mv) = self.prev_cell_mv else {
            self.prev_cell_mv = Some(cell_mv);
            self.prev_pack_ma = pack_ma;
            return false;
        };

        let di_ma = pack_ma - self.prev_pack_ma;
        self.prev_cell_mv = Some(cell_mv);
        self.prev_pack_ma = pack_ma;

        if di_ma.abs() < MIN_STEP_MA {
            return false;
        }

        let mut any = false;
        for i in 0..3 {
            let dv_mv = cell_mv[i] as i32 - prev_mv[i] as i32;
            // Charging step (di > 0) must raise V (dv > 0); discharge step (di < 0) must drop V (dv < 0).
            if (di_ma > 0 && dv_mv <= 0) || (di_ma < 0 && dv_mv >= 0) {
                continue;
            }
            // R_int [0.1 mOhm] = (|dv_mv| * 10_000) / |di_ma|
            // Example: dv = 100 mV, di = 5000 mA -> 20.0 mOhm = 200 tenths.
            let num = (dv_mv.unsigned_abs() as u64) * 10_000;
            let den = di_ma.unsigned_abs() as u64;
            let raw_tenths = (num / den).clamp(50, 2500) as u16;
            // 1/4 EWMA: new = (3 * old + raw) / 4
            let old = self.rint_tenths_mohm[i] as u32;
            self.rint_tenths_mohm[i] = ((old * 3 + raw_tenths as u32 + 2) / 4) as u16;
            any = true;
        }
        if any {
            self.updates = self.updates.saturating_add(1);
        }
        any
    }

    #[inline]
    pub const fn rint_tenths_mohm(&self) -> [u16; 3] {
        self.rint_tenths_mohm
    }

    #[inline]
    pub const fn update_count(&self) -> u32 {
        self.updates
    }

    /// Pack State of Health (0..=100 %) determined by the weakest (highest-R_int) cell.
    pub fn soh_percent(&self) -> u8 {
        let worst = self.rint_tenths_mohm[0]
            .max(self.rint_tenths_mohm[1])
            .max(self.rint_tenths_mohm[2]);
        if worst <= P50B_FRESH_RINT_TENTHS_MOHM {
            return 100;
        }
        if worst >= P50B_EOL_RINT_TENTHS_MOHM {
            return 0;
        }
        let span = (P50B_EOL_RINT_TENTHS_MOHM - P50B_FRESH_RINT_TENTHS_MOHM) as u32;
        let used = (worst - P50B_FRESH_RINT_TENTHS_MOHM) as u32;
        (100 - (used * 100) / span) as u8
    }

    /// Real-time remaining burst power (in watts) before the weakest cell sags
    /// below `BURST_CUTOFF_MV` (3.00 V), capped by the 10 A primary fuse (`10_000 mA`).
    pub fn max_burst_watts(&self, ocv_cell_mv: [u16; 3], max_pack_ma: u32) -> u16 {
        let mut i_limit_ma = max_pack_ma;
        for i in 0..3 {
            if ocv_cell_mv[i] <= BURST_CUTOFF_MV {
                return 0;
            }
            let headroom_mv = (ocv_cell_mv[i] - BURST_CUTOFF_MV) as u64;
            let r_tenths = (self.rint_tenths_mohm[i] as u64).max(1);
            // I_max [mA] = headroom_mv * 10_000 / r_tenths
            let cell_i_ma = ((headroom_mv * 10_000) / r_tenths).min(u32::MAX as u64) as u32;
            if cell_i_ma < i_limit_ma {
                i_limit_ma = cell_i_ma;
            }
        }
        // Loaded pack voltage = sum(ocv_i - I * R_i)
        let mut v_pack_loaded_mv = 0u64;
        for i in 0..3 {
            let drop_mv = ((i_limit_ma as u64) * (self.rint_tenths_mohm[i] as u64)) / 10_000;
            v_pack_loaded_mv += (ocv_cell_mv[i] as u64).saturating_sub(drop_mv);
        }
        // P [W] = V_mv * I_ma / 1_000_000
        ((v_pack_loaded_mv * (i_limit_ma as u64)) / 1_000_000).min(u16::MAX as u64) as u16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_cell_rint_and_computes_soh_and_burst_power() {
        let mut est = RintEstimator::new();
        // Initial OCV at 0 A
        assert!(!est.update([3900, 3900, 3900], 0));
        // Repeated 10 A load steps where Cell 2 has degraded to 30 mOhm (300 mV sag at 10 A)
        // and Cells 1 & 3 are 15 mOhm (150 mV sag at 10 A).
        for _ in 0..16 {
            assert!(est.update([3750, 3600, 3750], -10_000));
            assert!(est.update([3900, 3900, 3900], 0));
        }
        let r = est.rint_tenths_mohm();
        assert!((r[0] as i32 - 150).abs() <= 5, "cell 0 r={}", r[0]);
        assert!((r[1] as i32 - 300).abs() <= 5, "cell 1 r={}", r[1]);
        assert!((r[2] as i32 - 150).abs() <= 5, "cell 2 r={}", r[2]);
        assert!((est.soh_percent() as i32 - 50).abs() <= 1, "soh={}", est.soh_percent());

        // At 3.9 V OCV and 10 A fuse limit, pack delivers ~111 W burst
        let burst_w = est.max_burst_watts([3900, 3900, 3900], 10_000);
        assert!(burst_w >= 105 && burst_w <= 115, "burst_w={}", burst_w);
    }
}
