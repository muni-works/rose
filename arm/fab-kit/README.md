# fab-kit: cut files for the kit frame

> **DO NOT MAKE the forearm tubes: wrong geometry in export (2026-12-22).**
> `lymb-mini/forearm-tube.step` and `lymb/forearm-tube.step` have none of their 4 × Ø4.5 cross-holes.
> vcad drops the cuts when it exports the part. The design (`forearm-tube.loon`, `parts.json`) is right; the STEP isn't.

- Nothing here is recorded as quoted, ordered or cut.
- To clear this note: re-export once vcad's fix lands, then check volume, open edges and a section view against the design.
- The tab slots in these STEPs haven't been verified either.
- Only the tubes were checked. The laser parts are cut from their DXFs, which `fab_bones.py` writes without vcad.
