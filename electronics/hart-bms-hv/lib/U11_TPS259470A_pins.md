# U11: TPS259470ARPWR, pin record

- **Datasheet:** TI SLVSFC9C (revised May 2026), table 5-1.
- **Symbol:** `hart_bms_hv:TPS259470A`, copied from nerv's `nerv.kicad_sym` (`6a0b2ce8`).
- **Footprint:** `hart_bms_hv:Texas_RPW0010A_VQFN-HR-10`, nerv's file unchanged, with its land record (drawn by nerv, checked by kore).
- **Copied by:** hart worker, 2026-12-22, pins compared with TI's table.
- **Checked by:** loon-sot (audit), 2026-12-22, at `6e22ffed`: all ten pins, symbol and footprint file. The pins only, not the circuit.

| pin and pad | name | function in the datasheet | our net |
|---|---|---|---|
| 1 | EN/UVLO | on above 1.183 to 1.223 V | `CUT_EN` |
| 2 | OVLO | opens above 1.183 to 1.223 V | `CUT_OV` |
| 3 | AUXOFF | open drain, high when switched through | open |
| 4 | FLT | open drain, low on a fault | open |
| 5 | IN | input, 28 V at most | `+5V_RAW` |
| 6 | OUT | output | `CUT_OUT` |
| 7 | DVDT | capacitor sets the turn-on speed | `CUT_SR` |
| 8 | GND | ground | `B_NEG` |
| 9 | ILM | resistor sets the current limit, never open | `CUT_ILM` |
| 10 | ITIMER | open = fastest | open |
