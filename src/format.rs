//! Per-version format resolution: which format of an event or a piece of event data a combat log
//! version is written in.
//!
//! Every PHP builder that picks a class by combat log version has a format enum here, one variant
//! per class it can pick, and a [`FormatTable`] listing, per lineage, the first version that uses
//! each format.

use crate::error::Error;
use crate::version::{CombatLogLineage, CombatLogVersion};

/// Per lineage, the first combat log version that uses each format, in ascending version order.
#[derive(Debug)]
pub struct FormatTable<F: 'static> {
    /// The PHP builder class name, e.g. `MissedBuilder`.
    pub builder: &'static str,
    pub classic: &'static [(i64, F)],
    pub retail: &'static [(i64, F)],
    pub forever: &'static [(i64, F)],
}

impl<F: Copy> FormatTable<F> {
    pub fn for_lineage(&self, lineage: CombatLogLineage) -> &'static [(i64, F)] {
        match lineage {
            CombatLogLineage::Classic => self.classic,
            CombatLogLineage::Retail => self.retail,
            CombatLogLineage::Forever => self.forever,
        }
    }

    /// The format with the greatest first version at or below `combat_log_version`, within the
    /// version's own lineage. A build that is not registered yet resolves to the newest format of
    /// its lineage.
    pub fn resolve(&self, combat_log_version: i64) -> Result<F, Error> {
        let lineage = CombatLogLineage::from_combat_log_version(combat_log_version);
        let mut format = None;
        for &(first_combat_log_version, candidate) in self.for_lineage(lineage) {
            if first_combat_log_version > combat_log_version {
                break;
            }
            format = Some(candidate);
        }

        format.ok_or(Error::NoFormatForVersion {
            builder: self.builder,
            lineage,
            combat_log_version,
        })
    }
}

/// A format enum: one variant per PHP class a builder can pick.
pub trait Format: Copy + 'static {
    const TABLE: FormatTable<Self>;

    /// The short PHP class name of this format, e.g. `MissedV22`.
    fn class_name(self) -> &'static str;

    /// See [`FormatTable::resolve`].
    fn resolve(combat_log_version: i64) -> Result<Self, Error> {
        Self::TABLE.resolve(combat_log_version)
    }
}

