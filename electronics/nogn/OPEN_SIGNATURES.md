# Open signatures before the placement

2026-12-22, one list for the audit. From the circuit and the makers' sheets, nothing measured. Nothing here is signed unless it says so. **Signed by the audit on 2026-12-22 (read at `8b380a47`): `HV48`, `HVSIG` and the four slope capacitors.**

## 1. Distances, in `nogn.signed.json`

Values from IPC-2221C table 6-1, second-hand, still to be compared with the standard.

| Rule | Smallest gap | Largest difference between own pads | Where and in which fault |
|---|---|---|---|
| class `HV48`, **signed**, void from 101 V | 0.3 mm | 100 V | 32 nets, outer layers under solder mask |
| class `HVSIG`, **signed** | 0.3 mm | 86 V | 27 nets, the same |
| own pads of the slope capacitors `C820`, `C840`, `C854`, `C972`, **signed**; again if `U19` or `U48` changes | 0.40 mm | 33 V | slope pin to ground, chip at its own limit |
| `U3` | 0.26 mm | **54 V all the time,** 86 V for 10 µs | `VWIDE` to the ground pad, 48 V jumping at the plug. A shorted `U3` puts 54 V on its small pins |
| `U32` | 0.20 mm | **54 V all the time,** 86 V for 10 µs | `V48F` to `SW_UV`, `VWIDE` to `WB_UVLO` |
| `Q1`, `Q2` | 0.14 mm | 14 V, 54 V with a dead `U3` | gate to source |
| `U26` | 0.15 mm | 0 V | two empty pads between two pads on the same net, `L48_IN` |
| `U4`, `U15`, `U17`, `U18` | 0.35 mm | 43 V at `U17`, 36.5 V at the others | charge pump pin to ground. 36 V in normal use at `U17` with USB-C at 20 V |
| `U19`, `U48`, `U814` | 0.20 mm | 33 V | slope pin to ground, 26 V in normal use |
| `U24` | 0.26 mm | 31.5 V | slope pin to ground, 22.6 V in normal use |
| `J60` | 0.20 mm | 54 V, 3.4 V in normal use | `CHUK_EN` beside ground, 48 V wire touching it in the neck |

**Missing for every chip row:** the maker's land pattern compared, solder mask between the pads at our fab, dirt and moisture. **I'd look at `U3` and `U32` first:** they have 48 V between close pads all the time, not only in a fault. For `J60` I'd rather give `CHUK_EN` an empty contact on each side than sign it; the connector isn't chosen yet.

## 2. Parts still over in the voltage check

| Part | What | My view |
|---|---|---|
| `U6`, `U7`, enable pins | 2.3 V over the supply for up to 20 ms if `VSYS_OR` is shorted to ground, allowed 0.3 V | 0.2 µC out of 100 nF, and the head is off then anyway |
| `U8`, `U51`, switch pins | 0.7 V over the supply, allowed 0.3 V | the chip's own body diode, always so in a converter |
| `Q45`, source over gate | 0.7 V, allowed 0.3 V | leakage only, the gate's own protection carries it |
| `Q48`, base over emitter | 1.2 V, takes 5 V. **With `D29` open it breaks down,** at 22 µA at most | no damage expected |
| `U851`, line pins | 6.5 V, takes 4 V | **no signature** (coordinator), the audit has to read the answer. May die. `U37` then stops the robot or works on, `SAFETY_LATCH.md` |
| `U704`, `U705`, `U812`, `U813` | 4.6 V, take 4.0 V, if `U47` needs 3 µs | waits for bench row 86 |
| `U36` | 5.9 V, takes 4.1 V, if `U26` or `U27` shorts | accepted by the coordinator |
| `U3` on `WB_VCC` and `WB_FB`, `C14`, `Q2`'s gate | 54 V with a dead `U3` | no draft, as agreed |
| `U11`, `U12`, `U13`, `C72`, `C74`, `C78`, `C941` | USB-C, up to 28 V | not safe, waits for the USB-C answer |
| `Q51` | 21 V at the gate with `R923` open, takes 20 V | fix is written down, comes with the charger side |

## 3. To read

- **Dead chips:** eight rows signed by the audit, entered. `U24` now names `R1087`, 0.019 W.
- **`leaks`:** `D37`, `D38`, `D50`, `D56`, `D62`, `D65`. **`between`:** `Q40`, `Q54`, `Q61`, `Q63`, `Q790`, `Q800`.
- **`U9`, `U50`** with TPS7A91 and the capacitors on +3V3: read by the audit at `8b380a47`, right on paper.
- **`R838`, `R839`, `R1088`** and the case "`U851` dies".
- **`U51`, for the converter table:** shorted, not fitted today. 5.1 V at `U811`'s input, stays; `U811` holds 1.2 V or switches off when hot; takes 6 V (TI SBVS322C). +1V8 isn't touched as long as `R1089` is out. Cameras lost at worst.
- **`U811`:** `U9` shorted gives 2.19 V now, not 2.14 V.
