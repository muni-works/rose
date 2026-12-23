//! Simulated head pack: BQ76952 and BQ25713 with TI's factory defaults (SLUUBY2B §13, SLUSD83C §9.6).
#![allow(dead_code)]

use hart_bms_fw::board::PackVariant;
use hart_bms_fw::controller::BmsController;
use hart_bms_fw::hal::{BoardIo, BusError, I2cBus, NorFlash};
use hart_bms_fw::hdq::{crc8_smbus, HDQ_FRAME_BYTES};
use hart_bms_fw::low_charge::LOW_CHARGE_SECTOR;
use hart_bms_fw::ui::LedBar;
use std::collections::HashMap;

pub const AFE: u8 = 0x08;
pub const CHARGER: u8 = 0x6B;

pub const COV_THRESHOLD: u16 = 0x9278;
pub const COV_DELAY: u16 = 0x9279;
pub const ENABLED_A: u16 = 0x9261;
pub const ENABLED_C: u16 = 0x9263;
pub const CHG_FET_A: u16 = 0x9265;
pub const CHG_FET_C: u16 = 0x9267;
pub const HWD_DELAY: u16 = 0x92B2;

pub struct Sim {
    pub cells: [u16; 3],
    /// A load draws only while the FETs are on, unless one leaks.
    pub pack_ma: i32,
    pub leaks: bool,
    /// How far the stack's own reading is off the sum of the cells.
    pub stack_error_mv: i32,
    pub ts1_dk: u16,
    /// The two sensors beside the yaw motor, on `DCHG` and `DDSG`.
    pub leg_dk: [u16; 2],
    pub ts3_dk: u16,
    pub die_dk: u16,
    pub safety_a: u8,
    pub safety_b: u8,
    pub safety_c: u8,
    pub recover_cmds: usize,
    pub shut_down: bool,
    pub ram: HashMap<u16, u8>,
    /// Every data-memory write: address and bytes.
    pub dm_writes: Vec<(u16, Vec<u8>)>,
    /// Data-memory address whose writes the chip silently drops.
    pub stuck_dm: Option<u16>,
    pub fet_en: bool,
    pub fets_blocked: bool,
    /// The charge FET alone is open, as after an overvoltage or a hot cell.
    pub chg_open: bool,
    pub hwd_fault: bool,
    /// A trip really holds the FETs off, whatever the status bytes say.
    pub trip_held: bool,
    /// The chip keeps its FETs on, whatever it's told.
    pub ignores_off: bool,
    /// The processor's own way to the gates, past the chip.
    pub held_by_pin: bool,
    /// The discharge FET is shorted.
    pub dsg_shorted: bool,
    /// Voltage left on the head's capacitors, in mV.
    pub head_mv: i32,
    /// The chip ignores the command to let go of a trip.
    pub keeps_trip: bool,
    pub afe_dead: bool,
    /// The chip still answers but has stopped measuring.
    pub scan_stuck: bool,
    round: u32,
    /// `Alarm Status`, only its FULLSCAN bit.
    alarm: u16,
    /// Reads of the pack chip that fail before one works again.
    pub afe_fail_reads: usize,
    cfg_mode: bool,
    sel: u16,
    buf: Vec<u8>,
    pub chg: HashMap<u8, u16>,
    /// Charger register whose writes are silently dropped.
    pub stuck_chg: Option<u8>,
    pub charger_writes: usize,
    pub config_updates: usize,
}

