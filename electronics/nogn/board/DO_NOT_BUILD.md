# Do not build or order this board

Marked 2026-12-22 on the coordinator's instruction. It covers every board and fab file in this folder.

- **The 12 V converter's input capacitors are about 30 mm from its FETs.** They should be within 3 mm.
- 64 of 111 supply pins are over 5 mm from their capacitor. See [PLACEMENT_CHECK.md](../PLACEMENT_CHECK.md).
- **`D17` and `D808` are in backwards.** They would short the pack and the 48 V input. `nogn.kicad_sch` has the same fault; only `nogn.loon` is fixed.
- It doesn't match `nogn.loon`. Parts, power copper, connectors and the module's supply have all changed since.

The next board gets a new placement. Until it exists and passes its checks, nogn stays on fab hold.

## What also blocks an order of the next board

- **Waits on hart:** the pack must stay off after an empty cut until its button or a charger. PR #124, merged as `8c8e6459`. Not yet tested on a real pack.
- **NVIDIA's module data sheet** (Cam's list). Unchecked until then: its power-down sequence after a hardware cut, and its temperature limits against ours.
- **48 V on `V12` if `Q1` or `U3` shorts:** clamp and switch-off are drawn. Calculated peak 26.0 V. **Blocks until:** multisim has confirmed it, hart's plus contact is shown to be under 15 V within 1 ms (pack out, asleep, FETs off), and the parts below are replaced: `U6`, `U7`, `U814` (20 V), `U706` (16 V), 25 V capacitors on `V12` and `VSYS_OR`. `U19` (28 V) is too close.
- **Bridge check** (`shared/bridge-check`): no written results yet, the audit has to accept each one.
- `R812` to `R815`, maker's sheets for `D27`/`D28` and Molex's contacts, `L5`'s land, the replacements for `U6` and `U7`, the coil's part number (audit).
- **Precharge in hart's pack is required.** Without it up to 202 A flow into this board (multisim). `Q15` is now a CSD18510Q5B, which TI allows 400 A pulsed, so one missed precharge should do no damage here **[C]**. Blocker until the audit has checked the part and a bench start without precharge has shown it.
- **No `vcad route` or `vcad fab-prep` until vcad's via fix is merged** (audit): both can delete hand-placed vias. After every route: `shared/copper-check` (rose#128).
- The temperature sensors' limits, until bench rows 25 and 34 are done.

- **The hardware temperature cut measures the wrong air.** The board sits in front of the heatsink: about 44 °C there when the fan gets 57.5 °C (skul, calculated, 30 °C room, full power). `TH1` has to move behind the fan, on a cable.

## Protections that are only planned

None of these is in the netlist or the software. Each one is drawn and checked, or dropped by the coordinator, before an order.

| Protection | Against | Waits on |
|---|---|---|
| Higher-rated `U6`, `U7` (LM61495), `U19`, `U814` (TPS26600), `U706` (TPS70930), 35 V capacitors | 26 V on the 12 V rail | drawing, board area |
| FET that pulls `POWER_EN` low | `U24` shorted: the module keeps running past the temperature cut | NVIDIA's sheet, to confirm the pin |
| `U6` and `U7` wait for `SYS_RESET*`, and `POWER_EN` for a stable supply | feeding an unpowered module | NVIDIA's sheet |
| Fan supply that goes to 12 V without firmware | fan stops with a hung module | design |
| Heartbeat chip stops the charging: no valid pack data for 1 s, current gone for 10 ms, 65 minutes on a low cell, any `stop` with 0x80 until the pack's button was pressed | live charge contact, dead cell, restart after a short | program, wiring to `U19` and the data line |
| Second charge limit of 0.5 A in hardware, until current was seen (coordinator) | fault at the charge contact | drawing: `U19`'s limit resistor in two steps, low by default |
| `Q41`, `Q50`, `Q55` with a higher rating | FDV301N takes 25 V, `VSYS_OR` reaches 26 V (audit) | a part that switches at 1.8 V |
| Two separate plus and minus wires with a shunt each | a lost spare contact in the battery plug | hart's plug, about 70 mm² |
| A check for a shorted `Q15` at every start, before the neck's 48 V is let through; if it fails, no neck power and the head says so (coordinator) | the pack loses its only barrier against the 12 V fault | design. Idea: switch `U15` off for 1 ms on pack power; a healthy `Q15` then drops about 0.6 V |
| A check that `Q44` really opens | a 48 V switch that is stuck on | design |
| Contact wear warning, +10 mΩ and stop at +20 mΩ | hot battery contacts | program |
| Temperature steps for cells, air and chip, movement stop | heat | program. Nothing in hardware enforces them |
| Plate temperature limit (`BUCK_12V.md`) | hot converter | design |
| Clamp on the T1 pair | voltage from the neck wire | design |
| Coating on the coil's joints, plastic sheet under it | bare 48 V at the lower edge | build notes, skul |
| hart: precharge, fuse at the pack end, plug pull and heat tests | sparks, shorted lead | hart |
| nerv: stop on silence alone, in writing | dead CAN chips on this board | nerv |
| Stiffer `SYS_EN` line, own resistor for each EN pin | `U6`, `U7` or `U24` shorted from VIN to EN keeps the module on past both cuts | audit's answer |
| `R20` as two resistors | one short puts 12.6 V on three EN pins (6.5 and 7 V) | audit's answer |
| `R905` as two resistors | one short puts 48 V on `U32`'s over-voltage pin (7 V) | audit's answer |
| Schottky diode in series with `Q19` | `U18` or `Q19` shorted: USB-C's 20 V on `V12`, up to 100 W into `D39` | audit, coordinator. Limiting USB-C to 15 V instead leaves too little power |
| `TH1` and a second thermistor for the air steps on a cable behind the fan, with protection against 12 V from the fan's plug | heat that the board doesn't see | skul: place, plug, size. Then drawing |
| Lower clamp and exact trip point, 13.3 to 13.6 V, on the 12 V rail | the parts rated for 20 V | multisim: 19.5 V or less with all tolerances. Otherwise higher-rated parts |
| "Battery swap" message to the pack | pack can't be switched off with the head closed | program, wiring to the data line |
