# skul v2 around nogn: where the board sits and where each port lands (2026-12-17; edges accepted by nogn into its SPEC.md)

The nogn spec is locked: rose `claude/nerv-review` @ a74fc51, `electronics/nogn/SPEC.md`. The shell is node v1.21 (`node_print.py`).
Head frame: x forward (face glass at x 56), y left (+), z up from the foot.
Interior numbers come from slices and rays on `fab/node/node-{rear,face}.stl`, ±2 mm.

## Interior envelope (inside the 2 mm wall)

| z | x (back → face inner) | y |
|---|---|---|
| 10 | −25 … 52 (the desk-lean flat cuts the back) | ±45 |
| 20 | −49 … 54 | ±50 |
| 30 | −54 … 54 | ±55 |
| 40–45 | −53 … 54 (the old power-board pad: −53) | ±58 |
| 60–110 | −63 … 54 | ±59 |
| 120 | −59 … | ±56; the XVF3800 sits under the crown from z 113 |

Things already in the shell:
- Display: behind the face for z 37–126, back face at x ≈ 41.5 (an 84 × 84 square module today; see Display below).
- Eyes: chin windows at y ±30, z 28.5.
- Ears/speakers: side walls at x ≈ −6, z ≈ 66–84.
- Neck dock: on the lean flat, centre x −16, y 0, 4 × M3.
- Crown: the XVF3800, Ø100 at z 120.

## nogn placement

**Vertical, in the head's mid-plane (y = 0).** That matches the spec's edge names (right edge = face, left = back, top, bottom). The module side faces +y, and the board's back face sits at y 0.
- Board (u right, v down from top-left) → head: **x = −52 + u, z = 96 − v.** The board spans x −52 … 33 and z 40 … 96.
- Holes: (3.5, 3.5) → (−48.5, 92.5); (81.5, 3.5) → (29.5, 92.5); (3.5, 52.5) → (−48.5, 43.5); (81.5, 52.5) → (29.5, 43.5).
- Mount: a printed keel at y −10 … −8 rises from the floor and back wall, with 4 bosses and M3 standoffs **7 mm** long to the board's back face.
- **Back-side parts (M.2, AX210, deserializer): ≤ 6 mm** (y 0 … −6).
- Module side: SO-DIMM + module + thermal plate + fan should reach **≤ y +26**. Module footprint: x −45 … 25, z 45.5 … 90.5.
- **8 mm** free in front of the right edge (x 33 → display back 41.5).
- **About 1 mm** at the back-bottom corner (x −52 vs wall −53 at z 40).

## Edges: where each port lands

| port (spec edge) | lands at | ask |
|---|---|---|
| RJ45 (bottom) | **u = 36** → x −16: straight down a printed tube to the **neck dock centre**, floor ≈ z 5, so a ~35 mm tube | the jack must face down (-z). One cable from the neck. On a desk, power comes from USB-C or the battery (no plug room under the lean flat) |
| 2 × HFM eye jacks + IMU (right) | **move to the bottom edge, u 70–82, facing down** | the right edge has only 8 mm before the display; an HFM plug plus coax bend needs ~30. Coax runs forward and down to the chin eyes at z ≤ 44 |
| DP/HDMI out (right) | right edge, high (v 5–20), but **side-entry (+y) or FPC/right-angle**, not a straight plug | same 8 mm |
| privacy LED (right) | right edge, lowest point (v ≈ 52, z 44) | a printed light pipe (~25 mm forward, 15 down) to a Ø2 window in the chin centre, between the eyes |
| USB-C dev + recovery/reset pinholes (left) | **v 40–54 (z 42–56)**, where the back wall is closest (x −53) | the wall face is 1–3 mm from the receptacle; the shell gets a local boss so the plug reaches. Pinholes beside it |
| fan header (top) | anywhere | fan on the thermal plate, blowing +y: in through the back grille, out a new +y side vent (x −40 … 20, z 50 … 90) |
| ambient light sensor (top) | **no window possible**: the crown is covered by the XVF3800 | drop it and use camera exposure, or put it at the top-front corner (u ≥ 78) with a ~40 mm pipe to the brow (z ~130) |

## The rest

- **Pack** (3S1P P50B, 72 × 66 × 22): it can't stay flat over the dock, because the RJ45 tube goes there. Stand it on edge on the board's back side: **x −45 … 27, y −43 … −21, z 46 … 112**, clear of the −y eye (z ≤ 44) and 3 mm from the −y ear speaker (check). Leads (XT30 + JST-GH 6) reach the board's back face.
  - The centre of mass shifts ~−9 mm in y and goes up; flag it for neck sizing.
- **Eyes**: 2 × e-con AR0234 GMSL2. I've reserved **32 × 32 × 40** each at y ±30, x 14 … 54, z 12 … 44 (needs e-con's drawing). The sliders and Ø11 windows stay.
- **Display**: a 4" round 720 × 720 is about Ø102 active plus the bezel. The flat face is only 96 wide × 98 tall, so **the round module doesn't fit the current face**. This is the biggest shell change: a round bezel, the face widened, or a smaller round panel. Needs the VIEWE/FanyiTek drawing.
- **Wi-Fi**: 2 flex antennas inside the upper side walls, y ±55, z 95–110, away from the pack and board. U.FL leads ≤ 150 mm.
- **Touch pads**: copper on the inside of the upper sides/brow, to the touch-pad header.
- **Speakers**: the ears stay where they are. Leads ~100 mm to the amp connectors.
- **Mic array**: stays in the crown. USB from the hub.

