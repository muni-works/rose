# Bench test: neck contacts under the twist

**Not run. No parts ordered.** The datasheet life is for pins pressed straight. Ours also slide 14.5 mm sideways on every turn.

Limits marked (d) come from a datasheet or an agreed circuit. The rest are our choices: change them before the test, not after.

## Setup
- 3 sets of real contact parts: fixed half with 4x 0853 and 8x 0906, and a head plate with the real pad plating. Record the plating type and thickness.
- A motor turns the plate on and off by 45° with the real leaf springs. One cycle is on and off, 4 s or longer.
- Sliding is done with the power off, as the interlock ensures in use.

**Cycles: 10,000 per set.** The target is 5,000, more than 13 years at one removal a day. 10,000 gives a factor of two. About 11 hours per set.

## Measure
| | when | how | pass |
|---|---|---|---|
| Contact resistance, every pin | 0, 100, 500, 1,000, then every 1,000 | 4-wire, 100 mA, under 20 mV open circuit, 3 reseats each | 0853 and 0906: never above 40 mΩ (twice the 20 mΩ datasheet maximum (d)) |
| Heating, shared load | 0, 5,000, 10,000 | 3 A through both pairs, 1 h, chuk closed, thermocouple at each pin | 30 °C rise or less |
| Heating, one pin out | same | 3 A through a single 48 V and a single GND pin | 30 °C rise or less |
| Spring force | 0, 5,000, 10,000 | at mid stroke | at least 80 % of the first reading; no pin sticks |
| Insulation, 48 V to GND, body and each signal | 0, 5,000, 10,000, before cleaning | 100 V DC | 10 MΩ or more |
| Wear | 5,000, 10,000 | microscope photos of every tip and pad | no base metal or nickel showing at 5,000 |
| Opening order | 0, 10,000 | scope on SEAT1, SEAT2 and both 48 V pins; slow, then 10 turns as fast as a person can | SEAT opens first every time, 10 ms or more before the first 48 V pin (nerv needs 5 (d)) |
| Dropouts | 0, 5,000, 10,000 | light dummy head (the real one breaks the shear pins at 3 g), 5 g sine, 10-500 Hz, 3 axes, 30 min each, 3 A on power and 0.2 mA on SEAT | count every gap from 0.01 ms on every pin, see below |
| Bounce while the neck moves | 0, 5,000, 10,000 | full tilt and yaw at top speed, stopping hard at each end, 2.6 kg on the head side, 30 min, 3 A on power and 0.2 mA on SEAT | same |
| Hot run | 0, 10,000 | chuk held at its real temperature, 70 °C until someone measures it, 3 A for 4 h, then again through one 48 V and one GND pin | no pin above 100 °C; resistance still under 40 mΩ |

The bounce check needs a working neck, or a rig that copies its motion.

