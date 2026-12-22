/// Fresh Molicel P50B 21700 DC internal resistance baseline (15.0 mOhm = 150 tenths of mOhm).
pub const P50B_FRESH_RINT_TENTHS_MOHM: u16 = 150;
/// End-of-life DC internal resistance threshold (45.0 mOhm = 450 tenths of mOhm -> 0% SoH).
pub const P50B_EOL_RINT_TENTHS_MOHM: u16 = 450;
/// Minimum current step (1 A) to accept a measurement.
pub const MIN_STEP_MA: i32 = 1000;
/// The chip updates the current every 3 ms but the cell voltages only every 63 ms, so single readings can't be
/// compared: a step would show in the current first. Everything is averaged over this long instead.
pub const BLOCK_MS: u32 = 130;
/// The current is steady if it stays this close to its level, in mA, and moves no more than twice that in a block.
pub const STEADY_MA: i32 = 150;
/// Steady blocks after the first one, before a step (0.8 s in all) and after it (about 1 s).
/// The result is the resistance 1 s after a step, the same delay as the pack's undervoltage cut-off.
const BEFORE_BLOCKS: u32 = 5;
const AFTER_BLOCKS: u32 = 7;
/// A cell this much colder than when it was measured, in 0.1 degC, makes the measurement worthless. A warmer one has less
/// resistance, so the old value is on the safe side and stays.
pub const TEMP_DROP_DC: i16 = 100;
/// Minimum valid cell voltage under burst load (3.00 V = 3000 mV).
pub const BURST_CUTOFF_MV: u16 = 3000;

/// Averages over one block.
#[derive(Copy, Clone, Debug)]
struct Block {
    ma: i32,
    /// In 0.1 mV.
    cell_tenths_mv: [i32; 3],
    steady: bool,
}

/// Running sums of the block being filled.
#[derive(Copy, Clone, Debug)]
struct Sums {
    start_ms: u32,
    n: i32,
    ma: i32,
    ma_range: (i32, i32),
    cell_mv: [i32; 3],
}

/// Online per-cell DC internal resistance estimator (\(R_{\text{int}} = \Delta V / \Delta I\)):
/// compares a settled load with the settled load after a step. Integer arithmetic, 0.1 mOhm resolution.
/// Lives in memory only, so a restart begins again at the default and 0 updates.
#[derive(Copy, Clone, Debug)]
pub struct RintEstimator {
    /// Smoothed per-cell DC internal resistance in 0.1 mOhm (e.g. 165 = 16.5 mOhm).
    rint_tenths_mohm: [u16; 3],
    updates: u32,
    /// Cell temperature at the last measurement.
    temp_dc: i16,
    sums: Option<Sums>,
    /// The first block at the present load, the latest one, and how many followed the first.
    level: Option<Block>,
    last: Option<Block>,
    steady: u32,
    /// The settled load before the last step, and how many blocks ago that was.
    before: Option<(Block, u32)>,
}

impl RintEstimator {
    pub const fn new() -> Self {
        Self {
            rint_tenths_mohm: [P50B_FRESH_RINT_TENTHS_MOHM; 3],
            updates: 0,
            temp_dc: 0,
            sums: None,
            level: None,
            last: None,
            steady: 0,
            before: None,
        }
    }

    /// Feed one reading of the `cells` cells in use. Returns `true` when it completes a measurement.
    /// `temp_dc` is `None` when the cell sensor is missing: without it a measurement can't be trusted later.
    pub fn update(&mut self, now_ms: u32, cells: usize, cell_mv: [u16; 3], pack_ma: i32, temp_dc: Option<i16>) -> bool {
        if self.updates > 0 && temp_dc.is_none_or(|t| t < self.temp_dc.saturating_sub(TEMP_DROP_DC)) {
            *self = Self::new();
        }
        let s = self.sums.get_or_insert(Sums { start_ms: now_ms, n: 0, ma: 0, ma_range: (pack_ma, pack_ma), cell_mv: [0; 3] });
        s.n += 1;
        s.ma = s.ma.saturating_add(pack_ma);
        s.ma_range = (s.ma_range.0.min(pack_ma), s.ma_range.1.max(pack_ma));
        for (sum, mv) in s.cell_mv.iter_mut().zip(cell_mv) {
            *sum += mv as i32;
        }
        if now_ms.wrapping_sub(s.start_ms) < BLOCK_MS {
            return false;
        }
        let block = Block {
            ma: s.ma / s.n,
            cell_tenths_mv: s.cell_mv.map(|v| v * 10 / s.n),
            steady: s.ma_range.1 - s.ma_range.0 <= 2 * STEADY_MA,
        };
        self.sums = None;
        match (self.finish_block(block, cells), temp_dc) {
            (Some(r), Some(t)) => {
                self.accept(r, cells, t);
                true
            }
            _ => false,
        }
    }

