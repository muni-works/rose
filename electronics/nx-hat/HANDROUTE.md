# NX hat hand routing log

Seeded from the vcad pass (`place/nx_hat_routed.kicad_pcb`, 92.8%), then hand-finished in
`place/hand/board/nx_hat_hand.kicad_pcb` with `place/hand/lay.py`. Line scripts are in
`place/hand/scripts/` (`T.sh` tries In3 then In2 for `@`; explicit layers are used as written).
Rules today: 0.1 mm clearance, 0.45/0.2 via. **The 54–58 V clearance class is not added yet.**

## U14 (BQ25713 charger)
| net | path | width | note |
|---|---|---|---|
| CHG_SW1, CHG_BT1 | B pin stub 0.12, then 0.25 to C/L | 0.12/0.25 | pin pitch limits the neck |
| CHG_REGN | B 0.12→0.2, via 91.2,33.3 to R71 on F | 0.2 | |
| CHG_HD1 | B stub, via 90.0,32.5, In2 west to Q10 | 0.12 | ~10 mm |
| CHG_LD1 | via 90.8,32.5, In3 west/north to Q11 via 81.1,21.09 | 0.12 | ~25 mm, **risk: thin gate drive** |
| CHG_HD2 | via 93.05,32.5, In2 east x 98.75, B to Q12 | 0.12 | ~20 mm |
| CHG_LD2 | via 92.0,32.75, In2 east x 99.4, B to Q12 | 0.12 | ~30 mm, **risk: thin gate drive** |
| CHG_SW2 sense | via 93.65,31.0, In3 x 95.5 north to Q12 | 0.15 | |
| CHG_PSYS, CHG_PROCHOT, PD_SDA, NTC2_HOT | B stub to via row y 23.95/24.6, In2 bus west (y 23.3–25.75) | 0.12 | |
| CHG_C1 | via 92.4,23.95, In2 to via 90.1,21.4, F to R80; B to C29 | 0.12 | |
| NTC2_CMP | via 91.6,23.95, In3 to C106 | 0.12 | |
| CHG_BAT (sense) | R82.1 F, via 88.0,26.15, In2 y 26.45 east, x 95.2 south to via 94.55,29.8 | 0.15 | tap at pad outer end: not true Kelvin yet |
| BAT_P (sense) | R82.2 F x 87.45 south, via 87.45,26.6, In2 y 27.25, under U14 to via 93.85,29.4 | 0.15 | same |
