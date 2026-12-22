# Open signatures before the placement

2026-12-22, one list for the audit. From the circuit and the makers' sheets, nothing measured. Nothing here is signed unless it says so. **Signed by the audit on 2026-12-22 (read at `8b380a47`): `HV48`, `HVSIG` and the four slope capacitors.**

## 1. Distances, in `nogn.signed.json`

Values from IPC-2221C table 6-1, second-hand, still to be compared with the standard.

| Rule | Smallest gap | Largest difference between own pads | Where and in which fault |
|---|---|---|---|
| class `HV48`, **signed**, void from 101 V | 0.3 mm | 100 V | 32 nets, outer layers under solder mask |
| class `HVSIG`, **signed** | 0.3 mm | 86 V | 27 nets, the same |
| own pads of the slope capacitors `C840`, `C854`, `C972`, **signed**, `C820` no longer needs it (5 V at most); again if `U19` or `U48` changes | 0.40 mm | 33 V | slope pin to ground, chip at its own limit |
| `U3`, row pins only, **signed** | 0.26 mm | 14 V, 54 V with a dead `U3` | **the 48 V pins and the ground pad have 0.5 mm now,** on a new land. The rule leaves them out. Pads 15 and 16 stay without copper or net: `WB_BST` beside them is at 61 V |
| `U32`, coated, **signed**, void if a coating condition isn't met | 0.20 mm | **54 V all the time,** 86 V for 10 µs | `V48F` to `SW_UV`, `VWIDE` to `WB_UVLO`. Coating approved by the coordinator |
| `Q1`, `Q2`, **signed** | 0.14 mm | 14 V, 54 V with a dead `U3` | gate to source |
| `U26`, **signed,** small pins only; the ground pad keeps 0.56 mm | 0.20 mm | 0 V | two empty pads between two pads on the same net, `L48_IN` |
| `U4`, `U15`, `U17`, `U18`, **signed** up to 50 V | **0.40 mm,** was 0.35 | 43 V at `U17`, 36.5 V at the others | charge pump pin to ground. Pads 0.55 mm wide now, own land `SOT-23-6_Pad0.55`, record by kore. 36 V in normal use at `U17` with USB-C at 20 V |
| `U19`, `U48`, **won't be signed** | 0.20 mm | 33 V | slope pin to ground, 26 V in normal use. 0.25 mm wanted |
| `U24`, **signed by the audit for 0.25 mm or more, each chip measured** | 0.26 mm | 31.5 V for 10 ms | slope pin to ground, 22.6 V in normal use |
| `J60`, **won't be signed** | 0.20 mm | 54 V, 3.4 V in normal use | `CHUK_EN` beside ground, 48 V wire touching it in the neck. Gets an empty contact on each side |

**`U3` and `U32`: the makers' sheets don't settle it.** The 48 V is there all the time, so no fault argument counts (coordinator).

| | Rating | Between neighbouring pins |
|---|---|---|
| `U32`, LM5069 (TI SNVS452G, page 4) **[D]** | VIN, SENSE, OUT, PGD, GATE, UVLO to ground 100 V, OVLO 7 V, VIN to SENSE ±0.3 V | **not given.** The land on page 37 has the same 0.20 mm gaps as ours |
| `U3`, LM5145 (TI SNVSAI4B, page 6) **[D]** | VIN, SW, ILIM, EN to ground 105 V, BST 115 V | **not given.** Our land was wrong: KiCad's is TI's older RGY0020A with a 2.05 × 3.05 mm centre pad. This chip is RGY0020B with 1.7 × 2.7 mm (pages 64 and 65) |

- **Pairs with 48 V all the time:** `U32` pins 2-3 and 9-8; `U3` pin 20 and, while switching, the `WB_SW`, `WB_BST`, `WB_HO` and `WB_ILIM` pads against the ground pad and their neighbours.
- **Solder mask between the pads:** in our file a web of 0.20 mm is left at `U32`, 0.26 mm at `U3`. TI says it depends on the board factory. **Not asked, not guaranteed.** The audit doesn't count it: 0.5 mm for bare pads.
- **Coordinator, 2026-12-22: coating allowed** for `U3`, `U32`, `U19`, `U48`, `U814` and `U24`, on the conditions of rose#213, one signed line each. What it needs is in `board/ORDER_NOTES.md`.
  - **`U32`: fits.** Its leads are outside, so the coating can be checked under UV.
  - **`U3`: not needed any more,** see the new land.
  - **`U24`: signed by the audit on 2026-12-22, not for 0.21 mm:** "0.25 mm or more between the slope pin's lead and the ground lead beside it, measured under a microscope on the chips that go on the board, before soldering. 22.6 V for good, 31.5 V for 10 ms. Board cleaned, no condensation. Second-hand source, not yet compared with the standard." A chip under 0.25 mm doesn't go on. Coating doesn't help, the gap is under the package. Its pads have 0.26 mm, its own leads 0.26 mm as drawn and 0.21 mm at the edge of TI's tolerance.
  - **`U19`, `U48`: need another chip,** once charging is settled. They're too close even without a fault. **Narrower pads don't help:** the chip's own leads 7 and 8 are 0.20 mm apart as drawn, 0.15 mm at worst (TI 4225183/A), and with 0.25 mm between the pads the leads would hang over the edge.
  - **`U814` is a TPS26600PWPR now** (coordinator, 2026-12-22; drawn, not placed). **Circuit and pins signed on paper by the audit.** Its MODE pin is open, and TI gives no recommended value for it, so the check says "partly". kore's record for its land is in, pins 0.40 mm wide instead of TI's 0.45. Checked against TI SLVSDG2G:
    - **Gaps:** 0.25 mm between the pads, 0.35 mm between the leads at worst. 21.5 V at most between neighbours, for 10 ms (`V12` to `CAM_PWR_EN`), 12.6 V in normal use. The slope pin takes 5 V at most.
    - **Heat [C]:** 0.11 W at the full 0.67 A and 0.25 Ω, hot. About 4 K at TI's 38.6 K/W, 9 K on a board twice as bad. The two cameras need about 0.2 A.
    - **Short [C]:** at most 9.3 W for 4 ms, then 0.54 s off, 0.07 W on average. TI's curve gives about 60 ms at 9 W and 105 °C before it gets too hot. It tries again for as long as the short lasts. The old one stayed off.
    - **Limit resistor open or shorted:** 0.06 or 0.1 A, cameras off, nothing hot.
    - **A silent fault (audit, accepted because written down here):** `R1011` shorted, or `R1009` or `R1010` open, puts the over-voltage pin at 0 V. The chip then uses its built-in 31 to 34 V and nobody notices. The cameras are unprotected until a 12 V fault comes on top.
    - **Over-voltage:** off at 13.4 to 14.1 V. Comes back when `V12` is under about 12.4 V.
    - **Its row "damage after a dead chip" is gone:** the pin that got 21.5 V takes 62 V here. `R817` still limits what reaches the module to 0.2 mA.

