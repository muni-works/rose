//! Every setting's address, size and range, taken from the rows of TI's SLUUBY2B Table 13-37 and not from `bq76952.rs`.
//! The driver's own read-back can't catch a wrong address: it reads the same wrong address back.

mod common;
use common::*;
use hart_bms_fw::board::PackVariant;
use hart_bms_fw::controller::BmsController;

/// Address, name, bytes, signed, lowest and highest value.
const MANUAL: &[(u16, &str, usize, bool, i32, i32)] = &[
    (0x923F, "Shutdown: Shutdown Cell Voltage", 2, true, 0, 32767),
    (0x9243, "Shutdown: Low V Shutdown Delay", 1, false, 0, 63),
    (0x9234, "Configuration: Power Config", 2, false, 0x0000, 0xFFFF),
    (0x92FD, "Configuration: TS1 Config", 1, false, 0x00, 0xFF),
    (0x92FE, "Configuration: TS2 Config", 1, false, 0x00, 0xFF),
    (0x9301, "Configuration: DCHG Pin Config", 1, false, 0x00, 0xFF),
    (0x9302, "Configuration: DDSG Pin Config", 1, false, 0x00, 0xFF),
    (0x92FF, "Configuration: TS3 Config", 1, false, 0x00, 0xFF),
    (0x9304, "Configuration: Vcell Mode", 2, false, 0x0000, 0xFFFF),
    (0x925F, "Protection: Protection Configuration", 2, false, 0x0000, 0x07FF),
    (0x9261, "Protection: Enabled Protections A", 1, false, 0x00, 0xFF),
    (0x9262, "Protection: Enabled Protections B", 1, false, 0x00, 0xFF),
    (0x9263, "Protection: Enabled Protections C", 1, false, 0x00, 0xFF),
    (0x9265, "Protection: CHG FET Protections A", 1, false, 0x00, 0xFF),
    (0x9266, "Protection: CHG FET Protections B", 1, false, 0x00, 0xFF),
    (0x9267, "Protection: CHG FET Protections C", 1, false, 0x00, 0xFF),
    (0x9269, "Protection: DSG FET Protections A", 1, false, 0x00, 0xFF),
    (0x926A, "Protection: DSG FET Protections B", 1, false, 0x00, 0xFF),
    (0x926B, "Protection: DSG FET Protections C", 1, false, 0x00, 0xFF),
    (0x9275, "CUV: Threshold", 1, false, 20, 90),
    (0x9276, "CUV: Delay", 2, false, 1, 2047),
    (0x927B, "CUV: Recovery Hysteresis", 1, false, 2, 20),
    (0x9278, "COV: Threshold", 1, false, 20, 110),
    (0x9279, "COV: Delay", 2, false, 1, 2047),
    (0x927C, "COV: Recovery Hysteresis", 1, false, 2, 20),
    (0x9280, "OCC: Threshold", 1, false, 2, 62),
    (0x9281, "OCC: Delay", 1, false, 1, 127),
    (0x9284, "OCD2: Threshold", 1, false, 2, 100),
    (0x9285, "OCD2: Delay", 1, false, 1, 127),
    (0x9286, "SCD: Threshold", 1, false, 0, 15),
    (0x9287, "SCD: Delay", 1, false, 1, 31),
    (0x928A, "OCD3: Threshold", 2, true, -32768, 0),
    (0x928C, "OCD3: Delay", 1, false, 0, 255),
    (0x928D, "OCD: Recovery Threshold", 2, true, -32768, 32767),
    (0x928F, "OCDL: Latch Limit", 1, false, 0, 255),
    (0x9290, "OCDL: Counter Dec Delay", 1, false, 0, 255),
    (0x9295, "SCDL: Latch Limit", 1, false, 0, 255),
    (0x9296, "SCDL: Counter Dec Delay", 1, false, 0, 255),
    (0x929A, "OTC: Threshold", 1, true, -40, 120),
    (0x929C, "OTC: Recovery", 1, true, -40, 120),
    (0x9273, "Protection: Body Diode Threshold", 2, true, 0, 32767),
    (0x9308, "FET: FET Options", 1, false, 0x00, 0xFF),
    (0x929D, "OTD: Threshold", 1, true, -40, 120),
    (0x929E, "OTD: Delay", 1, false, 0, 255),
    (0x929F, "OTD: Recovery", 1, true, -40, 120),
    (0x92A0, "OTF: Threshold", 1, false, 0, 150),
    (0x92A1, "OTF: Delay", 1, false, 0, 255),
    (0x92A2, "OTF: Recovery", 1, false, 0, 150),
    (0x92A3, "OTINT: Threshold", 1, true, -40, 120),
    (0x92A4, "OTINT: Delay", 1, false, 0, 255),
    (0x92A5, "OTINT: Recovery", 1, true, -40, 120),
    (0x92A6, "UTC: Threshold", 1, true, -40, 120),
    (0x92A8, "UTC: Recovery", 1, true, -40, 120),
    (0x92A9, "UTD: Threshold", 1, true, -40, 120),
    (0x92AA, "UTD: Delay", 1, false, 0, 255),
    (0x92AB, "UTD: Recovery", 1, true, -40, 120),
    (0x92AF, "Recovery: Time", 1, false, 0, 255),
    (0x92B2, "HWD: Delay", 2, false, 0, 65535),
    (0x926D, "Alarm: Default Alarm Mask", 2, false, 0x0000, 0xFFFF),
];

#[test]
fn every_setting_lands_on_its_own_address() {
    for variant in [PackVariant::Head3S, PackVariant::Mini2S] {
        let mut r = Rig::new([3700, 3705, 3702]);
        r.fw = BmsController::new(variant);
        r.fw.init(&mut r.sim, &mut r.flash).unwrap();
        for (addr, name, size, signed, lo, hi) in MANUAL {
            let writes: Vec<_> = r.sim.dm_writes.iter().filter(|(a, _)| a == addr).collect();
            assert_eq!(writes.len(), 1, "{variant:?}: {name} at {addr:#x} must be written once");
            let b = &writes[0].1;
            assert_eq!(b.len(), *size, "{variant:?}: size of {name}");
            let v = match (size, signed) {
                (1, false) => b[0] as i32,
                (1, true) => b[0] as i8 as i32,
                (_, false) => u16::from_le_bytes([b[0], b[1]]) as i32,
                (_, true) => i16::from_le_bytes([b[0], b[1]]) as i32,
            };
            assert!((*lo..=*hi).contains(&v), "{variant:?}: {name} = {v}");
        }
        for (a, _) in &r.sim.dm_writes {
            assert!(MANUAL.iter().any(|m| m.0 == *a), "{variant:?}: {a:#x} isn't one of our settings");
        }
    }
}
