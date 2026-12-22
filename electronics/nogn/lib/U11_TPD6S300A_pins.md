# U11: TPD6S300ARUKR, pin record

- **Datasheet:** TI SLVSEL8 (June 2018), pin functions table, sections 7.1 and 7.4, and land drawing 4222676/A (RUK0020B).
- **Symbol:** `Power_Protection:TPD6S300A`, KiCad's. **Footprint:** `Package_DFN_QFN:WQFN-20-1EP_3x3mm_P0.4mm_EP1.7x1.7mm`, KiCad's, made for RUK0020B.
- **Placed by:** nogn worker.
- **Checked by:** loon-sot worker, 2026-12-22, against the datasheet, on `nogn.loon` at 66e4ce28. The record is void if the symbol, footprint, part number or a net below changes.

**Result:** all 20 pins and the thermal pad match.

**USB data through the SBU switches:** TI allows it. Pins 1 and 2: "Alternatively, connect to either USB2.0 pin of the USB Type-C connector to protect the USB2.0 pins instead of the SBU pins."

**Empty pack:** by the two datasheets the head still gets 5 V over USB-C. Pins 6 and 7 are tied to the CC contacts, so the chip shows its own resistors without a supply. U12 then makes `PD_3V3` from the plug's 5 V and is strapped to pass 5 V on. Higher voltages need the configuration in U13. Not measured.

**Land:** pitch, pad width and thermal pad match TI's drawing. The outer pads are 0.825 mm long, TI draws 0.6 mm: longer outward, same inner edge within 0.05 mm.

**Not covered here:** placement, copper, stencil openings and the USB signal quality through the switches.

| pin and pad | datasheet name | function in the datasheet | our symbol | our net |
|---|---|---|---|---|
| 1 | C_SBU1 | plug side of SBU switch 1; may go to a USB 2.0 pin of the plug instead | C_SBU1 | `CUSB_DP` |
| 2 | C_SBU2 | plug side of SBU switch 2; may go to a USB 2.0 pin of the plug instead | C_SBU2 | `CUSB_DN` |
| 3 | VBIAS | 0.1 uF to GND, at least 35 V | VBIAS | `U11_VB` |
| 4 | C_CC1 | plug side of CC1 | C_CC1 | `C_CC1` |
| 5 | C_CC2 | plug side of CC2 | C_CC2 | `C_CC2` |
| 6 | RPD_G2 | short to C_CC2 for the dead-battery resistor | RPD_G2 | `C_CC2` |
| 7 | RPD_G1 | short to C_CC1 for the dead-battery resistor | RPD_G1 | `C_CC1` |
| 8 | GND | ground | GND | `GND` |
| 9 | FLT | open drain, fault report | ~{FLT} | open |
| 10 | VPWR | supply, 2.7 to 4.5 V, 5 V at most | VPWR | `PD_3V3` |
| 11 | CC2 | system side of CC2 | CC2 | `CC2` |
| 12 | CC1 | system side of CC1 | CC1 | `CC1` |
| 13 | GND | ground | GND | `GND` |
| 14 | SBU2 | system side of SBU switch 2 | SBU2 | `USBC_DN` |
| 15 | SBU1 | system side of SBU switch 1 | SBU1 | `USBC_DP` |
| 16 | N.C. | connect to ground | GND | `GND` |
| 17 | N.C. | connect to ground | GND | `GND` |
| 18 | GND | ground | GND | `GND` |
| 19 | D2 | USB 2.0 static protection, to a USB 2.0 pin of the plug | D2 | `CUSB_DN` |
| 20 | D1 | USB 2.0 static protection, to a USB 2.0 pin of the plug | D1 | `CUSB_DP` |
| 21 | thermal pad | ground | GND | `GND` |
