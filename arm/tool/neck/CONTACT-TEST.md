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
| Dropouts | 0, 10,000 | 5 g sine, 10-500 Hz, 3 axes, 30 min each, 3 A on power and 0.2 mA on SEAT | no gap over 0.1 ms (nerv's filter is 0.3 (d)) |
| Bounce while the neck moves | 0, 10,000 | full tilt and yaw at top speed, stopping hard at each end, 1.7 kg on the head side, 30 min, 3 A on power and 0.2 mA on SEAT | no gap over 0.1 ms on any pin |
| Hot run | 0, 10,000 | chuk held at its real temperature, 70 °C until someone measures it, 3 A for 4 h, then again through one 48 V and one GND pin | no pin above 100 °C; resistance still under 40 mΩ |

The bounce check needs a working neck, or a rig that copies its motion.

**Then abuse one set:** 50 turns with 48 V and 3 A left on, as if the interlock had failed. No pass limit. Record arcing, pad damage and resistance.

## Result
- **Pass:** all three sets meet every limit, without cleaning or replacing anything.
- **Any failure:** stop that set, keep the parts, and record the cycle count and photos.
- **What a pass doesn't prove:** three sets are too few to give a failure rate. Dust, sweat and humidity aren't covered.

## Start with one cheap set (about $130)
**Don't order: Cam approves first.** This set asks one question: do the pins and pads survive 10,000 turns with low resistance and little heat? It needs no machined parts.

A printed holder takes the pins, a gold-plated board stands in for the head's pads, and a stepper turns it 45° and back under spring force.

| | quantity | each | total | price from |
|---|---|---|---|---|
| Mill-Max 0853-0-15-20-82-14-11-0 | 6 (4 + 2 spare) | $2.14 | $12.84 | Digi-Key listing (another says $1.82, Mouser $1.32) |
| Mill-Max 0906-0-15-20-76-14-11-0 | 10 (8 + 2 spare) | $0.62 | $6.20 | Digi-Key listing |
| Stepper 17HS19-1684S1 | 1 | $10.44 | $10.44 | StepperOnline listing |
| Stepper driver, Pololu 1182 | 1 | $8.95 | $8.95 | Pololu listing |
| Thermocouple, Adafruit 270 | 2 | $9.95 | $19.90 | Adafruit listing |
| Pin board and pad board, 5 of each, gold (ENIG) | 2 orders | $20 | $40 | **estimate**: $2 base, ENIG $8 to 18 |
| Springs, bearing, screws, wire, filament | 1 | $15 | $15 | **estimate** |
| Shipping | | | $15 | **estimate** |
| **Total** | | | **about $130, of which $58 is listed prices** | |

Listed prices come from undated web listings and need a check before ordering.

- **It answers:** resistance, wear, heating at 3 A shared and through one pin, opening order.
- **It adds one check for nerv:** 8 A for 0.3 s through one worn pin, the most its neck motor feed lets through before tripping.
- **It doesn't answer:** strength of the machined chuk, real leaf springs, vibration, the 70 °C run. Printed parts creep, so spring force has to be measured before and after.
- **ENIG gold is thin.** If it wears through but the pins are fine, that calls for hard gold, not a different pin.
- **Needs:** a scope, a 4-wire meter, a 3 A supply and printer time. The printer stays untouched until the coordinator clears it.
- **If it fails,** we've spent $130 instead of about $710.

## Full test, after that
Three machined sets, about $710. **Only the pins are priced.** The machined parts ($450) are a guess: they can't be quoted until vcad's export of `fixed_half` is fixed.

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