## 2. Parts still over in the voltage check

| Part | What | My view |
|---|---|---|
| `U6`, `U7`, enable pins | 2.3 V over the supply for up to 20 ms if `VSYS_OR` is shorted to ground, allowed 0.3 V | 0.2 µC out of 100 nF, and the head is off then anyway. **Audit agrees** |
| `U8`, `U51`, switch pins | 0.7 V over the supply, allowed 0.3 V | the chip's own body diode, always so in a converter. **Audit agrees** |
| `Q45`, source over gate | 0.7 V, allowed 0.3 V | leakage only, the gate's own protection carries it. **Audit agrees** |
| `Q48`, base over emitter | 1.2 V, takes 5 V. **With `D29` open it breaks down,** at 22 µA at most | no damage expected. **Audit agrees** |
| `U851`, line pins | 6.5 V, takes 4 V | **Audit: the reasoning holds,** 3.8 V at worst on +3V3_S2, `U37` takes 4.0 V. It may die without taking the stop path with it. The lost link is the coordinator's to accept |
| `U704`, `U705`, `U812`, `U813` | 4.6 V, take 4.0 V, if `U47` needs 3 µs | waits for bench row 86 |
| `U36` | 5.9 V, takes 4.1 V, if `U26` or `U27` shorts | accepted by the coordinator |
| `U3` on `WB_VCC` and `WB_FB`, `C14`, `Q2`'s gate | 54 V with a dead `U3` | no draft, as agreed |
| `U11`, `U12`, `U13`, `C72`, `C74`, `C78`, `C941` | USB-C, up to 28 V | not safe, waits for the USB-C answer |
| `Q51` | 21 V at the gate with `R923` open, takes 20 V | fix is written down, comes with the charger side |

## 3. To read

- **Dead chips:** eight rows signed by the audit, entered. `U24` now names `R1087`, 0.019 W.
- **`leaks`:** `D37`, `D38`, `D50`, `D56`, `D62`, `D65`. **`between`:** `Q40`, `Q54`, `Q61`, `Q63`, `Q790`, `Q800`.
- **`U9`, `U50`** with TPS7A91 and the capacitors on +3V3: read by the audit at `8b380a47`, right on paper.
- **`leaks`, `between`, `R1088`** and the 2512 size of `R838`, `R839`: read by the audit at `082a1ebb`, right.
- **`U51`, for the converter table** (row in rose#215): shorted, not fitted today. 5.1 V at `U811`'s input, stays; `U811` holds 1.2 V or switches off when hot; takes 6.5 V in use, 7.0 V at most (TI SBVS282A, page 4). +1V8 isn't touched as long as `R1089` is out. Cameras lost at worst.
- **`U811` is a TPS7A91 now** (`SAFETY_LATCH.md`): read by the audit at `1e6732e5`, right. `U9` shorted gives 2.19 V at its input.
- **`U52`, signed on paper by the audit at `3095d2cb`:** switch for `U851` alone, with `R1096`, `C984`, `C985`; `C860` is 2.2 µF now.
- **`U26`, new land** `Texas_DGN0008B_HVSSOP-8-1EP_3x3mm_P0.65mm_EP1.88x1.98mm`: KiCad's had the smaller centre pad of another TI package (DGN0008D). Paste opening after TI since kore's check. **Record by kore, 2026-12-22,** as for `U3`.
- **`Q3`, `Q18`, `Q19`, new land** `Texas_Q5A_SON-8_5x6mm` after TI SLPS526, pages 9 and 10. KiCad's was Infineon's: source pads 0.50 mm wide instead of 0.65, 0.4 mm longer overall. **Record by kore, 2026-12-22.**
- **Still to compare with the makers' drawings, before routing:** `U21`, `U22`, `U30`, `U37`, `U810`.
- **`tools/fit_check.ts`:** `R1089` and `R1090` never both fitted, read from the parts list.
