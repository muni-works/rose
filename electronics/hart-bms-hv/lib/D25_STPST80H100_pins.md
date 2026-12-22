# D25: STPST80H100-Y (HU3PAK), pin record

- **Datasheet:** ST DS14555 rev 2 (October 2024), pinout page 1, land figure 10, page 7. Order code STPST80H100L2Y.
- **Symbol:** KiCad `Device:D` (1 = K, 2 = A). **Footprint:** `hart_bms_hv:ST_HU3PAK`, top view, anode leads on the left, cathode tab on the right.
- **Drawn by:** hart worker, 2026-12-22, from ST's figure 10.
- **Checked by:** loon-sot, 2026-12-22, at e6d4abf. Pads, nets and land right.

**Land:** 7 pads of 3.0 × 0.9 mm on 1.27 mm pitch, 2 pads of 1.5 × 2.45 mm; 19.0 mm across, 14.7 mm over the cathode pads.

| pad | datasheet | our net |
|---|---|---|
| 1 (two pads) | K | `PACK_POS` |
| 2 (five leads, from the top) | A | `PACK_NEG` |
| unnumbered (the bottom two leads) | NC | open |

**NC leads:** at the bottom end of the lead row in top view, confirmed by the second check. ST shows it only in the picture on page 1; figure 10 has no pin names.

**Cooling:** through the top, and the metal there is one piece with the cathode tabs, so at P+. Nothing grounded may touch it.