## Next (skul side)

Once nogn confirms or moves these, rebuild the rear shell around them:
- the keel and its bosses
- the RJ45 tube through the dock
- the USB-C boss
- the +y vent
- the pack cradle
- the LED pipe
- a round face once the display is chosen

Then print 2.

## Display pick (Cam delegated, 2026-12-17)

**Waveshare 3.4inch 800x800 LCD (SKU 27478)**: HDMI round touch, IPS.
- Display area 87.6 × 87.6 (Ø87.6 round).
- 10-point capacitive touch on USB Type-C.
- 5 V Type-C power, 1.5 W.
- 115 × 115 × 17 mm overall (wiki).
- $83.99 at q1; $81.27 at 50–99 (waveshare.com, 2026-12-17).

Why: the 4" 720 × 720 round (SKU 27486, $89.99, out of stock) is larger again. The 3.4" active circle (Ø87.6) is close to the old 84 square, so the face keeps its proportions.

**Open, blocks the face:** the 115 × 115 outline is a bounding box, and the drawing is image-only. If the round glass or back board is really 115 wide, it can't fit inside the head's ±61.6 outer width with a wall. Then the head widens ~20 mm, or the glass is mounted proud as a bezel ring. Next: read the outline image off the wiki.

Its 17 mm depth puts the module's back at x ≈ 39, which leaves about 6 mm in front of nogn's right edge.

## nogn heights update (nogn 2f6d07a, 2026-12-17)

nogn now uses the tall SO-DIMM 260 socket (Cam approved), and its back side has parts taller than the 6 mm limit. skul v2 takes these changes:

- **Module side:** the allowance grows from y +26 to **y +30**. That still leaves about 29 mm to the inner wall (about y +59).
- **Back side:** the 6 mm limit is dropped. The keel moves to y −17 … −15 and the standoffs grow to **15 mm**, which clears RJ45 J800 (13.6), the HFM jacks J810/J811 (12.75), J12 XT30 (8), L1 (7) and the M.2 cards on 4.2 mm sockets. The keel stays a solid plate.
- **Pack:** the pack sits at y −43 … −21, which leaves 4 mm of air behind the keel. hart's smart-pack board fits in that bay only if the pack plus board stays at y ≤ −19; hart is checking that separately.
- **Bottom edge:**
  - J800 hangs about 2 mm past the board edge. It opens downward to the dock RJ45 tube at u 34–51, so the tube is widened to suit.
  - The HFM plugs leave downward at u 56–78, so the chin needs a slot for the eye cables there.
- **Ports stay where they were:** J11 USB-C on the left edge at v 37–47, and HDMI side-entry on the right edge at v 15–34.

## nogn port moves (nogn 8d3582f, 2026-12-17)

These supersede the matching items above. Coordinates are board u/v, with v measured down from the top.

**Bottom edge (back side):**
- J800 RJ45: centred at u 40.6, body u 32–49.2. The dock RJ45 tube is centred on u 40.6.
- J810/J811 camera (HFM) jacks: centred at u 55.0 and 65.8. The chin slot is at **u 49.7–71.3**.
- J12 pack XT30, rev C: centred at u 20.5, body u 14–27. It now carries charge-in and HDQ, so the bay needs **one lead only**.

**Left edge:**
- J11 USB-C: centred at v 36, so the USB-C boss moves up.
- J21 speakers GH-4 (front side): v 41.6–48, cable exits sideways.

**Right edge:**
- J34 HDMI: centred at v 25.5.
- J20 mic GH-4 (back side): v 37.8–44.2.
- J700 display GH-6 (front side): v 41.8–48.2, cable exits sideways. One 6-wire lead to the display carries 5 V power plus USB touch.
- Right-edge air is 8 mm. The GH leads need to bend inside it, so I'll check that once the display is drawn.

**Module:** M2.5 standoffs at about (10.7, 52.0) and (74.3, 51.7). The module side still gets the +30 allowance until the tall-socket part is picked.

**M.2 cards:** they hang from the top edge down to v ≈ 41.5 and stand about 5 mm proud. The 15 mm back standoffs already clear them.

## Head pack bay: smart pack (hart b4b029b, rev B/C)

**Bay is (b), 72 × 66 × 26** with the board over the cells, at x −45…27, y −47…−21, z 46…112.
- The extra 4 mm of thickness goes outward, toward −y. That leaves ~12 mm to the inner wall at y ≈ −59 and 4 mm of air behind the keel.
- (a), 94 long on the end, doesn't fit along x. The back inner wall is at about x −59, and the display back is at x ≈ 39. That's 98 mm in all, so (a) would leave ≤ 4 mm at either end, with no room for the lead or the cradle walls.
- One XT30PW lead runs to nogn J12 at u 20.5, on the bottom edge.

## Audit: what the v1.21 model has vs what v2 uses (2026-12-18)

The renders draw the v1.21 shell, and that shell carries v1's own glass and face graphic. The exploded view therefore showed two displays: v1's square glass on the face plate, plus the new round module. Part by part:

