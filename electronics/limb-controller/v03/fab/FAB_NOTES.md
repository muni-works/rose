# nerv v0.3: CircuitHub fab notes (DRAFT, board not routed)

- Import: KiCad 6+ project: nerv.kicad_pro, nerv.kicad_sch, place/nerv_hand.kicad_pcb (zones refilled). Copy them in here once the board is at 0 unconnected / 0 violations.
- Stackup: 6 layers, 1.6 mm, 1 oz (35 um) copper on all layers, ENIG. CircuitHub standard.
- Min trace/space 0.15 / 0.15 mm, through vias 0.45 / 0.25 mm.
- Impedance: USB 90 ohm differential, Ethernet 100 ohm differential.
- BOM: fab/bom.csv (SH1 shield dropped). Lines with only a class MPN (e.g. "GRM155 X7R/C0G (class)") still need an exact part chosen.
- Export classification: to be given by the user at upload. No upload or quote without Cam's go.
- Via-in-pad (Cam OK 2026-12-17): some vias sit in SMD pads (0.4 mm pad / 0.2 mm drill, e.g. U1 pin 9 HS_TMR). Order with **filled and capped vias (VIPPO)**, a CircuitHub option. Normal vias: 0.45/0.25 through. No blind or buried vias.