fn afe_defaults() -> HashMap<u16, u8> {
    let mut r = HashMap::new();
    let b = |r: &mut HashMap<u16, u8>, a: u16, v: &[u8]| {
        for (i, x) in v.iter().enumerate() {
            r.insert(a + i as u16, *x);
        }
    };
    b(&mut r, 0x9234, &[0x82, 0x29]); // Power Config
    b(&mut r, 0x9304, &[0, 0]); // VCell Mode
    b(&mut r, 0x923F, &[0, 0]); // Shutdown Cell Voltage: off
    b(&mut r, 0x9243, &[1]); // Low V Shutdown Delay, s
    b(&mut r, 0x92FD, &[0x07, 0x00, 0x00]); // TS1..TS3 config
    b(&mut r, COV_THRESHOLD, &[86, 74, 0]); // 4.35 V, 74 x 3.3 ms
    b(&mut r, 0x927C, &[2]);
    b(&mut r, ENABLED_A, &[0x88, 0x00, 0x00]);
    b(&mut r, CHG_FET_A, &[0x98, 0xD5, 0x56]);
    b(&mut r, 0x9269, &[0xE4, 0xE6, 0xE2]);
    b(&mut r, 0x929A, &[55, 2, 50]); // OTC
    b(&mut r, 0x9273, &[50, 0]); // Body Diode Threshold
    b(&mut r, 0x9308, &[0x0D]); // FET Options
    b(&mut r, 0x92A3, &[85, 2, 80]); // OTINT
    b(&mut r, 0x92A6, &[0, 2, 5]); // UTC
    b(&mut r, 0x929D, &[60, 2, 55]); // OTD
    b(&mut r, 0x92A9, &[0, 2, 5]); // UTD
    b(&mut r, HWD_DELAY, &[60, 0]);
    b(&mut r, 0x926D, &[0x00, 0xF8]); // Default Alarm Mask
    b(&mut r, 0x925F, &[0x02, 0x00]); // Protection Configuration
    b(&mut r, 0x9275, &[50, 74, 0]); // CUV
    b(&mut r, 0x927B, &[2]);
    b(&mut r, 0x9280, &[2, 4]); // OCC
    b(&mut r, 0x9282, &[4, 1, 3, 7]); // OCD1, OCD2
    b(&mut r, 0x9286, &[0, 2]); // SCD: 10 mV, 15 us
    b(&mut r, 0x928A, &[0x60, 0xF0, 2]); // OCD3: -4000, 2 s
    b(&mut r, 0x928D, &[200, 0]); // OCD recovery
    b(&mut r, 0x928F, &[0, 10]); // OCDL
    b(&mut r, 0x9295, &[0, 10]); // SCDL
    r
}

impl Sim {
    pub fn new(cells: [u16; 3]) -> Self {
        Self {
            cells,
            pack_ma: 0,
            leaks: false,
            stack_error_mv: 0,
            ts1_dk: 2982,
            leg_dk: [2982; 2],
            ts3_dk: 3032,
            die_dk: 3082,
            safety_a: 0,
            safety_b: 0,
            safety_c: 0,
            recover_cmds: 0,
            shut_down: false,
            ram: afe_defaults(),
            dm_writes: Vec::new(),
            stuck_dm: None,
            fet_en: false,
            fets_blocked: false,
            chg_open: false,
            hwd_fault: false,
            trip_held: false,
            ignores_off: false,
            held_by_pin: false,
            dsg_shorted: false,
            head_mv: 0,
            keeps_trip: false,
            afe_dead: false,
            scan_stuck: false,
            round: 0,
            alarm: 0,
            afe_fail_reads: 0,
            cfg_mode: false,
            sel: 0,
            buf: Vec::new(),
            chg: HashMap::from([(0x00, 0xE70E), (0x02, 0), (0x04, 12_592), (0x0C, 0x2400), (0x0E, 0x4100), (0x30, 0x0211), (0x20, 0x8400)]),
            stuck_chg: None,
            charger_writes: 0,
            config_updates: 0,
        }
    }

    pub fn set_cell_temp(&mut self, deg_c: i16) {
        self.ts1_dk = (2732 + deg_c * 10) as u16;
        self.leg_dk = [self.ts1_dk; 2];
    }

    pub fn dm8(&self, a: u16) -> u8 {
        self.ram[&a]
    }

    pub fn dm16(&self, a: u16) -> u16 {
        u16::from_le_bytes([self.ram[&a], self.ram[&(a + 1)]])
    }

    /// Current the firmware has asked the charger for.
    pub fn charge_ma(&self) -> u16 {
        self.chg[&0x02]
    }

    pub fn fets_on(&self) -> bool {
        self.drives_fets() && !self.held_by_pin
    }

    /// What the chip does with its outputs, and reports.
    fn drives_fets(&self) -> bool {
        self.ignores_off || self.fet_en && !self.fets_blocked && !self.hwd_fault && !self.trip_held && !self.cfg_mode
    }

    /// The chip loses power and comes back with factory settings.
    pub fn afe_reset(&mut self) {
        self.ram = afe_defaults();
        self.fet_en = false;
        self.fets_blocked = false;
        self.cfg_mode = false;
    }

    /// `s` seconds with no bus traffic at all: the firmware has died.
    pub fn silence(&mut self, s: u16) {
        let enabled = self.dm8(ENABLED_C) & 0x02 != 0;
        let opens_charge = self.dm8(CHG_FET_C) & 0x02 != 0;
        if enabled && opens_charge && s >= self.dm16(HWD_DELAY) {
            self.hwd_fault = true;
        }
        self.charger_silence(s);
    }

