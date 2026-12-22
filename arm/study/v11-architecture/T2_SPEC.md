# v11 lymb shell spec - T2 cup joints, lofted (Cam 2026-12-19: "that's the one. let's adapt the model")

Units: the mock's 1 unit = 100 mm. Side profiles live in `t2_profiles.js`; the loft method is described below. Every
figure here is modelled (massing). Cam picked the default crown, exponent 3.0.

## Architecture (locked)
- 7 DoF, H2 direction: J1 yaw RS04, J2 shoulder pitch RS04, J3 upper-arm roll RS03, J4 elbow RS03, J5 forearm roll
  RS02, J6 wrist pitch RS02, J7 tool roll (as v10). Every motor sits at its joint. Payload 1.68 kg, 9.21 kg (h2_slim.py).
- Mono shell, the whole arm black OR white. The only accent is the orange tool ring, plus the metal tool face.
- Pitch joints are T2 cups. The parent link ends in a cup (inner radius = knob + 3 mm gap) that wraps the child's round
  knob on the BACK side only: the cup arc runs 120 deg..180 deg about the joint axis, and the lip tapers to a tip over the
  last 28 mm. The inner (flexor) side is creased open. The child knob holds the joint motor. Locked angles
  (2026-12-22, option B): elbow cup 122..175 deg, wrist cup 122..185 deg (see Ranges).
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
| cups | elbow rI 60 (forearm knob 57), lip arc 175 -> 122 deg; wrist rI 42 (wrist knob 40), lip arc 185 -> 122 deg (locked option B, see Ranges) | | |

## Ranges (locked 2026-12-22, option B, 3D)
**Shoulder -18..+180, elbow -131/+72, wrist -110/+78.** These are 3D first-touch angles: the first 1 deg step
with more than 1 mm³ of new overlap, at 0.5 mm pitch. Model: `t2_arm.loon`. Check: `vcad check-joint-range`.

Cam picked option B: the two pitch cups trimmed from the js cup geometry, which still gives the profiles above.
- **Elbow cup (rI 60):** lip tip aT 115 -> 122 deg, crease end aB 185 -> 175 deg.
- **Wrist cup (rI 42):** lip tip aT 115 -> 122 deg, crease unchanged.

At the centre plane the trimmed outline is the js cup polygon with those angles. The trim is a prism through Y, so
the rest of each section is untouched.

| joint | locked (touch) | 200 mm³ interference | what stops it |
|---|---|---|---|
| shoulder down | **-18** | -19 | upper arm on the J1 puck (not the saddle neck) |
| shoulder up | **+180** | +180 | free to the limit; the knob touches the saddle at +192 |
| elbow flex | **-131** | -132 | forearm on the upper-arm cup (distal of J3) |
| elbow extend | **+72** | +76 | forearm on the upper-arm cup lip |
| wrist flex | **-110** | -116 | the wrist touches the forearm cup at -114, so -110 holds 4 deg spare |
| wrist extend | **+78** | +82 | wrist on the forearm cup lip |

### Tradeoffs of the trim (accepted with B)
- **Cup wrap:** the elbow cup covers 17 deg less of the forearm knob (lip arc 70 -> 53 deg). The wrist cup covers
  7 deg less (70 -> 63 deg).
- **Stiffness at the crease end:** the elbow section depth at the crease end (x 240) drops from 67.4 to 57.0 mm
  (-15 %). That is about 28 % lower bending stiffness for a constant-wall shell (I ~ d²), or 39 % lower if solid
  (I ~ d³). The cups are skin and joint loads go through the actuator bearings, so this is shell stiffness and how
  well the shell hides the knob, not the arm's load path.
- **Folded-elbow wrist flex is limited to -85.** At the elbow stop (-130), the guessed tool envelope (Ø62 x 45 mm
  J7 body + Ø63 x 8 mm flange) hits the upper arm at wrist -85. The untrimmed A allowed -107 at its own -124 stop.
  This number moves with the real tool length.
- **Material:** 17.0 cm³ off the elbow cup (3.4 % of the cup end) and 1.5 cm³ off the wrist cup (0.8 %). The
  lip tips end up thicker: elbow 7.6 -> 11.1 mm, wrist 1.9 -> 4.3 mm.

