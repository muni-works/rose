# lymb design language, for rose's body

**Status: modelled design intent, 2026-12-18.** Generated from `skin_v10.py` (default path) and the V10 docs
(V10.md, V10.1-V10.9, LYMB-SKIN-DFM.md, TORSO-INTERFACE.md). Nothing here is built or measured. Cites are
`file:line` in `arm/` unless they say otherwise. "Not specified" means no file gives a number.

**The default path.** `LYMB_ID=tube` (skin_v10.py:141) pulls in `sleek` (:150), which pulls in
`soft, noeye, smooth, hull, slim` (:152). `CIRCLE`, `FINISH`, `ROOTS`, `CRADLE`, `SLIT` (:159-162, :903) and `V108`
(:997) are on too. Much of the file is older passes still behind flags. Those parts are listed in section 4, not as rules.

**Wall (settled 2026-12-18):** 1.2 mm MJF PA12 on every printed skin part. `skin_print_kit.py` hollows to 1.2 (`WALL`), and the 0.9 in older tables is superseded. With `TUBE_M` 1.5 that leaves about 0.3 mm inside a link circle; frame clearance is checked per part in the print export.

**Desk vs body.** The tulip base, round J1 collar, cup and fork inserts only exist on the desk pedestal
(`F.PEDESTAL`, :765, :789, :854). Rose's arms get the body turret (:769, :785) and an open J1 ring on the flank (:874-879).

---

## 1. Form

### Link sleeves

| rule | value | source |
|---|---|---|
| section | true circle, just clearing the structure | `TUBE_CIRCLE` :162, `a = b = hypot(...) + TUBE_M` :250 |
| standoff, circle to structure | 1.5 mm (comment: "0.9 mm wall inside it") | `TUBE_M` :157 |
| non-circle option | round-ended ovals: corner = `MONO_RC` x min(half-width, half-depth), `MONO_RC` 1.0 under tube (0.55 under sleek) | `LYMB_ID_CIRCLE=0` :162, :153, `rr_ring` :165 |
| older corner (v10.2-v10.8) | 0.30 x half-depth | `RC` :135 |
| spline | one monotone PCHIP through the stations, no overshoot, no ripples | :193-205 |
| envelope | single-peak hull of each section curve: fills dips, keeps deliberate tapers | `_hull_top` / `hull` :393-417 |
| upper arm taper | `slim`: each station as wide as the widest structure still ahead toward the elbow, so it only narrows J2 -> elbow, centred, no biceps swell | :532-540; V10.9 "Slim bicep" |
| forearm taper | starts at `FORE_K` x the upper arm's elbow section (lymb 1.0, mini 0.9), tapers to `FORE_END` 0.9 at the wrist | :597-606; mini preset rose_fork.py:89 |
| inside a drum | the link only clears its own structure; the full section starts outside. Neck starts `HIDE_IN` 6 mm inside the drum rim | :156, :607-615 |
| wrist | round (tube), ends in a turned lip round the nub (below) | :631, :638-660 |

### Sleeve meets drum

| rule | value | source |
|---|---|---|
| seam | one cylinder coaxial with the joint cuts both sleeves back. The gap stays constant at every angle, so no sliver or pinch | `seam_cut` :293, docstring :471-475 |
| parting gap | 1.0 mm (seam r = drum r + `GAP`); also used at the J1 seam (`zt = zo - GAP`) | `GAP` :134, :499, :859 |
| roots | convex, width-only boss where a link meets J4 / J6: + B (1 - (d/L)^2)^1.5, L = 0.55 x drum R, B = min(0.22 x link half-width, drum face half-width - link half-width - 3) | `roots` :265-283, `LYMB_ID_ROOT_K` :280 |
| roots at J2 | none: the cup holds the drum there | :547 |
| J2 end of the upper sleeve | carried back into the drum so the seam cuts a true saddle, a constant GAP all round (Cam: "an inelegance below the shoulder") | `LYMB_ID_J2SADDLE` :548-558 |
| flare | off. Only roots on the default path | :136-138, :543 |

### Drums (pitch joints J2, J4, J6)