    /// The same for the charger alone. Its watchdog (ChargeOption0 bits 14:13, SLUSD83C 9.3.10.1) clears ChargeCurrent.
    /// The latest each step can take, from the electrical table.
    pub fn charger_silence(&mut self, s: u16) {
        let latest = [u16::MAX, 7, 105, 210][(self.chg[&0x00] >> 13 & 3) as usize];
        if s >= latest {
            self.chg.insert(0x02, 0);
        }
    }

    /// The chip's own cell temperature stop: does the charge FET open at this temperature, whatever the firmware does?
    pub fn chip_stops_charge_at(&self, deg_c: i16) -> bool {
        self.dm8(0x9262) & 0x10 != 0 && self.dm8(0x9266) & 0x10 != 0 && deg_c >= self.dm8(0x929A) as i8 as i16
    }

    /// The charger's registers are bytes: low at the even address, high at the odd one.
    fn charger_byte(&mut self, addr: u8, b: u8) {
        if addr == 0x0D && !(4..=63).contains(&b) {
            return; // minimum system voltage outside 1.024 to 16.128 V: ignored
        }
        let w = self.chg.entry(addr & !1).or_insert(0);
        *w = if addr & 1 == 0 { *w & 0xFF00 | b as u16 } else { *w & 0x00FF | (b as u16) << 8 };
    }

    /// A full round of measurements is three loops of 63 ms, and is reported only if the alarm mask asks for it.
    fn scan(&mut self, now_ms: u32) {
        let round = now_ms / 189; // some tests take steps of many ms
        if core::mem::replace(&mut self.round, round) != round && !self.scan_stuck {
            self.alarm |= self.dm16(0x926D) & 0x80;
        }
    }

    fn cov_fault(&self) -> bool {
        let mv = self.dm8(COV_THRESHOLD) as u32 * 506 / 10;
        self.dm8(ENABLED_A) & 0x08 != 0 && self.cells.iter().any(|&c| c as u32 > mv)
    }

    fn afe_write(&mut self, reg: u8, d: &[u8]) {
        match (reg, d.len()) {
            (0x3E, 2) => {
                let s = u16::from_le_bytes([d[0], d[1]]);
                match s {
                    0x0010 => self.shut_down = true, // SHUTDOWN, TI SLUUBY2B table 12-22; 0x000F is DEEPSLEEP
                    0x009B | 0x009C => {
                        self.recover_cmds += 1;
                        if self.keeps_trip {
                            return;
                        }
                        self.trip_held = false;
                        self.safety_a &= !0xE0;
                        self.safety_c = 0;
                    }
                    0x0022 => self.fet_en = !self.fet_en,
                    0x0090 => {
                        // The worst case: setting up wipes a cut-off.
                        self.safety_b = 0;
                        self.cfg_mode = true;
                        self.config_updates += 1;
                    }
                    0x0092 => self.cfg_mode = false,
                    0x0095 => self.fets_blocked = true,
                    0x0096 => self.fets_blocked = false,
                    _ => {}
                }
                self.sel = s;
                self.buf.clear();
            }
            (0x3E, _) => {
                self.sel = u16::from_le_bytes([d[0], d[1]]);
                self.buf = d[2..].to_vec();
            }
            (0x62, 2) => self.alarm &= !u16::from_le_bytes([d[0], d[1]]),
            (0x60, 2) => {
                let sum = self.sel.to_le_bytes().iter().chain(&self.buf).fold(0u8, |a, x| a.wrapping_add(*x));
                assert_eq!(d[0], !sum, "data memory checksum");
                assert_eq!(d[1] as usize, self.buf.len() + 4, "data memory length");
                assert!(self.cfg_mode, "settings written outside CONFIG_UPDATE");
                self.dm_writes.push((self.sel, self.buf.clone()));
                if self.stuck_dm != Some(self.sel) {
                    for (i, x) in self.buf.clone().iter().enumerate() {
                        self.ram.insert(self.sel + i as u16, *x);
                    }
                }
            }
            _ => {}
        }
    }