### Scenarios (`--joints j2_shoulder,j4_elbow,j6_wrist --step 1 --threshold 1 --resolution 0.5`)
Each sweep moves one joint with the others held at the scenario pose. The angles below are absolute.

| file | pose | result |
|---|---|---|
| `t2_kin_free.loon` | zero, no desk | the locked stops above |
| `t2_kin_up.loon` | J2 +90 (upper arm vertical), desk | elbow / wrist the same as free (elbow extend +71): the desk never limits them with the upper arm up |
| `t2_kin_roll90.loon` | J3 +90 (elbow bends sideways), desk | elbow / wrist the same as free (sanity check on the J3 split) |
| `t2_kin_folded.loon` | J2 +45, elbow -130, desk | the shoulder can drop to +35 before the tool lands on the desk; wrist flex -85 (tool on upper arm) |
| `t2_kin_tuck.loon` | J2 +90, elbow -130, desk | same: shoulder down to +35 (tool on desk), wrist flex -85 |
| `t2_kin.loon` | zero, desk, locked limits | the straight arm reaches the desk at shoulder -11 / elbow -22 (tool on desk). That is the workspace, not a joint stop |
| `t2_kin_a_free.loon` | option A, zero, no desk | the record: elbow -124/+65, wrist -110 (-114)/+71 |

Base assumptions (not in this spec): desk top z 0, J2 axis z 150 (v11 desk Z_SH), saddle + neck 100 mm wide, J1
puck Ø130 over z 30..64, tulip foot Ø190 -> Ø140 over z 0..30. J7 + tool is an assumed envelope (above). The desk
is a workspace plane for firmware, not a joint limit.

Not covered: the rose torso (T2 has no flank mount defined; the full still carries lymb_v11 slim with J1 RS03),
J1 / J3 / J5 / J7 roll stops (harness soft stops, V11_ENGINEERING), and internal actuator fit (below).

### History: how the ranges got here
- **2D (`node t2_profiles.js`):** shoulder -18..+180, elbow -130/+70, wrist -110/+76. This was optimistic. The js
  sweep only tests every other polygon vertex at 2 deg steps, so it misses shallow edge crossings. A dense re-run
  of the same profiles (0.5 mm edge sampling, 0.5 deg steps) gives elbow -124/+64 and wrist -110/+70.
- **Option A** (untrimmed js cups, in 3D): elbow -124/+64, wrist -110/+71. This agrees with the dense 2D sweep.
  A is kept as `t2-assembly-a` in `t2_arm.loon` and as the `renders/t2-A-*` comparison record.
- **Option B** (trimmed, locked): the dense 2D sweep picked the angles. Each deg of lip tip buys 1 deg of
  extension, and aB 175 frees elbow flex. 3D confirmed them, above.

### Renders (`renders/`, vcad photoreal, `--camera 90,0` = side view from +Y)
Pose views have the upper arm vertical (J2 +90) and no desk. A is at its own stops, B at the spec stops.
- `t2-{A,B}-elbow-flex.png` (A -124, B -130), `t2-{A,B}-elbow-ext.png` (A +64, B +70)
- `t2-{A,B}-wrist-flex.png` (-110 both), `t2-{A,B}-wrist-ext.png` (A +71, B +76)
- `t2-{A,B}-{elbow,wrist}-cup.png`: centre-plane section close-ups. The cup is dark, the child knob is light grey,
  and the material B removes is orange. In the B wrist close-up, most of the orange is a sub-mm loft-facet sliver
  along the inner arc; the tip trim is the small block at the top.

Scenes are `t2_view_*.loon` and `t2_cupview.loon`. Under `--photoreal`, vcad ignores `--azimuth` / `--elevation` /
`--distance` (the output is byte-identical to the default view). Only `--camera az,el` and `--preset` take effect,
and framing is always auto-fit, so the close-ups are scenes that contain only the cup. Reported to vcad. (The "loft
boolean bugs" reported with it were operand order: vcad loon booleans put the subject last, `[difference a b]` = b - a.)

## Fit checks to make
- J3 RS03 (107 OD) at x 128: about 123 mm of depth there.
- J4 RS03 in the forearm knob: 114 x 88 mm.
- J5 RS02 (78.5) in the belly: 90 x 82 mm.
- J6 RS02 in the wrist knob: 80 x 78 mm. Very tight.
