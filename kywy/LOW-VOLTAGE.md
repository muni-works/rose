# kywy low-voltage board: requirements

**Direction approved by Cam, 2026-12-22: a low-voltage (2S) body board plus a smaller pack case. Then parked, so nothing is designed.** Tags: **[D]** datasheet, **[R]** repo file, **[S]** seller or third-party page, **[C]** calculated here, **[G]** guess.

| need | value |
|---|---|
| Pack | 2S1P P50B, 36 Wh: 7.2 V nominal, 8.4 V full, 7.0 V cutoff [R] |
| Servo rail | straight from the protected pack. LX-225 is 6–8.4 V [S], so a full pack has **no margin**. Charge to 8.3 V [R] and clamp regen |
| Servo current | 13 servos: 1.3 A no-load, 52 A if all stall (4 A each) [S, C]. A crouch takes about 1.2 A per knee [C, assumes current scales with torque] |
| Total, continuous | 4.2 A walking [R, estimate]. Design for **10 A** [G]; the sealed pack is good for 9.8 A [R] |
| Total, peak | **20 A for 1 s** [G]. The repo's 38 A peak [R, estimate] is above the 20 A fuse. Firmware must limit torque |
| Brain | RK1: 5 V [S], 7 W TDP [S], 5–15 W [R, estimate]. Allow 15 W, about 2.4 A from the pack [C] |
| Servo bus | half-duplex single wire, 115200 baud [S, LX-224 sheet]. Logic level unknown. **Use three buses** (two legs, neck): one bus manages about 37 Hz for all 13 servos, three about 95 Hz [C, LX packet sizes from memory: verify] |
| Charging | USB-C PD, up to 20 V, with power path so it runs while charging. The BQ25713 on the head pack does this for 1–4 cells from 3.5–24 V [D]; hart mini leaves it off |
| Protection | reverse polarity, pack fuse, limit per servo branch, cell under/over-voltage, over-temperature, servo-rail cut that leaves the brain up |
| Power switch | soft switch on the back, low-drain off state, plus a hard servo stop [G] |
| Outline | up to 110 × 46 × 8 mm, plus connectors. This fits with a 76 × 44 × 23 mm pack and a 100 × 79 × 22 mm nogn [R, packing search] |

**Settle first:** the BMS limits disagree: 20/40 A (`battery/README.md`), 10/20 A (`battery/BMS.md`), 15 A (`battery/DESIGN.md`).

## Can 2S feed nogn mini?

**Not reliably as built. Add a boost to about 12 V on the body board.**

- nogn's 9–58 V input won't start: it turns on at 10 V [R].
- Its pack connector (J12) goes through an ideal diode to the 5 V converter, which accepts 3.8–17 V [D]. But at 800 kHz with 310 ns minimum off time it needs about 6.7 V plus losses to hold 5 V [C].
- At 20 A the pack sags 0.4–0.6 V [C, 18–31 mΩ], so a half-empty pack drops below that and the brain can brown out.
- One boost candidate is TPS61288: 2–18 V in, up to 18 V out, 45 W from two cells [D].
- J12 also passes USB-C power out, up to 2 A, for a charger on the body board [R].

## Compared with a 36–50 V pack and CAN servos

| | 2S + LX-225 | 12S + CAN (RobStride 05) |
|---|---|---|
| Servos, 13 | $273–390 [R] | about $1,430–2,015 at $110–155 each [S] |
| Servo mass | 0.82 kg | 2.48 kg (191 g each) [S] |
| Servo size | 40 × 20 × 40 mm | 46 × 46 × 44 mm: about 3× the volume, new legs |
| Torque | 2.45 N·m peak [S] | 1.6–1.8 rated, 5.5 peak [S] |
| Pack | 0.24 kg, can fit | hart pro, 1.24 kg, 178 × 88 × 73 mm: **doesn't fit** [R] |
| Robot mass | 1.92 kg [R] | about 4.6 kg [C]; crouch torque scales to about 1.8 N·m, at the rated limit |
| Body board | new design | nerv exists, with 4 limb CAN buses + neck [R] |
| Brain supply | needs a boost | nogn takes it directly |

CAN gets proven electronics, but the servos alone cost more than the $999 price and the robot has to grow. No smaller 12S pack or lighter CAN servo was found; the search was brief.

Sources: [LX-225](https://www.hiwonder.com/products/lx-225), [LX-224 sheet](https://engineering.purdue.edu/477grp4/Files/refs/motors.pdf), [RK1 docs](https://docs.turingpi.com/docs/turing-rk1-specs-and-io-ports), [RK1 TDP](https://linuxgizmos.com/turing-pi-reveals-rk1-cm-specifications/), [TPS56C215](https://www.ti.com/lit/ds/symlink/tps56c215.pdf), [BQ25713](https://www.ti.com/lit/ds/symlink/bq25713.pdf), [TPS61288](https://www.ti.com/lit/ds/symlink/tps61288.pdf), RobStride 05 [specs](https://openelab.io/blogs/learn/what-is-robstride05-lightweight-qdd-motor-wrists-grippers) and [price](https://www.roboticscenter.ai/store/product/robstride-05/).