| v1.21 model (node.loon / fab/node) | v2 | Status |
|---|---|---|
| node-rear.stl, node-face.stl (shell) | v2 shell | **not built**: waiting on the display outline, e-con eye drawing and the chuk floor |
| node-glass + node-face (84 sq glass, eye graphic) | round glass of the Waveshare 3.4" | v1 glass dropped from the exploded view |
| node-display (84 × 84 × 11.5) | Waveshare 3.4" round, 17 deep | modelled from spec (skul_parts.py) |
| node-dk-board / -io / -stack (P3768 devkit) | nogn + Orin on the tall SO-DIMM | real: KiCad VRML |
| node-battery (70 × 66 × 22 on the floor) | smart pack, bay (b) 72 × 66 × 26 on edge | modelled from hart rev C |
| node-power + node-usb-c (PD/charger board) | gone: charger in the pack, USB-C is nogn J11 | — |
| node-stereo-board + lenses (IMX219-83) | 2× e-con AR0234 GMSL2 on HFM | **not modelled**: drawing pending |
| node-xvf-* (XVF3800 Ø100 ring, top) | mic array on nogn J20 (GH-4) | kept as is; not in the renders yet |
| node-speakers (2× Ø28) | same, on nogn J21 | kept; not in the renders yet |
| dock RJ45 tube, PoE | **gone**: chuk neck (below) | — |
| node-puck (desk) | desk chuk dock (below) | to design |

## Neck: chuk (nogn cf3d90e, Cam 2026-12-18)

The head now mounts on chuk, the lymb tool changer, as a tool. This replaces the RJ45/PoE dock.

- **Floor:** a chuk **tool plate** takes the place of the RJ45 tube. It is the gen_chuk.py tool half: Ø ~58.6 over the lugs (r 26–28.8), 2 datum bores at r 21, and a contact-pad strip at r 18–24 centred on 180°. The 180° side faces −x, toward the back.
  - A small contact PCB sits on the pad strip.
  - One GH-10 lead runs from it to nogn J800 at u 40.6 on the bottom edge (mouth out the bottom).
  - The lead carries 48V×2, GND×2, CANH/L, EN (mate-last), ESTOP and T1_P/N.
- **Power:** the head wakes when 48 V appears. A TPS26631 eFuse is gated by EN, and the pack charges from it through nogn. USB-C J11 still charges the pack on its own.
- **Desk use:** the puck becomes a fixed chuk arm-half: bayonet ring, pogo block, a 48 V supply in, and CAN/T1 terminated or brought out to USB. The same head then drops onto a rose arm or neck unchanged.
- **Dropped:** the RJ45 tube, its bottom-edge keep-out and PoE. The J800 courtyard is now a GH-10, so the back-side height there falls from 13.6 to about 4.3; the 15 mm standoffs stay for the HFM jacks.
- **Open:** the chuk plate is Ø58.6, while the head floor is about 80 × 88. Where does the plate sit under the head's centre of mass (x ≈ −5)? And does the bayonet's twist-to-lock suit a head?

## Face: concept 1, smoked mask (Cam picked, 2026-12-18)

- **Look.** One dark front wraps from the brow over to the cheek returns (x ≥ 46, z 12–141). Behind it is the 4" square panel. The eyes sit on the camera baseline at y ±28 and z 86, so where it looks is where it sees.
- **Renders.** `desk/skul_on_mini.sh` mounts it on the rose mini, and `desk/split_mask.py` splits the mask region out of the shell.

**Manufacturing (beta, and later at volume):**
- **The front glass stays flat.** It's a laser-cut, 2D, 2 mm cover in tinted PMMA or PC, or 0.7 mm chemically strengthened glass at volume. A flat cover keeps the eyes free of optical distortion and needs no mould.
- **The wrap is in the shell, not the glass.** The brow and cheek returns are part of the printed shell (MJF PA12, or SLA for the gloss). They're finished gloss black to match the glass, with a 0.3 mm shadow-gap where they meet. A double-curved one-piece glass would need an injection tool (roughly $8–20k) plus hard-coat. That's a volume move, not beta.
- **Dead-front ink on the back of the glass (standard cover-glass practice):**
  - black opaque ink everywhere;
  - a ~25%-transmission window over the active area of the panel;
  - two clear camera holes with AR coat, hidden by a small dark ring;
  - a 1 mm clear dot for the ALS.
  Every off-the-shelf phone cover-glass vendor can screen this.
- **Cameras sit behind the glass** in the clear holes, with the lens pressed to the glass through a foam gasket so no stray light leaks in from the panel.
- **The lids** (privacy shutters) run behind the glass in a printed track. A future pass can make them visible through the mask as eyelids.
- **Neck.** The chuk tool plate (Ø58.6, aluminium, machined or MIM at volume) is captured in the floor with 4 M3 screws into heat-set inserts. It sits in a 1 mm recess so the head rests on the neck rather than bolting to it.

## nogn 8128629 (2026-12-18): cable routes

- **Neck.** J800 is a GH-10 on the back side at (40.6, 52.5), with its mouth out the bottom edge. A short GH-10 harness drops straight down to the chuk contact plate in the floor. A 6 mm-wide channel runs in the keel; no cut-out is needed.
- **Eyes.**
  - The eye connectors are now two vertical U.FL-class micro-coax sockets near the top edge (u ≈ 43, v 3–8, back side).
  - Two Ø1.1 coax cables run up over the board's top edge, then forward under the crown to the eye boards behind the glass at z 86. That's about 90 mm each, clipped to the keel.
  - The HFM chin slot is dropped.
- **Back side.** The DP83TC812 and LAN7801 are under 1 mm and need nothing from the shell.
- **Unchanged.** The pack lead to J12 at u 19, USB-C, the right edge and the 85 × 56 outline.

## Glassless face options (Cam: no front glass for now, 2026-12-18)

These combine options 1, 3 and 5. Render: `desk/face_noglass.sh` → `renders/face-noglass.png`. No cover glass in any of them: each display brings its own glass and sits in a printed bezel.