**Why from 0.01 ms:** the head's supply goes off about 0.05 ms after both 48 V pins open (nerv, from the drawing, not measured). The head keeps its cells, so the computer stays on, but the walk ends until a person comes (nogn). The limits and the shake test are in nogn's `electronics/nogn/NECK_CONTACT_TEST.md` (#54). **Count SEAT separately, its limit is 1 ms:** nerv is slowing that check down so short breaks don't end a walk (planned). Measure each pin on its own, and also whether both pins of a pole ever open together. Do it at 0, 5,000 and 10,000 cycles.

**Then abuse one set:** 50 turns with 48 V and 3 A left on, as if the interlock had failed. No pass limit. Record arcing, pad damage and resistance. There's no maker's figure for opening under load, so after a head is torn off with the power on, all power pins and pads get replaced.

## Result
- **Pass:** all three sets meet every limit, without cleaning or replacing anything.
- **Any failure:** stop that set, keep the parts, and record the cycle count and photos.
- **What a pass doesn't prove:** three sets are too few to give a failure rate. Dust, sweat and humidity aren't covered.

## Start with one cheap set (about $210, not ready to order)
**Don't order: Cam approves first, and hard gold needs a quote before that.** This set asks one question: do the pins and pads survive 10,000 turns with low resistance and little heat? It needs no machined parts.

A printed holder takes the pins, a plated board stands in for the head's pads, and a stepper turns it 45° and back under spring force.

**Pads: hard gold, 30 µin (0.76 µm) or more over nickel.** ENIG gold is only about 2 to 4 µin and would probably wear through, which says little about the final pads. An ENIG board is an optional second sample.

**Pin set: all 8 power pins are the same 0853,** four for nogn (r 18.5, 14.5 mm slide) and four for the neck motors (r 12, 9.4 mm slide). The motor pins carry the higher current, so they set the test: 4.8 A for 1 h, and 8 A for 0.3 s, each through one worn pin.

| | quantity | each | total | price from |
|---|---|---|---|---|
| Mill-Max 0853-0-15-20-82-14-11-0 | 10 (8 + 2 spare) | $1.82 | $18.15 | Digi-Key, search listing, undated |
| Mill-Max 0906-0-15-20-76-14-11-0 | 10 (8 + 2 spare) | $0.62 | $6.20 | Digi-Key, search listing, undated |
| Stepper 17HS19-1684S1 | 1 | $10.44 | $10.44 | StepperOnline, search listing, undated |
| Stepper driver, Pololu 1182 | 1 | $8.95 | $8.95 | **page read 2026-12-22** |
| Thermocouple, Adafruit 270 | 2 | $9.95 | $19.90 | **page read 2026-12-22** |
| Pad board, hard gold | 1 order | $100 | $100 | **placeholder, needs a quote** |
| Pin board, plain finish | 1 order | $5 | $5 | estimate |
| Springs, bearing, screws, wire, filament | 1 | $15 | $15 | estimate |
| Shipping | | | $25 | estimate |
| **Total** | | | **about $210** | $64 listed, of which $29 read from the seller's page |
| Optional: ENIG pad board | 1 order | $20 | $20 | estimate |

- **Gold edge fingers can probably stand in for the pads.** PCBWay plates them in hard gold, up to 50 µin, near the board edge and up to 40 mm long. The pin slides 14.5 mm in a straight line instead of an arc. No published price, so it still needs a quote. JLCPCB doesn't do hard gold fingers.
- **The pad board is drawn, do not make:** [pad_board/pad_board.loon](pad_board/pad_board.loon), 120 x 48 mm, two layers, copper only on top. 16 gold fingers, 0.5 mm from the edge. The pins rest 2.5 mm in and slide 14.5 mm straight, off the shorter fingers onto bare laminate, **so the opening order is tested too.** Every finger has its own force and sense connection at the resting point.
  - `node pad_board/check.mjs <folder>` builds it, compares it with the design point by point and runs KiCad 10.0.9: no errors, 26 warnings. 24 are labels printed over pads, 2 are header footprints that differ slightly from KiCad's.
  - loon-sot has checked the netlist (first version, 112 mm wide). On their advice 48 V and GND traces now keep 0.85 mm.
  - **The motor pins slide 14.5 mm here, 9.4 on the robot.** A pass counts. A failure may only come from the extra 5 mm.
  - **The opening order isn't to scale for the motor pins:** SEAT1 leads 48V_M1 by 1.5 mm here, roughly half of the robot's lead (loon-sot). If M1 fails the 10 ms, recalculate before blaming the design.
  - **The board warms up too:** the 48 V traces by about 9 °C at 4.8 A (IPC-2221 formula, 35 µm copper). Measure the trace as well as the pin.
  - **When ordering: 1 oz (35 µm) copper or more, no bevel on the edge, and no silkscreen,** because vcad puts the labels on the gold. J1 pins 1 to 8 are the sense lines of fingers 1 to 8. J2 has sense and force for fingers 9 to 16, in pairs.
  - Nothing made with vcad goes out until the parts are cleared (coordinator, 2026-12-22).
- **Hard gold:** JLCPCB doesn't offer it. PCBWay lists it, but gives the price only in its order system. I found no published price for a small order.
- **Digi-Key and StepperOnline block automated reading,** so someone has to check those three prices by hand.
- **It answers:** resistance, wear, heating, opening order.
- **It doesn't answer:** strength of the machined chuk, real leaf springs, vibration, the 70 °C run. Printed parts creep, so measure spring force before and after.
- **Needs:** a scope, a 4-wire meter, a supply that gives 8 A pulses, and printer time. The printer stays untouched until the coordinator clears it.

## Full test, after that
Three machined sets, about $710 before the neck motor pins and hard gold are added. **Only the pins are priced.** The machined parts ($450) are a guess: they can't be quoted until vcad's export of `fixed_half` is fixed.

| | quantity | each | total |
|---|---|---|---|
| Mill-Max 0853-0-15-20-82-14-11-0 | 15 (12 + 3 spare) | $1.32 | $20 |
| Mill-Max 0906-0-15-20-76-14-11-0 | 30 (24 + 6 spare) | $0.56 | $17 |
| Pin boards and gold pad rings | 3 sets | $30 est | $90 est |
| Machined fixed halves, plates, leaf springs | 3 sets | $150 est | $450 est |
| Shrouds and bosses, printed | 3 sets | $5 est | $15 est |
| Stepper, driver, frame | 1 | $80 est | $80 est |
| Heater pad, thermocouples | 1 | $40 est | $40 est |
| **Total** | | | **about $710, of which $37 is priced** |

Assumes we already have a scope, a 4-wire meter and a 100 V insulation tester. The machined parts can't be ordered until vcad's export is fixed.