    /// Readings were lost: a step may have been missed, so start looking again. Keeps the results.
    pub fn interrupt(&mut self) {
        let (rint_tenths_mohm, updates, temp_dc) = (self.rint_tenths_mohm, self.updates, self.temp_dc);
        *self = Self { rint_tenths_mohm, updates, temp_dc, ..Self::new() };
    }

    fn finish_block(&mut self, b: Block, cells: usize) -> Option<[u16; 3]> {
        let same_load = b.steady && self.level.is_some_and(|l| l.steady && (b.ma - l.ma).abs() <= STEADY_MA);
        self.before = self.before.map(|(x, age)| (x, age + 1));
        if same_load {
            self.steady += 1;
        } else {
            if self.steady >= BEFORE_BLOCKS {
                self.before = self.last.map(|l| (l, 0));
            }
            self.level = Some(b);
            self.steady = 0;
        }
        self.last = Some(b);
        // Two blocks more than a clean step takes, or the load wandered in between.
        let (from, _) = self.before.filter(|(_, age)| self.steady == AFTER_BLOCKS && *age <= AFTER_BLOCKS + 2)?;
        Self::resistance(&from, &b, cells)
    }

    /// Every cell in use has to give a sensible result, or none counts. Not while charging.
    fn resistance(from: &Block, to: &Block, cells: usize) -> Option<[u16; 3]> {
        let di = to.ma - from.ma;
        if di.abs() < MIN_STEP_MA || from.ma.max(to.ma) > STEADY_MA {
            return None;
        }
        let mut r = [0; 3];
        for i in 0..cells.min(3) {
            // 0.1 mV / mA = 100 mOhm = 1000 tenths.
            let tenths = (to.cell_tenths_mv[i] - from.cell_tenths_mv[i]) * 1000 / di;
            if tenths < 50 {
                return None;
            }
            r[i] = tenths.min(2500) as u16;
        }
        Some(r)
    }

    /// The first measurement replaces the default, later ones move the value by a quarter.
    fn accept(&mut self, r: [u16; 3], cells: usize, temp_dc: i16) {
        for i in 0..cells.min(3) {
            let old = self.rint_tenths_mohm[i] as u32;
            self.rint_tenths_mohm[i] = if self.updates == 0 { r[i] } else { ((old * 3 + r[i] as u32 + 2) / 4) as u16 };
        }
        self.updates = self.updates.saturating_add(1);
        self.temp_dc = temp_dc;
    }

    #[inline]
    pub const fn rint_tenths_mohm(&self) -> [u16; 3] {
        self.rint_tenths_mohm
    }

    #[inline]
    pub const fn update_count(&self) -> u32 {
        self.updates
    }

