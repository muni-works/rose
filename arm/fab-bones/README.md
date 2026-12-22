# fab-bones: the billet frame, superseded by `../fab-kit/`

> **DO NOT MAKE any tube in here: wrong geometry in export (2026-12-22).**
> `lymb-pro/upper-tube.step`, `lymb/upper-tube.step` and all three `forearm-tube.step` files are plain tubes:
> none of the 4 × Ø4.5 cross-holes. vcad drops the cuts when it exports the part. The design (`.loon`, `parts.json`) is right; the STEP isn't.

- Nothing here is recorded as quoted, ordered or cut.
- To clear this note: re-export once vcad's fix lands, then check volume, open edges and a section view against the design.
- Only the tubes were checked, not the knuckles or the shoulder bone.
