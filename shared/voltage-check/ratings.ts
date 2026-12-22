// How much voltage each part takes, read from its maker's sheet. Add a part only with the sheet open, and name the document and its revision.
// `value` is matched at the start of the part's value in the Loon, for a connector anywhere in its value or footprint.
export type Limit = {
  /** Pin names, whole and without case. For connectors every contact counts, so it's left out. */
  pin?: RegExp;
  /** The pin the voltage is measured to. Ground when left out. */
  to?: RegExp;
  /** Volts in normal use. For a clamp this is its standoff voltage. */
  use?: number;
  /** Volts it survives. A clamp has none: conducting in a fault is its job. */
  max?: number;
};
export type Rating = { value: RegExp; connector?: true; sheet: string; limits: Limit[] };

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

export const RATINGS: Rating[] = [
  // Hot swap, ideal diodes, switches
  chip(/LM5050/, "TI SNVS629F, December 2019", [/^(IN|OUT|VS)$/, 75, 100], [/^GATE$/, undefined, 100], [/^OFF$/, 5.5, 7]),
  chip(/LM5069/, "TI SNVS452G, January 2020", [/^VIN$/, 80, 100], [/^(SENSE|OUT|GATE|UVLO)$/, undefined, 100], [/^PGD$/, 80, 100], [/^OVLO$/, undefined, 7]),
  chip(/TPS4811/, "TI SLUSEE5E, April 2026", [/^(VS|CS\+|CS[-–])$/, 80, 100], [/^(ISCP|SRC)$/, undefined, 100], [/^(PU|PD|G|BST)$/, undefined, 112], [/^(PU|PD|G|BST)$/, undefined, 16, /^SRC$/],
    [/^EN\/UVLO$/, 15, 20], [/^FLT_[IT]$/, 15, 20], [/^INP(_G)?$/, undefined, 20], [/^(TMR|IWRN|DIODE)$/, undefined, 5.5], [/^IMON$/, 5, 7.5]),
  chip(/LM74700/, "TI SNOSD17G, December 2020", [/^(ANODE|EN)$/, undefined, 65], [/^CATHODE$/, undefined, 75, /^ANODE$/], [/^(GATE|VCAP)$/, undefined, 15, /^ANODE$/]),
  chip(/TPS25983/, "TI SLVSHH5C, May 2026", [/^IN\b.*/, 26, 30], [/^OUT$/, undefined, 30], [/^(EN\/UVLO|OVLO)$/, 6, 7], [/^PG$/, undefined, 7]),
  chip(/TPS25947/, "TI SLVSFC9C, May 2026", [/^IN$/, 23, 28], [/^OUT$/, 23, 28], [/^EN\/UVLO$/, 5, 6.5], [/^OVLO$/, 1.5, 6.5], [/^(PG|PGTH)$/, undefined, 6.5]),
  chip(/TPS22810/, "TI SLVSDH0C, January 2018", [/^(VIN|EN\/UVLO)$/, 18, 20], [/^VOUT$/, undefined, 20]),
  chip(/TPS22918/, "TI SLVSD76C, July 2017", [/^(VIN|ON)$/, 5.5, 6], [/^VOUT$/, undefined, 6]),
  chip(/TPS2116/, "TI SLVSFG1A, May 2021", [/^(VIN[12]|VOUT|PR1|MODE)$/, 5.5, 6]),
  chip(/TPS25751D/, "TI SLVSH93A, March 2024", [/^(VBUS|VBUS_IN|PPHV)$/, undefined, 28], [/^VIN_3V3$/, undefined, 4], [/^CC[12]$/, undefined, 26]),
  // Converters and regulators
  chip(/LM5164/, "TI SNVSAU4D, February 2026", [/^(VIN|EN\/UVLO|SW)$/, 100, 100], [/^(FB|RON)$/, undefined, 5.5], [/^BST$/, undefined, 105.5], [/^BST$/, undefined, 5.5, /^SW$/], [/^PGOOD$/, undefined, 14]),
  chip(/LM5145/, "TI SNVSAI4B, November 2020", [/^(VIN|SW|ILIM|EN\/UVLO)$/, 75, 105], [/^VCC$/, 13, 14], [/^PGOOD$/, 13, 14], [/^(FB|COMP|SS\/TRK|RT)$/, undefined, 6], [/^BST$/, 88, 115], [/^BST$/, 13, 14, /^SW$/]),
  chip(/TPS56C215/, "TI SLVSD05H, June 2025", [/^VIN$/, 17, 20], [/^SW$/, undefined, 19], [/^(EN|SS|MODE|FB|PGOOD)$/, undefined, 6.5], [/^VREG5$/, undefined, 6], [/^BOOT$/, undefined, 25.5], [/^BOOT$/, undefined, 6.5, /^SW$/]),
  chip(/TPS629210/, "TI SLVSGE0B, January 2022", [/^VIN$/, 17, 18], [/^(EN|PG)$/, undefined, 18], [/^(VOS|FB\/VSET)$/, undefined, 6]),
  chip(/TLV62569/, "TI SLVSDG1C, October 2017", [/^VIN$/, 5.5, 6], [/^EN$/, undefined, 6], [/^FB$/, undefined, 5.5]),
  chip(/TPS7A4001/, "TI SBVS162B, July 2015", [/^(IN|EN)$/, 100, 105], [/^OUT$/, 90, 105], [/^FB$/, undefined, 2]),
  chip(/TPS709/, "TI SBVS186H, July 2021", [/^IN$/, 30, 32], [/^(EN|OUT)$/, 6.5, 7]),
  chip(/TLV757/, "TI SBVS322C, March 2024", [/^(IN|EN)$/, 5.5, 6]),
  chip(/MCP1703A/, "Microchip DS20005122B", [/^VI$/, 16, 18]),
  chip(/AP2112/, "Diodes DS39724 Rev. 2", [/^VIN$/, undefined, 6.5]),
  chip(/REF33/, "TI SBOS392I, April 2026", [/^IN$/, 5.5, 7.5]),
  // Supervisors, logic, measurement
  chip(/TPS3760/, "TI SBVS420A, September 2023", [/^(VDD|SENSE|~\{RESET\})$/, 65, 70], [/^CTR\/~\{MR\}$/, 5.5, 6]),
  chip(/TLV320[12]/, "TI SBOS561C, May 2024", [/^V\+$/, 5.5, 7]),
  chip(/TLV70[34]/, "TI SLVSE13J, November 2024", [/^V\+$/, 6.5, 7]),
  chip(/SN74LVC1G17/, "TI SCES351Y, October 2025", [/^VCC$/, undefined, 6.5]),
  chip(/SN74LVC1G74/, "TI SCES794G, September 2021", [/^VCC$/, undefined, 6.5]),
  chip(/SN74LVC1G123/, "TI SCES586E, March 2024", [/^VCC$/, undefined, 6.5]),
  chip(/SN74LVC1G08/, "TI SCES217AA, August 2026", [/^VCC$/, undefined, 6.5]),
  chip(/SN74AUP1T34/, "TI SCES841F, April 2018", [/^VCC[AB]$/, 3.6, 4]),
  chip(/CD74HC4060/, "TI SCHS207G, October 2003", [/^VDD$/, 6, 7]),
  chip(/INA228/, "TI SLYS021A, May 2022", [/^VS$/, undefined, 6], [/^(VBUS|VIN[+-])$/i, undefined, 85]),
  chip(/TMP102/, "TI SBOS397I, June 2024", [/^V\+$/, 3.6, 4]),
  chip(/MSPM0L1306/, "TI SLASEX0D, January 2024", [/^VDD$/, undefined, 4.1]),
  // CAN and Ethernet
  chip(/TCAN1042H/, "TI SLLSES7D, October 2021", [/^VDD$/, 5.5, 7], [/^VIO$/i, 5.5, 7], [/^CAN[HL]$/, undefined, 70]),
  chip(/TCAN1044/, "TI SLLSFJ3D, October 2024", [/^(VCC|VIO)$/, undefined, 6], [/^CAN[HL]$/, undefined, 58]),
  chip(/MCP2562FD/, "Microchip DS20005284A", [/^(VDD|VIO)$/i, 5.5, 7], [/^CAN[HL]$/, undefined, 58]),
  chip(/MCP2518FD/, "Microchip DS20006027B", [/^VDD$/, 5.5, 6]),
  chip(/DP83TC812/, "TI SNLS654D, July 2026", [/^(VDDA|VDDIO|VDDMAC|VSLEEP)$/, undefined, 4]),
  chip(/LAN7801/, "Microchip DS00002123J", [/^(VDDVARIO|VDD_SW_IN|VDD33_REG_IN|VDD33A)$/, undefined, 4.6], [/^(VDD12A|VDD12CORE)$/, undefined, 1.5]),
  // Transistors
  fet(/CSD17578Q5A/, "TI SLPS526", 30, 20),
  fet(/CSD17573Q5B/, "TI SLPS492B, April 2017", 30, 20),
  fet(/CSD19532Q5B/, "TI SLPS414B, May 2017", 100, 20),
  fet(/CSD19537Q3/, "TI SLPS549B, November 2022", 100, 20),
  fet(/FDV301N/, "onsemi FDV301N/D Rev. 10, May 2025", 25, 8, 0.3),
  // Clamps: the net's normal voltage has to stay below the standoff voltage
  { value: /USBLC6-2/, sheet: "ST DS4260 Rev 7, December 2021", limits: [{ pin: /^(VBUS|I\/O[12])$/, use: 5.25 }] },
  { value: /TPD4E05U06/, sheet: "TI SLVSBO7O, August 2024", limits: [{ pin: /^D[12][+-]$/, use: 5.5 }] },
  { value: /TVS1400/, sheet: "TI SLVSED3A, March 2018", limits: [{ pin: /^IN$/, use: 14 }] },
  { value: /TVS2200/, sheet: "TI SLVSED5C, August 2023", limits: [{ pin: /^IN$/, use: 22 }] },
  // Connectors: volts between neighbours
  { value: /SM\d+B-GHS/, connector: true, sheet: "JST GH connector catalogue page, no revision printed", limits: [{ use: 50, max: 50 }] },
];
