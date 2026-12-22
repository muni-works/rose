# Second board for panel power (on paper, 2026-12-22)

**Decided (coordinator):** the panel's 5 V leaves nerv. The USB-C socket too, as long as nerv can be flashed and debugged with this board unplugged: `J6` (SWD) stays on nerv and nerv powers itself from the pack. The klik header only if audit agrees that its stop contact isn't needed. The tab areas count as lost. **Everything else here is a proposal.** No drawing, nothing ordered. Areas in mm², both sides, measured from the parts.

## What can move

| | Leaves nerv | Comes back as plugs | Saves | If its cable comes off |
|---|---|---|---|---|
| **Panel and blower 5 V** (`U63`, `U64`, `U56`) | 381 | 103 (2-pin 48 V plug) | 278 | Blowers and panel out, robot sits down |
| **klik header `J7`** | 83 | 0 (signals go through `J5`) | 83 | klik out. **It must lose its stop contact** |
| **USB-C socket** (`J3`, `U24`) | 127 | 70 (5-pin plug) | 57 | No USB service, robot runs on |
| *Ethernet to the head* (`U21`) | 181 | *can't move* | 181 | *Stays (coordinator). No safety function uses it (nogn); leaving it out would be Cam's decision, and only if the board can't grow* |

**Looked at and left on nerv:**
- **Panel bus buffer `U57`:** it keeps a broken panel cable from blocking nerv's own bus.
- **Motion sensor `U26`, flash `U25`:** sitting down and the fault log need them.
- **Debug contacts `J6`:** a long wire on the processor's reset would be a new risk.
- **Ethernet as a cable:** nine fast lines to the processor don't belong on a cable.
- **Stop, brake, ports, input, frame check, pack CAN:** not touched.

## Does it reach 150 to spare?

Room at 84.4 % filling: 11,167. **With the tab areas counted as lost (201): 11,002.** Parts without `Q59`, with the charger inputs (178) and an estimated 15 for "pressing again while armed":

| Moved | parts | to spare, tabs usable | to spare, tabs lost |
|---|---|---|---|
| Panel 5 V only | 11,156 | 11 | -154 |
| and klik | 11,073 | 94 | -71 |
| and USB-C | 11,016 | 151 | **-14** |
| and no Ethernet | 10,835 | 332 | **167** |

- **Moving alone doesn't reach 150 with the tabs at their worst.** It takes Ethernet out, or about 1.2 mm more on the 78 mm side (149 per mm; 132 per mm on the 88.5 mm side).
- If `Q59` is needed, 151 less in every row.

**Asked of rose: 3 mm more on the 78 mm side,** 88.5 x 81 mm. That's 447 more at the same filling. With Ethernet kept, the tabs lost and 33 for protection on nerv (below):

| Moved | to spare at 88.5 x 81 |
|---|---|
| Panel 5 V and USB-C, klik stays | 317 |
| and klik | 400 |
| Panel 5 V and USB-C, klik stays, `Q59` needed | 166 |

## The board

- **Size, estimated:** about 50 x 35 mm, parts on one side, 12 mm high. **Place: asked rose.**
- **48 V tap:** fuse `F4` (1.25 A) and `R339` stay on nerv, right at the tap. So the cable is protected over its whole length.
- **Cable 1:** 48 V and GND, 2 pins, locking (Nano-Fit). Nothing else in it.
- **Cable 2:** `J5` as today (GH-8): bus, `ARM_STAT`, power button, GND. Its 5 V pin stays empty.
- **Cable 3:** USB, only if the socket moves.
- **The stop button stays on `J4`,** with its own cable straight to nerv. None of its wires touch this board.

## If it fails or a cable comes off

1. The panel doesn't answer on the bus. nerv reads it at least every 0.5 s.
2. After three missed answers (*proposed*, about 1.5 s) nerv tells the head and sits down in a controlled way. No new arming.
3. The stop button works as before, both contacts.
4. The power button is gone, so nobody can arm.
5. **The warning light and sound before the 60 s cut-off are gone too.** The sit has to be finished well before that.

## Open

- **48 V now sits on the same board as the lines of `J5`.** Today the panel only has 5 V. The protection goes onto this board, at its plug, with distance between the 48 V side and the signals (coordinator). Estimate, not a circuit: **about 80 here** (a resistor and a clamp for each of 4 lines, one bigger clamp), **33 on nerv** (4 resistors 0603 and 2 paired clamps). audit is asked whether that's needed.
- `J7`'s stop contact: without it one part of stop contact 1's chain goes away. audit has to agree.
- Blowers: which parts get too hot without them, and how fast (kore, skul, rose).