    fn afe_read(&self, reg: u8, n: usize) -> Vec<u8> {
        let v = |x: u16| x.to_le_bytes().to_vec();
        match reg {
            0x14 => v(self.cells[0]),
            0x16 => v(self.cells[1]),
            0x32 => v(self.cells[2]),
            0x34 => v(((self.cells.iter().map(|&c| c as i16 as i32).sum::<i32>() + self.stack_error_mv) / 10) as u16),
            // Through a shorted discharge FET the charge FET's body diode is still in the way.
            0x36 => {
                let stack = self.cells.iter().map(|&c| c as i16 as i32).sum::<i32>();
                let through = if self.fets_on() { stack } else if self.dsg_shorted { stack - 700 } else { 0 };
                v((through.max(self.head_mv) / 10) as u16)
            }
            0x3A => {
                let flows = self.fets_on() || self.leaks || self.pack_ma > 0;
                v((if flows { self.pack_ma } else { 0 } * 2) as i16 as u16)
            }
            0x70 => v(self.ts1_dk),
            0x74 => v(self.ts3_dk),
            // A pin that isn't set up as a cell thermistor measures nothing.
            0x78 => v(if self.ram.get(&0x9301) == Some(&0x07) { self.leg_dk[0] } else { 0 }),
            0x7A => v(if self.ram.get(&0x9302) == Some(&0x07) { self.leg_dk[1] } else { 0 }),
            0x68 => v(self.die_dk),
            0x62 => v(self.alarm),
            0x03 => vec![self.safety_a | if self.cov_fault() { 0x08 } else { 0 }],
            0x05 => vec![self.safety_b],
            0x07 => vec![self.safety_c],
            0x7F => vec![if !self.drives_fets() { 0 } else if self.chg_open { 0x04 } else { 0x05 }],
            0x12 => v(self.cfg_mode as u16),
            0x3E => v(self.sel),
            0x40 if self.sel == 0x0057 => v((self.fet_en as u16) << 4),
            0x40 => (0..n).map(|i| *self.ram.get(&(self.sel + i as u16)).unwrap_or(&0)).collect(),
            _ => vec![0; n],
        }
    }
}

impl I2cBus for Sim {
    fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), BusError> {
        if addr == AFE {
            if self.afe_dead {
                return Err(BusError::Nack);
            }
            self.hwd_fault = false;
            let d: Vec<u8> = bytes[1..].iter().step_by(2).copied().collect();
            self.afe_write(bytes[0], &d);
            return Ok(());
        }
        if addr == CHARGER {
            self.charger_writes += 1;
            if self.stuck_chg != Some(bytes[0]) {
                self.charger_byte(bytes[0], bytes[1]);
                self.charger_byte(bytes[0] + 1, bytes[2]);
            }
            return Ok(());
        }
        Err(BusError::Nack)
    }

    fn write_read(&mut self, addr: u8, write: &[u8], read: &mut [u8]) -> Result<(), BusError> {
        let reg = write[0];
        if addr == AFE {
            if self.afe_dead {
                return Err(BusError::Nack);
            }
            if self.afe_fail_reads > 0 {
                self.afe_fail_reads -= 1;
                return Err(BusError::Timeout);
            }
            self.hwd_fault = false;
            let d = self.afe_read(reg, read.len() / 2);
            for (i, &b) in d.iter().take(read.len() / 2).enumerate() {
                read[i * 2] = b;
                read[i * 2 + 1] = if i == 0 { crc8_smbus(&[AFE << 1, reg, (AFE << 1) | 1, b]) } else { crc8_smbus(&[b]) };
            }
            return Ok(());
        }
        if addr == CHARGER {
            let v = if reg == 0x2E { 0x8840 } else { *self.chg.get(&reg).ok_or(BusError::Nack)? };
            read[..2].copy_from_slice(&v.to_le_bytes());
            return Ok(());
        }
        Err(BusError::Nack)
    }
}

pub struct Flash {
    mem: Vec<u8>,
    pub erases: usize,
    /// Of those, how often the stop record.
    pub stop_erases: usize,
    pub fail_reads: bool,
    /// Writes that fail before one works again.
    pub fail_writes: usize,
    /// Writes that arrive but are reported as failed, before one is reported right again.
    pub fail_reports: usize,
}

impl Flash {
    pub fn new() -> Self {
        Self { mem: vec![0xFF; 66 * 4096], erases: 0, stop_erases: 0, fail_reads: false, fail_writes: 0, fail_reports: 0 }
    }
}

impl Flash {
    /// What the bench tool does over the debug pads.
    pub fn bench_erase(&mut self) {
        self.mem[4096..8192].fill(0xFF);
    }

    /// The `i`-th entry of the stop record.
    pub fn entry(&mut self, i: usize) -> &mut [u8] {
        &mut self.mem[4096 + i * 4..4096 + i * 4 + 4]
    }

    /// Entries used in the count of low-cell charging.
    pub fn low_charge_entries(&self) -> usize {
        self.mem[..4096].chunks(4).filter(|e| *e != [0xFF; 4]).count()
    }

    /// Overwrite the `i`-th entry of that count.
    pub fn corrupt_low_charge(&mut self, i: usize) {
        self.mem[i * 4..i * 4 + 4].copy_from_slice(&[0x12, 0x34, 0x56, 0x78]);
    }

