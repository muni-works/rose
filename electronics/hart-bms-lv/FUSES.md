# The two fuses in the head pack: `F1` and `F5`

2026-12-22. By hand and from data sheets; **nothing is measured, simulated, drawn or ordered.**

`F1` is the plain fuse. `F5` is the protection fuse with a heater that cuts the pack off for good on overcharge.

**Decided on paper (Coordinator), the same pair for both head packs:** `F1` = Schurter UMT-H, 10 A (3403.0284), and a stronger `F5`, 30 or 45 A, whichever keeps clear distance at every current by its sheet. Second source for `F1`: Conquer SDA 010, once its sheet passes the same table.

The 10 A `F1` replaces the 20 A Littelfuse 0456020 proposed earlier the same day: it opens at 20 A within 2 minutes, so nothing has to carry 28 A. **`F5` isn't proven:** no sheet for a part above 12 A could be read.

## What's wrong today

- **`F1`: the part number 0456010 doesn't exist.** The parts list has 0453010, which breaks only 300 A at 32 V DC.
- **`F5` (SFH-1212A) is too small.** It carries 12 A at 40 °C and 10 A at 60 °C (Sony, 2004), and the pack may give just under 10 A without a trip.
- **The worst short is higher than 338 A.** That sum used the old FETs. With today's (0.7 mΩ each) it's 400 A.

| dead short at the output, new warm P50B cells, 12.6 V | total | current | times 1.5 |
|---|---|---|---|
| today's parts | 31.5 mΩ | 400 A | 600 A |
| **UMT-H 10 A (7.3 mΩ) and `F5` 1.3 mΩ** | 31.5 mΩ | **400 A** | **600 A** |
| the same, nothing counted for the FETs | 30.1 mΩ | 419 A | 628 A |
| 0456020 (2.3 mΩ) and `F5` 1.3 mΩ | 26.5 mΩ | 475 A | 713 A |

## Real currents, both head packs

| | average and 10 s | peak | basis |
|---|---|---|---|
| 47 W | 4.3 A; 5.2 A nearly empty (9.0 V) | 10 A for 1 s, 20 A for 0.1 s, 40 A for 30 µs: the AFE's trips | skul's worst case; trips from the firmware |
| only if the 40 W mode ever runs from the pack | 66.5 W, 7.4 A nearly empty | the same | estimate; the head is specified for 25 W |

Charging puts 2 A the other way through both fuses. kywy's 2S body pack is parked and gets its own choice later. HV has no `F5`.

## `F1`: Schurter UMT-H, 10 A

From its sheet of 2022-03-21:

| need | UMT-H 10 A | |
|---|---|---|
| breaks 700 A at DC | **1,500 A at 125 V DC,** 3.6 times 419 A | met |
| carries 5.2 A at 60 °C on the board for years | 6.3 A (10 A, less 16 % for heat, less the usual 25 %) | met, 83 % used |
| 10 A for 1 s, the slowest trip | holds 12.5 A for an hour at least | met |
| 20 A for 0.1 s | opens after about 1.5 s at the earliest | met |
| 40 A for 30 µs | 0.05 A²s of 180 | met |
| opens before a 30 A `F5` | needs `F5`'s sheet, table below | **open** |

- **It opens at 20 A within 2 minutes, guaranteed by its sheet.** A frozen, aged P28A pack at −20 °C gives only 22 A into a short; that now opens too.
- 16 × 5.4 mm and about 5.4 mm high, so about 90 mm² against 43 for the 0456020.
- **The slow trip stays at 10 A for 1 s.** nogn's answer: if the 48 V goes while the head runs in 40 W mode, the pack gets 7.4 to 7.8 A at once, and nothing in hardware limits how long. A trip there switches the head off while the robot walks.
- **Decided (Coordinator, 2026-12-22): a second, slower step on top of it, 8 A for 10 s,** in the firmware. A steady 8.4 to 10 A at 60 °C would age the fuse; 10 s of it doesn't. The pack's voltage can't fall much below 9.0 V under load: undervoltage switches off at 2.985 V per cell after 1 s. So 70 W is 7.8 A at most, 0.2 A under the step.
- **Does `F1` stand that often enough at 60 °C?** By hand, yes, several thousand times. Heat takes 16 % off its rating, so the pulse counts as if it were 19 % larger:

  | pulse | energy, corrected to 23 °C | share of what melts it at the earliest | |
  |---|---|---|---|
  | 10 A for 1 s | 142 A²s | about 40 % | |
  | 8 A for 10 s | 907 A²s | about 45 % | |

  A rule of thumb from fuse makers allows about 1,000 pulses at 38 % and more below that. **So count on several hundred to a thousand trips, not more,** each with time to cool. A trip is a fault that ends with a person at the button, so that's plenty. The sheet gives no number of pulses.
- If the 40 W mode ever runs from the pack: the 12.5 A type (3403.0285, 1,000 A at 125 V DC, 7.9 A at 60 °C).

**Looked at:**

| part | breaks at DC | result |
|---|---|---|
| **Schurter UMT-H 10 A** | 1,500 A, 125 V | chosen |
| Conquer SDA 010, 10 A | 1,500 A, 125 V | same size and nearly the same figures (6 mΩ, 194 A²s): second source |
| Schurter UMT-H 12.5 A | 1,000 A, 125 V | for the 40 W mode |
| Schurter UMT-H and Conquer SDA, 15 to 20 A | 500 A | too low |
| Littelfuse 451/453, 10 to 15 A | 300 A, 32 V | too low |
| Littelfuse 456, 20 A | 1,000 A, 32 V | the fastest, but nothing opens below about 28 A |
| Conquer MMS-P and 28MH, Schurter UHS | 300 to 1,500 A | start at 20 or 50 A |
| Littelfuse 317 (SMD Autofuse) 15 A | 1,000 A, 18 V | sheet not read; the charge side can reach 20 V |

