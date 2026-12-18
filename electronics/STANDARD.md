# Board standard (locked 2026-12-17, nerv size split the same day)

nogn (head brain) is 85 × 56. nerv (spinal cord, body) grew to 120 × 75 (Cam, nerv SPEC ed929d0: ~10,000 mm² of parts
vs 9,520 on both sides of 85 × 56). Both keep the rules below; only the outline and hole positions scale.

- Outline: nogn 85 × 56 mm, nerv 120 × 75 mm. Corner radius 4 mm. No chamfer.
- Key slot 4 × 2.5 mm, centred on the top (long) edge.
- Mount holes 4× M3 (Ø3.2, Ø5.2 keepout pad, GND), 3.5 mm in from each corner: nogn (3.5, 3.5), (81.5, 3.5), (3.5, 52.5), (81.5, 52.5); nerv (3.5, 3.5), (116.5, 3.5), (3.5, 71.5), (116.5, 71.5).
- Board coordinates: u along the long edge from the left, v down from the top edge. Front = top side.
- Art follows torc's silk rules: stroke font, 0.15/0.12 mm lines, ≥0.7 mm caps, no refdes or values, SN box, board code = first 7 hex of the Loon master's SHA-256, white silk only.
- Each board carries a board-ID EEPROM (SN, revision, calibration).
- Stackup and thickness are each board's own call.
- Reference mount: frog (`~/Developer/rose-frog`, branch `claude/frog-quad`) puts nerv on a 95 × 62 × 2 mm 6061 adapter plate on the aft wall, M3 × 10 press-in standoffs, top edge 5 mm under the skin.

Link between the boards: one RJ45 cable, 802.3bt Type 4 PoE (nerv = PSE, nogn = PD), 1000BASE-T or 100BASE-TX, with PTP on both ends.
