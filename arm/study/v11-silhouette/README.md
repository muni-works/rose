# lymb v11 silhouette study (2026-12-19) — jam only, v10 unchanged

Cam: "silhouette study ... just for the arms ... make the lymb smoother and more biomimetic, like the t2 arms,
without losing payload. Let's not change the current design yet - new version to jam on".

Method (same as rose's T2 body study): front view of a hanging arm (J3 = 90, viewed along J2), shoulder joint to
wrist joint at equal length, T2 traced over each. Grey line = bare frame + motors, the floor a skin can't go under.
T2 from the front product photo (one projection only; shoulder cap approximate). lymb figures modelled.

| | T2 | lymb | Max | mini |
|---|---|---|---|---|
| elbow, share of shoulder→wrist | 0.53 | 0.60 | 0.59 | 0.48 (to flange) |
| upper-arm width, % of shoulder→wrist | ~19 | ~24-28 | ~24-28 | ~26 |
| forearm width | ~15-17 | ~17-22 | ~21-23 | ~19 |

Findings
- The motors alone are wider than T2 at equal length: T2-thin needs smaller motors, i.e. payload. Not proposed.
- What the skin can change: steps where sleeves meet drums, the pinched neck above the elbow, the box-ended
  forearm/wrist blocks. Target (blue): drawn half-widths through PCHIP, >= 3 mm over the frame, tapering
  shoulder > elbow > wrist (0.72, 0.77), a small forearm swell past the elbow. Silhouette area -3 % (lymb),
  -6 % (Max), -6 % (mini). Skin only, so motors, holds and payload unchanged (skin mass not yet re-run).
- Elbow height is the other dial: lymb 265/235 (same reach) puts the elbow at 0.53 like T2 and raises modelled
  payload, J2 hold 1.58 -> 1.68 kg (J4 5.65 -> 4.94, J3 4.77 -> 4.15, J6 unchanged). Max 270/230: J2 4.16 -> 4.23,
  min hold (J5 1.97) unchanged. Frame re-cut; not range-checked.

Not done: the target is 2D. Lofting it (behind a flag, default off), coverage (cov2), joint ranges (rng) and skin
mass are the next step.

## Mock 1 (2026-12-19): `LYMB_ID=tube,bio` (skin_v10, default off)

Each link a "bone": seam to seam, max(the structure's need, a drawn depth) that swells into its proximal drum
(0.95 x drum), narrows mid-shaft, and tapers into the next (0.88-0.9 x drum); oval sections, drum faces 0.82 x radius.
Knobs: LYMB_BIO_END / DELT / WAIST / EL_IN / SWELL / WR / TIP / KA / KB / DRUM_WD. Mass files: skin_mass_v10-bio*.

| modelled (final shape, re-run 2026-12-19) | v10 300/200 | bio 300/200 | bio 265/235 |
|---|---|---|---|
| mass | 9.83 kg | 9.85 kg | 9.87 kg |
| J2 hold (payload) | 1.58 | 1.56 | 1.66 |
| J4 / J6 / J3 holds | 5.65 / 2.68 / 4.77 | 5.64 / 2.67 / 4.76 | 4.94 / 2.67 / 4.15 |
| skin range J2 / J4 / J6 | -165..0 / +-100 / +-70 | -175..5 / +-95 / +-90 | -175..5 / +-95 / +-90 |
| coverage | clean | clean | clean |

Read: links now run continuously joint to joint and the forearm reads as a limb, but the arm is stockier and the
drums still dominate. The 265/235 frame is not re-cut (fab_bones not run).

## Mock 2 (2026-12-19, Cam: "both"): tuned bones + hidden drums

`v11-mocks.png`, white and black colourways, left to right: v10 / bio / bio tuned / bio tuned + `hide`.

- **tuned**: LYMB_BIO_WAIST=0.72 DELT=0.97 SWELL=1.0 EL_IN=0.84 WR=0.84. Barely reads: the waist sits on the
  structure's own floor, so a slimmer drawn waist changes little (upper volume 1296 -> 1305 cm3).
- **hide** (`LYMB_ID=tube,bio,hide`): the drums in the links' colour, no eye, and only a 10 mm dark band round each
  barrel (LYMB_BIO_BAND half-width). In white it is the one that reads as one object; in black it changes little.
- Both: skin range -175..5 / +-95 / +-90, coverage clean, J2 hold 1.56 kg (mass 9.85 kg). Material swap only, so
  mass unchanged; the band is not in the mass roll-up (~10 g).

## Mock 3 (2026-12-19, Cam: the wrist's "link neatly joining to the joint" across the whole arm): `LYMB_ID=tube,bio,hide,flow`

`v11-flow.png`: v10 (left) vs flow (right), 3/4 and side, white and black.

- Each link grows out of the drum it owns at the drum's depth from the drum's centre (tangent, sides flush with the
  drum faces): upper from J2 (the upper now owns the J2 drum; LYMB_BIO_OWN2 0.9), forearm from J4, wrist from J6
  (LYMB_BIO_OWN 1.0). Each tucks in at the next drum's seam. Every sleeve wrapped in its concave envelope (hull):
  convex, no waists, no ripples.
- Tried: tuck ends carried into the drum (saddle horns, LYMB_BIO_TUCK) - J4 / J6 fell to +-40 (the horns meet the
  owning link's full-depth corners); OWN2 1.0 cost J2 -145. Kept tuck at the seam, OWN2 0.9.
- Modelled: skin range J2 -160..5 / J4 +-85 / J6 +-85 (v10 -165..0 / +-100 / +-70); coverage clean;
  mass 9.88 kg; J2 hold 1.55 kg (v10 1.58).
- Still off: the upper's tuck end into the elbow reads as a stepped stub in side view - the one join that isn't neat yet.

## Mock 4 (2026-12-19, Cam: "yes, try it"): `LYMB_ID=tube,bio,hide,flow,elbow`

`v11-elbow.png`: v10 / flow / flow + elbow, 3/4 and side, white and black.

- The upper owns J4 as well: it grows out of J2 and into J4 at full depth - shoulder to elbow is one tube with no
  step. The forearm now tucks in at both ends (J4 and J6); the wrist still grows out of J6.
- Modelled: skin range J2 -160..5 / J4 +-85 / J6 +-85 (same as flow); coverage clean; mass 9.88 kg; J2 hold 1.55 kg.
- Trade: the elbow step moved rather than vanished - the forearm's start at J4 is now the tucked end. Reads cleaner in
  3/4 (the bigger link is the continuous one), about even in pure side view.