| | Face | Cameras | Parts | Manufacturing risk |
|---|---|---|---|---|
| A | bare 4" panel, its own glass flush in a pocket (v1.21) | two lenses in the brow strip above the panel | panel + HDMI | low: the panel's glass is the face; the gaze is ~40 mm above the drawn eyes |
| B | two 1.43" round AMOLED eye modules (own glass, ~$15 each, SPI/QSPI) in printed sockets under a brow ridge | small lenses in the brow, just above each eye (gaze off by ~28 mm) | 2 round modules | low: off-the-shelf modules, the bezel is printed |
| C | none; the camera lenses *are* the eyes, in sockets with a light-pipe ring (RGB LEDs behind) that shapes blink and squint | in the eyes (honest gaze) | 2 rings, ~12 LEDs | lowest: no display at all |
| D | round eye screens with the camera looking out through the pupil | in the pupils (honest gaze) | 2 round displays **with a centre hole** | high: needs a holed or custom display (automotive-style); a stretch for beta |

The bezel and brow are part of the printed shell (MJF/SLA). Socket rings can be printed, or turned aluminium for the premium look.

## Screenless, "it's all in the eyes" (Cam: NEO face, cute like K1, eyes up, 2026-12-18)

The screen is dropped. The face is smooth; the eyes are two glossy dark domes with the cameras behind them (honest gaze), raised to z ≈ 100. Render: `desk/face_eyes.sh` → `renders/face-eyes.png`.
- **1 NEO:** Ø28 domes at y ±24, z 102.
- **2 K1-cute:** Ø38 domes at y ±27, z 98, each with a catch-light ring.
- **3 Biomimetic:** Ø26 domes in matte orbits (Ø35) under a soft brow.

**Manufacturing:**
- **Eye domes:** a tinted PC/PMMA hemisphere about 3–4.5 mm tall. Off-the-shelf "dome camera bubbles" and CCTV smoked domes exist in these sizes, or SLA clear + dye + clear coat for beta. An injection tool for a small dome is cheap, about $2–4k.
- **Camera seal:** the camera sits at the dome's centre. An internal light baffle (a printed tube to the dome) stops reflections.
- **Face:** the window is filled, so the face is one printed part (MJF PA12, dyed + vapour-smoothed) with no glass at all.
- **Expression, optional:** an addressable LED ring behind each dome (IS31FL3741) for blink, catch-light and gaze glow. The light shows through the tint, dark when off.
- **Pan/tilt:** move rose's neck pan/tilt into skul's puck. Then the desk head can look at you, and on the body the neck actuators do the same job. Open: two RS00s in the puck versus small servos for the desk only.

## Direction locked: recessed lens eyes, NEO / K1 (Cam 2026-12-18)

- **No screen, no glass.** The face is one smooth printed surface. The cameras *are* the eyes: two small lenses set slightly back in the face, like human eye sockets. The recess protects the lenses and gives an honest gaze.
- **Mock:** `desk/face_v2.py` + `desk/skul_v2_face.sh`.
  - Eyes at y ±25, z 90.
  - Each socket is Ø17 at the face, 45° down to Ø13, 2.5 mm deep.
  - A Ø13 dark bezel ring holds a domed lens that sits 1.5 mm below the face.
- **Removed from v2:**
  - the 4" panel, its pocket and window, and the HDMI/display lead (nogn J700, J34 can go);
  - the chin camera windows and the IMX219 stereo board;
  - the chin shutter tracks and sliders.
- **Privacy:** the shutter moves to the eyes, as small eyelid sliders behind the face that cover each lens. That's the eyelid idea, and it's still a hardware guarantee.
- **Cameras:** e-con AR0234 boards sit right behind the sockets at z 90. Their coax runs from nogn's top edge, the shortest it's been.
- **Expression budget:** no face display. It comes from the neck (pan/tilt), the eyelids, a status light and the voice.
- **Open:**
  - Do the 2 RS00 pan/tilt move into the desk puck?
  - Does the face's chin grille stay as the speaker port?
  - Fabric face (NEO) or printed soft-touch?

## Form studies (2026-12-18)

Three silhouettes, all with the v2 eyes. They're solid exteriors at about 124 W × 126–134 D × 140–156 H. Generator: `desk/form_studies.py`; renders: `desk/form_render.sh` → `renders/form-studies.png` (desk and mini).

| | Form | Reads as | Manufacturing |
|---|---|---|---|
| 1 | **Egg** (NEO): one ellipsoid with a flat oval face and a flat foot | calm, friendly, very "NEO"; slightly alien on the body | **Easiest.** Split front/back at the face's tangent plane; every surface drafts off that line. Two parts: a printed or later moulded crown, and a face plate. The flat face takes the eyes and fabric well. |
| 2 | **Pod** (K1): a rounded box, r 26, with a recessed face pad | cute, toy-like, robust; holds internals best (square-ish volume) | **Easy.** Two halves split at the pad edge, with ≥ 1° draft on the sides. The pad can be a separate insert, in fabric, soft-touch or a contrast colour. It is the best volume fit for nogn, the pack and the speakers. |
| 3 | **Skull**: cranium + narrower face + jaw hulled, occiput swelling back | the most biomimetic; on the body it reads as a head, on the desk as an odd egg | **Hardest.** The occiput undercuts the neck, so it needs three parts or side-action moulds. The face is narrower than the internals want (nogn at 85 × 56 plus the pack). |

## Egg chosen (Cam 2026-12-18)

