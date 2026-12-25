# nogn: capacitor, crystal and converter distances

2026-12-22. DRC never checks these. Distances are straight lines between pad centres, on either side of the board. The copper path is longer.

| | Source layout, `nogn.loon` at `1f8bd31` | Older board file, `board/nogn_routed.kicad_pcb` |
|---|---|---|
| Supply pins measured | 115 | 111 |
| Within 2 mm of a capacitor | 36 | 32 |
| 2 to 5 mm | 26 | 15 |
| **Over 5 mm** | **53** | **64** |
| Of those, over 10 mm | 25 | 35 |

**Neither layout passes.** In the source layout, 47 of 115 capacitors to ground are over 5 mm from every chip, FET or connector pin on their net (the module's pins not counted).

**Crystals to their capacitors**

| Crystal | Distance to its capacitors | Distance to the chip |
|---|---|---|
| `Y850`, Ethernet | **13.0 and 17.3 mm** | 11.9 and 15.1 mm |
| `Y810`, camera receiver | **10.0 and 12.2 mm** | 9.7 and 11.3 mm |
| `Y851`, neck Ethernet | 7.4 and 3.9 mm | 2.1 (through `R878`) and 3.9 mm |
| `Y30`, USB hub | 5.1 and 4.5 mm | 4.8 mm |

**Converter inputs, nearest capacitor:** distance to the input pin, then to ground

| Converter | Source layout | Older board file |
|---|---|---|
| 12 V, `Q1` and `Q2` | 3.7 and 3.7 mm | **27.6 and 32.0 mm** |
| Module 5 V, `U5` (going away) | 2.4 and 5.1 mm | 21.7 and 20.3 mm |
| 5 V, `U6` | 2.3 and 2.2 mm | 8.0 and 4.5 mm |
| M.2 3.3 V, `U7` | 1.0 and 2.9 mm, other side | 10.0 and 13.0 mm |
| 3.3 V, `U8` | **8.8 and 9.8 mm** | 4.3 and 5.3 mm |

**Worst parts in the source layout:** `U12` (USB-C controller, all its supply capacitors 15 to 24 mm away), `U21` and `U22` (speaker amplifiers, 7 to 11 mm), `U850` (Ethernet, up to 9.7 mm), `U800` (15 mm), and the internal supply capacitors of `U3`, `U5`, `U6` and `U7` (6 to 9 mm).

**Limits of this check:** some listed pins only sense a voltage or don't need their own capacitor, such as `U11`, `U4`, `U15`, `U17` and `U18`. One capacitor can be counted for several pins. The module, FETs and connectors aren't in the first table.

**Limits proposed for the next layout:** 2 mm for small bypass and internal supply capacitors, 3 mm for crystals to their capacitors and chip, and 3 mm for each leg of a converter's input loop. Any exception gets a written reason.

## Room check with everything in, 2026-12-22

**It doesn't fit on 85 × 56 mm, with or without charging over USB-C.** `tools/room_check.rs` moves all parts around on both sides, with the height limits under the module, the SSD and the Wi-Fi card. **It doesn't place a single track or via,** so a good result here is necessary, not sufficient.

| Version | Parts' area of the free area | Still overlapping | Capacitors too far from their chip |
|---|---|---|---|
| All parts, USB-C charging in | 71 % | 5 parts | **36 of 165** |
| Without USB-C charging | 67 % | 1 part, barely | **16 of 150** |
| All parts, board 10 mm longer (95 mm) | about 60 % | 0 | 11 of 165 |
| Without USB-C charging, 95 mm | about 57 % | 1 part (a coil) | 9 of 150 |
| **All parts, 48 V and 12 V converter on a second board** | 58 % | 0 | **9 of 147** |
| The same without USB-C charging | 53 % | 1 part, barely | 6 of 132 |

- **Limits for capacitors:** 2 mm for small ones, 3.5 mm for large ones. A few of the last ones are large storage capacitors that may sit further away, so 0 isn't needed there. In the first two rows it's also the small ones at the chips.
- **Runs:** first two rows three starts each and the best one continued, the others one start each. Longer runs may gain a little.
- **Rule of thumb: a board like this needs 40 to 50 % free for tracks, vias and power copper [E].** The first two rows leave 29 and 33 %.
- **Included:** `U6`/`U7` in their new size, 6-pin fan and sensor plug, three test pads and ground instead of the debug plug, no measuring chip, and space for parts not drawn yet: fan supply, eFuse replacement, two shunts, POWER_EN FET, reset wiring, 0.5 A step, data line, sensor protection, T1 clamp, neck plugs.
- **Pictures:** [all parts on one board](board/room/with_usbc_charging.png), [48 V on a second board](board/room/second_board.png).

**What "without USB-C charging" means**

| | |
|---|---|
| Goes | `U12`, `U13`, `U17`, `Q18`, `D12`, `D44`, `R994`, 19 small parts. 26 in all |
| Comes | two 5.1 kΩ resistors on CC |
| 20 V from a faulty charger or cable | on the supply pin: goes nowhere. On CC: 4 mA and 0.08 W in the resistor **[C]**, so size 0603. On the data lines: **`U11` stays for that,** it takes 24 V at the socket **[D]**, but runs from +3V3 then instead of from `U12`. A plain spark protection would let 20 V reach the module. **Head off:** checked in TI's sheet, see below |
| Stays | the socket and USB 2.0 data to the module, for programming |
| A laptop's 5 V | **ends at the socket.** The pins connect to nothing on the board, so nothing can be fed from it. The two CC resistors only tell the laptop that something is plugged in. A PD charger stays at 5 V, because nobody asks for more |
| Open faults that disappear | `U12`; `C94`; USB-C's 20 V reaching the 12 V rail; 20 V at `U19`, it then sees the 12 V rail only |
| Open faults that stay | all others, also the live charge contact if `U19` shorts |

**`U11` with the head off (TPD6S300A, SLVSEL8) [D]:**
- **20 V on a data line, no supply:** TI states the leakage for 0 V and 3.3 V supply with 24 V on the socket side: at most 1 µA comes out towards the module, 0.4 mA flows into the socket pin.
- **A laptop can't feed the board backwards:** the same switches are off without supply, whatever the line carries up to 24 V. 1 µA lifts nothing. The laptop's 5 V ends at the socket, its CC pull-ups end in the two 5.1 kΩ resistors.
- **Head on:** they open at 4.35 to 4.7 V. In TI's plug-in test up to 8 V got through for a moment. Whether the module's USB pins take that is in NVIDIA's sheet, not read.
- **Not stated by TI:** supply between 0 and 2.5 V, so while the head starts or stops. Bench row 92.

**Second round, after skul's answer.** The mini's only spot for a second board takes 45 × 30 × 9 mm and 0.7 W, so the 48 V part can't go there, and 95 mm doesn't fit either. All rows with the XAL6030 coils. "Hub gone" means `U30` is dropped and its two devices use the module's own USB ports.

| Main board 85 × 56 mm, moved away: | USB-C charging | Parts' area | Overlapping | Capacitors too far | Second board |
|---|---|---|---|---|---|
| nothing | in | 71 % | 10 and 11 | 43 and 46 of 165 | none |
| nothing | out | 67 % | 2 and 3 | 27 and 33 of 150 | none |
| nothing, hub gone | in | 70 % | 5 | 29 of 157 | none |
| nothing, hub gone | out | 65 % | 3 | 18 and 19 of 142 | none |
| Ethernet, hub gone | in | 66 % | 2 and 3 | 17 and 26 of 135 | about 0.35 W, 7 wires |
| Ethernet, hub gone | out | 62 % | 0 | 14 of 120 | same |
| Ethernet and speaker amplifiers, hub gone | out | 61 % | 2 | 10 and 14 of 116 | about 0.5 W, 12 wires |
| Charging and pack switch | in | 67 % | 4 | 34 of 155 | thick wires, over 0.7 W |
| Ethernet and monitoring, hub gone | in | 56 % | 0 | 3 of 103 | about 0.5 W |
| Ethernet and monitoring, hub gone | out | 52 % | 0 | 2 of 88 | same |
| **The same plus CAN and the neck's signal plug** | in | 55 % | 0 | 5 and 6 of 99 | **about 0.4 W, 0.6 W worst, about 40 contacts** |
| The same plus CAN and the neck's signal plug | out | 50 % | 1 | 5 of 84 | same |
| CAN, heartbeat, Ethernet, signal plug; latch chip stays | in | 61 % | 0, 1 and 1 | 13, 18 and 21 of 122 | about 0.4 W, 26 contacts |
| The same; latch chip stays | out | 56 % | 0 | 7 of 107 | same |
| For comparison: 48 V and 12 V converter | in | 58 % | 0 | 9 of 141 | 3 to 5 W, out for the mini |

- **Runs differ in length.** The rows with "nothing" and the last three are single runs; most others were continued once. Continuing usually lowers the numbers, so small differences between rows mean nothing.
- **Still no track or via placed.** By the 40 to 50 % rule only the rows at 56 % or less have room.
- Two rows' plug didn't find a place in some runs, because it was entered as one stiff block.
- **Chosen by the coordinator:** the latch chip stays on the main board. [SPLIT.md](SPLIT.md) describes that version. The version in bold is in `8da63f4c`.

**What would have moved in the first plan:** `L11`, `Q44`, `U32`, `U3`, `Q1`, `Q2`, `L1`, `D39`, the hardware latch and their small parts, 73 parts, about 820 mm². It needs roughly 45 × 30 mm. No 48 V would come near the module any more, and the converter's heat neither. In return there's one more plug between the boards: 12 V, ground and about six signals. **Every one of those wires has to mean "off" when it's open.** Not designed.

## Rules for the new placement

Agreed with the coordinator on 2026-12-22. The circuits and their pin checks come first.

1. **Placed first, because they can't bend:** the 260-pin socket, the camera and SSD pairs, and the converter input loops.
2. **Reserved from the start:** the fan and its supply, and the temperature sensor's corner with its slot.
3. **The limits above are pass rules.** If something doesn't fit, report what would have to be dropped. Don't stretch a limit.
4. **To show before the real board changes:** a picture, these distances, and every fast signal pair whose length or layer changed.

**Kept clear for skul's inner frame (skul, 2026-12-22):**

| Place | x | y | Limit |
|---|---|---|---|
| two fins, back side, above the gap | 34 to 40 | 7 to 12.5 and 43.5 to 49 | 1.5 mm high at most, with solder and screw ends |
| the same, below the gap, wider for the strips' screws | 0 to 7.5 | 7 to 16 and 40 to 49 | 1.5 mm |
| gap for the SSD | 7.5 to 34 | | the heights below |
| Wi-Fi antennas | from about 28 on | | at least 30 mm from the steel strips. These lie 2.5 mm below the lower edge, y -3 to 16 and 40 to 59, up to x -2.5 |
| lower edge, x 0 | | whole width | nothing past the edge, both sides |

- **In the way today:** `J31` with the SSD (4.2 mm, y 0.5 to 18 at the socket), `SW1`, `J35`, `J811`, and `J800`, which leaves the board anyway. `U8` and four 0402 parts are flat enough.
- **The SSD can't just move down:** socket and card are about 39 mm long, the fins leave 31. **Turned by 90° it just fits by its outline,** about x 9.5 to 48.5, y 15 to 41, beside the USB-C socket `J11`. The Wi-Fi card then moves 1 to 2 mm towards x 85, and the fan plug `J30` has to go elsewhere. Not needed any more. **Decided (coordinator, 2026-12-22, on paper): gaps in both fins with two steel strips, and the SSD stays upright.** Not placed or routed yet. It has to move about 2.5 mm inwards, see the heights below. The card needs 0.5 mm of air at worst, room to put it in, and its screw (coordinator). skul's posts win if there's a conflict.
- **Highest part on the back, x 0 to 70** (skul, 2026-12-22, second table: 0.5 mm stay free in the worst case, tolerance taken off, solder pins and screw included): **y 0 to 1: 2.5 mm, 1 to 2: 3.1, 2 to 3: 3.9, 3 to 18: 4.8.** The same from the other edge. Where the fins stand, 1.5 mm.
- **Gap in both fins at x 7 to 34** (approved), of which x 7 to 7.5 is lost to the screws' wider frame. Its upper end could move out by another 1 to 2 mm, skul would recalculate that.
- **SSD upright in that gap, checked so far:** socket 4.2 mm (TE's page, nominal) from y 3.5 on, against 4.8. **Not checked, and blocking an order, until TE's drawing is there:** the socket's tolerance, the card with its chips, the screw head and the hole. The screw may move by 1 mm in y.
- **The SSD can only be changed with the board out of the frame** (skul): behind the board there's no height to tilt the card in. Accepted by the coordinator, if a new system can go in without taking it out (`HEAD_POWER.md`, "New system without taking the SSD out") and preferably without lifting the heatsink. **The heatsink stays on the module (skul):** board, module and heatsink go in and out as one piece, so no new paste and no torque step. That holds only while the heatsink is fixed to board or module alone. **Keep it that way.** Before that, base, battery and the inside with the frame come out of the shell.
- **USB-C at the back, low, for service only, under a cover** (skul, 2026-12-22: Cam didn't object). Service only means it's no everyday port. **The charging part stays in** until it's decided whether the head keeps cells (coordinator). USB-C and recovery pinhole at the back, in the middle, low, about 49 mm height in the head's frame, 16 mm above the underside, below the fan. A socket in the wall with a short cable to `J11`, so `J11` needn't sit at the edge but stays at KiCad x 0 to 10, near y 28. The button sits in the wall too, the board is about 25 mm away. **No microphone switch** (Cam, 2026-12-22).
  - **Place (skul's proposal A).** Head frame / level with KiCad: USB-C y 0, z 49 / x 2.5, y 28. Pinhole y −13, z 49 / x 2.5, y 41.  The wall is 25 to 30 mm behind the board. The board gets one plug for USB-C and button, at x 0 to 10. Not drawn.
  - **Fan supply, fan plug and the two air sensors: don't place, route or order** until Cam has picked how air gets in and out (skul).
  - **USB-C cable:** USB 2.0 only, 100 mm or less, shielded, data pair twisted **[E]**. Socket shell and shield are the board's ground and may not touch frame, ball or neck.
- `J12` is gone, see `MODULE_FIT.md`. The pack leads leave over x 85, at y 6 to 28.

**`TP9` to `TP11`** (`PRE_1V8`, +1V8, ground) have to be reachable with a probe while the board sits in the frame, at every service (coordinator). **Place (skul): module side, KiCad x 79 to 84, y 28 to 42,** at least 10 mm from every 48 V part and the pack leads, 3 mm from the edge. Reachable once the inside is out of the shell, as for a battery swap, not on the robot. None of the three carries more than 4.6 V. Printed beside them: "2.12-2.19" and "1.79-1.84". At least 3 mm of bare board between them and to any other open metal, so a probe can't slip onto a neighbour. Not placed.

**`TX1` and `D61`** (Orin NX only, wrong module): module side, KiCad x 79 to 84, y 6 to 28 (skul). Readable from behind once the inside is out. This needs the module's edge to stay at x 77.5 or lower, and no metal tab of `U1`'s socket in the strip. Its outline reaches x 82 in places: to check. The whole strip y 6 to 42 is one free area for text, light and test points (skul).

**`D64`,** the third clamp, needs another SMC place right beside `D39` and `D47`, about 60 mm² **[E]**, on the same copper.

**Cameras (2026-12-22):** `J812` and `J813` about 18 × 6 mm each with the cable side open, `J814` and `J815` about 6 × 4 mm right beside them **[E]**. The data pairs run to `U1` on one layer with ground under them. `C823` and `C825` at the sockets. In exchange the MAX9296A, its two regulators, `U51`, the coax plugs and four coils go.

**Mounting pads** (coordinator, 2026-12-22, after a track on such a pad was found on the nx-hat). `U1`, `J20`, `J21`, `J30`, `J31`, `J60`, `J701` and `J11`'s shell tabs are on GND in the source now. `SW2`'s two posts have no pad name and so no net.

- **Tried in KiCad 10.0.9 on a copy:** a +3V3 track from a +3V3 pad onto each of the 22 pads. **All 22 reported as `shorting_items`.** To repeat after the placement.
- **A trap for everybody who tests this:** a loose track that isn't tied to a pad of its own net gets no report on a GND pad. `kicad-cli` gives it the pad's net when it loads the board. On a pad without a net it is reported. So tie the test track to a real pad. A routed track always is.

**`R838` and `R839`:** 2512 now, about 28 mm² each **[E]**. Nothing within 3 mm; no connector, sensor or electrolytic capacitor within 5 mm.

**`U9` and `U50`,** TPS7A91: 2.5 × 2.5 mm with a thermal pad and six vias each, five 10 µF in 0603. About 15 mm² more than before **[E]**. The two side by side, `C977` at `U50`'s output, `C978` at `U9`'s input.

**Fan and sensor cable:** its own return wire for each sensor, not shared with the fan's ground. Service extension of 300 mm for the light check (skul), plugs keyed, never left in the head. Fine for the sensor lines: both are filtered with 100 nF, so the fan's switching couples in under 10 mV, about 0.5 °C **[E]**. A broken or loose wire reads as "too hot" or "sensor fault" and keeps the head off. **To check with the real cable, fan at every speed.**

**High-voltage clearance, 0.3 mm (coordinator, 2026-12-22):** for every net that can reach 30 V or more in a fault, on outer layers under solder mask. 59 nets in two classes, `HV48` (32, wide tracks) and `HVSIG` (27 small signals: neck wires, `U3`'s and `U32`'s pins). **Bare pads: 0.5 mm,** in `nogn.kicad_dru`, which has to lie beside the board under its name. Bare outer copper: 0.64 mm, measured by a person. Inner layers may go to 0.2 mm with a signed rule. From IPC-2221C table 6-1, second-hand: **somebody has to compare it with the standard before the first order.** The list comes from `nogn.volts.json` and is checked by `shared/rules-check`; `tools/hv_class.ts` is gone.

**Proven in KiCad 10.0.9 (2026-12-22, parked board, vcad's own class blocks taken out):** every net of every class reports a gap 0.02 mm too narrow, the bare pads of both high-voltage classes too. No shorts, no crossings, 118 clearance errors (163 before the 0603 parts), nobody has signed any:
- **Old vias too close, to fix in the new placement:** at `Q2`, `C13`, `L1` (0.165 mm), `C19`, `Q1` and `J800`, and between ground and `WB_SW`.
- **Small parts, decided by the coordinator on 2026-12-22:** the voltage between the part's own two pads in one fault counts, not the one to ground.
  - **Over 50 V: now 0603.** 21 resistors (`R11`, `R13` to `R18`, `R834`, `R835`, `R838`, `R839`, `R879` to `R881`, `R907`, `R909`, `R965`, `R976`, `R979`, `R1006`, `R1007`) and 8 capacitors for 100 V (`C11`, `C12`, `C15`, `C28`, `C808`, `C881` to `C883`). `C11`, `C12` and `C28` were 50 V. About 75 mm² more **[E]**.
  - **31 to 50 V: `C820`, `C840`, `C854` and `C972` stay 0402.** 33 V at most, 50 V parts, pads 0.40 mm apart. One rule in `nogn.kicad_dru` for their own two pads only, tried in KiCad 10.0.9: it reaches those four pairs and nothing else. **Open until signed.**
  - No other small part on these nets has pads too close. Neighbours keep 0.5 mm.
  - **0603 solves the distance, not the heat.** With 54 V across them: `R838` 0.62 W, `R839` 0.29 W (48 V on a seat wire), `R14` 0.29 W, `R11` 0.21 W, `R16` far more (`U3` dead). They may burn open. For the seat wires that's not decided.
- **Chips and one connector with closer pads:** eight rules in `nogn.kicad_dru`, each only for the named parts' own pads. Tried in KiCad 10.0.9, they reach nothing else. Unsigned, list in [OPEN_SIGNATURES.md](OPEN_SIGNATURES.md). With them 49 clearance errors are left: the old vias and one pair of neighbours, `L851` and `R877`, 0.48 mm.

**Plug openings (audit, 2026-12-22, read at `19d277eb`). To fix in the new placement, the audit looks again afterwards:**

- **`J30`, fan:** can't be plugged in today. It opens into the board, about 1 mm from the SSD card. It needs another place or direction.
- **`J11`, USB-C:** 1.0 mm behind the edge, so the plug hits the board. **Its front has to be flush with x 0.** The audit would also accept it sticking out, skul's lower edge doesn't.
- **`J21`, speakers:** `R50` and `R51` stand 1.6 mm in front of the opening. Keep the way for plug and wires free.
- **`J14`:** the wires need the whole way to the x 85 edge free. `J60` and `J14` aren't placed yet.
- `J20` is fine. `J800` too, but it leaves the board.
- **Under the two M.2 cards:** compare every part's height with the gap under the card. Today `U13`, `Q18`, `L813`, `Q1` and `Q2` lie under the SSD, `U30` and `U20` under the Wi-Fi card, among others. The sockets are chosen (4.2 mm types), the gap itself has to come from TE's drawing.

**48 V switch FET:** at least 12 mm from `Q1`'s edge, better 15 mm, to keep it under 100 °C. Temperature test point beside it. See `MODULE_FIT.md`.

**For the fab drawing:** the nine 0.2 mm vias under `U24` sit under solder paste, so they must be filled, plugged or tented (TI). The same for the nine 0.33 mm vias under `U850` (Microchip): the paste openings miss them, but melted solder can still run in. `H1` and `H2` take 5.5 mm heads, no washers.

## Vias too close in the old routed board (2026-12-22)

KiCad 10.0.9 on a copy of `board/nogn_routed.kicad_pcb`, zones refilled, its own project file (0.1 mm, holes 0.1 mm; with 0.3 mm as a test the errors go up, so the file counts): **57 clearance errors, all with a via, at 22 places, 3 shorts and 4 holes on foreign pads.** Closest: 0.007 mm between `WB_COMP` and `WB_CZ` at (40.8, 35.3). The shorts are ground vias on pads without a net: `U1` 185 and 187, `U851` 19, and `J31`'s mounting pads. `PCIE1_CLKREQ` sits on `U1` 77.

**None of these vias exists in `nogn.loon`.** That board file is marked do-not-build and gets replaced as a whole. `J31`'s mounting pads are on GND in the source since. **For the new board:**
- No via on or within 0.1 mm of a pad without a net. A pad only gets a net if the maker's sheet allows it.
- The source still has close ones of its own, at `Q3`: ground via (14.05, 26.0) 0.065 mm from pad 2, `VSYS_OR` via (11.6, 26.0) 0.074 mm from pad 1. Both have to move, like the ones at `L1` and `J800` above.
- **Before the DRC that counts (vcad manager):** compare the project file with the fab's current page (clearance, hole to copper, via and drill sizes), take vcad's own `(net_class …)` blocks and limits out of a copy, prove that the rules apply, then run it.
- Compare `J31`'s mounting pads on ground with the connector's sheet.
- **Fabrication files come from KiCad, never from vcad,** also with a clean DRC.

**The old board file stays as it is** (coordinator), with the mark in the file itself.

## New shape, 76 × 61.5 mm, 2026-12-23

**Proposed with skul, because the new neck top needs the room (Cam likes its shape). NOT settled: today's parts don't fit, see below. Outlines and heights only, no track placed, `nogn.loon` not changed yet, nothing measured.**

Head frame: z = 124.5 − y of the board, sides at ±38, front face at x −37. The side towards the inside of the head is the board's back.

| What | Board, mm | Head frame |
|---|---|---|
| module and its connector, lying | connector x 1.4 to 74.6, y 7 to 17.6; module to y 55.6 | z 69 to 117.5 |
| SSD and Wi-Fi card, 26 mm wide each, side by side | y 7 to 48.8, 19 mm between them | z 76 to 117.5, 5 deep |
| `L11`, 11 high | x 18 to 30.4, y 49.7 to 60.7 | lower strip, z 63 to 76, only there may anything be 11 deep |
| `J11`, plug for the cable to USB-C, recovery button and `D58` | x 30.6 to 41.2, y 51.8 to 60.8 | lower strip, near the middle |
| cut corner for the USB-C cable (skul) | x 68 to 76, y 56.5 to 61.5 | y 30 to 38, z 63 to 68 |
| `J14`, pack, not fitted in the first heads | x 28 to 48, y 0.6 to 6.6 | top edge |
| board screws | (3.5, 3.5), (72.5, 3.5), (14, 58), (62, 58) | |
| second board | 48 × 30, 9 deep with plugs, with the neck motors' switch | x 30 to 39, z 63 to 93 |

`SW1` is gone. Everything else was free to move. The rest may be 5 mm high on the back, 3.38 under the module, 1.2 under the cards.

**It doesn't fit with today's parts. My first check, committed at `a2a785ae`, used a parts list from the morning of 2026-12-22 and was wrong.** Since then about 340 parts came and 100 went. With `nogn.loon` of today, second board's parts and the hub taken out:

| | Parts' area of the free area | Overlapping | Capacitors too far |
|---|---|---|---|
| 76 × 61.5 mm, skul's corner cut off | **81 %** | 73 and 105 of 684 | 59 and 56 of 150 |
| old shape, 85 × 56 mm | 78 % | 31 and 20 | 48 and 46 |

**What gets it small enough,** 76 × 61.5 mm, one run each:

| Taken off the main board | Parts' area | Overlapping | Capacitors too far |
|---|---|---|---|
| battery part (charger, pack switch, data wire, `J14`), about 610 mm² | 72 % | 3 | 39 of 133 |
| the same and speakers and microphone supply, 200 mm² more | 69 % | 8 | 15 of 127 |
| **48 V part on its own board,** battery part stays | **56 %** | 2 | 8 of 118 |
| **48 V part on its own board, battery part gone** | **48 %** | 2 | 1 of 101 |
| all three | 45 % | 0 | 2 of 95 |

- **Only the 48 V part gets it under the 50 to 60 % a routed board needs.** The battery part alone doesn't.
- **48 V part:** `L11`, both 48 V switches with cut and latch hardware, 12 V converter, the 12 V rail's clamps and cut-off. About 1,700 mm² found by the netlist, some resistors not counted, so up to about 2,200 **[E]**. That needs a board of roughly 60 × 35 mm, both sides **[E]**.
- **Its price:** a third board, 3 to 5 W of heat in another place, and safety signals over one more plug. **Each of those wires has to mean "off" when it's open.** Not designed.
- The corner cut-out isn't the problem, it costs about 80 mm² on both sides together.
- **From now on the parts list is made from `nogn.loon` before every check.**

### Way out, proposed: a wider front board takes the 48 V part

**Dropped on 2026-12-23: Cam wants no front board and no back panel.** See "Everything on one board" at the end.

skul has room for **72 × 29 mm instead of 48 × 30** (head frame x 30 to 39, y ±36, z 64 to 93, 9 deep with everything). No third board then. Checked with today's parts, 4.4 mm high on one side, 2.9 on the other, corners free for screws:

| | Parts' area | Overlapping | Capacitors too far |
|---|---|---|---|
| front board: CAN, Ethernet, heartbeat **and the whole 48 V part** without `L11`, 3 runs | **69 %** | 0, 0 and 0 | 8, 5 and 5 of 63 |
| main board 76 × 61.5 without battery part, `L11` stays | 44 % | 1 | 1 of 101 |
| main board with battery part | 52 % | 1 | 0 of 118 |

- **69 % is too full for tracks,** and the main board has room left. Shared out evenly both come to about 53 % without the battery part, 58 % with it **[C]**. So about 450 mm² have to go back to the main board. Which parts: open.
- **22 nets cross between the 48 V part and the rest,** 12 V and ground among them. The flat cable has 30 contacts and is full. So a second plug for power, and **every safety wire has to mean "off" when it's open.** Not designed, the audit has to read it.
- **Heat:** 3 to 5 W more at the front **[E]**, beside the fan (2.5 mm) and the speaker (2 mm). skul has to check it. Away from the module, which is good.
- **48 V then runs at the front:** neck, `L11` on the main board, front board. Not good yet, `L11` is 11 high and doesn't fit the front board's 9. Another choke or another way in: open.
- **The neck motors' switch, the nod's circuit and the heat line aren't in any of these figures,** because they aren't drawn yet.

**Battery part, what would leave the main board (for the head with a cell later),** as found from the netlist, to be checked before anything is taken out:
`U48` `U53` `U54` `U15` `Q15` `U27` `D66` `L7` `Q71` `Q72` `D67` `D68` `D32` `R914` `Q790` `D69` `D33` `D48` `D17` `Q62` `D38` `J14` `D55` `R797` `R1053` `R1067` `C972` `C989` `C990` `R1118` `R1126` `C790` `C888` `C889` `C971` `C974` `C986` `C987` `C988` `C991` `C992` `C993` `C994` `C995` `C996` `C997`

**48 V part for the front board,** same way:
`U3` `Q1` `Q2` `L1` `Q76` `Q801` `D65` `D27` `D28` `R912` `R908` `U32` `Q44` `Q78` `D74` `Q81` `R1151` `R1152` `D71` `U57` `D72` `D73` `Q77` `D76` `Q79` `Q80` `D75` `D29` `Q48` `D30` `D62` `Q45` `Q53` `Q46` `Q66` `D39` `D47` `D64` `U42` `Q63` `D41` `Q60` `Q61` `D42` `R838` `R839` `U4` `Q3` `U26` `D24` `D25` `D37` `D51` `D53` `Q67` `C10` `C24` `R907` `C904` `C905` `R12` `R1036` `R1149` `R1170` `R1178` `C12` `C13` `C14` `C15` `C16` `C17` `C18` `C19` `C20` `C21` `C22` `C23` `C25` `C26` `C27` `C792` `C793` `C886` `C887` `C901` `C902` `C903` `C944` `C945` `C1000` `C1001` `C11` `C28` `R871` `D22` `R882` `R883` `R884` `D23` `R943` `R967` `R977` `R978` `C934` `R987` `R988` `R989` `R979` `R980` `R981` `R976` `R903` `R904` `R905` `R906` `R909` `R805` `R806` `C809` `R910` `R911` `R10` `R11` `R13` `R14` `R15` `R16` `R17` `R18` `R1001` `R1002` `R1003` `R1004` `R1005` `R1006` `R1039` `C956` `R1040` `R1043` `R1074` `R1121` `R1142` `R1143` `R1148` `R1150` `R1176` `R1177` `R1175` `R1174` `R1159` `R1160` `R1153` `R1154` `R1155` `R1156` `R1157` `R1158` `R1161` `R1162` `R1163` `R1164` `R1165` `R1166` `R1167` `C1002` `R1168` `R1169` `R1171` `R1172` `R1173` `R1179`
- **Not checked:** the 48 × 30 board with the switch on it (48 × 25 passed), the 48 V wires' way in, `J11`'s cable length, the 12 mm from `Q44` to `Q1` with real edges, every pair of fast signals.
- **No wall and no cell.** The power parts have no room for hart's wall with 15 mm past them. **Nobody may call this board ready for a cell** (skul, nogn).

## Positions as of 2026-12-22, for skul

| What | Where, KiCad mm |
|---|---|
| `Q1`, `Q2` | x 43, y 48 |
| `Q44` | x 56, y 48 |
| neck's 48 V wires, soldered with a clamp, back side | x 14 to 24, y 30 to 56. **Conflict:** the SSD's card reaches y 42 at x 9.5 to 31.5, and the wires' block (10 × 14 × 3 mm, y 36 to 50) lies in it from y 36 to 42. The room check didn't compare the two, both are fixed there. So y 43 to 56, not run yet |
| SSD | upright: socket x 7.5 to 33.5, y 0.5 to 16, card x 9.5 to 31.5 up to y 42 |
| second board | 48 × 25 or 56 × 25, with 15 × 12 mm for the neck motors' switch: no overlap in 5 of 5 runs, every capacitor within its limit |

**SSD 4.5 mm further up, for skul's guard around the nod axis** (x 0 to 12, y 13 to 43 free of tall parts): one of three runs without overlap, the other two with two small parts slightly over, capacitors as before. Then the socket ends at x 38, in the fin at x 34 to 40, so the gap in the fins has to move too. **12 mm don't fit:** the card would end at x 43.5, where `Q1` and `Q2` are. **`J11` (USB-C, x 0.5 to 9.4, y 29 to 40, 3.2 mm high) stands in the guard's way as well,** and `SW1` in one corner. No decision, Cam picks the neck first.

No tracks in any of these runs. **The nod motor's circuit isn't in there,** it needs about 45 × 25 mm of its own, see [NOD_SUPPLY.md](NOD_SUPPLY.md).

## Everything on one board (2026-12-23)

**Cam: no front board, no back panel.** Parts list made from `nogn.loon` at `fb4dfe0b`. Areas are courtyards **[C]**, nothing is cut from the netlist yet, nothing measured. 50 to 60 % is what a routed board needs.

**As drawn: 6,008 of about 6,880 mm², 87 %. It doesn't fit.**

| Step, each on top of the one before | Parts, mm² | 76 × 61.5 | 76 × 67.5 |
|---|---|---|---|
| no cable to a second board, last battery parts | 5,741 | 83 % | 74 % |
| no light sensor, no board ID chip, debug plug as pads, small recovery button, one trigger plug instead of two | 5,551 | 81 % | 71 % |
| no Ethernet through the neck, no USB hub. **nerv is asked** | 5,102 | 74 % | 66 % |
| `Q44` cut by `U36`, fan timer by `U37`, no ideal diode. **Only with the audit's yes** | 4,639 | 67 % | 60 % |
| neck plug as a short cable, smaller seat resistors | 4,449 | 65 % | 57 % |
| still to be drawn: 20 V USB-C 90, current measuring 25, heat line 40 **[E]** | 4,604 | **67 %** | **59 %** |

**Trial placement,** `tools/room_check.rs`, one run each, 25 million moves, 0.15 mm gap. The neck plug is left out in all of them, the parts still to be drawn are in as blocks, the seat resistors aren't smaller yet. The percentages differ a little from the table for that reason. No tracks.

| Cut up to | 76 × 61.5: fill, overlapping, capacitors too far | 76 × 67.5: the same |
|---|---|---|
| cable, battery parts | 79 %, 108, 72 of 180 | 70 %, 8, 46 of 180 |
| small parts | 76 %, 56, 67 of 178 | 68 %, 3, 40 of 178 |
| Ethernet, hub | 70 %, 4, 45 of 144 | 62 %, 1, 22 of 144 |
| audit's three | 63 %, 2, 26 of 139 | **56 %, 1, 6 of 139** |

- **skul doesn't give 6 mm all over, only a tab on top:** 56 mm wide, 5 mm high (2026-12-23, calculated from the shell, hart still has to look). Width stays 76, nothing below z 63, corner cut stays. That's 7,214 mm² for the parts that can move.

| On skul's outline with the tab | Fill | Runs | Overlapping | Capacitors too far |
|---|---|---|---|---|
| Ethernet and hub out, all safety parts stay | 65 % | 3 | 3, 2, 0 | 33, 31, 29 of 144 |
| the audit's three out as well, seat resistors smaller | **59 %** | 4 | 0, 1, 0, 1 | 14, 23, 10, 17 of 139 |

- **So 59 % is the edge of what can be routed, and only with every cut.** The placement was done by a program that knows no tracks. A real layout still has to show it.
- **Neck:** a short cable at a side edge, z above 78, at most 5 high, instead of the 12-way plug (skul). Left or right: gryp. Its solder pads aren't in the sums.
- **USB-C:** on a short cable to the service cover. Recovery button and blue light at the lower edge on the module's side (skul). `J11` can become a small cable plug then, not in the sums.
- **Neck motors: nothing for them on this board** (coordinator). Their plugs, supply and CAN lines have no place here.
- Parts under the module (3.38 mm) and under the cards (1.2 mm) are already counted.
- **Where the front board's parts go:** 48 V input, CAN and heartbeat onto this board. Ethernet out, if nerv can do without. The neck plug onto a short cable. USB-C, recovery button and blue light: skul is asked.

### Area by function

| Function | mm² | | Function | mm² |
|---|---|---|---|---|
| 12 V converter | 365 | | latch chip | 222 |
| Ethernet | 352 | | heartbeat | 215 |
| neck plug `J800` | 317 | | 12 V clamps | 197 |
| cut for a stuck `Q44` | 304 | | run path | 171 |
| 48 V filter and clamps | 303 | | module 5 V, `U5` | 144 |
| camera plugs, run lines | 298 | | USB-C, service | 141 |
| 48 V switch | 256 | | fan timer | 139 |
| cable to a second board | 240 | | 5 V and M.2 3.3 V, each | 130 |