## What `F5` has to show

The UMT-H is slower than the 456. Its sheet gives a fastest and a slowest curve; only the slowest counts here:

| short | `F1` at the latest | `F5` has to take longer than | today's 12 A `F5`, typical |
|---|---|---|---|
| 50 A | 1.1 s | 2.0 s | 0.87 s: **fails** |
| 60 A | 0.55 s | 1.0 s | 0.43 s: **fails** |
| 80 A | 0.19 s | 0.31 s | 0.14 s: **fails** |
| 100 A | 0.09 s | 0.14 s | 0.06 s: **fails** |
| 200 A and more | 910 A²s | 1,200 A²s | about 200 A²s: **fails** |

The third column is `F1`'s slowest time at 87 % of the current: a cold `F1` carries up to 15 % more at −20 °C. Above 100 A it's extended at constant energy. Typical for the UMT-H is 180 A²s, so the real margin is larger.

- **At high currents a 30 A part may just miss it.** Scaled from the 12 A type, it would need about 1,250 A²s to open. That's a guess, not a sheet value. If it misses: the 45 A type, or the faster 0456020 with its 28 A.
- Heater: has to work over the whole range, 9.0 to 12.9 V. At 60 °C it carries 10 A or more. It breaks 50 A or more at 13 V DC.
- Candidates: Dexerials SFK-1230 (30 A, 9.5 × 5.0 × 2.0 mm, about 1.3 mΩ, from a search extract of the sheet dated 2025-10-08) and Littelfuse ITV9550, 30 and 45 A.

## What has to carry how much

Worst case: the discharge FET `Q2` has failed shut, or the AFE is dead with its FETs on, and the load is just too small for `F1`. **Up to 20 A for 2 minutes, and up to 12.5 A for over an hour.** In between the sheet gives no slowest time, so everything is laid out for **20 A steady**, at 60 °C:

| piece | 20 A | |
|---|---|---|
| board copper | 5 mm on one 2 oz outer layer, or 2 mm on each side (30 K, IPC-2221) | has to be drawn; today's list says 15 A |
| wires | 14 AWG on the cell side; on the head side 16 AWG on each of two contacts, 10 A each | to choose |
| **plug, the weakest piece:** Molex Ultra-Fit, two contacts per pole | 10 A each, against 12 to 14 A at most | **on paper, not shown:** the figure with 6 contacts loaded and at 60 °C is unread. With one contact broken as well, the other gets 20 A, which is too much |
| today's XT30 | 15 A steady, 30 A for 1 minute | too weak for 20 A steady; it goes in the next layout |

**One plug contact broken as well:**
- **With a healthy pack it's covered:** at most 10 A for 1 s, and 8 A for longer than 10 s, on the remaining contact, against 12 to 14 A.
- **20 A on one contact needs three faults at once:** a broken contact, `Q2` shorted or the AFE dead, and an overload up to 20 A that nogn's own protection lets through. The Coordinator has accepted that, on condition of the check below.
- **Two of the three can hide.** A broken contact shows only in the plug check at a pack swap. A shorted `Q2` shows nowhere yet: **the firmware looks at every start, and after every stop, whether the output is dead before it switches on, and refuses if it isn't** (own pull request, tested in simulation only).

## Ways not taken

- **Two 12 A `F5` side by side:** both heaters must fire, or the pack stays connected and keeps charging. No sheet covers it.
- **No `F5`, the backup chip opens the second charge switch:** two barriers, but both are FETs, and one surge can short both. It isn't permanent and needs a self-test at every start.

## Firing `F5` above 50 A (accepted)

- **The firmware can't fire it today.** It never sends the command (0x001D), and the AFE's setting "blow the fuse on permanent failure" is off and read back every 10 s. It stays that way.
- **If it's ever wanted, the rule is:** open both FETs first. Fire only after the measured current has stayed under 40 A for 100 ms. Above that, or if the current can't be read: don't fire, keep the FETs off, report the fault. `F1` breaks anything larger. Never through the AFE's own automatic, because that doesn't look at the current.
- **`U2` fires in hardware** and doesn't look at the current either. It needs a cell above 4.30 V for 4 s. `F1` opens within 1.1 s above 50 A, and a shorted cell sags far below 4.30 V. So the two can't meet, except with a wrong cell reading at the same moment.

## Still open

- Sheets on Cam's list: Dexerials SFK, Littelfuse ITV9550.
- multisim: the worst short with a fresh, warm P50B pack, then `F1` against `F5`: −20, 25 and 60 °C, new and aged, every current above 50 A.
- Bench: a few of each fuse at 50, 60 and 80 A, cold and hot.
- `U2`'s output voltage at 13 V supply; its sheet gives it at 18 V only.
- A land record for each new footprint by someone who didn't draw it.

Sources: [Schurter UMT-H](https://www.schurter.com/en/datasheet/UMT-H) (read from a [copy at CERN](https://sy-dep-epc-lpc.web.cern.ch/components/datasheets/epc-lpc%20(converters)/UMT-H_Fuse_(SCHURTER).pdf)) · [Conquer SMD fuses](https://www.conquer.com.tw/File/Types/2/Surface%20Mount%20Fuse%20(SMD).pdf)
