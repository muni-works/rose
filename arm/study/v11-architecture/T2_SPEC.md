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
Shoulder -18..+180, elbow -130/+70, wrist -110/+76. Not yet checked in 3D or against the base.

## Fit checks to make
- J3 RS03 (107 OD) at x 128: about 123 mm of depth there.
- J4 RS03 in the forearm knob: 114 x 88 mm.
- J5 RS02 (78.5) in the belly: 90 x 82 mm.
- J6 RS02 in the wrist knob: 80 x 78 mm. Very tight.