    /// Overwrite the `i`-th entry of the stop record.
    pub fn corrupt(&mut self, i: usize) {
        self.mem[4096 + i * 4..4096 + i * 4 + 4].copy_from_slice(&[0x12, 0x34, 0x56, 0x78]);
    }
}

impl NorFlash for Flash {
    fn erase_sector(&mut self, addr: u32) -> Result<(), BusError> {
        let off = (addr - LOW_CHARGE_SECTOR) as usize;
        self.mem[off..off + 4096].fill(0xFF);
        self.erases += 1;
        self.stop_erases += (off == 4096) as usize;
        Ok(())
    }
    fn write_page(&mut self, addr: u32, data: &[u8]) -> Result<(), BusError> {
        let off = (addr - LOW_CHARGE_SECTOR) as usize;
        if self.fail_writes > 0 {
            self.fail_writes -= 1;
            return Err(BusError::Timeout);
        }
        // NOR flash only clears bits.
        self.mem[off..off + data.len()].iter_mut().zip(data).for_each(|(m, d)| *m &= d);
        if self.fail_reports > 0 {
            self.fail_reports -= 1;
            return Err(BusError::Timeout);
        }
        Ok(())
    }
    fn read(&mut self, addr: u32, out: &mut [u8]) -> Result<(), BusError> {
        let off = (addr - LOW_CHARGE_SECTOR) as usize;
        if self.fail_reads {
            return Err(BusError::Timeout);
        }
        out.copy_from_slice(&self.mem[off..off + out.len()]);
        Ok(())
    }
}

pub struct Io {
    pub btn: bool,
    /// An adapter is connected.
    pub chg_ok: bool,
    pub rst_shut: bool,
    pub afe_dead: bool,
    pub last_telem: Option<[u8; HDQ_FRAME_BYTES]>,
    pub leds: LedBar,
    /// Bytes on the data line that the firmware hasn't read yet.
    pub rx: std::collections::VecDeque<u8>,
    /// Our own bytes come back on the same line.
    pub sent_frames: usize,
}

impl Default for Io {
    fn default() -> Self {
        Self { btn: false, chg_ok: true, rst_shut: false, afe_dead: false, last_telem: None, leds: LedBar::default(), rx: Default::default(), sent_frames: 0 }
    }
}

impl BoardIo for Io {
    fn button_pressed(&self) -> bool { self.btn }
    fn afe_alert_active(&self) -> bool { false }
    fn chg_ok(&self) -> bool { self.chg_ok }
    fn set_leds(&mut self, bar: LedBar) { self.leds = bar; }
    fn set_afe_rst_shut(&mut self, asserted: bool) { self.rst_shut = asserted; }
    fn set_afe_dead(&mut self, dead: bool) { self.afe_dead = dead; }
    fn publish_telemetry(&mut self, frame: &[u8; HDQ_FRAME_BYTES]) {
        self.last_telem = Some(*frame);
        self.sent_frames += 1;
        self.rx.extend(frame);
    }
    fn receive(&mut self) -> Option<u8> { self.rx.pop_front() }
}

/// Head pack plus its firmware, on a 1 ms clock.
pub struct Rig {
    pub sim: Sim,
    pub flash: Flash,
    pub io: Io,
    pub fw: BmsController,
    pub now: u32,
}

impl Rig {
    pub fn new(cells: [u16; 3]) -> Self {
        Self { sim: Sim::new(cells), flash: Flash::new(), io: Io::default(), fw: BmsController::new(PackVariant::Head3S), now: 0 }
    }

    /// Start the firmware. A failed start is the firmware's to handle, so the error is dropped.
    pub fn boot(mut self) -> Self {
        let _ = self.fw.init(&mut self.sim, &mut self.flash);
        self
    }

    /// The firmware restarts, as after a watchdog reset. The chip and the flash keep going.
    pub fn restart_firmware(&mut self) {
        self.fw = BmsController::new(PackVariant::Head3S);
        self.now = 0;
        (self.io.afe_dead, self.sim.held_by_pin) = (false, false); // the pin is low at reset
        let _ = self.fw.init(&mut self.sim, &mut self.flash);
    }

    /// Run for `ms`; returns the highest charge current asked for in that time, including at the start.
    pub fn run(&mut self, ms: u32) -> u16 {
        let mut peak = self.sim.charge_ma();
        for _ in 0..ms {
            self.now += 1;
            self.sim.scan(self.now);
            let _ = self.fw.tick_1ms(self.now, &mut self.sim, &mut self.flash, &mut self.io);
            self.sim.held_by_pin = self.io.afe_dead;
            peak = peak.max(self.sim.charge_ma());
        }
        peak
    }
}
