# nerv v0.3 datasheet checks (2026-12-16)

Rules followed: official manufacturer sources only. "pdf p." = page of the PDF file as downloaded; for TI and ST documents this matches the printed page number (ST prints "n/236"). Values marked NOT FOUND were not retrieved and are not guessed.

## 1. Hot-swap / surge front end

### Analog Devices LTC4364 / LTC4368 / LTC4380 / ADuM3160 / ADuM4160: NOT FOUND
analog.com did not respond from this machine (curl: HTTP/2 INTERNAL_ERROR, then HTTP/1.1 timed out; WebFetch: "no data for 30s" on both the datasheet PDF and the product page). None of the asked LTC4364 values (VCC range/abs max, sense threshold, fault timer, linear vs trip, inrush, OV clamp, reverse blocking, restart/latch, gate drive) were verified. Re-run from another network before relying on any LTC4364 number.

### TI LM5069 (SNVS452G, Sep 2006, revised Jan 2020), https://www.ti.com/lit/ds/symlink/lm5069.pdf
- VIN operating 9 V to 80 V (pdf p.1 features; p.4 Recommended Operating Conditions "VIN Supply voltage 9 80 V"). Section 8 says "transient capability to 100 V".
- **VIN min = 9 V, so it does NOT cover 2S (6.0 V).**
- Current limit: active (linear) limiting. Pin table p.3: "If the voltage across RS reaches 55 mV the load current is limited and the fault timer activates." Electrical table p.6: VCL 48.5 / 55 / 61.5 mV (min/typ/max). Circuit breaker VCB 80 / 105 / 130 mV (p.6).
- Programmable power limit in the pass FET, plus a programmable fault timer (p.1).
- Inrush: current/power limit, plus optional dv/dt start-up with Cdv/dt (p.1 typical application).
- OV: adjustable OVLO lockout (it turns off, it does not clamp). OVLOTH 2.4 / 2.5 / 2.6 V (p.6).
- Restart: LM5069-1 latches off; LM5069-2 auto-retries at a fixed duty cycle (p.1, Device Comparison p.2, p.11).
- Gate: internal charge pump drives an external N-FET (p.1).
- Reverse blocking: none listed.

### TI TPS2663x (SLVSE94G, Sep 2018, revised Jun 2024), https://www.ti.com/lit/ds/symlink/tps2663.pdf
- 4.5 V to 60 V operating, 67 V abs max (p.1).
- **Integrated 31 mΩ FET, 0.6 A to 6 A current limit (p.1). It cannot carry 45 A.** It has a B-FET driver for an external reverse-blocking N-FET (fast reverse block 0.17 µs, p.1), but the main switch is internal.
- Active current limiting (device table p.3). dVdT slew-rate inrush control. MODE selects auto-retry or latch-off. TPS26630/1 have an adjustable OV cutoff; TPS26632/3/5/6 have a fixed 35 V or 39 V OV clamp.
- Covers 2S, but only fits a low-current branch, not the 45 A main path.

### TI LM74502 / LM74502H (SNOSDE5A, Dec 2021, revised May 2022), https://www.ti.com/lit/ds/symlink/lm74502.pdf
- 3.2 V to 65 V input range, 3.9 V start-up, -65 V reverse rating (p.1). Recommended operating V(VS) 4 to 60 V.
- Drives external back-to-back N-FETs. OV/UV cutoff. Description (p.1): "does not have reverse current blocking" when used for reverse-polarity protection only.
- **No current limit.** Covers 2S (6 V).

### TI LM74930-Q1 (TI datasheet symlink lm74930-q1.pdf, file downloaded 2026-12-16; revision line not captured), https://www.ti.com/lit/ds/symlink/lm74930-q1.pdf
- 4 V to 65 V input range, reverse input down to -65 V (p.1). Recommended operating V(VS) 4 to 65 V.
- Drives external back-to-back common-source N-FETs. It is an ideal diode (10.5 mV regulation, -10.5 mV reverse threshold, 0.5 µs DGATE off). **It blocks reverse current from output to input.** MODE=Low allows bidirectional flow (p.1).
- Adjustable overcurrent and short-circuit protection as a circuit breaker with a TMR timer, plus IMON output (p.1; pin table p.4). ISCP tied to C gives a fixed 20 mV short-circuit threshold (p.4).
- Not stated: active linear current limiting. It is described as a breaker.
- OV: adjustable, with an option for "overvoltage clamp with circuit breaker (timer)" (p.4, TMR pin).
- Covers 2S at 6.0 V.

### Coverage at 6.0 V
- Cover 2S: LM74930-Q1, LM74502, TPS2663 (TPS2663 is 6 A only).
- Does not cover 2S: LM5069 (9 V min).
- LTC4364/68/80: unverified.
- No TI part I verified both covers 6 to 60 V and does linear current limiting with an external FET at 45 A.

## 2. Servo buses