    /// The count for the head: 0 to 255, then from 8 again. It never looks like a pack with too few measurements, and it
    /// still changes with every new one.
    pub const fn shown_count(&self) -> u8 {
        if self.updates < 256 { self.updates as u8 } else { (8 + (self.updates - 256) % 248) as u8 }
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

    /// A pack as the chip reports it: current every 3 ms, cell voltages every 63 ms, both with noise.
    struct Pack {
        est: RintEstimator,
        now: u32,
        r_tenths: [i32; 3],
        shown_mv: [u16; 3],
        ma: i32,
        temp: i16,
        cells: usize,
    }

    impl Pack {
        fn new(r_tenths: [i32; 3]) -> Self {
            Self { est: RintEstimator::new(), now: 0, r_tenths, shown_mv: [3700; 3], ma: 0, temp: 230, cells: 3 }
        }
        /// Hold a load; returns how many measurements were completed.
        fn hold(&mut self, ma: i32, ms: u32) -> u32 {
            let before = self.est.update_count();
            for _ in 0..ms {
                self.now += 1;
                let noise = (self.now * 7919 % 5) as i32 - 2;
                if self.now % 3 == 0 {
                    self.ma = ma + noise * 10;
                }
                if self.now % 63 == 0 {
                    self.shown_mv = self.r_tenths.map(|r| (3700 + ma * r / 10_000 + noise) as u16);
                }
                self.est.update(self.now, self.cells, self.shown_mv, self.ma, Some(self.temp));
            }
            self.est.update_count().saturating_sub(before)
        }
        fn close(&self, tolerance: i32) {
            for i in 0..self.cells {
                let got = self.est.rint_tenths_mohm()[i] as i32;
                assert!((got - self.r_tenths[i]).abs() <= tolerance, "cell {i}: {got} for {}", self.r_tenths[i]);
            }
        }
    }

    #[test]
    fn first_step_gives_the_resistance() {
        // 15 to 20 W on the head pack, at any moment within the chip's cycle and our blocks.
        for ma in [-1400, -2000, -4000] {
            for shift in 0..40 {
                let mut p = Pack::new([300, 450, 1200]);
                p.hold(-300, 1000 + shift * 5);
                assert_eq!(p.hold(-300 + ma, 2000), 1, "{ma} mA, shift {shift}");
                p.close(if ma == -1400 { 25 } else { 15 });
            }
        }
    }

    #[test]
    fn three_steps_give_six_readings() {
        let mut p = Pack::new([300, 450, 1200]);
        p.hold(-300, 1000);
        for _ in 0..3 {
            assert_eq!(p.hold(-1800, 2000), 1);
            assert_eq!(p.hold(-300, 2000), 1);
        }
        p.close(12);
    }

    #[test]
    fn unsuitable_steps_are_ignored() {
        let mut p = Pack::new([300; 3]);
        p.hold(-300, 1500);
        assert_eq!(p.hold(-1100, 2000), 0, "too small");
        assert_eq!(p.hold(-3000, 600), 0, "too short");
        assert_eq!(p.hold(-1100, 600), 0);
        for _ in 0..20 {
            assert_eq!(p.hold(-3000, 200) + p.hold(-500, 200), 0, "never settles");
        }
        p.hold(0, 2000);
        let n = p.est.update_count();
        p.hold(2000, 3000); // charging
        p.hold(0, 3000);
        assert_eq!(p.est.update_count(), n);
        // A slow ramp isn't a step.
        let n = p.est.update_count();
        for i in 0..60 {
            p.hold(-i * 60, 130);
        }
        p.hold(-3600, 3000);
        assert_eq!(p.est.update_count(), n);
    }

    #[test]
    fn one_odd_cell_makes_the_whole_reading_invalid() {
        let mut p = Pack::new([300, 0, 300]); // the middle cell doesn't react
        p.hold(0, 1500);
        assert_eq!(p.hold(-3000, 2000), 0);
    }

    #[test]
    fn a_two_cell_pack_is_measured_too() {
        let mut p = Pack::new([200, 250, 0]);
        p.cells = 2;
        p.hold(0, 1500);
        assert_eq!(p.hold(-3000, 2000), 1);
        p.close(15);
    }

    #[test]
    fn values_are_dropped_when_the_cells_get_much_colder() {
        let mut p = Pack::new([300; 3]);
        p.hold(0, 1500);
        p.hold(-3000, 2000);
        p.temp = 135;
        p.hold(-3000, 100);
        assert_eq!(p.est.update_count(), 1);
        p.temp = 125;
        p.r_tenths = [900; 3];
        p.hold(-3000, 1500);
        assert_eq!(p.est.update_count(), 0);
        assert_eq!(p.hold(-1000, 2000), 1);
        p.close(25);
        // Same without a sensor: nothing to judge by.
        p.est.update(p.now + 1, 3, p.shown_mv, p.ma, None);
        assert_eq!(p.est.update_count(), 0);
    }

    #[test]
    fn values_stay_when_the_cells_get_warmer() {
        let mut p = Pack::new([600; 3]);
        p.hold(0, 1500);
        assert_eq!(p.hold(-3000, 2000), 1);
        p.temp = 450; // 22 degC warmer
        p.hold(-3000, 1500);
        assert_eq!(p.est.update_count(), 1);
        p.close(15);
        // Back to where they were measured: still true.
        p.temp = 230;
        p.hold(-3000, 1500);
        assert_eq!(p.est.update_count(), 1);
        // Measured again while warm, the value counts from there.
        p.temp = 450;
        p.r_tenths = [300; 3];
        p.hold(-3000, 1500);
        for _ in 0..4 {
            assert_eq!(p.hold(-1000, 2000) + p.hold(-3000, 2000), 2);
        }
        assert!(p.est.rint_tenths_mohm()[0] > 300, "comes down from above");
        p.close(40);
        p.temp = 345;
        p.hold(-3000, 200);
        assert_eq!(p.est.update_count(), 0, "10.5 degC colder than that");
    }

    #[test]
    fn the_shown_count_goes_on_after_255() {
        let mut e = RintEstimator::new();
        let mut last = 0;
        for n in 1..2_000u32 {
            e.updates = n;
            let c = e.shown_count();
            assert!(c != last && (n < 8 || c >= 8), "{n}: {c}");
            last = c;
        }
    }

    #[test]
    fn a_gap_in_the_readings_starts_the_search_again() {
        let mut p = Pack::new([300; 3]);
        p.hold(0, 1500);
        assert_eq!(p.hold(-3000, 2000), 1);
        p.est.interrupt();
        assert_eq!(p.hold(0, 2000), 0);
        assert_eq!(p.est.update_count(), 1, "results stay");
    }

    #[test]
    fn soh_and_burst_power() {
        let mut p = Pack::new([150, 300, 150]);
        for _ in 0..8 {
            p.hold(0, 2000);
            p.hold(-10_000, 2000);
        }
        p.close(5);
        assert!((p.est.soh_percent() as i32 - 50).abs() <= 2, "soh={}", p.est.soh_percent());
        // At 3.9 V OCV and 10 A fuse limit, pack delivers ~111 W burst
        let burst_w = p.est.max_burst_watts([3900, 3900, 3900], 10_000);
        assert!((105..=115).contains(&burst_w), "burst_w={burst_w}");
    }
}