| rule | value | source |
|---|---|---|
| width vs diameter | width >= 0.9 x diameter at every pitch joint. The code takes `max(sleeve width, DRUM_WD x R)` on the half-width, so 0.9 is a floor | `DRUM_WD` :155, :684 |
| why | "the lymb's elbow was a 0.47 wheel next to a 0.99 shoulder can" | :684 comment; V10.9 "Consistent drums" |
| radius steps | J2 > J4 > J6. Tube drums (B): lymb r 72 / 63 / 48, mini r 58 / 46 / 40. No fixed step ratio is specified | V10.9 "B"; mini preset rose_fork.py:87-88 |
| older fork drums | OD 137 / 126 / 96 (v10.4, fork era, superseded) | :489 comment, V10.4 |
| edge | one roundover, `EDGE` 3.0 mm, on every drum, the collar and the foot (Cam: 1-3) | :158, :442 |
| face | recessed 1.2 mm inside a 4.0 mm land | :442, :445 |
| dish | face dished 1.0 mm deeper at the centre (cosine) | `LYMB_ID_DISH` :452-453 |
| cap groove | 0.8 wide (half-width 0.4), 0.6 deep, centred at R - EDGE - 2.0. It is also the drum's parting line (cap inside, barrel outside) | :452, :454; DFM fix 4 |
| cap ring | annulus in the bottom half of the groove (hy - 0.6 .. hy - 0.3, radius rg +- 0.4). The top 0.3 mm stays a shadow line | :707-712 |
| eyes / hub caps | none (`noeye`) | :152 |
| note | the `soft_drum` docstring's "6 % edge, 2 mm land" is stale. The live values are above | :440 vs :442-445 |

### Parting lines and the slit

| rule | value | source |
|---|---|---|
| J3 roll seam | 1.5 mm gap (halves at X3 +- 0.75), each sleeve end chamfered 0.5 x 45. Reads as one V over the gap | :563-579; DFM fix 1 |
| sections across J3 | identical both sides (one loft split) | :559, V10.6 |
| B' slit | each link sleeve (upper, upperd, fore, wrist) is one part with one line on its **inner face** (y = 0, arm -z, toward the base / torso), 0.5 mm wide, 1 mm deep in the model | :903-916; DFM "B'" |
| slit closure | 2 mm lap (tongue in groove) + 3-4 dia 6 x 2 magnets, no tools. Bending to open is about 0.3 % on a 1.2 mm PA12 wall | LYMB-SKIN-DFM.md |
| no other lines | "the top and the outside stay seamless" | LYMB-SKIN-DFM.md |
| desk base | the J1 seam is the base's only line | :805-808; V10.9 "finish pass" |

### Tool end

- Wrist sleeve continues past J7 as a turned lip. It ends 1.5 mm behind the nub face (`LIP_BACK`) in a 45 deg chamfer, up to 2.5 mm (:643, :652).
- Clears everything that turns by 1.2 mm (`LIP_GAP` :648).
- Lip radius >= 32 (the chuk ring, r 32): it ramps out over 3x the step to meet the ring flush (`LIP_R` :651, :654). The lymb / max lip is r 35.8 and keeps a 3.8 mm step on purpose (DFM fix 5).
- One accent ring at J7: 2.0 mm wide, flush in the sleeve's own section, 3 mm short of the flange (:663).

### Base (desk only), J1, turret