### ROBOTIS Dynamixel XL430-W250-T, https://emanual.robotis.com/docs/en/dxl/x/xl430-w250/ (web e-manual, no revision)
- Supply: 6.5 to 12.0 V, recommended 11.1 V (Specifications). Voltage-limit registers can be set over 6.5 to 14.0 V.
- Physical: "TTL Multidrop Bus (5V Logic)". Protocol: "TTL Half Duplex Asynchronous Serial", 8N1, single DATA wire.
- Baud: 9,600 bps to 4.5 Mbps. Default is register Baud Rate(8) = 1, which is 57,600 bps. Value 7 = 4.5 Mbps.
- Connector: JST EHR-03 housing, B3B-EH-A header, SEH-001T-P0.6 crimp. Pinout 1 GND, 2 VDD, 3 DATA.
- Interface circuit (Communication Circuit section): UART converted to half duplex with a tri-state buffer. The page states the circuit is "designed for 5V or 5V tolerant MCU" and to use a level shifter otherwise.
- The buffer part number is only in the circuit image, which I could not read: NOT FOUND in text. The 74LS241 named in the brief was not confirmed.

### Feetech STS3215
Sources: feetechrc.com product page https://www.feetechrc.com/en/2020-05-13_56655.html (7.4 V version, "half duplex asynchronous communication", "TTL communication level"). Spec values below come from the FEETECH wiki at ftservo.github.io/ftservo-wiki (FEETECH's wiki, hosted on GitHub; not the feetechrc.com domain). The wiki links official PDFs:
- C001: https://www.feetechrc.com/Data/feetechrc/upload/file/20260622/6391772523943436695270694.pdf
- C018: .../6391772519923113075854851.pdf
- Both PDFs are rev A/0. I did not open them directly.

Values:
- **ST-3215-C001 (7.4 V version).** Operating 6 to 7.4 V. The wiki flags that the PDF says 4.0 V minimum (unresolved).
- **ST-3215-C018 (12 V version).** Key parameter 9 to 12.6 V. The official table says 4 to 14 V and the PDF says 12 V; the wiki flags this as unresolved.
- Half-duplex async serial, TTL, single wire.
- Signal levels (PDF p.8 per wiki): high 2 to 5 V, low 0 to 0.45 V. So 3.3 V drive is within spec. Input 5 V tolerance of the servo is implied, not stated.
- Baud: 38,400 bps to 1 Mbps. Default is register 0x06 = 0, which is 1,000,000 bps (STS memory table).
- Connector: NOT FOUND (wiki says pinout "to be supplied").
- Interface circuit: NOT FOUND.

### Hiwonder LX-225, https://www.hiwonder.com/products/lx-225 (product page spec table)
- Operating voltage 6 to 8.4 V.
- Control: "UART serial commands", baud 115200. Max baud: NOT FOUND.
- Connector PH2.0-3P. Daisy-chained ("three connectors").
- Logic level, half-duplex statement, and interface circuit: NOT FOUND. The bus servo protocol PDF was not retrieved.

## 3. STM32H723 USB
- DS13313 Rev 5 (May 2025), https://www.st.com/resource/en/datasheet/stm32h723vg.pdf, section 3.43 "Universal serial bus on-the-go high-speed (OTG_HS)", p.50/236. The section says the OTG_HS core supports HS up to 480 Mbit/s. It integrates transceivers for full-speed (12 Mbit/s) and a ULPI for high speed. "When using the USB OTG_HS interface in HS mode, an external PHY device connected to the ULPI is required."
- RM0468 Rev 3 (Dec 2021), section 62.2.1 General features, p.2635/3357: "An on-chip full-speed PHY" and "A ULPI interface for external high-speed PHY". p.2639: ULPI is used to connect an external HS PHY.
- **Conclusion: the embedded PHY is FS only. HS needs an external ULPI PHY.**
- **ULPI on LQFP100: not usable.** DS13313 Table 7 (p.59) shows that OTG_HS_ULPI_DIR (PC2) and OTG_HS_ULPI_NXT (PC3) appear only in the UFBGA144 column ("- - -" for TFBGA100, LQFP100 and LQFP144). On LQFP100, pins 17 and 18 are PC2_C and PC3_C, which are analog-only (TT_a) with no alternate functions. The AF table (p.76) lists DIR/NXT only on PC2/PC3. The other ULPI pins (STP PC0, CK, D0 to D7) do appear on LQFP100, but without DIR and NXT the ULPI cannot work.

## 4. Isolated USB
### TI ISOUSB211 (SLLSFC5D, Nov 2021, revised Apr 2025), https://www.ti.com/lit/ds/symlink/isousb211.pdf
- LS 1.5, FS 12 and HS 480 Mbps, USB 2.0 repeater, no crystal needed (p.1).
- Per side, pins (p.3 to 4):
  - VBUSx at 4.25 to 5.5 V feeds an internal 3.3 V LDO. Otherwise supply V3P3Vx with an external 3.3 V.
  - VCCx at 2.4 to 5.5 V feeds an internal 1.8 V LDO. Otherwise supply V1P8Vx with an external 1.8 V.
  - Abs max (p.5): VBUS 6 V, V3P3 4.25 V, V1P8 2.1 V.
- **It needs power on both sides; it does not transfer power.** "Used in conjunction with isolated power supplies" (p.1). The application section suggests an isolated DC/DC such as the SN6505 to make the remote-side supply.
- Cheapest FS isolated option (ADuM3160 / ADuM4160): NOT FOUND, because analog.com was unreachable and their speed and price were not verified.
