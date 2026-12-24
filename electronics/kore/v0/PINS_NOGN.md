# New pin table for nogn (on paper, not drawn)

*kore, 2026-12-23. Agreed with nogn, read by audit: fine on paper. By reading both circuits, nothing measured. **kore's schematic, `pinmap.csv` and `gen_kore.py` still show the old table** (nogn `74ce4c8`). kore is on hold; this gets drawn when it resumes.*

nogn (`37df5362`) now carries kore and Orin modules, and gives every module 5 V. kore follows its table. 224 of 260 pins stay as they are, 14 change only their name (213, 215, 236, 238, 251 to 260). These are different:

| Pin | Signal | Seen from kore | RK3588 ball | Remarks |
|---|---|---|---|---|
| 3, 5 | left camera D0_N, D0_P | in | AG34, AG33 | moved from 4 and 6 |
| 15, 17 | left camera D1_N, D1_P | in | AH34, AH33 | moved from 16 and 18. The clock stays on 9 and 11 |
| 4, 6, 16, 18 | | open | | |
| **87** | `ESTOP_TOG` | out | A27, GPIO1_A3 | **see below** |
| 114 | `CAM0_RUN_1V8` | out | A25, GPIO1_A1 | was `MUTE_STATUS` |
| 120 | `CAM1_RUN_1V8` | out | D26, GPIO1_B2 | was `PD_IRQ` |
| 118 | `LIGHT_OK_N_1V8` | in, low = privacy light has current | C27, GPIO1_B0 | was the output `CAM_FSYNC` |
| 127 | `DOCK_OFF` | in, high = 48 V missing | C25, GPIO1_A7 | was the output `PWR_HOLD` |
| 203 | `HB_COUNT_1V8` | in | E27, GPIO1_B7 | |
| 205 | `LATCH_TX` | in, serial data | E24, UART7_RX_M2 | was `HDQ_1V8` |
| **217** | `MODULE_ID` | 10 kohm, 1 %, to ground | none | says "kore". **Never used to choose a voltage.** A broken contact looks like an Orin, harmless, both get 5 V |
| 218 | `CAM_ON_1V8` | out | C24, GPIO1_A6 | was `DESER_PWDN` |
| 228 | `CAM_TRIG_1V8` | out | D27, GPIO1_B3 | |
| **233** | `SHUTDOWN_REQ` | **out,** low = please switch me off | D25, GPIO1_B1, through a transistor | **see below** |
| 97 | `TRIP_OK_1V8` | open | | nogn may drop it |
| 126, 128, 211 | | open | | |

**Why these balls:** inputs sit on balls that the RK3588 pulls up after a reset, outputs on ones it pulls down (`_u` and `_d` in Rockchip's names). So before any program runs, 118 reads "no light" and 127 "48 V missing", the safe side, and cameras and trigger are off. *Rockchip's table of supply domains is still missing (`OPEN.md`, point 7), so 1.8 V on all of them is assumed, as for the rest of GPIO1.*

## 87: only the program itself may toggle it
- **Never by PWM.** The ball can do it, and a PWM block keeps going when the program hangs. The robot would then never get its stop.
- nogn counts a stop 37 to 90 ms after the last edge. **The rule: an edge at least every 10 ms** (audit). 30 would be too close to the 37.
- During nogn's start test the pin stays still for 150 ms first, then it starts.
- The toggling has to come from the part of the program that would notice a hang, not from a timer interrupt that runs on by itself.

## 233: open drain
nogn pulls this pin up to 5 V with 100 kohm, the RK3588 takes 1.8 V. **So a small transistor on kore:** gate on the ball with 100 kohm to ground, drain on pin 233. It has to be fully on with 1.8 V at the gate, less tolerance (audit), type open. Off while kore boots. A program that hangs leaves it as it was, normally off.

## 118 and 127
nogn adds 1 kohm in series to each, so that a wrong program on a module can't fight its circuit. nogn still has to calculate the levels.

## OPEN: kore's 5 V input doesn't protect what's behind it
Found on 2026-12-23. By TI's and Rockchip's sheets, not simulated.

| | |
|---|---|
| nogn in normal use | 4.90 to 5.10 V |
| nogn's switch opens at | 5.30 to 6.03 V. **Just below that a fault stays on without a time limit** |
| nogn's converter shorted | about 6.6 V, for 2.6 us (typical, no maximum known), then about 20 us at 4 A until it's under 6.0 V, longer with less load |
| **kore's input, TPS259472** | stands 28 V itself, but **only clamps, at up to 6.12 V,** after 5 us (typical) |
| RK860 (three) | **6.0 V at most** |
| RK806 | 6.5 V at most |

So up to 6.12 V can reach the three RK860, even without a fast peak. The two SY8089 take 6.0 V at most too.

***Proposed:* TPS259474A instead of the TPS259472A,** a cut-off instead of a clamp. Same package, same pins except pin 2, which gets a divider from the 5 V input: 36.5k over 10k, 0.1 %. **It then opens at 5.49 to 5.70 V,** after 1.2 us (typical), and stays 0.39 V above nogn's highest normal voltage.
- **Not the same otherwise:** at too much current it switches off instead of limiting. Whether kore starts with that has to be checked.
- **audit: right, and no 5 V from nogn before it's there.** Still to show: how far the voltage behind it gets in those 1.2 us. Stock isn't checked.
- **Worked out on paper: [INPUT_5V.md](INPUT_5V.md),** with peak, start-up and a lower divider as a proposal.
- **Without this, no kore gets 5 V from nogn.**