| rule | value | source |
|---|---|---|
| tulip base | foot and J1 drum are one turned form. The wall sweeps up in one smoothstep S-curve from the pedestal radius into the J1 drum at the J1 seam. Never inside r1 or the plate rim | :854-866 |
| tulip start | 6 mm below the plate's top face | `LYMB_ID_TULIP_DROP` :860 |
| foot radius | rb = max(r1 + 8, pedestal corner + 3, base plate rim + 2 + EDGE); bottom roundover EDGE | :858-859 |
| J1 collar | round, continuing the base; top edge round = min(EDGE, 0.6 x collar height). V10.9 says "4 mm"; the code says min(3, ...): conflict | :776; V10.9 "tulip base" |
| cup (desk) | the collar rises into a cup round the shoulder drum, up to the J2 axis (`CUP` 0), saddled by the drum's seam cylinder. Slot half-width = widest upper-sleeve half-width + 3 mm | :789-800 |
| cup edges | every edge (rim, slot lips, slot floor) takes EDGE via a smooth max, k = 1.7 x EDGE. It only removes material | :804-809 |
| fork inserts | dark (`joint`) inserts flush in 0.5 mm pockets in both slot floors, inset EDGE + 1 | `LYMB_ID_INS_T` :827-840 |
| turret neck (desk) | rounded rect, corner 0.7 (1.0 bares the mini's J2 plates); grows 1.5 mm across the arm only | `LYMB_ID_NECK_RC` :782, `NECK_GROW` :781 |
| turret (body) | one loft, corner 0.42. The shoulder line holds for the first 15 mm off the flank, then drops inside the J2 seam circle to the tower neck | :769-770, :785 |
| J1 on the body | open graphite ring flush on the flank: r = J1 can + 1.5 .. + 6.5 (61.5..66.5 on the RS04), 2 mm thick (zo - 3 .. zo - GAP). The motor face is open inside it. rose's torso owns the gunmetal bezel | :874-879; TORSO-INTERFACE §1 |

### Form-rule env defaults (`LYMB_ID_*` and friends)

- **Form rules:** `LYMB_ID` tube; `CIRCLE` 1; `RC` 1.0 (tube); `DRUM_WD` 0.9; `HIDE_IN` 6.0; `TUBE_M` 1.5; `EDGE` 3.0; `ROOTS` 1; `ROOT_K` 0.22; `CRADLE` 1; `FINISH` 1; `FORE_K` 1.0; `FORE_END` 0.9; `HIDE` 1; `J2SADDLE` 1; `DISH` 1.0; `LIP_BACK` 1.5; `LIP_GAP` 1.2; `LIP_R` 32.0; `TULIP` 1; `TULIP_DROP` 6.0; `NECK_RC` 0.7; `NECK_GROW` 1.5; `CUP` 0.0; `INS_T` 0.5; `SLIT` 1; `DJ4` / `DJ6` 0 (circle); `LYMB_CAPRING` dark; `LYMB_CW` black; `LYMB_SKIN` plastic.
- **Build / mesh knobs, not form:** `LS_EDGE` 1.0, `CORNERS` 1, `GROW` 0.0, `J2CARVE` 1, `LYMB_SEAM_PREVIEW`.
- **Off on the default path:** `FLARE_MAX` 0.55, `WRIST_RC` 0.5, `EYE` 0.30, `LYMB_HOOD`, `LYMB_BICEPS_RATIO` 1.3, `LYMB_ELBOW_K` 0.8 (mini preset 0.55), `LYMB_BIN` (all of these are overwritten by `slim` or gated off).
- **Mini preset:** `LYMB_RP_J2` 58, `RP_J4` 46, `RP_J6` 40, `ELBOW_K` 0.55, `FORE_K` 0.9 (rose_fork.py:87-89).

---

## 2. Exposed vs skinned

| what | shows? | how |
|---|---|---|
| link structure (kit plates, tube, knuckles) | no | wrapped by the sleeves. Desk arms sell skinned only (Cam, V10.9). On rose the arms are `ROSE_ARM_BARE=0` |
| drums J2 / J4 / J6 | yes, as finished parts | J2 is the heat path (turned 6061); J4 / J6 have caps on the motors' own screws (V10.8, DFM) |
| drum caps | yes, quiet | dished disc inside the cap-ring groove; no bezel, no eye |
| motor faces | no on the arm (closed caps since V10.8). **Yes on the body's J1**: open ring, motor face in air | :874-879, SHOULDER.md |
| J3, J7 rolls | no: under the sleeve, marked only by the J3 V-line and the J7 accent ring | :563-579, :663 |
| knuckle plates | no. They stand at the sleeve's open end inside the drum zone; DFM's 0-0.35 mm readings there were the end opening, not the wall | DFM "Fix 2" |
| tube | no (skinned). Bare bones only on a desk option, mill finish | V10.9 |
| plates | only inside open rings, black-anodized (`sheet_dark`) | :53, :970; V10.3 |
| fork (desk) | dark inserts flush in the slot floors, "the fork reads as a deliberate fork" | :826 comment |

Rule of thumb from the record: structure shows only as a finished turned or anodized part (drum, cap, ring) or behind
an opening the heat path needs. Never a raw edge (V10.3 "no plate flank shows"; V10.5 audit).

---

## 3. CMF

All colours are linear RGB (the renderer is linear: sRGB 0.416 "read as yellow", :52).

| material | linear RGB | metal | rough | hex given | where (default tube path) | source |
|---|---|---|---|---|---|---|
| skin, plastic, black | 0.071 0.071 0.075 | 0.0 | 0.55 | #121213 | all link sleeves, turret, tulip | :40-41 |
| skin, plastic, white | 0.925 0.925 0.918 | 0.0 | 0.55 | #ECECE9 | same, white colourway | :40-41 |
| skin, metal (5052 0.8 mm), black | 0.071 0.071 0.075 | 0.85 | 0.42 | not specified | `LYMB_SKIN=metal` only | :35-36, :42 |
| skin, metal, white (clear anodize) | 0.78 0.79 0.80 | 0.85 | 0.42 | not specified | same | :42 |
| joint | 0.071 0.071 0.075 | 0.0 | 0.55 | not specified | J4 / J6 drums (`CAPS_ONLY`), fork inserts. Black on both colourways | :47, :705, :998 |
| drum (6061 black anodized satin) | 0.071 0.071 0.075 | 0.6 | 0.4 | not specified | J2 drum | :48, :705 |
| puck, graphite | 0.06 0.062 0.066 | 0.6 | 0.38 | not specified | body J1 flank ring only | :49, :879 |
| trim, gunmetal | 0.30 0.32 0.34 | 0.8 | 0.35 | not specified | **nothing on the tube arm.** Its users (ring-J3, eyes, V108 cap rings, bezels) are all off | :50, :592, :714, :729, :737 |
| accent, muni orange | 1.0 0.144 0.0 | 0.0 | 0.35 | #ff6a00 | ring-J7 only: "the one accent, the tool-flange inlay" | :51-52; V10.9 |
| capring | 0.03 0.03 0.032 (or the accent with `LYMB_CAPRING=accent`) | 0.0 | 0.6 | not specified | hairline in each drum cap groove; "later a status light" | :52, :444 |
| sheet_dark | 0.02 0.02 0.022 | 0.8 | 0.35 | not specified | 5052 plates, black anodized | :53 |
| cable_dark | 0.02 0.02 0.02 | 0.0 | 0.7 | not specified | black silicone harness | :54 |

**Colourways** (`LYMB_CW`, :34; V10.8 §5):
- **black:** everything black.
- **white:** white links, black joints, drums and caps.
- The humanoid covers follow the link tone in the arm renders (render_v10.py:166-168 overrides `satin_black` to the arm tone).
- V10.8 says gunmetal "stays at the rings on both". On today's tube path no gunmetal ring is drawn; the only gunmetal next to the arm is rose's `trim-j1ring`.

**Finish and process** (DFM table):
- Sleeves: MJF PA12, dyed, vapour-smoothed.
- J2 drum: turned 6061, black anodized.
- J4 / J6: PA12 barrel with 6061 caps.
- Cap rings: SLA or turned 6061, bonded.
- J7 ring: SLA orange, bonded flush.
- Wall thickness **conflicts**: 0.9 in the DFM table and `WALL_THIN` (:1006), "needs >= 1.2" in the DFM issue column, 1.2 in the B' bend check.

**Mismatch with the body today:**
- `body/vcad_export.py:45-46` uses `satin_black` 0.090 0.094 0.106 (metal 0.1, rough 0.55).
- It also uses orange 1.0 0.353 0.039 (metal 0, rough 0.45) for both `puck` and `accent`.
- Neither matches the arm.

---

## 4. Tried and rejected

| tried | why it went | doc |
|---|---|---|
| hull-lofted shells (quad00 port) | "reads as a bone, not a taper"; edges poked through | V10.1, V10.2 |
| pods | Rose's language: "graphite pucks + slim tapered sleeves, no pods" | V10.2, :469 |
| graphite pucks + gunmetal hub caps | replaced by open rings, then closed drums | V10.2 -> V10.3 -> V10.8 |
| open ring pucks with a dot-grid barrel and gunmetal bezels | Cam: no dot-grids on the visible arm; heat moved to 6061 drums | V10.3, V10.8 |
| J3 / J7 dot-grid fields, cortex-style hex | same; J3 cools through a 6061 band under the sleeve | V10.5, V10.8, :587 |
| vented caps | cost J2 0.2 kg of hold against an open face | :687-688 comment |
| aluminium flank panels | no holder plates to cover on bones / kit | V10.3, V10.9 |
| deltoid hood over J2 | Cam: no cap overlap; rose: keep J2 open; it held the humanoid backswing to -75 | V10.4, V10.6, :747 |
| cap overlapping the sleeve 8-10 mm | would cover J2's grid and stop J2 near 0 | V10.5 |
| 0.5 mm shadow gap at J2 | the 1 mm seam radius sets J2's range | V10.6 |
| chest socket / recess r 75 | J1 now sits flush on the flank instead | V10.1, V10.2 |
| biceps fullness (1.15 then 1.3 : 1, fullest 27 % down) | range, then Cam: "make the bicep smaller and match the simplicity of the ulna" | V10.5, V10.6, V10.9 |
| rounded-rect sleek skin (corner 0.55) | Cam: "simple and slimmer and circular" (after "think UR cobot") | V10.9 |
| smooth links that follow the frame | reverted (1453261) | V10.9 "B kept" |
| straight cones | lost range (mini elbow +-60) | V10.9 "B kept" |
| flat round-ended ovals (`CIRCLE=0`) | dropped; B kept. Still a flag | V10.9 "B kept" |
| big matched drums (lymb 72 / 73 / 62) | Cam: "b is best", "shrink the joint cans" | V10.9 "B" |
| inconsistent drum proportions | Cam: "better but still not consistent" -> `DRUM_WD` | V10.9 |
| gunmetal J3 trim ring / hairline | sleek: bare hairline | V10.5, V10.9 |
| J3 groove 3 wide x 0.7 deep | left 0.05 mm over the structure -> 0.5 x 45 chamfers | DFM fix 1 |
| warm black #1e1813 | V10.8: "no brown" | V10.2, V10.8 |
| Make green #39ff14 accent | -> muni orange #ff6a00 (Cam 2026-12-17) | V10.2, :52 |
| y = 0 split halves (option A) | a seam along the top and bottom of every link and through the cup | DFM |
| closed one-piece rings (option B) | don't come apart in the field (bolts under captured sleeves) -> B' slit | DFM |
| stacked desk base (puck, drum, bands) | Cam: "make the base more elegant like the links" -> tulip | V10.2, V10.9 |
| collar lid + cup as separate lines | "one base line" | V10.9 finish pass |
| flat-ended upper sleeve at J2 | wedge gap side-on -> saddle | V10.9, :548 |
| bare nub puck at the tool | -> turned lip, "a recessed face, not a bare puck" | V10.9, :639 |
| `mono` (drums in the link material), `flare`, `fair` | defined, off, no recorded reason | :136-144 |

---

## 5. Recommendations for rose's legs and torso

**What I read:** `body/k1_design.py` (header, `housing`, `bone`, `block`, `torso_shell`, leg block :273-345, shoulder and torso :485-600, pelvis and neck comments :600-700), `body/k1_structure.py` variant params, `body/vcad_export.py` MATS, `mini/README.md`, `body/SHOULDER.md`.

**What I didn't read:** the rest of `k1_structure.py`, `k1_design.py` :360-480 (arm and hand), any renders, `../sizing`.

**Where the body is today:**
- Joint housings: hulled drums at motor + 4 mm (`PAD`), 7 mm edge round (`FIL`), proud cap discs (k1_design.py:14, :25-37).
- Bones: rounded-rect, corner 0.4 x min, `flat` 1.3, a 1.16 thigh swell on the full, a sculpted calf (:139-156, :307, :318-323).
- Knee fold made by sweep `relief` cuts (:328-331).
- A shin panel groove (`GROOVE_D` 1.2 / `GROOVE_W` 1.6, :59, :325).
- Gunmetal trims: yaw ring, ankle, hip guard, waist hub, j1ring.
- A hip "pitch-roll-yaw cluster merged into one lobe" (:3).

All of the following are **recommendations**, in priority order.

1. **CMF first: one palette with the arm.**
   - Covers to the arm skin: black 0.071 0.071 0.075, metal 0.0, rough 0.55, or white 0.925 0.925 0.918. Today they are 0.090 0.094 0.106, metal 0.1.
   - Orange to 1.0 0.144 0.0 / 0.35. Today it is 0.353 G.
   - Joint drums in `joint` / `drum` black.
   - The arm allows exactly one accent per limb, at the end effector. The body's waist band ("the orange band at the bottom of the rib cage", k1_design.py:511) and orange `puck` caps break that. Decide with Cam whether the body gets one accent (sole / foot end, to mirror J7) or none.
2. **Leg drums = arm drums.** Knee, hip pitch and ankle as soft drums:
   - width >= 0.9 x diameter;
   - one 3 mm `EDGE`, not `FIL` 7;
   - face recessed 1.2 in a 4.0 land, dished 1.0;
   - 0.8 x 0.6 cap groove at R - 3 - 2 with a dark cap ring;
   - no proud caps.

   Step the radii down the limb like J2 > J4 > J6: hip > knee > ankle.
3. **Coaxial seams, GAP 1.0.** At every leg pitch joint, cut both covers with one cylinder r = drum + 1.0, instead of sweep `relief` cuts. The gap then stays constant at every angle. Add width-only roots (B 0.22, L 0.55 R) where a link meets its drum.
4. **Links as circles on a monotone taper.**
   - Thigh and shin as true circles, 1.5 mm off the structure, PCHIP and single-peak hull, only narrowing hip -> knee -> ankle.
   - Drop the 1.16 thigh swell and the calf bulge: the arm rejected biceps fullness for exactly this reason.
   - If packaging needs it, fall back to round-ended ovals (corner 1.0 x min), not corner 0.4 rounded rects.
   - The shin can start at the thigh's knee section and taper to 0.9, like the forearm (`FORE_K` / `FORE_END`).
5. **One part per link, one hidden slit.** Each leg cover is one sleeve, slit on the face least seen.
   - The medial face (toward the other leg) is the analogue of the arm's -z. Not specified for legs.
   - Lap + magnets.
   - Remove the shin panel groove.
   - No vents or perforations on visible faces (V10.8). The mini chest's slots and intake grille conflict; the full shows none.
6. **Hip yaw into pitch like J1 into J2.** The nearest arm precedent for a yaw stage carrying a pitch drum is the desk collar + cup: a round collar rising into a cup that holds the drum, slot = link + 3 mm, every edge `EDGE`, one line. The body turret (shoulder line 15 mm, then a rounded neck, corner 0.42) is the other. Both are a fit only if the hip clears its range. Not checked.
7. **Gunmetal: drop it, or say why.** The tube arm uses none. Keep rose's `trim-j1ring` (it frames the arm's open J1 ring, r 68.5-73.5, SHOULDER.md). Turn the yaw ring, ankle trim and waist hub to drum black or skin.
8. **Torso: the arm has no rule for a big non-rotating volume (not specified).**
   - Keep the torso's own big radii. Match `EDGE` 3 only on small features.
   - Hold the "one line" habit: as few parting lines as the build allows, each coaxial or hidden.
   - Hard interface, unchanged:
     - flank at |y| 145.6 (J1's foot on the side plate, no chest adapter: rose 8ef4070; was 186.6);
     - corner clear r 88 (TORSO-INTERFACE §1);
     - >= 5 mm to the J1/J2 swept envelope (`interface/j1j2_envelope_l.stl`, r 162 max);
     - ~10 mm of flank clear round the J1 ring;
     - body J2 soft limit (-130, 0): "J2 +10 puts the upper sleeve into the chest" (V10.9).
   - TORSO-INTERFACE's dot-grid, bezel and panel rows are v10.3 and superseded.
9. **Desk-only features don't carry over:** tulip foot, fork inserts, `LYMB_ID_CUP`. If the foot or pelvis wants a precedent, the tulip's single S-curve into a seam is the one to copy.
