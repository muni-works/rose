# Open items (block fab)

Closed items are kept, struck through, with where they were closed. The board is **not ready for fab** while any
unstruck item remains.

## Module / SO-DIMM (PINCHECK.md, lib/pin_verify.csv)
1. ~~SO-DIMM pinout from Antmicro only~~. All 158 used pins match the NVIDIA P3768 A04 module symbol (OrCAD sch
   p4–6) and DS-11105. Two wiring fixes applied: **PCIe TX/RX were swapped at the M.2 socket** (now module TX →
   M.2 47/49, 35/37, 23/25, 11/13), and **CAM0 clock moved from SO-DIMM 10/12 to 9/11** (CSI1_CLK, as the devkit).
   - Open: the CAM0 clock move follows the devkit, not a document; confirm in the Orin design guide (DG-10931).
2. ~~VDD_IN range~~: 4.75–5.25 V (MODULE_ID low) / 4.75–20 V (high), DS-11105 Table 22. 5 V suits both.
3. ~~DSI~~: pins 70–84 are RSVD in DS-11105; no DSI. Display is DP1 → HDMI.
4. IO voltage: 155 of 158 pins sourced. **Unverified: pins 94 (HDMI_CEC), 98, 100 (DP1_AUX used as DDC)**; the
   devkit uses DP1 as DisplayPort and shows no level. Assumed 1.8 V (translated by U31/U34). Needs DG-10931.
5. ~~DDC pin order~~: SCL = 100 (AUX_P), SDA = 98 (AUX_N); TMDS lane order matches the devkit.
6. ~~CSI pairing, PCIe naming~~: CSI0 data + CSI1_CLK, CSI2 data + CSI2_CLK; PCIe fixed (item 1).
7. ~~MODULE_ID~~: left open as on the devkit (5 V only). POWER_EN: 5 V max analog input; the diode-OR stays < 5 V.
   FORCE_RECOVERY jumper, SYS_RESET / SHUTDOWN_REQ / SLEEP unused: accepted.

## Circuit
8. ~~LM5145 / BQ25713 compensation~~: COMP.md (Type III from SNVSAI4B Eq 15–16; BQ25713 EVM values). Model only;
   check on the bench (load step) before calling it done.
9. ~~Dock charging~~: yes (Cam). V12 OR VBUS_PD → CHG_VIN through two LM74700s; module owns the BQ25713 on I2C1.
   DESIGN.md "Dock charging", "I2C arbitration".
10. TPS25751: ~~config spec~~ (TPS25751_CONFIG.md), ~~exposed pads~~ (39 GND, 40 DRAIN), ~~PPHV bulk / VIN_3V3 /
    LDO_1V5 caps~~ (C98 47 µF, C99 10 µF, C73 10 µF). Still open:
    - the EEPROM image has to be built in TI's config tool (register names in the spec are from memory: check
      against the TPS25751 TRM);
    - CC caps 330 pF [est];
    - **dead-battery inrush**: AlwaysEnableSink closes the sink on any source, and the BQ25713 defaults to a 3.25 A
      input limit until the module boots. On a 500 mA port that leans on the charger's VINDPM. Cam to choose: lower
      ILIM_HIZ (also caps PD charging) or accept VINDPM.
11. BQ77915: OCDP tied to VSS, CBI → VSS, PRES diode-OR behaviour vs Fig 9-4, OV/UV variant for P50B. (unchanged)
12. ~~NTC~~: two channels. NTC1 → BQ77915 TS; NTC2 → BQ25713 comparator (CMPIN, 60 °C trip) → module GPIO (NTC2_HOT,
    SO-DIMM 130). **Pack change needed:** SKUL-PACK.md must bring out two NTCs, both returning on B0.
13. ~~DDC translator~~: PCA9306 (U34); TXS0108E keeps only HPD/CEC.
14. Fan PWM through BSS138 is inverted; fan PWM on GPIO07 (206) where the devkit uses GPIO14 (230): pinmux/DT change.
15. MAX98357A has no software shutdown wired (SD_MODE from 5 V).
16. I2C1 has 2.2 k pull-ups on the module and R60/R61 2.2 k on the hat: 1.1 k combined, 3 mA at 3.3 V. At the
    Fm limit; consider DNP R60/R61.

## Mechanical / parts
17. ~~Hat header~~: Samtec FTSH-120-01-L-DV-K (280 VAC / 3.4 A per pin), VBAT on 1–4, pads 5–6 removed: 1.80 mm
    copper gap vs IPC-2221B Table 6-1 B2 0.6 mm (51–100 V). MECH.md. The IPC value is from the table as remembered,
    the standard is not on disk; the Samtec land's 2.79 mm pad length is read from a garbled PDF [verify].
18. **M.2 footprint is a placeholder.** `lib/nxhat.pretty/M2_M_Key_2242_TE_2199230` has correct M.2 pin numbering and
    pitch, but its pad size, row offset, hold-downs and standoff offset are not from a drawing (TE 2199230-4 turned
    out to be an E-key part). Pick a real M-key 4.2 mm socket, redo the land from its drawing, then re-route J31.
19. SO-DIMM uses KiCad's DDR4 260-pin socket land; the devkit uses a Jetson-keyed 260-pin socket. Check keying and
    land against the chosen socket's drawing.
20. Layout: see STATUS.md.
