//! Hardware pinout and compile-time/runtime pack variant profiles for `hart-bms-lv` rev C.
//! Matches `electronics/hart-bms-lv/hart_bms_lv.loon` (RP2350A QFN-60).

/// RP2350A GPIO pin numbers on `hart-bms-lv` rev C.
pub mod pins {
    /// I2C0 SDA — internal bus to `BQ7695202` (`0x08`) and `BQ25713` (`0x6B`).
    pub const I2C0_SDA: u8 = 0; // QFN-60 pin 2
    /// I2C0 SCL — internal bus to `BQ7695202` and `BQ25713`.
    pub const I2C0_SCL: u8 = 1; // QFN-60 pin 3
    /// External telemetry: `PACK_HDQ` (XT30PW S2 on `head`) or `I2C1_SDA` (`J5` pin 1 on `mini`).
    pub const EXT_SDA_HDQ: u8 = 2; // QFN-60 pin 4
    /// External `I2C1_SCL` (`J5` pin 2 on `mini`; unused on `head`).
    pub const EXT_SCL: u8 = 3; // QFN-60 pin 5
    /// `BQ76952` `ALERT` active-low open-drain interrupt.
    pub const AFE_ALERT: u8 = 4; // QFN-60 pin 7
    /// `BQ76952` `RST_SHUT` active-high reset (>1 s = SHUTDOWN).
    pub const AFE_RST_SHUT: u8 = 5; // QFN-60 pin 8
    /// `BQ25713` `CHRG_OK` (`head` only).
    pub const CHG_OK: u8 = 19; // QFN-60 pin 31
    /// `BQ25713` `PROCHOT` active-low (`head` only).
    pub const CHG_PROCHOT: u8 = 20; // QFN-60 pin 32
    /// 4-LED edge fuel-gauge bar: `D8` (25% / fault), `D10` (50%), `D11` (75%), `D12` (100%).
    pub const LED_SOC: [u8; 4] = [21, 22, 23, 24]; // QFN-60 pins 33..36
    /// `SW1` tactile wake / fuel-gauge / ship-mode button (active-low).
    pub const BTN_SENSE: u8 = 25; // QFN-60 pin 37
    /// `BQ25713` `IBAT` analog monitor (`ADC0`, `head` only).
    pub const CHG_IBAT_ADC: u8 = 26; // QFN-60 pin 40
}

/// Target battery pack tier sharing the `hart-bms-lv` 66 x 20 mm PCB.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum PackVariant {
    /// `skul` / `nogn` 3S1P P50B (54 Wh, 10.8 V nom / 12.45 V robot-full / 9.0 V cutoff).
    /// Populates `BQ25713` charger (`U5`), 10 A `F1` (`0453010.MR`), `PACK_HDQ` on `J3` S2.
    Head3S,
    /// `kywy` 2S1P P50B (36 Wh, 7.2 V nom / 8.30 V robot-full / 7.0 V cutoff @ 3.5 V/cell).
    /// Charger `U5` DNP, 20 A `F1` (`0456020.ER`), external I2C on `J5` (supersedes `BQ34Z100-G1`).
    Mini2S,
}

/// External host telemetry transport for the active variant.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ExternalBus {
    /// Single-wire `PACK_HDQ` over XT30PW(2+2) S2 to `nogn`.
    PackHdq,
    /// 2-pin I2C target over `J5` (`EXT_SDA_HDQ` / `EXT_SCL`) to `kywy`.
    I2cTarget { addr: u8 },
}

/// Protection, charging, and cell-count profile derived from `PackVariant`.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct PackProfile {
    pub variant: PackVariant,
    pub series_cells: u8,
    /// `BQ76952` `Settings:Configuration:VCell Mode` bitmask (SLUSE13B Table 16-3).
    /// Top cell always routes to `VC16` on `hart-bms-lv`: 3S = `0x8003`, 2S = `0x8001` (with `VC2` strapped to `VC1`).
    pub vcell_mode_mask: u16,
    /// Cell full charge target in mV (4150 mV = Muni robot-full).
    pub cell_full_mv: u16,
    /// Stop-charge threshold of the BQ76952 in mV. 4200 +/-15 mV stays 61 mV below the lowest trip (4276 mV)
    /// of the `BQ771800` backup, which blows the pack fuse for good.
    pub cell_ovp_mv: u16,
    /// Cell discharge cutoff / UVP in mV (`head` = 3000 mV, `mini` = 3500 mV to hold `nerv` 7.0 V floor).
    pub cell_uvp_mv: u16,
    /// Nominal design capacity in mAh (Molicel P50B = 5000 mAh).
    pub design_capacity_mah: u32,
    /// Continuous discharge rating in mA (`head` = 10 A, `mini` = 20 A).
    pub max_discharge_ma: i32,
    /// Onboard `BQ25713` charger charge current limit in mA (`None` when DNP on `mini`).
    pub charger_ibat_ma: Option<u16>,
    /// Onboard `BQ25713` input current limit in mA. The chip treats it as a maximum; `nogn`'s eFuse can latch off from 2310 mA.
    pub charger_iin_ma: Option<u16>,
    pub external_bus: ExternalBus,
}

impl PackProfile {
    pub const fn for_variant(variant: PackVariant) -> Self {
        match variant {
            PackVariant::Head3S => Self {
                variant,
                series_cells: 3,
                // Cell 1 = VC1-VC0 (bit 0), Cell 2 = VC2-VC1 (bit 1), Cell 3 = VC16-VC2 (bit 15)
                vcell_mode_mask: 0x8003,
                cell_full_mv: 4150,
                cell_ovp_mv: 4200,
                cell_uvp_mv: 3000,
                design_capacity_mah: 5000,
                max_discharge_ma: 10_000,
                charger_ibat_ma: Some(2000),
                charger_iin_ma: Some(1800),
                external_bus: ExternalBus::PackHdq,
            },
            PackVariant::Mini2S => Self {
                variant,
                series_cells: 2,
                // Cell 1 = VC1-VC0 (bit 0), Cell 2 = VC16-VC1 (bit 15; VC2 strapped to VC1)
                vcell_mode_mask: 0x8001,
                cell_full_mv: 4150,
                cell_ovp_mv: 4200,
                cell_uvp_mv: 3500,
                design_capacity_mah: 5000,
                max_discharge_ma: 20_000,
                charger_ibat_ma: None,
                charger_iin_ma: None,
                external_bus: ExternalBus::I2cTarget { addr: 0x55 },
            },
        }
    }

    /// Robot-full pack voltage in mV (`series_cells * cell_full_mv`).
    #[inline]
    pub const fn pack_full_mv(&self) -> u16 {
        self.series_cells as u16 * self.cell_full_mv
    }
}
