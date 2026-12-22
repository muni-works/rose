# fab-bones: the billet frame, superseded by `../fab-kit/`

> **`lymb-mini/` IS SUPERSEDED by the folded frame (Cam, 2026-12-22). DO NOT ORDER.** See `../build/MINI-BUILD.md`. Files kept for reference.

> **DO NOT MAKE these from their STEP: wrong geometry in export (2026-12-22).**
>
> | STEP | what's wrong |
> |---|---|
> | every `forearm-tube` and `upper-tube` (5 files) | plain tubes: none of the 4 × Ø4.5 cross-holes |
> | `lymb/j3-out-knuckle`, `lymb-pro/j3-out-knuckle` | the 2 cross-holes through the socket are missing |
> | `lymb-pro/shoulder-bone` | 4 of the 10 Ø4.5 holes in the J2 face plate are outlines with no walls |

- The design (`.loon`, `parts.json`) is right; the STEP isn't. The nubs and tool discs showed no dropped cuts. The other knuckles have no STEP.
- Nothing here is recorded as quoted, ordered or cut.
- **To clear a note:** wait for the vcad fix for that part (each has its own cause), re-export, then check the STEP point by point against the design. Matching volume or open edges isn't enough.
