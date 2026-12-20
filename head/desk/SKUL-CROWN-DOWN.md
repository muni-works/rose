# Skul v3 crown-down assembly (Option 03)

Crown-down internal insertion and clearance check for **Option 03**: original short EduLite 05 tilt neck (~40 mm), internal RS00 yaw actuator inside the skull, vertical occiput `nogn + cooler`, and a split 3×21700 battery arc around the yaw drum.

## Coordinate frame

Upright head coordinates (mm): `+X` toward face, `+Z` toward crown, `Y = 0` mid-sagittal plane. In the renders, the shell is flipped crown-down (`(x, y, z) -> (x, -y, -z)`) so the underside opening faces up during assembly.

## Option 03 component envelopes

| Part | Role | Envelope (mm, upright head frame) |
| --- | --- | --- |
| `eye -` / `eye +` | Stereo camera proxies (`10 × 16 × 16`) | `x = 29.5..39.5`, `y = ±(14..30)`, `z = 80..96` |
| `3x21700` | Split 3S 21700 arc + BMS strip | Left/right cheek cells `Ø21 × 70` vertical at `x = -17`, `y = ±34`, `z = 48..118`; top bridge cell `Ø21 × 70` along Y at `x = 4`, `z = 104`, `y = -35..35`; BMS `[-12, -22, 116]..[10, 22, 122]` |
| `nogn` | Vertical occiput compute + cooler | PCB `[-43.5, -28, 46]..[-28.3, 28, 131]` (`15.2 × 56 × 85`); cooler `[-58.3, -22.5, 53.5]..[-43.5, 22.5, 123.5]` (`14.8 × 45 × 70`) |
| `rs00 yaw` | Internal yaw actuator + chuk plate | Chuk tool plate `Ø58.6 × 4` at `z = 35..39`; RS00 yaw `Ø57 × 51` at `z = 39..90`, centered at `(4, 0)` |
| `dock` | Original short EduLite 05 tilt neck | Top chuk `z = 31..35`, yoke/post `z = -18..31`, EduLite 05 tilt drum `Ø48 × 46` along Y at `(4, 0, -8.5)` (`z = -32.5..15.5`), bottom chuk `z = -36.5..-32.5` |

## Shaped underside opening

- **Footprint:** `95.4 mm × 92.2 mm` (`X = -59.9..35.5`, `Y = ±46.1`, max cut `z = 52.28 mm`)
- **Reference Ø63 opening:** blocked on straight insertion (`3x21700` and `nogn` cross the rim).
- **Saddle cover:** matches the shaped opening with a `0.855 mm` projection margin around the rim and a `Ø63` neck pass-through (`1.973 mm` clearance to the tilt neck).

## Verified swept-box insertion clearances (`cargo test --release`)

All six parts are tested by sweeping axis-aligned bounding boxes along their exact insertion waypoints against the trimmed 44-ring × 96-point v3 shell, the underside saddle, and all previously seated parts.

| Stage | Part | Path | Ref Ø63 wall | Shaped wall | Prior parts (L∞) | Saddle hits |
| --- | --- | --- | --- | --- | --- | --- |
| 01 | `eye -` | `126 mm` crown, `30.5 mm` face | `+0.925 mm` | `+0.991 mm` | `+9.998 mm` | `0` |
| 02 | `eye +` | `126 mm` crown, `30.5 mm` face | `+0.925 mm` | `+0.991 mm` | `+9.998 mm` | `0` |
| 03 | `3x21700` | `134 mm` straight axial | blocked | `+1.599 mm` | `+9.998 mm` | `0` |
| 03 | `nogn` | `134 mm` straight axial | blocked | `+1.394 mm` | `+9.998 mm` | `0` |
| 03 | `rs00 yaw` | `134 mm` straight axial | `+1.001 mm` | `+1.001 mm` | `+0.200 mm` (`0.590 mm` radial to eyes) | `0` |
| 04 | `dock` | `44 mm` straight axial | `+1.973 mm` | `+1.975 mm` | `+9.998 mm` | `0` (`+1.973 mm` gap) |

- **RS00 yaw vs. `3x21700`:** `false` (no overlap; `0.96 mm` radial gap to cheek cells).
- **RS00 yaw vs. `nogn`:** `false` (no overlap; `3.8 mm` X gap to PCB).
- **Cheek 21700 vs. `nogn`:** `3.4 mm` radial corner gap.

## Reproducing

Run on `mew` from the repo root:

```bash
WORK=/tmp/skul-opt03-run bash head/desk/crown_down.sh
```
