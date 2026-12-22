# U10: INA301A1IDGKR, pin record

- **Datasheet:** TI SBOS713A (revised February 2016), section 5, DGK package.
- **Symbol:** `hart_bms_hv:INA301`, ours. **Footprint:** KiCad `Package_SO:VSSOP-8_3x3mm_P0.65mm`, top view, pin 1 top left, 1 to 4 down the left side and 5 to 8 up the right.
- **Drawn by:** hart worker, 2026-12-22.
- **Checked by:** nobody yet. It has to be someone else. The land hasn't been compared with TI's drawing yet either.

| pin and pad | datasheet name | function in the datasheet | our symbol | our net |
|---|---|---|---|---|
| 1 | VS | supply, 2.7 to 5.5 V | VS | `TRIP_VS` |
| 2 | OUT | amplifier output | OUT | open |
| 3 | LIMIT | alert threshold | LIMIT | `TRIP_LIMIT` |
| 4 | GND | ground | GND | `B_NEG` |
| 5 | RESET | transparent (low) or latch (high) | RESET | `TRIP_ARM` |
| 6 | ALERT | alert, active low, open drain | ALERT | `TRIP_ALERT_N` |
| 7 | IN– | load side of the shunt | IN- | `TRIP_INN` |
| 8 | IN+ | supply side of the shunt | IN+ | `TRIP_INP` |

**IN+ and IN–:** the datasheet's names fit a shunt in the plus line. Ours is in the minus line. While discharging, the P− side is the more positive one, so IN+ goes there (`SH2_N`, `SH3_N`) and IN– to the B− side.
