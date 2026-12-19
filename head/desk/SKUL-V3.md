# skul v3: human-head form study (open, nothing locked)

- **v2 is locked** at tag `skul-v2`: the egg head, neck column, no collar ring. v3 work lives in `skul3_loon.py` and `skul3_study.sh` and touches nothing in v2.
- **Theory (Cam):** a simplified but more human head reads as someone, not something. That should change how people treat it: where they look, how they talk to it, how much they trust it.

## Silhouette rules taken from the human skull
1. **Longer than wide.** A human head is about 1.3 times as long as it is wide; the v2 egg is 0.9. v3 is 126 long by 106 wide (1.19).
2. **The face is a plane.** The front of each cross-section is a flat superellipse (power 3); the back is round (2.2).
3. **The cranium carries back.** The back of the head is furthest out just above ear height (z 84), well behind the neck. The crown is the high point, and it sits behind the face.
4. **The brow is the most forward point above the nose.** The eyes sit in sockets under it, so a camera lens reads as an eye in shadow.
5. **The ears sit behind the middle of the head**, between eye height and nose height. On skul they are the speaker grilles.

## Features (first pass)
- **Brow:** one soft bar about 2.5 mm proud that fades round the temples.
- **Eyes:** a spherical socket about 18 mm across and 5 mm deep, with the lens dome rising from its floor.
- **Nose:** a wedge from the brow to a tip 7 mm proud at z 68.
- **Ears:** a 16 × 40 stadium with a shallow dish (the speaker field goes here).

## Next
- Tune the brow ends and the crown.
- Mouth: keep it, or let the nose and brow carry the face.
- Re-fit the yaw seat, boards and seam into the new form, then scale to full.

Render: `renders/skul3-study.png`. The top row is v2, the bottom row is v3. Columns: front, side, 3/4, back 3/4.

## v3-plain (Cam: "the top row, but with the bottom's shape")
- The v2 face on the v3 form: bezel-lens eyes, two-row mouth grille, a dot speaker field on each side, and the face seam as a 0.5 reveal at x 22. No brow, nose or ears.
- Let `s3-plain` (+ `s3-pbez`, `s3-plens`). It is the middle row of `skul3-study.png`.

## iteration 2 (Cam: keep the middle row, drop the bottom, chin in, integrate the neck, row-1 eyes)
- The foot ring now matches the tilt module's neck top (56 x 62 at the yaw axis), and the jaw runs back to it.
- Eyes are the v2 socket, bezel and lens dome.
- The study shows v2 vs v3-plain on the pan/tilt neck, with a fifth view nodded 45° down.
- s3-head (brow/nose/ears) is still in the file but no longer rendered.
- Open: the yaw RS00 seat (Ø66) no longer fits inside the narrower foot. Pan likely moves down into the neck, or the foot flares inside.

## iteration 3 (Cam: "make the neck more proportionate/shorter by integrating the actuators further into the skull")
- The v3 head foot is at z 50, down from 85. The EduLite tilt drum (axis z 41.5) and the top chuk now sit inside the skull; the visible neck is about 40 mm instead of about 75.
- The base widened to wrap the neck like a jaw (76 x 70 at the foot).
- `s3-plain` cuts a neck socket in the base: the neck column + drum swept from -30 to +60 deg, hulled pairwise.
- Seen: a notch under the chin where the swept socket breaks the front edge, and faint tessellation cracks on the crown.
- Open: the pan actuator (the internal RS00 yaw seat) has to move. Options: into the neck below the tilt, or into the skull above the drum.

## iteration 4 (Cam: "smooth the top of the skull to round, pull the jawline up")
- Crown: above z 96 (the widest ring) the rings follow one elliptical dome to the apex at z 157, peaking 6 mm behind centre. A dome started at z 112 left a crease ring.
- Jaw: the underside is cut by a plane rising 22 deg from the chin back to the nape.
- The face-seam reveal is dropped for the study (it rendered as cracks). It returns with the real cap/crown split.

## iteration 5 (Cam: "the mental tubercle needs to come up, leaving a smooth chin arc")
- The chin is an R30 arc (axis y at x 12, z 30, head frame) from the jaw line round into the face.
- Seen: a faint tangent line where the arc meets the face, and small tabs at the jaw corners where the neck socket meets the jaw plane. Fillet both in the shell pass.
- iteration 6 (Cam sketch: the jaw is a U in front view). Below z 40 the head is trimmed to an elliptical section, half width 47 and bottom at z 0, running fore-aft. The jaw corners now round down to the chin.
- iteration 7 (Cam: "clean up the notch and all the lines, move the mouth down").
  - The U jaw and the R30 chin are now built into the loft rings (U tangent to the cheek at z 40), not cut as booleans, so there are no creases.
  - The loft starts at z 8.
  - The neck socket is narrower (r 31.5) and sweeps -15..60 deg, so nod up is 15 deg (was 30). This removes the chin notch.
  - The mouth moved down to z 51/48.4 (was 57.4/54.8).
- access (Cam: magnets pop off in a fall; mock 4 twist-lock + 2 hinged crown). Parts s3-front4/back4/ring4 and s3-low2/top2 are in skul3_loon.py; the render is skul3_access.sh. The mockup render was stopped at session end and not reviewed.
