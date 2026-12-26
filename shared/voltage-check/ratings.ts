// How much voltage each part takes, read from its maker's sheet. Add a part only with the sheet open, and name the document and its revision.
// `value` is matched at the start of the part's value in the Loon, for a connector anywhere in its value or footprint.
/** `most` is the highest Zener voltage at the test current and 25 °C, `junction` the hottest it may get inside, `perWatt` kelvin per watt to the air on a normal board. */
export type Hold = { most: number; junction: number; perWatt: number };
export type Limit = {
  /** Pin names, whole and without case. For connectors every contact counts, so it's left out. */
  pin?: RegExp;
  /** The pin the voltage is measured to. Ground when left out. */
  to?: RegExp;
  /** Volts in normal use. For a clamp this is its standoff voltage. */
  use?: number;
  /** Volts it survives. A clamp has none: conducting in a fault is its job. */
  max?: number;
  /** Only for a chip that's entered in `floats`. On a chip on ground these nets mostly have no written difference. */
  floating?: true;
  /** A Zener. `use` is then the voltage its leakage is given at, `from` its lowest Zener voltage and `mA` the current that is given at. */
  zener?: { from: number; mA: number; /** Its highest Zener voltage, and how warm it gets. Only needed for one that conducts on purpose. */ hold?: Hold };
};
/** `numbered`: the limits name pin numbers, for a part whose symbol names its pins wrongly. */
export type Rating = { value: RegExp; connector?: true; numbered?: true; sheet: string; limits: Limit[] };

const chip = (value: RegExp, sheet: string, ...limits: [RegExp, number | undefined, number, RegExp?][]): Rating => ({
  value,
  sheet,
  limits: limits.map(([pin, use, max, to]) => ({ pin, use, max, to })),
});
/** N-channel. `below` is how far the gate may be under the source, when the sheet gives less than `gs` for that. */
const fet = (value: RegExp, sheet: string, ds: number, gs: number, below = gs): Rating => ({
  value,
  sheet,
  limits: [
    { pin: /^D$/, to: /^S$/, max: ds },
    { pin: /^G$/, to: /^S$/, max: gs },
    { pin: /^S$/, to: /^G$/, max: below },
  ],
});

/** `v` is the reverse voltage. Pins are regular expressions because some symbols only number them. */
const diode = (value: RegExp, sheet: string, v: number, k = /^K$/, a = /^A$/): Rating => ({ value, sheet, limits: [{ pin: k, to: a, max: v }] });
/** NPN. `eb` is how far the emitter may be above the base. */
const npn = (value: RegExp, sheet: string, ce: number, eb: number): Rating => ({
  value,
  sheet,
  limits: [
    { pin: /^C$/, to: /^E$/, max: ce },
    { pin: /^E$/, to: /^B$/, max: eb },
  ],
});
const pfet = (value: RegExp, sheet: string, ds: number, gs: number): Rating => ({
  value,
  sheet,
  limits: [
    { pin: /^S$/, to: /^D$/, max: ds },
    { pin: /^S$/, to: /^G$/, max: gs },
    { pin: /^G$/, to: /^S$/, max: gs },
  ],
});
/** `leak` is the voltage its leakage is given at, `from` the lowest Zener voltage, `mA` the current that is given at. */
const zener = (value: RegExp, sheet: string, leak: number, from: number, mA: number, pairs = [[/^K$/, /^A$/]], hold?: Hold): Rating => ({ value, sheet, limits: pairs.map(([pin, to]) => ({ pin, to, use: leak, zener: { from, mA, hold } })) });
/** Diodes DS18004 Rev. 38, page 2: 338 K/W to the air, 150 °C inside. Its 500 mW only count with the leads held at 75 °C. */
const bzt52c = (value: RegExp, leak: number, from: number, most: number): Rating => zener(value, "Diodes DS18004 Rev. 38", leak, from, 5, undefined, { most, junction: 150, perWatt: 338 });
/** Two separate diodes in one package. */
const TWO = [[/^K1$/, /^A1$/], [/^K2$/, /^A2$/]];
const clamp = (value: RegExp, sheet: string, use: number, k = /^K$/, a = /^A$/): Rating => ({ value, sheet, limits: [{ pin: k, to: a, use }] });