The egg is resized so the parts fit: an ellipsoid with radii 66 × 63 × 82, centred at (2, 0, 74). Flat oval face at x 48, flat foot at z 0. Overall 126 W × 112 D × 156 H, wall 2.5. `desk/egg.py` builds it; `desk/egg_render.sh` renders the desk, front, exploded and mini views.

**Fit,** checked with manifold against the interior:
- nogn, vertical: x −52…33, z 46…102. About 0 mm³ protrudes.
- Pack (b): x −42…30, y −45…−19, z 42…108. About 0.8 cm³ pokes into the shell at the occiput. Fix by trimming a cell end or growing the back 2 mm.
- Eye cameras: 20 deep behind each eye.

**Split:** a vertical plane at x 18. That gives a face cap (the flat face plus about 30 mm of wrap) and a crown. Both pull straight off the plane with no undercuts. Two prints now; two simple tools later.

**Seam:** about 2 mm, hidden as a deliberate reveal line around the face, like NEO's fabric mask edge. The face cap can be a different finish (fabric, soft-touch or colour) at no extra tooling.

**Foot:** a Ø60 × 3.5 recess for the chuk tool plate, centred at x 4.

**Not modelled yet:** bosses and screws at the seam, the speaker grille (moves to the crown sides or under the chin), mic holes, eyelid shutters, and cable routing.

## Egg v0 test-print detail (2026-12-18), `desk/fab/egg/`

All three parts are watertight single bodies: `egg-face.stl` (65.8 cm³), `egg-crown.stl` (88.0 cm³) and `egg-lids.stl` (2 × 0.4 cm³).

**Back:** grown 2 mm (radii 67 × 63 × 82, centred x 1), which clears the pack's interference.

**Seam:**
- The face cap carries a 1.2 × 4 tongue that runs into a 0.2-clearance groove in the crown.
- A 1.0 × 0.8 reveal on the outside makes the parting line read as a deliberate edge.

**Retention:**
- Two brow snap hooks on the cap go into crown windows.
- One M2.5 screw comes up from the foot into a chin boss with a heat-set insert.
- The screw is hidden under the puck/chuk.

**nogn:** two Ø6 floor posts at x −48 and 29, y −12, with M2.5 inserts at the top (z 46). Prototype only; a proper keel comes later.

**Speakers:** a Ø36 hex dot field (Ø1.4 holes) on each crown side at x −10, z 82, for two 28 mm drivers.

**Mics:** four Ø1.0 holes in a 40 mm square on top of the crown.

**Privacy eyelids:**
- Behind each eye is a track with a 1.8 × 14 × 16 lid that drops over the lens.
- The lever and linkage out the back are not modelled yet.

**Printing:**
- **Face cap:** face-down.
- **Crown:** seam-face-down, no supports except the hook windows.
- **Material:** MJF PA12 dyed black, or SLA tough resin for a quick check.

**Not checked:** the speaker and mic hole sizes against real drivers, and the eyelid travel versus the camera FOV.

## Lymb design language applied (from shop, rose 504b8b7, 2026-12-18)

Lymb rules: plain round forms, hidden parting lines (0.5 × 45° hairline where one has to show), no visible fasteners, no perforations, metal only where it does work, one muni-orange #ff6a00 ring at the tool end, and two colourways (all-black, or white with black joints).

Applied to skul in `desk/egg_lymb.py`, rendered by `desk/egg_lymb.sh` → `renders/egg-lymb.png`:
- The face edge is a 0.5 hairline, with no reveal groove.
- The cap/crown split moves to a hidden lap underneath. TODO in `egg.py`.
- An anodized collar with one orange ring at the neck, which is skul's J7.
- Speaker and mic holes leave the face and sides. Sound fires down or back through the foot and puck, honouring lymb's no-perforation rule.
- Three variants:
  - **A:** black.
  - **B:** white with black lenses.
  - **C:** black with a 22 × 2.2 mouth slot (speaker port and talk light). The slot is the one deliberate perforation.

## Holes back + two colourways (Cam 2026-12-18)

The print egg (`desk/fab/egg/`) now has:
- **Holes:** the side speaker fields and four top mic holes are back. A new 22 × 2.2 mouth slot (speaker port and talk light) is cut through the face cap, with a closed chamber boss behind it for a light pipe and acoustic seal.
- **Lymb hairlines:** the face edge has a 0.5 chamfer, and the seam reveal is reduced to 0.5 × 0.5.

**Colourways,** matching the product line (`desk/egg_cmf.sh` → `renders/egg-cmf.png`):
- all-black: PA12 dyed black;
- white with black joints: PA12 natural or white, painted or dyed. Lens bezels and the neck collar stay black anodized.

**TODO:** the orange neck ring is buried in the puck on the desk. It needs a visible neck collar between the egg and the puck or chuk.

- **Mouth as holes (Cam, 2026-12-18):** the slot is replaced by 13 Ø1.4 holes in two staggered rows, 18 mm wide at z 55–57, matching the speaker dot language. The chamber boss behind it stays.

## Desk stance + where the neck lives (2026-12-18)

**Decision proposed: the neck is its own module.** It is neither skul nor rose.
- rose's mini already has a 2-DoF neck (`rs00-headyaw` + `rs00-headpitch`).
- If skul carried its own pan/tilt, rose would end up with four neck joints, or skul would need two builds.
- So skul stays a passive head with a chuk plate in its foot.
- The 2-DoF neck (yaw RS00 + pitch RS00, chuk female on top, orange ring) is one unit. It bolts to rose's torso or to a weighted desk foot.
- Same head, same neck, same interface: buy skul + desk neck now, and move both onto rose later.

