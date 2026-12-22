//! Precharge rule for both boards: the main FETs close on bus voltage only, never on a timer.
//! The BQ76952 does the closing. Its own timeout closes them into a low bus, so it stays off (0 = none).
//! Not wired into a controller yet: neither board has the program for it.

/// One board's numbers.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Rule {
    /// The bus counts as up within this much of the pack, in 10 mV.
    pub delta_10mv: u16,
    /// How long a bus may take before giving up.
    pub limit_ms: u32,
}

/// Head pack, agreed with nogn: 0.5 V, 0.75 s.
pub const HEAD: Rule = Rule { delta_10mv: 50, limit_ms: 750 };
/// Body packs: 2.5 V, 2 s. The slowest known bus (107 uF through 1.5 kOhm) needs about 0.5 s.
pub const BODY: Rule = Rule { delta_10mv: 250, limit_ms: 2_000 };

impl Rule {
    /// BQ76952 data memory (SLUUBY2B Table 13-37): `(address, value, bytes)`.
    /// FET Options: TI's default 0x0D plus PDSG_EN (bit 4). Without it the chip skips precharge and closes at once.
    /// Then its timeout off, and close on voltage.
    pub const fn settings(&self) -> [(u16, u16, usize); 3] {
        [(0x9308, 0x1D, 1), (0x930E, 0, 1), (0x930F, self.delta_10mv, 1)]
    }
}

/// Time the output must stay off before another try (nogn's load switch needs it).
pub const OFF_MS: u32 = 1_000;

/// What to do with the FETs.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Precharge {
    /// Everything off.
    Off { since: u32 },
    /// The bus is charging.
    Rising { since: u32 },
    /// The chip has closed the main FETs.
    Closed,
    /// The bus never rose: everything off, and report it. Only `start` leaves this state.
    GaveUp { since: u32 },
}

impl Precharge {
    /// A deliberate start: power-up, or a reset by a person. Refused until the output has been off long enough.
    pub fn start(self, now: u32) -> Self {
        match self {
            Self::Off { since } | Self::GaveUp { since } if now.wrapping_sub(since) >= OFF_MS => Self::Rising { since: now },
            other => other,
        }
    }

    /// Call every poll with the chip's own main-FET status.
    pub fn poll(self, rule: &Rule, now: u32, main_closed: bool) -> Self {
        match self {
            Self::Rising { .. } if main_closed => Self::Closed,
            Self::Rising { since } if now.wrapping_sub(since) >= rule.limit_ms => Self::GaveUp { since: now },
            other => other,
        }
    }

    /// Whether the chip may drive its FETs.
    pub const fn fets_allowed(self) -> bool {
        matches!(self, Self::Rising { .. } | Self::Closed)
    }

    /// Reported as a fault.
    pub const fn failed(self) -> bool {
        matches!(self, Self::GaveUp { .. })
    }
}