export const RATINGS: Rating[] = [
  // Hot swap, ideal diodes, switches
  chip(/LM5050/, "TI SNVS629F, December 2019", [/^(IN|OUT|VS)$/, 75, 100], [/^GATE$/, undefined, 100], [/^OFF$/, 5.5, 7]),
  chip(/LM5069/, "TI SNVS452G, January 2020", [/^VIN$/, 80, 100], [/^(SENSE|OUT|GATE|UVLO)$/, undefined, 100], [/^PGD$/, 80, 100], [/^OVLO$/, undefined, 7]),
  chip(/TPS4811/, "TI SLUSEE5E, April 2026", [/^(VS|CS\+|CS[-–])$/, 80, 100], [/^(ISCP|SRC)$/, undefined, 100], [/^(PU|PD|G|BST)$/, undefined, 112], [/^(PU|PD|G|BST)$/, undefined, 16, /^SRC$/],
    [/^EN\/UVLO$/, 15, 20], [/^FLT_[IT]$/, 15, 20], [/^INP(_G)?$/, undefined, 20], [/^(TMR|IWRN|DIODE)$/, undefined, 5.5], [/^IMON$/, 5, 7.5]),
  chip(/LM74700/, "TI SNOSD17G, December 2020", [/^(ANODE|EN)$/, undefined, 65], [/^CATHODE$/, undefined, 75, /^ANODE$/], [/^(GATE|VCAP)$/, undefined, 15, /^ANODE$/]),
  chip(/TPS25983/, "TI SLVSHH5C, May 2026", [/^IN\b.*/, 26, 30], [/^OUT$/, undefined, 30], [/^(EN\/UVLO|OVLO)$/, 6, 7], [/^PG$/, undefined, 7]),
  chip(/TPS259470/, "TI SLVSFC9C, May 2026", [/^IN$/, 23, 28], [/^OUT$/, 23, 28], [/^EN\/UVLO$/, 5, 6.5], [/^OVLO$/, 1.5, 6.5], [/^FLT$/, undefined, 6.5]),
  chip(/TPS25947/, "TI SLVSFC9C, May 2026", [/^IN$/, 23, 28], [/^OUT$/, 23, 28], [/^EN\/UVLO$/, 5, 6.5], [/^OVLO$/, 1.5, 6.5], [/^(PG|PGTH)$/, undefined, 6.5]),
  chip(/TPS22810/, "TI SLVSDH0C, January 2018", [/^(VIN|EN\/UVLO)$/, 18, 20], [/^VOUT$/, undefined, 20]),
  chip(/TPS22918/, "TI SLVSD76C, July 2017", [/^(VIN|ON)$/, 5.5, 6], [/^VOUT$/, undefined, 6]),
  chip(/TPS2116/, "TI SLVSFG1A, May 2021", [/^(VIN[12]|VOUT|PR1|MODE)$/, 5.5, 6]),
  chip(/TPS25751D/, "TI SLVSH93A, March 2024", [/^(VBUS|VBUS_IN|PPHV)$/, undefined, 28], [/^VIN_3V3$/, undefined, 4], [/^CC[12]$/, undefined, 26],
    [/^PP5V$/, undefined, 6], [/^(ADCIN[12]|LDO_3V3)$/, undefined, 4], [/^LDO_1V5$/, undefined, 2], [/^(~\{)?I2C[ct]_(SCL|SDA|IRQ)\}?$/i, undefined, 4]),
  // USB-C protector. C_ pins face the plug
  chip(/TPD6S300A/, "TI SLVSEL8, June 2018", [/^VPWR$/, 4.5, 5], [/^(C_CC[12]|RPD_G[12])$/, 5.5, 24], [/^C_SBU[12]$/, 4.3, 24], [/^CC[12]$/, 5.5, 6], [/^SBU[12]$/, 4.3, 6], [/^D[12]$/, 5.5, 6], [/^(~\{FLT\}|FLT)$/, 5.5, 6], [/^VBIAS$/, undefined, 24]),
  // Converters and regulators
  chip(/LM5164/, "TI SNVSAU4D, February 2026", [/^(VIN|EN\/UVLO|SW)$/, 100, 100], [/^(FB|RON)$/, undefined, 5.5], [/^BST$/, undefined, 105.5], [/^BST$/, undefined, 5.5, /^SW$/], [/^PGOOD$/, undefined, 14]),
  chip(/LM5013/, "TI SNVSCB3, October 2022", [/^(VIN|EN\/UVLO|SW)$/, 100, 100], [/^(FB|RON)$/, undefined, 5.5], [/^BST$/, undefined, 105.5], [/^BST$/, undefined, 5.5, /^SW$/], [/^PGOOD$/, undefined, 14]),
  chip(/LM5145/, "TI SNVSAI4B, November 2020", [/^(VIN|SW|ILIM|EN\/UVLO)$/, 75, 105], [/^VCC$/, 13, 14], [/^PGOOD$/, 13, 14], [/^(FB|COMP|SS\/TRK|RT)$/, undefined, 6], [/^BST$/, 88, 115], [/^BST$/, 13, 14, /^SW$/]),
  chip(/TPS56C215/, "TI SLVSD05H, June 2025", [/^VIN$/, 17, 20], [/^SW$/, undefined, 19], [/^(EN|SS|MODE|FB|PGOOD)$/, undefined, 6.5], [/^VREG5$/, undefined, 6], [/^BOOT$/, undefined, 25.5], [/^BOOT$/, undefined, 6.5, /^SW$/]),
  chip(/TPS629210/, "TI SLVSGE0B, January 2022", [/^VIN$/, 17, 18], [/^(EN|PG)$/, undefined, 18], [/^(VOS|FB\/VSET)$/, undefined, 6], [/^SW$/, undefined, 0.3, /^VIN$/]),
  chip(/LMR514[45]0/, "TI SLUSEP7, December 2022", [/^(VIN|SW)$/, 36, 38], [/^EN$/, 36, 38], [/^EN$/, undefined, 0.3, /^VIN$/], [/^(FB|RT)$/, undefined, 5.5], [/^BOOT$/, undefined, 5.5, /^SW$/], [/^PG$/, 20, 20]),
  chip(/TLV62569/, "TI SLVSDG1C, October 2017", [/^VIN$/, 5.5, 6], [/^EN$/, undefined, 6], [/^FB$/, undefined, 5.5]),
  chip(/TPS7A4001/, "TI SBVS162B, July 2015", [/^(IN|EN)$/, 100, 105], [/^OUT$/, 90, 105], [/^FB$/, undefined, 2]),
  chip(/TPS709/, "TI SBVS186H, July 2021", [/^IN$/, 30, 32], [/^(EN|OUT)$/, 6.5, 7]),
  chip(/TLV757/, "TI SBVS322C, March 2024", [/^(IN|EN)$/, 5.5, 6]),
  chip(/TLV758/, "TI SBVS351D, October 2023", [/^(IN|EN)$/, 6, 6.5], [/^FB$/, undefined, 2], [/^OUT$/, 5.5, 6.5]),
  chip(/MCP1703A/, "Microchip DS20005122B", [/^VI$/, 16, 18]),
  chip(/AP2112/, "Diodes DS39724 Rev. 2", [/^VIN$/, undefined, 6.5]),
  chip(/REF33/, "TI SBOS392I, April 2026", [/^IN$/, 5.5, 7.5]),
  // Supervisors, logic, measurement
  chip(/TPS3760/, "TI SBVS420A, September 2023", [/^(VDD|SENSE|~\{RESET\})$/, 65, 70], [/^CTR\/~\{MR\}$/, 5.5, 6]),
  chip(/TPS3700/, "TI SBVS187G, February 2019", [/^VDD$/, 18, 20], [/^OUT[AB]$/, 18, 20], [/^(INA\+|INB[-–])$/, 6.5, 7]),
  chip(/TLV6710/, "TI SNVSAV4B, October 2018", [/^VDD$/, 36, 40], [/^OUT[AB]$/, 25, 28], [/^(INA\+|INB[-–])$/, 1.7, 7]),
  chip(/TLV803Z/, "TI SBVS157E, December 2020", [/^(VDD|~\{RESET\})$/, undefined, 6.5]),
  chip(/ADS7128/, "TI SBAS868A, May 2020", [/^[AD]VDD$/, 5.5, 5.5], [/^(SCL|SDA|ALERT)$/, undefined, 5.5], [/^AIN\d$/, 0.1, 0.3, /^AVDD$/]),
  chip(/TCA4307/, "TI SCPS270B, November 2023", [/^(VCC|EN|READY|S(CL|DA)(IN|OUT))$/, 5.5, 7]),
  {
    value: /TLV320[12]/,
    sheet: "TI SBOS561C, May 2024",
    limits: [
      { pin: /^V\+$/, use: 5.5, max: 7 },
      // Inputs: up to 0.2 V above the supply in use, 0.5 V at most, or 10 mA. Outputs have no limit of their own: high, they sit at the supply, so they take what it takes.
      { pin: /^(\+|-|IN[+-])$/, to: /^V\+$/, use: 0.2, max: 0.5, floating: true },
      { pin: /^(1|OUT)$/, max: 7, floating: true },
    ],
  },
  chip(/TLV70[34]/, "TI SLVSE13J, November 2024", [/^(V\+|VCC)$/, 6.5, 7]),
  chip(/SN74LVC1G17/, "TI SCES351Y, October 2025", [/^VCC$/, undefined, 6.5]),
  chip(/SN74LVC1G74/, "TI SCES794G, September 2021", [/^VCC$/, undefined, 6.5]),
  chip(/SN74LVC1G123/, "TI SCES586E, March 2024", [/^VCC$/, undefined, 6.5]),
  chip(/SN74LVC1G08/, "TI SCES217AA, August 2026", [/^VCC$/, undefined, 6.5]),
  chip(/SN74AUP1T34/, "TI SCES841F, April 2018", [/^VCC[AB]$/, 3.6, 4]),
  chip(/SN74LVC573A/, "TI SCAS300T, December 2026", [/^VCC$/, undefined, 6.5]),
  chip(/SN74LVC1G02/, "TI SCES213Y, August 2026", [/^VCC$/, undefined, 6.5]),
  chip(/SN74LVC1G14/, "TI SCES218AA, October 2025", [/^VCC$/, undefined, 6.5]),
  chip(/SN74LVC1G332/, "TI SCES489F, November 2026", [/^VCC$/, undefined, 6.5]),
  chip(/SN74AUP1G74/, "TI SCES644D, December 2015", [/^VCC$/, 3.6, 4.6], [/^(C|D|~\{S\}|~\{R\}|~\{PRE\}|~\{CLR\})$/, 3.6, 4.6]),
  chip(/SN74HC4060/, "TI SCLS161D, September 2003", [/^VDD$/, 6, 7]),
  chip(/LMV339/, "TI SLCS136V, May 2025", [/^V\+$/, 5.5, 5.5]),
  // Only the B version. The others take 36 V. KiCad calls its outputs "~".
  chip(/LM2901B/, "TI SLCS006Z, May 2025", [/^V\+$/, 36, 38], [/^[+-]$/, undefined, 38], [/^~$/, undefined, 38]),
  chip(/MAX803/, "onsemi MAX803/D Rev. 13, August 2026", [/^VCC$/, undefined, 6]),
  chip(/CD74HC4060/, "TI SCHS207G, October 2003", [/^VDD$/, 6, 7]),
  chip(/INA228/, "TI SLYS021A, May 2022", [/^VS$/, undefined, 6], [/^(VBUS|VIN[+-])$/i, undefined, 85]),
  chip(/TMP102/, "TI SBOS397I, June 2024", [/^V\+$/, 3.6, 4]),
  // Its IN+, IN- and OUT may be 0.3 V above V+, or more at 10 mA at most. That needs a person, so they stay "not checked".
  chip(/TLV1805/, "TI SNOSD50A, January 2020", [/^V\+$/, 40, 42], [/^SHDN$/, undefined, 5.5]),
  // Inputs as on the TLV1805. The outputs are open drain.
  chip(/TLV170[14]/, "TI SBOS589D, June 2015", [/^V\+$/, 36, 40]),
  chip(/INA290/, "TI SBOS961C", [/^V\+$/, 20, 22], [/^[+-]$/, 120, 122]),
  chip(/INA180/, "TI SBOS741H, July 2022", [/^V\+$/, 5.5, 6], [/^[+-]$/, 26, 26]),
  chip(/MSPM0L1306/, "TI SLASEX0D, January 2024", [/^VDD$/, undefined, 4.1]),
  chip(/STM32G0B1/, "ST DS13560 Rev 6, February 2026", [/^(VDD|VDDIO2|VBAT)$/, undefined, 4]),
  chip(/STM32H723/, "ST DS13313 Rev 5, May 2025", [/^(VDD|VDDA|VBAT)$/, 3.6, 4]),
  chip(/STM32C031/, "ST DS13867 Rev 4, January 2024", [/^VDD$/, 3.6, 4]),
  chip(/ISM330DHCX/, "ST DS13012 Rev 7, November 2020", [/^(VDD|VDDIO)$/, 3.6, 4.8]),
  chip(/24LC512/, "Microchip DS21754M", [/^VCC$/, undefined, 6.5]),
  chip(/24AA02E48T/, "Microchip DS20002124F", [/^V_\{CC\}$/, 5.5, 6.5]),
  chip(/W25Q128JV/, "Winbond W25Q128JV Revision J, April 2024", [/^VCC$/, 3.6, 4.6]),
  chip(/24AA02/, "Microchip DS21709J", [/^VCC$/, undefined, 6.5]),
  // CAN and Ethernet
  chip(/TCAN1042HGVDRQ1/, "TI SLLSES9D, October 2021", [/^VDD$/, 5.5, 7], [/^VIO$/i, 5.5, 7], [/^CAN[HL]$/, undefined, 70]),
  chip(/TCAN1042HGVDRBRQ1/, "TI SLLSES9D, October 2021", [/^VCC$/, 5.5, 7], [/^VIO$/i, 5.5, 7], [/^CAN[HL]$/, undefined, 70]),
  chip(/ISO1042/, "TI SLLSF09F, August 2026", [/^VCC1$/, 5.5, 6, /^GND1$/], [/^VCC2$/, 5.5, 6, /^GND2$/], [/^CAN[HL]$/, undefined, 70, /^GND2$/]),
  // Its input takes 6.5 V up to 105 °C, 6.3 V above.
  chip(/UCC33420/, "TI SLUSFK1E, February 2025", [/^(VINP|EN\/~\{FLT\})$/, 5.5, 6.3, /^GNDP$/], [/^(VCC|SEL)$/, 5.7, 6.5, /^GNDS$/]),
  chip(/TCAN1042H/, "TI SLLSES7D, October 2021", [/^VDD$/, 5.5, 7], [/^VIO$/i, 5.5, 7], [/^CAN[HL]$/, undefined, 70]),
  chip(/TCAN1044/, "TI SLLSFJ3D, October 2024", [/^(VCC|VIO)$/, undefined, 6], [/^CAN[HL]$/, undefined, 58]),
  chip(/MCP2562FD/, "Microchip DS20005284A", [/^(VDD|VIO)$/i, 5.5, 7], [/^CAN[HL]$/, undefined, 58]),
  chip(/MCP2518FD/, "Microchip DS20006027B", [/^VDD$/, 5.5, 6]),
  chip(/DP83TC812/, "TI SNLS654D, July 2026", [/^(VDDA|VDDIO|VDDMAC|VSLEEP|TRD_[PM])$/, undefined, 4]),
  chip(/USB2514B/, "Microchip DS00001692E", [/^VDDA?33$/, 3.6, 4.6], [/^VBUS_DET$/, undefined, 5.5]),
  chip(/LAN7801/, "Microchip DS00002123J", [/^(VDDVARIO|VDD_SW_IN|VDD33_REG_IN|VDD33A)$/, undefined, 4.6], [/^(VDD12A|VDD12CORE)$/, undefined, 1.5]),
  // Transistors
  fet(/CSD17578Q5A/, "TI SLPS526", 30, 20),
  fet(/CSD17573Q5B/, "TI SLPS492B, April 2017", 30, 20),
  fet(/CSD19532Q5B/, "TI SLPS414B, May 2017", 100, 20),
  fet(/IPT015N10N5/, "Infineon IPT015N10N5 Rev. 2.4, May 2023", 100, 20),
  fet(/CSD19537Q3/, "TI SLPS549B, November 2022", 100, 20),
  fet(/CSD18510Q5B/, "TI SLPS632, March 2017", 40, 20),
  fet(/NTR4003N/, "onsemi NTR4003N/D Rev. 6, January 2026", 30, 20),
  fet(/AO3400A/, "AOS AO3400A Rev. 3.1, July 2023", 30, 12),
  fet(/DMN62D0U/, "Diodes DS38023 Rev. 3", 60, 20),
  fet(/FDV301N/, "onsemi FDV301N/D Rev. 10, May 2025", 25, 8, 0.3),
  fet(/DMN10H220L/, "Diodes DS36720 Rev. 6", 100, 16),
  fet(/BSS123W/, "Diodes DS30368 Rev. 14", 100, 20),
  fet(/BSS123N/, "Infineon BSS123N Rev 2.3, November 2012", 100, 20),
  fet(/BSS123(?![WN])/, "Diodes DS30366 Rev. 24", 100, 20),
  fet(/2N7002(?![A-Z])/, "Diodes DS11303 Rev. 33; onsemi 2N7002L/D Rev. 11, June 2024", 60, 20),
  pfet(/ZXMP10A13F/, "Diodes DS33596 Rev. 6", 100, 20),
  pfet(/IRF5210S/, "International Rectifier PD-97049B, August 2009", 100, 20),
  fet(/DMN3730U/, "Diodes DS35308 Rev. 3", 30, 8),
  pfet(/BSS84/, "onsemi BSS84LT1/D Rev. 14, April 2024", 50, 20),
  pfet(/DMG2305UX/, "Diodes DS36196 Rev. 8", 20, 8),
  // Two makers use this name: 300 V and 5 V at onsemi, 160 V and 6 V at Diodes. The lower figures count.
  { value: /MMBTA92/, sheet: "onsemi MMBTA92LT1/D Rev. 13, November 2026; Diodes DS30061 Rev. 15", limits: [{ pin: /^E$/, to: /^C$/, max: 160 }, { pin: /^B$/, to: /^E$/, max: 5 }] },
  npn(/MMBT3904/, "onsemi MMBT3904LT1/D Rev. 15, September 2026", 40, 6),
  npn(/MMBT5551/, "onsemi MMBT5550LT1/D Rev. 15, September 2026", 160, 6),
  npn(/MMBTA42/, "onsemi MMBTA42LT1/D Rev. 15, September 2026", 300, 6),
  // Diodes: reverse voltage. BAV99W goes by pin number: KiCad's symbol calls its anode, pin 1, "K"
  diode(/FSV20100V/, "onsemi FSV20100V/D Rev. 4, September 2024", 100),
  diode(/SS510/, "Microdiode SS52C to SS5200C Rev. 2024A3", 100),
  diode(/PDS5100H/, "Diodes DS30471 Rev. 25", 100),
  diode(/ES5D/, "Hongjiacheng ES5AC to ES5JC Rev. 2.0", 200),
  diode(/BAV21WS/, "Diodes DS30119 Rev. 24", 200),
  diode(/BAV21W(?!S)/, "Diodes DS12024 Rev. 25", 200),
  diode(/BAT54WS/, "Diodes DS30098 Rev. 14", 30),
  diode(/BAT54T1/, "onsemi BAT54T1/D Rev. 12, November 2024", 30),
  diode(/BAT54CW/, "onsemi BAT54CWT1/D Rev. 12, January 2024", 30, /^(3|K)$/, /^([12]|A)$/),
  // Also takes 250 V in short repeated peaks. That isn't used here.
  { value: /BAS21DW/, sheet: "Diodes DS30617 Rev. 15", limits: TWO.map(([pin, to]) => ({ pin, to, max: 200 })) },
  { value: /BAT54SW/, sheet: "onsemi BAT54SWT1/D Rev. 14, November 2024", limits: [{ pin: /^K$/, to: /^COM$/, max: 30 }, { pin: /^COM$/, to: /^A$/, max: 30 }] },
  { value: /BAV99W/, numbered: true, sheet: "onsemi BAV99WT1/D Rev. 11, February 2022", limits: [{ pin: /^2$/, to: /^3$/, max: 100 }, { pin: /^3$/, to: /^1$/, max: 100 }] },
  { value: /BAT54S(?!W)/, sheet: "onsemi BAT54SLT1/D Rev. 18, May 2021", limits: [{ pin: /^K$/, to: /^COM$/, max: 30 }, { pin: /^COM$/, to: /^A$/, max: 30 }] },
  { value: /BAV199/, sheet: "onsemi BAV199LT1/D Rev. 13, September 2026", limits: [{ pin: /^K$/, to: /^COM$/, max: 70 }, { pin: /^COM$/, to: /^A$/, max: 70 }] },
  // By pin number: KiCad's symbol misnames its pins. The lower figure of two makers counts, onsemi gives 100 V.
  { value: /BAV99(?!W)/, numbered: true, sheet: "Diodes DS12007 Rev. 30; onsemi BAV99LT1/D Rev. 14", limits: [{ pin: /^2$/, to: /^3$/, max: 75 }, { pin: /^3$/, to: /^1$/, max: 75 }] },
  diode(/BAV70/, "onsemi BAV70LT1/D Rev. 15, September 2026", 100),
  diode(/B5819W/, "Diodes DS30217 Rev. 23", 40),
  diode(/STPS3L60/, "ST DS2134 Rev 7, January 2020", 60),
  diode(/1N4148W(?!S)/, "Diodes DS30086 Rev. 32", 100),
  diode(/1N4148WS/, "onsemi 1N4148WS/D Rev. 4, November 2024", 75),
  diode(/S5BC/, "Diodes DS16007 Rev. 10, March 2017", 100),
  diode(/BAT46W/, "Diodes DS30044 Rev. 21", 100),
  // Clamps: the net's normal voltage has to stay below the standoff voltage
  { value: /USBLC6-2/, sheet: "ST DS4260 Rev 7, December 2021", limits: [{ pin: /^(VBUS|I\/O[12])$/, use: 5.25 }] },
  { value: /TPD4E05U06/, sheet: "TI SLVSBO7O, August 2024", limits: [{ pin: /^D[12][+-]$/, use: 5.5 }] },
  { value: /TVS1400/, sheet: "TI SLVSED3A, March 2018", limits: [{ pin: /^IN$/, use: 14 }] },
  { value: /TVS2200/, sheet: "TI SLVSED5C, August 2023", limits: [{ pin: /^IN$/, use: 22 }] },
  { value: /ESDS312/, sheet: "TI SLVSEG9C, February 2024", limits: [{ pin: /^IO[12]$/, use: 3.6 }] },
  clamp(/SMC30J13A/, "ST DS8598 Rev 8, January 2024", 13),
  clamp(/SMBJ5.0A/, "Vishay 88392, January 2024", 5),
  clamp(/SMBJ12A/, "Vishay 88392, January 2024", 12),
  clamp(/SMBJ15A/, "Vishay 88392, January 2024", 15),
  clamp(/SMBJ58A/, "Vishay 88392, January 2024", 58),
  { value: /SMBJ58CA/, sheet: "Vishay 88392, January 2024", limits: [{ pin: /^A1$/, to: /^A2$/, use: 58 }, { pin: /^A2$/, to: /^A1$/, use: 58 }] },
  clamp(/SMF58A/, "MCC SMF series Rev. 4-1, July 2024", 58),
  { value: /8.0SMDJ51CA/, sheet: "Littelfuse 8.0SMDJ, 10 June 2019", limits: [{ pin: /^A1$/, to: /^A2$/, use: 51 }, { pin: /^A2$/, to: /^A1$/, use: 51 }] },
  { value: /8.0SMDJ54CA/, sheet: "Littelfuse 8.0SMDJ, 10 June 2019", limits: [{ pin: /^A1$/, to: /^A2$/, use: 54 }, { pin: /^A2$/, to: /^A1$/, use: 54 }] },
  clamp(/5.0SMDJ18A/, "DOWO 5.0SMDJ series, no revision printed", 18),
  clamp(/SP0503BAHT/, "Tech Public SP0503BAHTG, no revision printed", 5.5),
  { value: /PESD2CANFD24LT/, sheet: "Nexperia PESD2CANFD24LT-Q, 19 July 2022", limits: [{ pin: /^A[12]$/, use: 24 }] },
  // Opto emulator. By pin number: 1 and 2 are the light, 4 and 3 collector and emitter
  { value: /ISOM8110/, numbered: true, sheet: "TI SLLSFS9G, September 2025", limits: [{ pin: /^2$/, to: /^1$/, max: 7 }, { pin: /^4$/, to: /^3$/, max: 80 }, { pin: /^3$/, to: /^4$/, max: 7 }] },
  { value: /NUP4114/, sheet: "onsemi NUP4114/D Rev. 8, December 2021", limits: [{ pin: /^(I\/O[12]|VBUS)$/, use: 5.5 }] },
  // Zeners: the leakage is only given at the first voltage. From the second on they conduct
  zener(/BZT52C5V1S/, "Diodes DS30093 Rev. 20", 2, 4.8, 5),
  zener(/BZT52C6V8S/, "Diodes DS30093 Rev. 20", 4, 6.4, 5),
  bzt52c(/BZT52C3V3(?!S)/, 1, 3.1, 3.5),
  bzt52c(/BZT52C4V7(?!S)/, 2, 4.4, 5),
  bzt52c(/BZT52C5V1(?!S)/, 2, 4.8, 5.4),
  bzt52c(/BZT52C10(?!S)/, 7, 9.4, 10.6),
  bzt52c(/BZT52C12(?!S)/, 8, 11.4, 12.7),
  bzt52c(/BZT52C15(?!S)/, 10.5, 13.8, 15.6),
  zener(/MMBZ5232BS/, "Diodes DS31039 Rev. 15", 3, 5.32, 20, TWO),
  zener(/BZT52B6V2S/, "MSKSEMI BZT52B series, no revision printed", 4, 6.08, 5),
  // Connectors: volts between neighbours
  { value: /USB4105/, connector: true, sheet: "GCT USB4105 specification Rev A3, 27 February 2023", limits: [{ use: 48, max: 48 }] },
  { value: /SM\d+B-GHS/, connector: true, sheet: "JST GH connector catalogue page, no revision printed", limits: [{ use: 50, max: 50 }] },
  { value: /XT90PW-M/, connector: true, sheet: "Amass XT90PW-M Ver. 2026V0E", limits: [{ use: 150, max: 150 }] },
  { value: /XT30PW.2.2.-M/, connector: true, sheet: "Amass XT30PW(2+2)-M product specification", limits: [{ use: 500, max: 500 }] },
  { value: /XT90PW.2.2.-M/, connector: true, sheet: "Amass XT90PW(2+2)-M product specification", limits: [{ use: 500, max: 500 }] },
];
