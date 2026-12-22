//! Whole-controller tests that aren't about charging rules.

mod common;
use common::*;
use hart_bms_fw::board::PackVariant;
use hart_bms_fw::controller::BmsController;
use hart_bms_fw::hdq::TelemetryFrame;
use hart_bms_fw::FaultFlags;

#[test]
fn head_3s_fault_flash_and_telemetry() {
    let mut r = Rig::new([4000, 4010, 4005]);
    r.sim.pack_ma = -2500;
    r.fw.init(&mut r.sim, &mut r.flash).unwrap();
    r.run(80);
    assert_eq!(r.fw.flash_log().written_total(), 0);

    r.sim.safety_a = 1 << 7; // SCD
    r.run(25);
    assert_eq!(r.fw.flash_log().written_total(), 1);
    let hdr = r.fw.flash_log().read_slot_header(&mut r.flash, 0).unwrap().unwrap();
    assert_eq!(hdr.trigger_faults, FaultFlags::SCD);
    assert_eq!(hdr.sample_count, 100);

    let frame = TelemetryFrame::decode(&r.io.last_telem.unwrap()).unwrap();
    assert_eq!(frame.cell_mv, [4000, 4010, 4005]);
    assert_eq!(frame.faults, FaultFlags::SCD);
}

#[test]
fn mini_2s_skips_charger_uses_vc16_and_enters_ship_mode() {
    let mut r = Rig::new([3900, 0, 3910]);
    r.sim.pack_ma = -5000;
    r.fw = BmsController::new(PackVariant::Mini2S);
    r.fw.init(&mut r.sim, &mut r.flash).unwrap();

    let rep = r.fw.tick_1ms(100, &mut r.sim, &mut r.flash, &mut r.io).unwrap();
    assert_eq!(rep.sample.cell_mv, [3900, 3910, 0]);
    assert!(rep.telemetry_published);

    r.io.btn = true;
    r.fw.tick_1ms(1000, &mut r.sim, &mut r.flash, &mut r.io).unwrap();
    let rep = r.fw.tick_1ms(4000, &mut r.sim, &mut r.flash, &mut r.io).unwrap();
    assert!(rep.ship_mode_entered);
    assert!(r.io.rst_shut);
    assert_eq!(r.sim.charger_writes, 0, "no charger is fitted on mini");
}