macro_rules! formats {
    ($(
        $(#[$meta:meta])*
        $name:ident, $builder:literal {
            $($variant:ident => $class:literal),+ $(,)?
        }
        classic: [$($classic_version:ident => $classic_variant:ident),+ $(,)?]
        retail: [$($retail_version:ident => $retail_variant:ident),+ $(,)?]
        forever: [$($forever_version:ident => $forever_variant:ident),+ $(,)?]
    )+) => {
        $(
            $(#[$meta])*
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
            pub enum $name {
                $($variant),+
            }

            impl Format for $name {
                const TABLE: FormatTable<Self> = FormatTable {
                    builder: $builder,
                    classic: &[$((CombatLogVersion::$classic_version, $name::$classic_variant)),+],
                    retail: &[$((CombatLogVersion::$retail_version, $name::$retail_variant)),+],
                    forever: &[$((CombatLogVersion::$forever_version, $name::$forever_variant)),+],
                };

                fn class_name(self) -> &'static str {
                    match self {
                        $($name::$variant => $class),+
                    }
                }
            }
        )+

        /// Per format table: the builder name and, per lineage in [`CombatLogLineage::ALL`]
        /// order, the first versions it lists.
        pub fn all_first_versions() -> Vec<(&'static str, [Vec<i64>; 3])> {
            vec![$(first_versions(&$name::TABLE)),+]
        }
    };
}

fn first_versions<F: Copy>(table: &FormatTable<F>) -> (&'static str, [Vec<i64>; 3]) {
    let versions = |lineage| {
        table
            .for_lineage(lineage)
            .iter()
            .map(|&(version, _)| version)
            .collect()
    };

    (
        table.builder,
        [
            versions(CombatLogLineage::Classic),
            versions(CombatLogLineage::Retail),
            versions(CombatLogLineage::Forever),
        ],
    )
}

formats! {
    /// Advanced combat logging data.
    AdvancedDataFormat, "AdvancedDataBuilder" {
        V9 => "AdvancedDataV9",
        V9SoD => "AdvancedDataV9SoD",
        V20 => "AdvancedDataV20",
        V22 => "AdvancedDataV22",
    }
    classic: [CLASSIC => V9, CLASSIC_SOD_1_15_5 => V9SoD]
    retail: [RETAIL_10_1_0 => V20, RETAIL_11_0_5 => V22]
    forever: [FOREVER_1_60_1 => V22]

    /// The `_AURA_APPLIED` suffix.
    AuraAppliedFormat, "AuraAppliedBuilder" {
        V22 => "AuraAppliedV22",
        V22_1 => "AuraAppliedV22_1",
    }
    classic: [CLASSIC => V22]
    retail: [RETAIL_10_1_0 => V22, RETAIL_11_2_0 => V22_1]
    forever: [FOREVER_1_60_1 => V22_1]

    /// The `_AURA_REMOVED` suffix.
    AuraRemovedFormat, "AuraRemovedBuilder" {
        V22 => "AuraRemovedV22",
        V22_1 => "AuraRemovedV22_1",
    }
    classic: [CLASSIC => V22]
    retail: [RETAIL_10_1_0 => V22, RETAIL_11_2_0 => V22_1]
    forever: [FOREVER_1_60_1 => V22_1]

    /// The `_DAMAGE` suffix.
    DamageFormat, "DamageBuilder" {
        V20 => "DamageV20",
        V22 => "DamageV22",
    }
    classic: [CLASSIC => V20, CLASSIC_SOD_1_15_5 => V22]
    retail: [RETAIL_10_1_0 => V20, RETAIL_11_0_5 => V22]
    forever: [FOREVER_1_60_1 => V22]

    /// The `_DAMAGE_LANDED` suffix.
    DamageLandedFormat, "DamageLandedBuilder" {
        V20 => "DamageLandedV20",
        V22 => "DamageLandedV22",
    }
    classic: [CLASSIC => V20]
    retail: [RETAIL_10_1_0 => V20, RETAIL_11_0_5 => V22]
    forever: [FOREVER_1_60_1 => V22]

    /// The `_DAMAGE_LANDED_SUPPORT` suffix.
    DamageLandedSupportFormat, "DamageLandedSupportBuilder" {
        V20 => "DamageLandedSupportV20",
        V22 => "DamageLandedSupportV22",
    }
    classic: [CLASSIC => V20]
    retail: [RETAIL_10_1_0 => V20, RETAIL_11_0_5 => V22]
    forever: [FOREVER_1_60_1 => V22]

    /// The `_DAMAGE_SUPPORT` suffix.
    DamageSupportFormat, "DamageSupportBuilder" {
        V20 => "DamageSupportV20",
        V22 => "DamageSupportV22",
    }
    classic: [CLASSIC => V20]
    retail: [RETAIL_10_1_0 => V20, RETAIL_11_0_5 => V22]
    forever: [FOREVER_1_60_1 => V22]

    /// The `_ENERGIZE` suffix.
    EnergizeFormat, "EnergizeBuilder" {
        V9 => "EnergizeV9",
        V22 => "EnergizeV22",
    }
    classic: [CLASSIC => V22, CLASSIC_SOD_1_15_5 => V9]
    retail: [RETAIL_10_1_0 => V22]
    forever: [FOREVER_1_60_1 => V22]

    /// The `_MISSED` suffix.
    MissedFormat, "MissedBuilder" {
        V9SoD => "MissedV9SoD",
        V20 => "MissedV20",
        V22 => "MissedV22",
    }
    classic: [CLASSIC => V20, CLASSIC_SOD_1_15_5 => V9SoD]
    retail: [RETAIL_10_1_0 => V20, RETAIL_11_0_5 => V22]
    forever: [FOREVER_1_60_1 => V22]

    /// The `COMBATANT_INFO` special event.
    CombatantInfoFormat, "CombatantInfoBuilder" {
        V9SoD => "CombatantInfoV9SoD",
        V21 => "CombatantInfoV21",
        V22 => "CombatantInfoV22",
        V22Forever => "CombatantInfoV22Forever",
    }
    classic: [CLASSIC => V22, CLASSIC_SOD_1_15_5 => V9SoD]
    retail: [RETAIL_10_1_0 => V21, RETAIL_12_0_1 => V22]
    forever: [FOREVER_1_60_1 => V22Forever]

    /// The `DAMAGE_SHIELD` special event.
    DamageShieldFormat, "DamageShieldBuilder" {
        V9 => "DamageShieldV9",
        V9SoD => "DamageShieldV9SoD",
        V20 => "DamageShieldV20",
        V22 => "DamageShieldV22",
    }
    classic: [CLASSIC => V9, CLASSIC_SOD_1_15_5 => V9SoD]
    retail: [RETAIL_10_1_0 => V20, RETAIL_11_0_5 => V22]
    forever: [FOREVER_1_60_1 => V22]

    /// The `DAMAGE_SHIELD_MISSED` special event.
    DamageShieldMissedFormat, "DamageShieldMissedBuilder" {
        V9 => "DamageShieldMissedV9",
        V20 => "DamageShieldMissedV20",
    }
    classic: [CLASSIC => V9, CLASSIC_SOD_1_15_5 => V20]
    retail: [RETAIL_10_1_0 => V20]
    forever: [FOREVER_1_60_1 => V20]

    /// The `DAMAGE_SPLIT` special event.
    DamageSplitFormat, "DamageSplitBuilder" {
        V9SoD => "DamageSplitV9SoD",
        V20 => "DamageSplitV20",
        V22 => "DamageSplitV22",
    }
    classic: [CLASSIC => V20, CLASSIC_SOD_1_15_5 => V9SoD]
    retail: [RETAIL_10_1_0 => V20, RETAIL_11_0_5 => V22]
    forever: [FOREVER_1_60_1 => V22]

    /// The `ENCOUNTER_END` special event.
    EncounterEndFormat, "EncounterEndBuilder" {
        V9 => "EncounterEndV9",
        V20 => "EncounterEndV20",
    }
    classic: [CLASSIC => V9]
    retail: [RETAIL_10_1_0 => V20]
    forever: [FOREVER_1_60_1 => V20]

    /// The `ENCOUNTER_START` special event.
    EncounterStartFormat, "EncounterStartBuilder" {
        V9 => "EncounterStartV9",
        V20 => "EncounterStartV20",
    }
    classic: [CLASSIC => V9]
    retail: [RETAIL_10_1_0 => V20]
    forever: [FOREVER_1_60_1 => V20]

    /// The `ENVIRONMENTAL_DAMAGE` special event.
    EnvironmentalDamageFormat, "EnvironmentalDamageBuilder" {
        V9 => "EnvironmentalDamageV9",
        V9SoD => "EnvironmentalDamageV9SoD",
        V20 => "EnvironmentalDamageV20",
        V22 => "EnvironmentalDamageV22",
    }
    classic: [CLASSIC => V9, CLASSIC_SOD_1_15_5 => V9SoD]
    retail: [RETAIL_10_1_0 => V20, RETAIL_11_0_5 => V22]
    forever: [FOREVER_1_60_1 => V22]

    /// The `SPELL_ABSORBED` special event.
    SpellAbsorbedFormat, "SpellAbsorbedBuilder" {
        V9 => "SpellAbsorbedV9",
        V20 => "SpellAbsorbedV20",
    }
    classic: [CLASSIC => V9]
    retail: [RETAIL_10_1_0 => V20]
    forever: [FOREVER_1_60_1 => V20]

    /// The `SPELL_ABSORBED_SUPPORT` special event.
    SpellAbsorbedSupportFormat, "SpellAbsorbedSupportBuilder" {
        V9 => "SpellAbsorbedSupportV9",
        V20 => "SpellAbsorbedSupportV20",
    }
    classic: [CLASSIC => V9]
    retail: [RETAIL_10_1_0 => V20]
    forever: [FOREVER_1_60_1 => V20]
}
