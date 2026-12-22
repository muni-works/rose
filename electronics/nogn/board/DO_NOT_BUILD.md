# Do not build or order this board

Marked 2026-12-22 on the coordinator's instruction. It covers every board and fab file in this folder.

- **The 12 V converter's input capacitors are about 30 mm from its FETs.** They should be within 3 mm.
- 64 of 111 supply pins are over 5 mm from their capacitor. See [PLACEMENT_CHECK.md](../PLACEMENT_CHECK.md).
- **`D17` and `D808` are in backwards.** They would short the pack and the 48 V input. `nogn.kicad_sch` has the same fault; only `nogn.loon` is fixed.
- It doesn't match `nogn.loon`. Parts, power copper, connectors and the module's supply have all changed since.

The next board gets a new placement. Until it exists and passes its checks, nogn stays on fab hold.

## What also blocks an order of the next board

- **Coating is required,** see [ORDER_NOTES.md](ORDER_NOTES.md). No coating chosen yet.
- **Waits on hart:** the pack must stay off after an empty cut until its button or a charger. PR #124, merged as `8c8e6459`. Not yet tested on a real pack.
- **`J11`'s shield pad is called `SH` in KiCad 10.0.9's libraries,** `S1` in the older copy used so far (audit). Change the pin in `nogn.loon` together with the libraries, otherwise the export stops.
- **TE's drawing 2199230** (Cam's list): socket tolerance, chip side and screw of the SSD aren't checked.
- **Every regulator's row in `electronics/CONVERTER_FAULTS.md`** needs a result or an acceptance by name (audit, rose#195).
- **The recovery button:** drawn, not placed. It needs its plug, a real part and Cam's choice of place (`HEAD_POWER.md`).
- **Orin NX only.** `MODULE_ID`'s meaning and how strongly a 5 V module ties it to ground: to confirm in NVIDIA's newest NX sheet or design guide (`MODULE_FIT.md`).
- **NVIDIA's module data sheet, newest version** (Cam's list). We only have DS-10712-001 v0.4 from April 2022, public and marked preliminary. To confirm there: `PMIC_BBAT` 1.75 to 5.5 V (table 26) and at most 2.3 V on the 1.8 V pins (table 27), both in chapter 4, "DC Characteristics". Also its power-down sequence after a hardware cut, and its temperature limits against ours.
- **`U9` and `U50`, 1.8 V: may be placed, not ordered** (coordinator, 2026-12-22), until the camera receiver's sheet or bench row 106 shows its current. `U8` gives 1 A for all of +3V3, so +1V8 can't have 1 A (`SAFETY_LATCH.md`).
- **`Q1` and `Q15` both shorted: not safe.**
- **48 V on `V12` if `Q1` or `U3` shorts:** three SMC30J13A, an exact trip point, the latch and a 28 V camera switch are drawn. With one clamp open and the coil fully saturated 21.06 V, limit 21.5 V (multisim, `9359c4f0`, predicted, run with two clamps). **Blocks until:** multisim has run it as drawn, once with all three and once with one open, with 21.5 V at most at the pack's contact for about 3 µs (the coordinator's condition; hart has agreed in writing, 2026-12-22), the open points in `SAFETY_LATCH.md` are closed, hart's plus contact is shown to be under 15 V within 1 ms, also with `Q15` shorted, and the audit has read it.
- **Bridge check** (`shared/bridge-check`): 94 parts, results in [bridge_results.json](bridge_results.json). **24 are not safe yet:** `U814`, `U1`, `R3`, `U3`, `R13`, `Q1`, `Q2`, `C24`, `U24`, `U6`, `U7`, `U8`, `U12`, `C94`, `C95`, `U19`, `Q15`, `C790`, `U706`, `J800`, `U32`, `Q44`, `C823`, `C825`. `L3`, `L4` and `L5` lie in front of the new cuts and count with `U6`, `U7` and `U8`; these stay on the list until bench row 86 is measured. `U12`'s three lines to the module are still open. The audit accepts all 70 others (2026-12-22); `R3`'s new value is not read yet. Run it with `--high CHUK_48V --high VWIDE --high V12 --high VSYS_OR --high VBAT --high VBUS_C --high VBUS_PD --high PD_DRAIN --high PACK_CHG --high CHG_SW --high CHG_VIN --high VMOD --high VMOD_SW --high LBAT_IN --high L48_IN --high CAM_PWR --high P5_SW --high M2_SW --high P5_OUT --high M2_OUT --high L33_OUT --high L33_SW --high CHG_MID`.
- `R812` to `R815`, maker's sheets for `D27`/`D28` and Molex's contacts, `L5`'s land, the pins of `U6` and `U7`, the coil's part number (audit).
- **Precharge in hart's pack is required.** Without it up to 202 A flow into this board (multisim). `Q15` is now a CSD18510Q5B, which TI allows 400 A pulsed, so one missed precharge should do no damage here **[C]**. Blocker until the audit has checked the part and a bench start without precharge has shown it.
- **No `vcad route` or `vcad fab-prep` until vcad's via fix is merged** (audit): both can delete hand-placed vias. After every route: `shared/copper-check` (rose#128).
- The temperature sensors' limits, until bench rows 25 and 34 are done.