**Mock:** `desk/desk_neck.sh` → `renders/desk-neck.png`.
- **Foot:** Ø104 × 18, with a steel slug for weight. Pitch axis at z 74; head top at about 258.
- **Views:** black, white, pitched up 14° looking at you, and the back.

**Power: the pigtail is replaced by a USB-C receptacle on the foot's back.**
- Use USB PD 3.1 EPR (48 V / 5 A, 240 W), matching the head's 48 V wake rail.
- On standard 20 V PD, a boost to 48 V in the foot is needed. TBD with nogn/torc.
- USB 2/3 data through the same port reaches the Orin, for setup and debugging.
- The chuk carries 48 V + CAN from the foot up through the neck to the head.

**Still to resolve:**
- pitch range versus the egg clearing the yoke (about ±25° now);
- tip-over with the head at full pitch: about a 104 mm foot against a ~0.6 kg head at ~180 mm. Check it.
- the yoke and drums are blocky placeholders. They need lymb-style round drums.

**Fix:** the nogn floor posts are now clipped inside the shell; they were poking out the back.

## Neck flipped: pan lives in skul (Cam 2026-12-18), supersedes "neck is its own module"

- **Pan:** skul carries its own yaw RS00 (Ø57 × 51), standing on the floor at x 4. Its output flange drops through a Ø59 floor opening to the chuk, so the whole egg pans on it, on the desk and on rose alike.
- **Tilt:** stays below, in the stand on the desk and in rose's neck on the body. rose drops `rs00-headyaw` and keeps `rs00-headpitch`.
- **Result:** one fewer actuator in the system, and skul alone can look around a room. The stand is just a foot plus a pitch joint.
- **Fit:** nogn rises 12 mm (board z 58…114; posts now at x −48 and 33) and the pack rises to z 54. Clashes with the yaw drum are 0. The pack still pokes about 0.25 cm³ through the shell at the occiput; trim it at the next pass.
- **USB-C:** now on the egg's back, just below the occipital curve (z 34), as a 9.2 × 3.4 receptacle slot with an internal boss. It powers skul directly with USB PD; the stand takes 48 V + CAN back down through the chuk. The foot's USB-C is removed.
- **Mock:** `desk/desk_neck.sh` → `renders/desk-neck.png`.
- **Open:**
  - cable wrap through the yaw (slip ring vs a ±200° stop);
  - yaw RS00 heat in a closed printed shell;
  - USB PD at 48 V EPR versus a boost on 20 V.

## Short tilt module with a chuk at each end (Cam 2026-12-18)

The pedestal is now a short **tilt module**, 48 mm tall (z 10…58), down from 102:
- a bottom chuk plate;
- two cheeks;
- the pitch RS00 (axis y) at z 34;
- a top chuk.

**Desk vs rose:**
- On the desk it clicks onto a Ø104 × 10 weighted foot with a chuk receiver.
- On rose it hot-swaps onto the body's neck chuk, replacing `rs00-headpitch`.
- skul pans internally, so rose's neck needs no actuator of its own and becomes a bare chuk.

The orange ring stays at the top chuk, the tool end, and is the only one. The whole stack is about 214 mm tall. Mock: `desk/desk_neck.sh` → `renders/desk-neck.png` (black, white, pitched −18°, exploded).

**Open:**
- 48 V, CAN and USB data pass through two chuks plus the yaw, so pin the chuk count and current.
- Whether the bottom chuk is the same gender as rose's neck.
- Pitch stops: the egg's back clears the cheeks to about −20°/+30°.

## Tilt module shaped in lymb language (2026-12-18), `desk/tilt_module.py`

The module is a soft turned drum on a short flared neck, with a saddle yoke on top.
- **Drum:** Ø59 × 56, with 2 mm soft edges. It is the pitch RS00, axis y, at z 47. Its end faces are 0.8 mm recessed, holding anodized cap discs, which are the RS00 outputs.
- **Neck:** the drum sits on a flared neck rising from the bottom chuk plate (Ø62).
- **Yoke:** a saddle hangs on the caps through two Ø34 ears. It wraps over the drum, cleared Ø61 so it can pitch, and carries the top chuk (z 80…84) with the orange ring.
- **Fasteners:** none visible; the ears fix to the RS00 output screws under the caps.
- **Height:** the earlier blocky mock was too short; a real RS00 is Ø57. The module is now 74 mm (z 10…84) and the stack about 240 mm. A smaller pitch motor (RS-class Ø45) would save about 12 mm.
- **Render:** `desk/desk_neck.sh` → `renders/desk-neck.png` (black, white, pitched −20°, exploded).
- **Open:** the yoke ears are 4 mm thick printed. They should be aluminium or ribbed PA12 for head torque; check against skul's ~0.7 kg at ~90 mm.

## Tilt motor = RobStride EduLite 05; proportion on rose (2026-12-18)

**EduLite 05:**
- 46 × 46 × 44 mm, 242 g, 9:1 reduction, 6 N·m peak / 1.8 N·m rated, about $82 (OpenELAB, aifitlab).
- Head load is about 1.0–1.2 kg with the internal yaw RS00, CG about 60 mm above the pitch axis, so about 0.7 N·m static. That's inside rated.
- The drum shrinks to Ø48 (`tilt_module.py DR=24`), with pitch at z 41.5 and skul at z 73. The module is 63 mm, the desk stack about 230 mm.
- Its identity versus "EL05" is still unconfirmed (see arm/build/ORDER.md).

