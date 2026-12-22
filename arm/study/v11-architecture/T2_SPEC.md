# v11 lymb shell spec - T2 cup joints, lofted (Cam 2026-12-19: "that's the one. let's adapt the model")

Units: the mock's 1 unit = 100 mm. Side profiles live in `t2_profiles.js`; the loft method is described below. Every
figure here is modelled (massing). Cam picked the default crown, exponent 3.0.

## Architecture (locked)
- 7 DoF, H2 direction: J1 yaw RS04, J2 shoulder pitch RS04, J3 upper-arm roll RS03, J4 elbow RS03, J5 forearm roll
  RS02, J6 wrist pitch RS02, J7 tool roll (as v10). Every motor sits at its joint. Payload 1.68 kg, 9.21 kg (h2_slim.py).
- Mono shell, the whole arm black OR white. The only accent is the orange tool ring, plus the metal tool face.
- Pitch joints are T2 cups. The parent link ends in a cup (inner radius = knob + 3 mm gap) that wraps the child's round
  knob on the BACK side only: the cup arc runs 120 deg..180 deg about the joint axis, and the lip tapers to a tip over the
  last 28 mm. The inner (flexor) side is creased open. The child knob holds the joint motor.
- No forks, no side turret. The shoulder is centred: the upper arm's knob sits in a narrow saddle (r 76 mm, +-13 deg) on a
  short neck over the J1 puck.

## Sections
Each link is a loft along its axis. At every x the section is a superellipse, exponent 3.0, spanning the side profile's
[lo, hi] in depth and w(x) in width. Knob ends close as discs. Roll seams are 3 mm flat cuts.

| link | depth profile (half-depth, mm, at x mm) | width (mm) | seam |
|---|---|---|---|
| upper (U 300) | top 71@0, 66@70, 63@160, 62@275; bottom 71@0, 64@50, 55@150, 47@200 -> crease to the cup | 100 -> 93 | J3 at x 95 |
| forearm (200) | 57@0 knob, 40@66 neck, 45@115 belly (J5 RS02), 38@160 neck, 40@180 | 88/76/82/74/80 | J5 at x 115 |
| wrist link | knob 40, 27@42, 31@62, then the tool | 78/60/66 | - |
| cups | elbow rI 60 (forearm knob 57); wrist rI 42 (wrist knob 40) | | |

## Ranges (2D side-profile sweep, `node t2_profiles.js`)
Shoulder -18..+180, elbow -130/+70, wrist -110/+76. **Superseded by the 3D check below.** The js sweep only tests
every other polygon vertex, at 2 deg steps, so it misses shallow edge crossings. Re-run densely (0.5 mm edge
sampling, 0.5 deg steps), the same 2D profiles give shoulder -18.5..+182, elbow -124/+64, wrist -110/+70.

## Ranges, 3D (2026-12-22, `t2_arm.loon` + `vcad check-joint-range`)
Model: `t2_arm.loon` lofts the T2 profiles above to 3D: n 3 superellipse sections, knob ends as solids of
revolution, js cup/crease polygon. The J3 seam splits the upper arm at x 95, so the elbow cup rolls with J3. Joints
are J1 yaw, J2, J4 and J6, with axis -Y so the signs match the js (+ lifts the distal link). Base assumptions (not in
this spec): desk top z 0, J2 axis z 150 (v11 desk Z_SH), saddle + neck 100 mm wide, J1 puck Ø130 over z 30..64,
tulip foot Ø190 -> Ø140 over z 0..30. J7 + tool is an assumed envelope: Ø62 x 45 mm, then a Ø63 x 8 mm ISO-50 flange.

Each sweep moves one joint with the others held at the scenario pose. Angles below are absolute. "Touch" = the first
step with new overlap > 1 mm³ (step 1 deg, 0.5 mm pitch). "200" = the vcad default 200 mm³ interference threshold.

| joint | spec (2D) | 3D touch | 3D 200 mm³ | what hits | usable limit |
|---|---|---|---|---|---|
| shoulder down | -18 | **-18** | -19 | upper arm on the J1 puck (not the neck) | **-18** |
| shoulder up | +180 | +192 | +195 | upper arm on the saddle | **+180** (12 deg spare) |
| elbow flex | -130 | **-124** | -128 | forearm on the upper-arm cup (distal of J3) | **-124** |
| elbow extend | +70 | **+64** | +69 | forearm on the upper-arm cup (distal of J3) | **+64** |
| wrist flex | -110 | -114 | -116 | wrist on the forearm cup | **-110** (4 deg spare) |
| wrist extend | +76 | **+71** | +76 | wrist on the forearm cup | **+71** |

Scenario files (all `--joints j2_shoulder,j4_elbow,j6_wrist --step 1 --threshold 1 --resolution 0.5`):

| file | pose | result |
|---|---|---|
| `t2_kin_free.loon` | zero, no desk | the joint stops above |
| `t2_kin_up.loon` | J2 +90 (upper arm vertical), desk | elbow / wrist identical to free: the desk never limits them with the upper arm up |
| `t2_kin_roll90.loon` | J3 +90 (elbow bends sideways), desk | elbow / wrist identical to free (sanity check on the J3 split) |
| `t2_kin_folded.loon` | J2 +45, elbow -124, desk | shoulder can drop to +34 before the tool lands on the desk. **Wrist flex stops at -107**: the tool hits the upper arm |
| `t2_kin_tuck.loon` | J2 +90, elbow -124, desk | same: shoulder down to +34 (tool on desk), wrist -107 (tool on upper arm) |
| `t2_kin.loon` | zero, desk, spec limits | the straight arm meets the desk at shoulder -11 / elbow -22 (tool on desk). That is the workspace, not a joint stop |

Findings:
- **Shoulder holds the spec.** The -18 stop is the J1 puck, not the saddle neck. At -18 the 3D puck and the 2D
  neck happen to agree. Going up, the knob clears the saddle to +192.
- **Elbow is short by 6 deg each way: -124/+64, not -130/+70.** Both stops are the forearm against the upper-arm cup (rI 60 around the
  r 57 knob). It is not a 3D effect: the dense 2D sweep agrees. Getting -130/+70 back means trimming the cup (lip
  arc aT / aB, crease) and re-sweeping. Not done here.
- **Wrist extend is +71, not +76.** Flex keeps -110 with 4 deg spare. The dense 2D sweep says exactly -110; the 3D
  sections are rounded across the width, which buys the extra.
- **With the elbow folded, wrist flex drops to -107**, because the tool envelope meets the upper arm. That limit
  depends on the assumed J7/tool length.
- **On the desk at Z_SH 150,** a straight arm reaches the desk at shoulder -11. With the elbow folded, the shoulder
  can't go below +34. Treat the desk as a workspace plane in firmware, not as joint limits.
- Not covered: the rose torso. T2 has no flank mount defined; the full still carries lymb_v11 slim with J1 RS03.
  Also not covered: J1 / J3 / J5 / J7 roll stops (harness soft stops, V11_ENGINEERING) and internal actuator fit
  (below).

## Fit checks to make
- J3 RS03 (107 OD) at x 128: about 123 mm of depth there.
- J4 RS03 in the forearm knob: 114 x 88 mm.
- J5 RS02 (78.5) in the belly: 90 x 82 mm.
- J6 RS02 in the wrist knob: 80 x 78 mm. Very tight.