- **The hardware temperature cut measures the wrong air.** The board sits in front of the heatsink: about 44 °C there when the fan gets 57.5 °C (skul, calculated, 30 °C room, full power). `TH1` has to move behind the fan, on a cable.

## Protections that are only planned

None of these is in the netlist or the software. Each one is drawn and checked, or dropped by the coordinator, before an order.

| Protection | Against | Waits on |
|---|---|---|
| Lower clamp with an exact trip point: **drawn** | the same | multisim ran it as drawn; bench rows 52 and 71 |
| FET that pulls `POWER_EN` low: **drawn** (`Q64`, released by `Q65`) | `U24` shorted: the module keeps running past the temperature cut | confirmed in DS-10712-001 v0.4 (preliminary): low means off, 5 V type. Newest version still to check |
| `U6` and `U7` wait for `SYS_RESET*`, and `POWER_EN` for a stable supply | feeding an unpowered module | NVIDIA's sheet |
| Fan supply that goes to 12 V without firmware | fan stops with a hung module | design |
| Heartbeat chip stops the charging: no valid pack data for 1 s, current gone for 10 ms, 65 minutes on a low cell, any `stop` with 0x80 until the pack's button was pressed | live charge contact, dead cell, restart after a short | program, wiring to `U19` and the data line |
| Second charge limit of 0.5 A in hardware, until current was seen (coordinator) | fault at the charge contact | drawing: `U19`'s limit resistor in two steps, low by default |
| Two separate plus and minus wires with a shunt each | a lost spare contact in the battery plug | hart's plug, about 70 mm² |
| Start test of `Q15` and `Q44`: **drawn,** rules and model in `tools/`. If `Q15` fails: no neck power, and the head says so (coordinator) | the pack loses its only barrier against the 12 V fault; a 48 V switch that is stuck on | audit, chip program, bench rows 58 and 59 |
| Contact wear warning, +10 mΩ and stop at +20 mΩ | hot battery contacts | program |
| Temperature steps for cells, air and chip, movement stop | heat | program. Nothing in hardware enforces them |
| Plate temperature limit (`BUCK_12V.md`) | hot converter | design |
| Clamp on the T1 pair, on the chip side of the 100 nF, here **drawn** (`D52`, ESDS312, accepted by the audit), nerv asked | the pulse when 48 V touches a wire: about 1 A for 14 µs, 9 to 17 A for about 1 µs if the choke saturates **[E]**. Steady 48 V is blocked | audit, bench: 54 V touched to one wire 20 times, link still comes up |
| Detection of `Q15` or `Q3` stuck on its diode (`C790`, `C24`) | 3 to 4 W in one FET, over 200 °C steady | rule in the latch chip, calibration, coordinator and audit |
| Cut for over-voltage on the main board's 5 V and 3.3 V (`U6`, `U7`, `U8`, `U12`): **drawn** (`U45`, `U46`, `U47`, `D54`), `U12`'s three lines to the module still open | 12.6 V on parts for 5 V | audit, bench rows 86 and 87 |
| Coating on the coil's joints, plastic sheet under it | bare 48 V at the lower edge | build notes, skul |
| hart: precharge, fuse at the pack end, plug pull and heat tests | sparks, shorted lead | hart |
| nerv: stop on silence alone, in writing | dead CAN chips on this board | nerv |
| `TH1` and a second thermistor for the air steps on a cable behind the fan, with protection against 12 V from the fan's plug | heat that the board doesn't see | skul: place, plug, size. Then drawing |
| "Battery swap" message to the pack: send path **drawn** | pack can't be switched off with the head closed | program, no owner yet. Sequence in [SWAP.md](../SWAP.md) |
| No pack, no walking (coordinator, 2026-12-22) | a break in the neck contact while walking turns the head off | program here and on nerv. The overhead support stays until it is tested |
| Report: over 5 V at the neck input 3 s after the neck is gone | `Q3` shorted, pack voltage on open contacts | chip program. Reports only, blocks nothing |
| Text in the instructions: "An empty head can't be started from USB-C. Put it on the neck." And: "Store it at 60 % on the display, switched off, and bring it back to 60 % every 6 months." And: charge an empty pack within a month (hart) | someone using the head without the body (accepted by the coordinator on these conditions, 2026-12-22) | hart: proof that the neck alone brings back every empty pack |
| `U13` programmed with `TPS25751_CONFIG.md`, over-voltage set by hand | blank or wrong, USB-C stays at 5 V | image from TI's tool |