**On rose,** `desk/skul_rose.sh` → `renders/skul-rose.png` (mini and full, 3/4 and side). The tilt module's pitch axis lands on rose's old head-pitch axis.

**First read:**
- **mini:** the head-to-body ratio reads right, K1-ish and a little big, which suits the cute brief.
- **full:** the egg reads small against the wide torso.
- **both:** the neck reads too long. The leftover neck base plus the module stack about 20 mm too high.

**Next:**
- drop the module onto the torso collar so the bottom chuk is the old neck base;
- try the egg at about 110% on full only, or accept one head size and let full look small-headed like a realistic adult.
- **Pass 2 (same day):**
  - The module is dropped 20 mm so its bottom chuk sits at rose's old neck base, with the neck trims and N0/N1 stripped. `cover-neck` stays, because it is a kinematic link (`head_pitch` hangs on it).
  - full uses the egg at 110 % (`*-110` meshes).
  - **Read:** mini now looks right. full is better, but the module half-sinks into the chest collar and the head still reads a touch small, so try 115–120 %.
  - A visible vertical disc under the module on mini is the leftover `cover-neck`. A real integration replaces it with the chuk receiver.

## Seated on the chest; two head sizes (Cam 2026-12-18)

The chest tops were measured with `vcad eval-json`: mini at z 829 and full at 1522 (world). The tilt module's bottom chuk was sitting 30 mm and 59 mm above them. It is now dropped onto a flat chuk receiver (Ø72 × 4) on the chest top. In `skul_rose.sh`: DROP mini 50, full 79.

**The rose torso top must be a flat land with a chuk.** That is a rose body change; it is mocked here only as the receiver disc. The full chest mesh's top is not flat, so the module half-hides behind the shoulders.

**Two heads:**
- **skul (mini):** 126 × 112 × 156. It also goes on the desk.
- **skul-full:** 120 % (about 151 × 134 × 187), the same design scaled. In the render it reads in proportion on full.

Internals scale with room to spare. The eyes should stay the same lens size, with the spacing scaled.

## Neck sizing + adult full head (Cam 2026-12-18)

**Torque check** (static, head CG above the pitch axis):

| | Head mass | CG above pitch | Static | Actuator (rated / peak) | Margin |
|---|---|---|---|---|---|
| mini / desk skul | ~0.9 kg | ~100 mm | ~0.9 N·m | EduLite 05 (1.8 / 6) | 2× rated |
| full adult skul-full | ~1.6 kg | ~150 mm | ~2.4 N·m | RS00 (~5 / 14) | 2× rated |

Head mass is estimated from the shell, Orin/nogn, the 3 × 21700 pack, the yaw actuator, cameras and speakers.

**Going smaller than EduLite 05 fails.** Hobby-class smart servos (Dynamixel XL430, about 1.5 N·m stall) would run at about 60 % of stall just holding the head. EduLite 05 is the floor for the mini.

**Changes:**
- **Thinner mini neck:** the drum length now follows the motor (`tilt_module.py DR HL`).
  - mini drum Ø48 × 46 with 3 mm ears, 53 mm across the ears. The Ø62 chuk plates are now the widest part.
  - full keeps RS00: Ø59 × 56.
- **Adult full head:** skul-full is the egg scaled per axis 1.55 / 1.2 / 1.45, about 174 D × 151 W × 226 H, matching adult head length, breadth and height. On the full chest (374 wide) that's a 0.4 head-to-shoulder ratio, which is human. It still reads small next to rose's bulky shoulders, so consider slimming the full torso rather than growing the head further.
- **Render:** `desk/skul_rose.sh` → `renders/skul-rose.png`.

## Latest lymb arms on the rose renders (2026-12-18)

- **Source:** rose origin/main a2ccd6d (Pro J3 = RS04, face-to-wall corner joints), per shop. `desk/lymb_arms.py` calls `arm/skin_v10.frag` (skinned, LYMB_ID tube, LYMB_CW black), following `arm/rose_arms.py`'s mount.
- **Mount:** the arm yaw axis points forward, with J2 on the shoulder-pitch axis.
- **Shoulder faces,** measured with eval-json in world mm: mini y 138, z 774; full y 190, z 1410.
- **Sizes:** mini body gets `ROSE_ARM=lymb-mini`, full gets `v10` (Pro).
- **Body arms:** rose's own arms (`_la` / `_ra` parts) are stripped.
- **Run:** `ARMSRC=<checkout at a2ccd6d>/arm sh desk/skul_rose.sh`. A read-only detached worktree for this exists at the session scratchpad.
- **Read:** the lymb-mini is bulky on the mini body. Its shoulder drums are wider than the chest and the forearm reaches the knee. The Pro arm on full is in proportion.

**Open:** mini may want a slimmer lymb (smaller drums), or the mini body is too small for a lymb-mini.

## vcad only (Cam 2026-12-18: "we should not use manifold3d, we should use vcad for everything")

- **Ported to native loon:** skul's geometry is now in `desk/egg_loon.py` and `desk/tilt_loon.py`. They print loon `[let]`s, which `vcad eval-json` / `export` / `render` consume directly.
  - The ellipsoids are lofts of elliptical rings, because loon's `scale` is uniform only.
  - skul-full's per-axis adult scale is passed as arguments: `egg_loon.py 1.55 1.2 1.45 -adult`.
