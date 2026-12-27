//! The registry of supported client builds and the lineage lookup.

/// The combat log versions the parser has been verified against, as the PHP package encodes
/// them: `<combat log version><major:3><minor:3><patch:3>`, e.g. `22_012_002_000` is combat log
/// version 22 written by client 12.2.0.
pub struct CombatLogVersion;

impl CombatLogVersion {
    pub const CLASSIC: i64 = 9;
    pub const CLASSIC_TBC_2_5_5: i64 = 9_002_005_005;
    pub const CLASSIC_SOD_1_15_5: i64 = 9_001_015_005;
    pub const CLASSIC_SOD_1_15_6: i64 = 9_001_015_006;
    pub const CLASSIC_SOD_1_15_7: i64 = 9_001_015_007;
    pub const RETAIL_10_1_0: i64 = 20_010_001_000;
    pub const RETAIL_11_0_2: i64 = 21_011_000_002;
    pub const RETAIL_11_0_5: i64 = 22_011_000_005;
    pub const RETAIL_11_0_7: i64 = 22_011_000_007;
    pub const RETAIL_11_1_0: i64 = 22_011_001_000;
    pub const RETAIL_11_1_7: i64 = 22_011_001_007;
    pub const RETAIL_11_2_0: i64 = 22_011_002_000;
    pub const RETAIL_12_0_1: i64 = 22_012_000_001;
    pub const RETAIL_12_0_5: i64 = 22_012_000_005;
    pub const RETAIL_12_0_7: i64 = 22_012_000_007;
    pub const RETAIL_12_1_0: i64 = 22_012_001_000;
    pub const RETAIL_12_1_5: i64 = 22_012_001_005;
    pub const RETAIL_12_1_7: i64 = 22_012_001_007;
    pub const RETAIL_12_2_0: i64 = 22_012_002_000;
    pub const FOREVER_1_60_1: i64 = 22_001_060_001;

    /// Every registered Retail version and its registry id, in registration order.
    pub const RETAIL_ALL: &'static [(i64, u32)] = &[
        (Self::RETAIL_10_1_0, 2),
        (Self::RETAIL_11_0_2, 3),
        (Self::RETAIL_11_0_5, 4),
        (Self::RETAIL_11_0_7, 7),
        (Self::RETAIL_11_1_0, 8),
        (Self::RETAIL_11_1_7, 10),
        (Self::RETAIL_11_2_0, 11),
        (Self::RETAIL_12_0_1, 12),
        (Self::RETAIL_12_0_5, 14),
        (Self::RETAIL_12_0_7, 15),
        (Self::RETAIL_12_1_0, 16),
        (Self::RETAIL_12_1_5, 17),
        (Self::RETAIL_12_1_7, 18),
        (Self::RETAIL_12_2_0, 19),
    ];

    /// Every registered version and its registry id, in registration order.
    pub const ALL: &'static [(i64, u32)] = &[
        (Self::CLASSIC, 1),
        (Self::RETAIL_10_1_0, 2),
        (Self::RETAIL_11_0_2, 3),
        (Self::RETAIL_11_0_5, 4),
        (Self::CLASSIC_SOD_1_15_5, 5),
        (Self::CLASSIC_SOD_1_15_6, 6),
        (Self::RETAIL_11_0_7, 7),
        (Self::RETAIL_11_1_0, 8),
        (Self::CLASSIC_SOD_1_15_7, 9),
        (Self::RETAIL_11_1_7, 10),
        (Self::RETAIL_11_2_0, 11),
        (Self::RETAIL_12_0_1, 12),
        (Self::CLASSIC_TBC_2_5_5, 13),
        (Self::RETAIL_12_0_5, 14),
        (Self::RETAIL_12_0_7, 15),
        (Self::RETAIL_12_1_0, 16),
        (Self::RETAIL_12_1_5, 17),
        (Self::RETAIL_12_1_7, 18),
        (Self::RETAIL_12_2_0, 19),
        (Self::FOREVER_1_60_1, 20),
    ];

    /// The last registered Retail version: what a line is parsed with when no version is given.
    pub fn latest_retail() -> i64 {
        Self::RETAIL_ALL[Self::RETAIL_ALL.len() - 1].0
    }

    /// A registered version has been verified against real logs.
    pub fn is_registered(combat_log_version: i64) -> bool {
        Self::ALL
            .iter()
            .any(|&(version, _)| version == combat_log_version)
    }

    /// A supported version resolves to a format in every builder: it is at or above the oldest
    /// version its lineage can parse, registered or not.
    pub fn is_supported(combat_log_version: i64) -> bool {
        combat_log_version
            >= CombatLogLineage::from_combat_log_version(combat_log_version)
                .oldest_supported_combat_log_version()
    }
}

/// A family of WoW clients whose combat log formats evolve along one line. Versions of different
/// lineages are never compared to each other, so a new Classic build never falls into a Retail
/// format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CombatLogLineage {
    Classic,
    Retail,
    Forever,
}

impl CombatLogLineage {
    /// Every lineage, in declaration order.
    pub const ALL: [CombatLogLineage; 3] = [
        CombatLogLineage::Classic,
        CombatLogLineage::Retail,
        CombatLogLineage::Forever,
    ];

    /// Classic clients write combat log version 9, Retail clients 20 and up.
    const FIRST_RETAIL_COMBAT_LOG_VERSION_NUMBER: i64 = 10;

    /// WoW: Forever (project id 18) writes the combat log version number of Retail with a 1.x
    /// build. Classic Era builds are 1.x too, but those write combat log version 9.
    const FOREVER_MAJOR_VERSION: i64 = 1;

    pub fn from_combat_log_version(combat_log_version: i64) -> Self {
        if combat_log_version / 1_000_000_000 < Self::FIRST_RETAIL_COMBAT_LOG_VERSION_NUMBER {
            CombatLogLineage::Classic
        } else if combat_log_version / 1_000_000 % 1_000 == Self::FOREVER_MAJOR_VERSION {
            CombatLogLineage::Forever
        } else {
            CombatLogLineage::Retail
        }
    }

    /// The PHP enum's backing value.
    pub fn value(self) -> &'static str {
        match self {
            CombatLogLineage::Classic => "classic",
            CombatLogLineage::Retail => "retail",
            CombatLogLineage::Forever => "forever",
        }
    }

    pub fn oldest_supported_combat_log_version(self) -> i64 {
        match self {
            CombatLogLineage::Classic => CombatLogVersion::CLASSIC,
            CombatLogLineage::Retail => CombatLogVersion::RETAIL_10_1_0,
            CombatLogLineage::Forever => CombatLogVersion::FOREVER_1_60_1,
        }
    }
}