- **Render:** `skul_rose.sh` now renders from these lets, with no manifold3d or trimesh. Its output matches the earlier manifold build (tilt yoke 24.8 vs 24.6 cm³).
- **Slow eval:** the full egg takes about 3 min, mostly the speaker hole fields.
- **Still on manifold3d, superseded:**
  - `egg.py`, `egg_lymb.py`, `tilt_module.py`;
  - the older studies (`form_studies.py`, `face_v2.py`, `skul_parts.py`, `split_mask.py`, `wrl2stl.py`);
  - `fab/egg/*.stl`. Regenerate these with `vcad export` before any print.
- **Lymb arms:** the `ARMSRC` path in `skul_rose.sh` uses rose's own arm skin generator, which runs in Python. The rose agent's `claude/rose-lymb-arms` export (body + arms) also needs manifold3d < 4 and has no committed arm loon yet.

## nogn d0d9dc9 left-edge moves (2026-12-18)

Mapping: board (u right, v down) → head, with nogn raised 12 mm: x = −52 + u, z = 108 − v. The left edge sits at x −52, against the back wall.

- **J11 USB-C:** v 36.0 → 34.5, so the receptacle centre moves from z 72 to 73.5.
  - skul's user port is the separate USB-C slot under the occiput (back wall, z 34, Cam 2026-12-18). It is cabled to J11, not edge-mounted, so the shell cut stays put.
  - The J11 lead gets 1.5 mm longer; nothing else changes.
- **J21 speaker GH-4:** now on its side, with its mouth out the left edge at v 44 (z 64, x −52, board front).
  - The leads run back along the inside of the back wall, below the J11 lead. They split left and right round the crown at about z 64–82 to the two 28 mm drivers (dot fields at x −10, z 82, y ±55).
  - That's about 90 mm per side. Clip them to the nogn posts and keep them off the pack.
- **Shell:** no change. The USB-C slot, its boss and the speaker fields all stay where they are.

## Neck skin, lymb tube language (Cam 2026-12-18)

Built in `tilt_loon.py`, following arm/skin_v10 with LYMB_ID tube + FINISH.

- **`tm-sk-drum`:** the drum turned in one piece (revolve).
  - 1.5 mm off the motor, 3 mm edge roundover.
  - A 4 mm land at each end, carrying a 0.8 × 0.6 hairline ring 2 mm inside the edge, with the face inside it dished 1 mm.
- **`tm-sk-neck`:** one turned form. The Ø62 chuk plate coves elliptically into a Ø40 post that ends 6 mm inside the drum, so there are no stacked pucks.
- **`tm-yoke`:** now a slim U-fork. The hulled saddle read as a cowl over the drum.
  - Two 3 mm flat cheeks, each the Ø34 ear disc hulled up to a Ø16 pad.
  - A Ø(2HL+7) × 1.5 top disc, 0.5 clear of the drum skin.
- **Renders:**
  - `renders/neck-skin.png`: mini close-up.
  - `renders/skul-rose.png`: updated.
- **Not yet updated:** `desk_neck.sh` still uses the manifold3d `tilt_module.py` STLs.

## Neck as a neck (Cam 2026-12-18: "more like a neck - it doesn't need to be circular like the lymb")

The tilt only needs about ±25° for looking up, plus a full nod down, so the turned lymb drum gives way to a neck column (`tilt_loon.py`).

- **Column (`tm-neck`):** one loft of soft ovals (superellipse n 2.4).
  - Mid section (DR+4) × (HL+8); on mini that's about 56 × 62.
  - Flares +5 into the chuk plate like a trapezius and tapers to the head.
  - It hides the drum and the fork. The neck grows 12 mm (EXT), so skul sits at 85 on mini and 96 on full.
- **Split:** an arc concentric with the pitch axis, at r = ra + 0.5.
  - `tm-neck-hi`, the collar, rides on the yoke. `tm-neck-lo` stays on the base.
  - The seam reads as a curved jaw line down each side.
- **Range ("it should be able to look down all the way"):** 60° down and 30° up.
  - The lower column gives up the throat scoop the collar sweeps through.
  - In side view a collar edge at radius r starts at acos(AE / r) and nods to acos(AE / r) − N.
  - That curve is extruded across the neck, so there are no facets. Cam picked the scoop over a bellows.
  - At 60° down the chin clears the desk foot.
- **Earlier attempt:** a union of the collar swept in 4° steps took more than 12 min to evaluate, so it was dropped.
- **Renders:** `renders/desk-neck.png` (black, white, 60° nod, exploded) and `renders/neck-skin.png`.

## No collar ring; sticker flat (Cam 2026-12-18)

- **Collar ring:** the orange ring at the neck is removed from the desk and rose renders. The `el-ring` let stays in `egg_loon.py`, unused.
- **Sticker flat:** the back below the occiput is planed 1.5 mm deep, normal to the shell at z 40. That leaves an oval flat about 25 × 30 mm.
  - The USB-C slot sits at its lower edge, with sticker room above it for a label or serial.
  - The USB boss behind keeps the wall thick there.
  - Render: `renders/sticker-flat.png`.
- **vcad warnings:** cutting the flat makes vcad log "split_cylindrical_face … returned unsplit" warnings, but the result renders clean.

- **USB-C recess** (Cam: "recess the usbc port like the eyes"): a stadium countersink round the slot, 2.5 deep, r 3.4 at the floor flaring to r 5.4 at the flat. It is the same language as the eye sockets.
- **Reverted (Cam: "go back to how it was before we added the flat part"):** `egg_loon.py` is back to 406f565.
  - That drops the sticker flat and the USB-C recess, and the occipital shelf study (never committed).
  - The orange collar ring stays removed.
  - The USB-C is the plain slot through the back wall at z 34 again.
