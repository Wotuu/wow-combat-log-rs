use wow_combat_log::format::*;
use wow_combat_log::{CombatLogLineage, CombatLogVersion, Error};

fn resolve_class_name(builder: &str, combat_log_version: i64) -> Result<&'static str, Error> {
    fn class_name<F: Format>(combat_log_version: i64) -> Result<&'static str, Error> {
        F::resolve(combat_log_version).map(F::class_name)
    }

    match builder {
        "AdvancedData" => class_name::<AdvancedDataFormat>(combat_log_version),
        "AuraApplied" => class_name::<AuraAppliedFormat>(combat_log_version),
        "AuraRemoved" => class_name::<AuraRemovedFormat>(combat_log_version),
        "Damage" => class_name::<DamageFormat>(combat_log_version),
        "DamageLanded" => class_name::<DamageLandedFormat>(combat_log_version),
        "DamageLandedSupport" => class_name::<DamageLandedSupportFormat>(combat_log_version),
        "DamageSupport" => class_name::<DamageSupportFormat>(combat_log_version),
        "Energize" => class_name::<EnergizeFormat>(combat_log_version),
        "Missed" => class_name::<MissedFormat>(combat_log_version),
        "CombatantInfo" => class_name::<CombatantInfoFormat>(combat_log_version),
        "DamageShield" => class_name::<DamageShieldFormat>(combat_log_version),
        "DamageShieldMissed" => class_name::<DamageShieldMissedFormat>(combat_log_version),
        "DamageSplit" => class_name::<DamageSplitFormat>(combat_log_version),
        "EncounterEnd" => class_name::<EncounterEndFormat>(combat_log_version),
        "EncounterStart" => class_name::<EncounterStartFormat>(combat_log_version),
        "EnvironmentalDamage" => class_name::<EnvironmentalDamageFormat>(combat_log_version),
        "SpellAbsorbed" => class_name::<SpellAbsorbedFormat>(combat_log_version),
        "SpellAbsorbedSupport" => class_name::<SpellAbsorbedSupportFormat>(combat_log_version),
        _ => panic!("unknown builder {builder}"),
    }
}

#[test]
fn resolve_class_name_given_a_registered_version_around_a_format_change_returns_its_format() {
    let cases = [
        (
            "AdvancedDataBuilder CLASSIC",
            "AdvancedData",
            CombatLogVersion::CLASSIC,
            "AdvancedDataV9",
        ),
        (
            "AdvancedDataBuilder CLASSIC_SOD_1_15_5",
            "AdvancedData",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            "AdvancedDataV9SoD",
        ),
        (
            "AdvancedDataBuilder CLASSIC_TBC_2_5_5",
            "AdvancedData",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "AdvancedDataV9SoD",
        ),
        (
            "AdvancedDataBuilder RETAIL_10_1_0",
            "AdvancedData",
            CombatLogVersion::RETAIL_10_1_0,
            "AdvancedDataV20",
        ),
        (
            "AdvancedDataBuilder RETAIL_11_0_2",
            "AdvancedData",
            CombatLogVersion::RETAIL_11_0_2,
            "AdvancedDataV20",
        ),
        (
            "AdvancedDataBuilder RETAIL_11_0_5",
            "AdvancedData",
            CombatLogVersion::RETAIL_11_0_5,
            "AdvancedDataV22",
        ),
        (
            "AdvancedDataBuilder RETAIL_12_1_0",
            "AdvancedData",
            CombatLogVersion::RETAIL_12_1_0,
            "AdvancedDataV22",
        ),
        (
            "AdvancedDataBuilder FOREVER_1_60_1",
            "AdvancedData",
            CombatLogVersion::FOREVER_1_60_1,
            "AdvancedDataV22",
        ),
        (
            "AuraAppliedBuilder CLASSIC",
            "AuraApplied",
            CombatLogVersion::CLASSIC,
            "AuraAppliedV22",
        ),
        (
            "AuraAppliedBuilder CLASSIC_TBC_2_5_5",
            "AuraApplied",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "AuraAppliedV22",
        ),
        (
            "AuraAppliedBuilder RETAIL_10_1_0",
            "AuraApplied",
            CombatLogVersion::RETAIL_10_1_0,
            "AuraAppliedV22",
        ),
        (
            "AuraAppliedBuilder RETAIL_11_1_7",
            "AuraApplied",
            CombatLogVersion::RETAIL_11_1_7,
            "AuraAppliedV22",
        ),
        (
            "AuraAppliedBuilder RETAIL_11_2_0",
            "AuraApplied",
            CombatLogVersion::RETAIL_11_2_0,
            "AuraAppliedV22_1",
        ),
        (
            "AuraAppliedBuilder RETAIL_12_1_0",
            "AuraApplied",
            CombatLogVersion::RETAIL_12_1_0,
            "AuraAppliedV22_1",
        ),
        (
            "AuraAppliedBuilder FOREVER_1_60_1",
            "AuraApplied",
            CombatLogVersion::FOREVER_1_60_1,
            "AuraAppliedV22_1",
        ),
        (
            "AuraRemovedBuilder CLASSIC",
            "AuraRemoved",
            CombatLogVersion::CLASSIC,
            "AuraRemovedV22",
        ),
        (
            "AuraRemovedBuilder CLASSIC_TBC_2_5_5",
            "AuraRemoved",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "AuraRemovedV22",
        ),
        (
            "AuraRemovedBuilder RETAIL_10_1_0",
            "AuraRemoved",
            CombatLogVersion::RETAIL_10_1_0,
            "AuraRemovedV22",
        ),
        (
            "AuraRemovedBuilder RETAIL_11_1_7",
            "AuraRemoved",
            CombatLogVersion::RETAIL_11_1_7,
            "AuraRemovedV22",
        ),
        (
            "AuraRemovedBuilder RETAIL_11_2_0",
            "AuraRemoved",
            CombatLogVersion::RETAIL_11_2_0,
            "AuraRemovedV22_1",
        ),
        (
            "AuraRemovedBuilder RETAIL_12_1_0",
            "AuraRemoved",
            CombatLogVersion::RETAIL_12_1_0,
            "AuraRemovedV22_1",
        ),
        (
            "AuraRemovedBuilder FOREVER_1_60_1",
            "AuraRemoved",
            CombatLogVersion::FOREVER_1_60_1,
            "AuraRemovedV22_1",
        ),
        (
            "DamageLandedSupportBuilder CLASSIC",
            "DamageLandedSupport",
            CombatLogVersion::CLASSIC,
            "DamageLandedSupportV20",
        ),
        (
            "DamageLandedSupportBuilder CLASSIC_TBC_2_5_5",
            "DamageLandedSupport",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "DamageLandedSupportV20",
        ),
        (
            "DamageLandedSupportBuilder RETAIL_10_1_0",
            "DamageLandedSupport",
            CombatLogVersion::RETAIL_10_1_0,
            "DamageLandedSupportV20",
        ),
        (
            "DamageLandedSupportBuilder RETAIL_11_0_2",
            "DamageLandedSupport",
            CombatLogVersion::RETAIL_11_0_2,
            "DamageLandedSupportV20",
        ),
        (
            "DamageLandedSupportBuilder RETAIL_11_0_5",
            "DamageLandedSupport",
            CombatLogVersion::RETAIL_11_0_5,
            "DamageLandedSupportV22",
        ),
        (
            "DamageLandedSupportBuilder RETAIL_12_1_0",
            "DamageLandedSupport",
            CombatLogVersion::RETAIL_12_1_0,
            "DamageLandedSupportV22",
        ),
        (
            "DamageLandedSupportBuilder FOREVER_1_60_1",
            "DamageLandedSupport",
            CombatLogVersion::FOREVER_1_60_1,
            "DamageLandedSupportV22",
        ),
        (
            "DamageLandedBuilder CLASSIC",
            "DamageLanded",
            CombatLogVersion::CLASSIC,
            "DamageLandedV20",
        ),
        (
            "DamageLandedBuilder CLASSIC_TBC_2_5_5",
            "DamageLanded",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "DamageLandedV20",
        ),
        (
            "DamageLandedBuilder RETAIL_10_1_0",
            "DamageLanded",
            CombatLogVersion::RETAIL_10_1_0,
            "DamageLandedV20",
        ),
        (
            "DamageLandedBuilder RETAIL_11_0_2",
            "DamageLanded",
            CombatLogVersion::RETAIL_11_0_2,
            "DamageLandedV20",
        ),
        (
            "DamageLandedBuilder RETAIL_11_0_5",
            "DamageLanded",
            CombatLogVersion::RETAIL_11_0_5,
            "DamageLandedV22",
        ),
        (
            "DamageLandedBuilder RETAIL_12_1_0",
            "DamageLanded",
            CombatLogVersion::RETAIL_12_1_0,
            "DamageLandedV22",
        ),
        (
            "DamageLandedBuilder FOREVER_1_60_1",
            "DamageLanded",
            CombatLogVersion::FOREVER_1_60_1,
            "DamageLandedV22",
        ),
        (
            "DamageSupportBuilder CLASSIC",
            "DamageSupport",
            CombatLogVersion::CLASSIC,
            "DamageSupportV20",
        ),
        (
            "DamageSupportBuilder CLASSIC_TBC_2_5_5",
            "DamageSupport",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "DamageSupportV20",
        ),
        (
            "DamageSupportBuilder RETAIL_10_1_0",
            "DamageSupport",
            CombatLogVersion::RETAIL_10_1_0,
            "DamageSupportV20",
        ),
        (
            "DamageSupportBuilder RETAIL_11_0_2",
            "DamageSupport",
            CombatLogVersion::RETAIL_11_0_2,
            "DamageSupportV20",
        ),
        (
            "DamageSupportBuilder RETAIL_11_0_5",
            "DamageSupport",
            CombatLogVersion::RETAIL_11_0_5,
            "DamageSupportV22",
        ),
        (
            "DamageSupportBuilder RETAIL_12_1_0",
            "DamageSupport",
            CombatLogVersion::RETAIL_12_1_0,
            "DamageSupportV22",
        ),
        (
            "DamageSupportBuilder FOREVER_1_60_1",
            "DamageSupport",
            CombatLogVersion::FOREVER_1_60_1,
            "DamageSupportV22",
        ),
        (
            "DamageBuilder CLASSIC",
            "Damage",
            CombatLogVersion::CLASSIC,
            "DamageV20",
        ),
        (
            "DamageBuilder CLASSIC_SOD_1_15_5",
            "Damage",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            "DamageV22",
        ),
        (
            "DamageBuilder CLASSIC_TBC_2_5_5",
            "Damage",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "DamageV22",
        ),
        (
            "DamageBuilder RETAIL_10_1_0",
            "Damage",
            CombatLogVersion::RETAIL_10_1_0,
            "DamageV20",
        ),
        (
            "DamageBuilder RETAIL_11_0_2",
            "Damage",
            CombatLogVersion::RETAIL_11_0_2,
            "DamageV20",
        ),
        (
            "DamageBuilder RETAIL_11_0_5",
            "Damage",
            CombatLogVersion::RETAIL_11_0_5,
            "DamageV22",
        ),
        (
            "DamageBuilder RETAIL_12_1_0",
            "Damage",
            CombatLogVersion::RETAIL_12_1_0,
            "DamageV22",
        ),
        (
            "DamageBuilder FOREVER_1_60_1",
            "Damage",
            CombatLogVersion::FOREVER_1_60_1,
            "DamageV22",
        ),
        (
            "EnergizeBuilder CLASSIC",
            "Energize",
            CombatLogVersion::CLASSIC,
            "EnergizeV22",
        ),
        (
            "EnergizeBuilder CLASSIC_SOD_1_15_5",
            "Energize",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            "EnergizeV9",
        ),
        (
            "EnergizeBuilder CLASSIC_SOD_1_15_6",
            "Energize",
            CombatLogVersion::CLASSIC_SOD_1_15_6,
            "EnergizeV9",
        ),
        (
            "EnergizeBuilder CLASSIC_SOD_1_15_7",
            "Energize",
            CombatLogVersion::CLASSIC_SOD_1_15_7,
            "EnergizeV9",
        ),
        (
            "EnergizeBuilder CLASSIC_TBC_2_5_5",
            "Energize",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "EnergizeV9",
        ),
        (
            "EnergizeBuilder RETAIL_10_1_0",
            "Energize",
            CombatLogVersion::RETAIL_10_1_0,
            "EnergizeV22",
        ),
        (
            "EnergizeBuilder RETAIL_12_1_0",
            "Energize",
            CombatLogVersion::RETAIL_12_1_0,
            "EnergizeV22",
        ),
        (
            "EnergizeBuilder FOREVER_1_60_1",
            "Energize",
            CombatLogVersion::FOREVER_1_60_1,
            "EnergizeV22",
        ),
        (
            "MissedBuilder CLASSIC",
            "Missed",
            CombatLogVersion::CLASSIC,
            "MissedV20",
        ),
        (
            "MissedBuilder CLASSIC_SOD_1_15_5",
            "Missed",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            "MissedV9SoD",
        ),
        (
            "MissedBuilder CLASSIC_TBC_2_5_5",
            "Missed",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "MissedV9SoD",
        ),
        (
            "MissedBuilder RETAIL_10_1_0",
            "Missed",
            CombatLogVersion::RETAIL_10_1_0,
            "MissedV20",
        ),
        (
            "MissedBuilder RETAIL_11_0_2",
            "Missed",
            CombatLogVersion::RETAIL_11_0_2,
            "MissedV20",
        ),
        (
            "MissedBuilder RETAIL_11_0_5",
            "Missed",
            CombatLogVersion::RETAIL_11_0_5,
            "MissedV22",
        ),
        (
            "MissedBuilder RETAIL_12_1_0",
            "Missed",
            CombatLogVersion::RETAIL_12_1_0,
            "MissedV22",
        ),
        (
            "MissedBuilder FOREVER_1_60_1",
            "Missed",
            CombatLogVersion::FOREVER_1_60_1,
            "MissedV22",
        ),
        (
            "CombatantInfoBuilder CLASSIC",
            "CombatantInfo",
            CombatLogVersion::CLASSIC,
            "CombatantInfoV22",
        ),
        (
            "CombatantInfoBuilder CLASSIC_SOD_1_15_5",
            "CombatantInfo",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            "CombatantInfoV9SoD",
        ),
        (
            "CombatantInfoBuilder CLASSIC_TBC_2_5_5",
            "CombatantInfo",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "CombatantInfoV9SoD",
        ),
        (
            "CombatantInfoBuilder RETAIL_10_1_0",
            "CombatantInfo",
            CombatLogVersion::RETAIL_10_1_0,
            "CombatantInfoV21",
        ),
        (
            "CombatantInfoBuilder RETAIL_11_2_0",
            "CombatantInfo",
            CombatLogVersion::RETAIL_11_2_0,
            "CombatantInfoV21",
        ),
        (
            "CombatantInfoBuilder RETAIL_12_0_1",
            "CombatantInfo",
            CombatLogVersion::RETAIL_12_0_1,
            "CombatantInfoV22",
        ),
        (
            "CombatantInfoBuilder RETAIL_12_1_0",
            "CombatantInfo",
            CombatLogVersion::RETAIL_12_1_0,
            "CombatantInfoV22",
        ),
        (
            "CombatantInfoBuilder FOREVER_1_60_1",
            "CombatantInfo",
            CombatLogVersion::FOREVER_1_60_1,
            "CombatantInfoV22Forever",
        ),
        (
            "DamageShieldMissedBuilder CLASSIC",
            "DamageShieldMissed",
            CombatLogVersion::CLASSIC,
            "DamageShieldMissedV9",
        ),
        (
            "DamageShieldMissedBuilder CLASSIC_SOD_1_15_5",
            "DamageShieldMissed",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            "DamageShieldMissedV20",
        ),
        (
            "DamageShieldMissedBuilder CLASSIC_TBC_2_5_5",
            "DamageShieldMissed",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "DamageShieldMissedV20",
        ),
        (
            "DamageShieldMissedBuilder RETAIL_10_1_0",
            "DamageShieldMissed",
            CombatLogVersion::RETAIL_10_1_0,
            "DamageShieldMissedV20",
        ),
        (
            "DamageShieldMissedBuilder RETAIL_12_1_0",
            "DamageShieldMissed",
            CombatLogVersion::RETAIL_12_1_0,
            "DamageShieldMissedV20",
        ),
        (
            "DamageShieldMissedBuilder FOREVER_1_60_1",
            "DamageShieldMissed",
            CombatLogVersion::FOREVER_1_60_1,
            "DamageShieldMissedV20",
        ),
        (
            "DamageShieldBuilder CLASSIC",
            "DamageShield",
            CombatLogVersion::CLASSIC,
            "DamageShieldV9",
        ),
        (
            "DamageShieldBuilder CLASSIC_SOD_1_15_5",
            "DamageShield",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            "DamageShieldV9SoD",
        ),
        (
            "DamageShieldBuilder CLASSIC_TBC_2_5_5",
            "DamageShield",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "DamageShieldV9SoD",
        ),
        (
            "DamageShieldBuilder RETAIL_10_1_0",
            "DamageShield",
            CombatLogVersion::RETAIL_10_1_0,
            "DamageShieldV20",
        ),
        (
            "DamageShieldBuilder RETAIL_11_0_2",
            "DamageShield",
            CombatLogVersion::RETAIL_11_0_2,
            "DamageShieldV20",
        ),
        (
            "DamageShieldBuilder RETAIL_11_0_5",
            "DamageShield",
            CombatLogVersion::RETAIL_11_0_5,
            "DamageShieldV22",
        ),
        (
            "DamageShieldBuilder RETAIL_12_1_0",
            "DamageShield",
            CombatLogVersion::RETAIL_12_1_0,
            "DamageShieldV22",
        ),
        (
            "DamageShieldBuilder FOREVER_1_60_1",
            "DamageShield",
            CombatLogVersion::FOREVER_1_60_1,
            "DamageShieldV22",
        ),
        (
            "DamageSplitBuilder CLASSIC",
            "DamageSplit",
            CombatLogVersion::CLASSIC,
            "DamageSplitV20",
        ),
        (
            "DamageSplitBuilder CLASSIC_SOD_1_15_5",
            "DamageSplit",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            "DamageSplitV9SoD",
        ),
        (
            "DamageSplitBuilder CLASSIC_TBC_2_5_5",
            "DamageSplit",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "DamageSplitV9SoD",
        ),
        (
            "DamageSplitBuilder RETAIL_10_1_0",
            "DamageSplit",
            CombatLogVersion::RETAIL_10_1_0,
            "DamageSplitV20",
        ),
        (
            "DamageSplitBuilder RETAIL_11_0_2",
            "DamageSplit",
            CombatLogVersion::RETAIL_11_0_2,
            "DamageSplitV20",
        ),
        (
            "DamageSplitBuilder RETAIL_11_0_5",
            "DamageSplit",
            CombatLogVersion::RETAIL_11_0_5,
            "DamageSplitV22",
        ),
        (
            "DamageSplitBuilder RETAIL_12_1_0",
            "DamageSplit",
            CombatLogVersion::RETAIL_12_1_0,
            "DamageSplitV22",
        ),
        (
            "DamageSplitBuilder FOREVER_1_60_1",
            "DamageSplit",
            CombatLogVersion::FOREVER_1_60_1,
            "DamageSplitV22",
        ),
        (
            "EncounterEndBuilder CLASSIC",
            "EncounterEnd",
            CombatLogVersion::CLASSIC,
            "EncounterEndV9",
        ),
        (
            "EncounterEndBuilder CLASSIC_TBC_2_5_5",
            "EncounterEnd",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "EncounterEndV9",
        ),
        (
            "EncounterEndBuilder RETAIL_10_1_0",
            "EncounterEnd",
            CombatLogVersion::RETAIL_10_1_0,
            "EncounterEndV20",
        ),
        (
            "EncounterEndBuilder RETAIL_12_1_0",
            "EncounterEnd",
            CombatLogVersion::RETAIL_12_1_0,
            "EncounterEndV20",
        ),
        (
            "EncounterEndBuilder FOREVER_1_60_1",
            "EncounterEnd",
            CombatLogVersion::FOREVER_1_60_1,
            "EncounterEndV20",
        ),
        (
            "EncounterStartBuilder CLASSIC",
            "EncounterStart",
            CombatLogVersion::CLASSIC,
            "EncounterStartV9",
        ),
        (
            "EncounterStartBuilder CLASSIC_TBC_2_5_5",
            "EncounterStart",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "EncounterStartV9",
        ),
        (
            "EncounterStartBuilder RETAIL_10_1_0",
            "EncounterStart",
            CombatLogVersion::RETAIL_10_1_0,
            "EncounterStartV20",
        ),
        (
            "EncounterStartBuilder RETAIL_12_1_0",
            "EncounterStart",
            CombatLogVersion::RETAIL_12_1_0,
            "EncounterStartV20",
        ),
        (
            "EncounterStartBuilder FOREVER_1_60_1",
            "EncounterStart",
            CombatLogVersion::FOREVER_1_60_1,
            "EncounterStartV20",
        ),
        (
            "EnvironmentalDamageBuilder CLASSIC",
            "EnvironmentalDamage",
            CombatLogVersion::CLASSIC,
            "EnvironmentalDamageV9",
        ),
        (
            "EnvironmentalDamageBuilder CLASSIC_SOD_1_15_5",
            "EnvironmentalDamage",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            "EnvironmentalDamageV9SoD",
        ),
        (
            "EnvironmentalDamageBuilder CLASSIC_TBC_2_5_5",
            "EnvironmentalDamage",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "EnvironmentalDamageV9SoD",
        ),
        (
            "EnvironmentalDamageBuilder RETAIL_10_1_0",
            "EnvironmentalDamage",
            CombatLogVersion::RETAIL_10_1_0,
            "EnvironmentalDamageV20",
        ),
        (
            "EnvironmentalDamageBuilder RETAIL_11_0_2",
            "EnvironmentalDamage",
            CombatLogVersion::RETAIL_11_0_2,
            "EnvironmentalDamageV20",
        ),
        (
            "EnvironmentalDamageBuilder RETAIL_11_0_5",
            "EnvironmentalDamage",
            CombatLogVersion::RETAIL_11_0_5,
            "EnvironmentalDamageV22",
        ),
        (
            "EnvironmentalDamageBuilder RETAIL_12_1_0",
            "EnvironmentalDamage",
            CombatLogVersion::RETAIL_12_1_0,
            "EnvironmentalDamageV22",
        ),
        (
            "EnvironmentalDamageBuilder FOREVER_1_60_1",
            "EnvironmentalDamage",
            CombatLogVersion::FOREVER_1_60_1,
            "EnvironmentalDamageV22",
        ),
        (
            "SpellAbsorbedSupportBuilder CLASSIC",
            "SpellAbsorbedSupport",
            CombatLogVersion::CLASSIC,
            "SpellAbsorbedSupportV9",
        ),
        (
            "SpellAbsorbedSupportBuilder CLASSIC_TBC_2_5_5",
            "SpellAbsorbedSupport",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "SpellAbsorbedSupportV9",
        ),
        (
            "SpellAbsorbedSupportBuilder RETAIL_10_1_0",
            "SpellAbsorbedSupport",
            CombatLogVersion::RETAIL_10_1_0,
            "SpellAbsorbedSupportV20",
        ),
        (
            "SpellAbsorbedSupportBuilder RETAIL_12_1_0",
            "SpellAbsorbedSupport",
            CombatLogVersion::RETAIL_12_1_0,
            "SpellAbsorbedSupportV20",
        ),
        (
            "SpellAbsorbedSupportBuilder FOREVER_1_60_1",
            "SpellAbsorbedSupport",
            CombatLogVersion::FOREVER_1_60_1,
            "SpellAbsorbedSupportV20",
        ),
        (
            "SpellAbsorbedBuilder CLASSIC",
            "SpellAbsorbed",
            CombatLogVersion::CLASSIC,
            "SpellAbsorbedV9",
        ),
        (
            "SpellAbsorbedBuilder CLASSIC_TBC_2_5_5",
            "SpellAbsorbed",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "SpellAbsorbedV9",
        ),
        (
            "SpellAbsorbedBuilder RETAIL_10_1_0",
            "SpellAbsorbed",
            CombatLogVersion::RETAIL_10_1_0,
            "SpellAbsorbedV20",
        ),
        (
            "SpellAbsorbedBuilder RETAIL_12_1_0",
            "SpellAbsorbed",
            CombatLogVersion::RETAIL_12_1_0,
            "SpellAbsorbedV20",
        ),
        (
            "SpellAbsorbedBuilder FOREVER_1_60_1",
            "SpellAbsorbed",
            CombatLogVersion::FOREVER_1_60_1,
            "SpellAbsorbedV20",
        ),
    ];

    for (name, builder, combat_log_version, expected_class_name) in cases {
        assert_eq!(
            resolve_class_name(builder, combat_log_version),
            Ok(expected_class_name),
            "{name}"
        );
    }
}

#[test]
fn get_class_names_by_first_combat_log_version_given_every_builder_starts_each_lineage_at_its_oldest_supported_version_and_ascends()
 {
    // Arrange
    let builders = all_first_versions();

    // Act & Assert
    assert!(builders.len() >= 18);
    for (builder, first_versions_by_lineage) in builders {
        for (lineage, first_versions) in CombatLogLineage::ALL
            .into_iter()
            .zip(first_versions_by_lineage)
        {
            assert_eq!(
                first_versions.first().copied(),
                Some(lineage.oldest_supported_combat_log_version()),
                "{builder} does not start its {} formats at the oldest supported version",
                lineage.value()
            );
            let mut sorted = first_versions.clone();
            sorted.sort();
            assert_eq!(
                sorted,
                first_versions,
                "{builder} lists its {} formats out of order",
                lineage.value()
            );
            for first_version in first_versions {
                assert_eq!(
                    CombatLogLineage::from_combat_log_version(first_version),
                    lineage,
                    "{builder} lists {first_version} under {}",
                    lineage.value()
                );
            }
        }
    }
}

#[test]
fn resolve_class_name_given_an_unregistered_retail_build_newer_than_all_formats_returns_the_newest_retail_format()
 {
    // Act
    let result = MissedFormat::resolve(22_012_009_009);

    // Assert
    assert_eq!(result, Ok(MissedFormat::V22));
}

#[test]
fn resolve_class_name_given_an_unregistered_classic_build_newer_than_all_formats_returns_the_newest_classic_format()
 {
    // Act
    let result = MissedFormat::resolve(9_005_005_000);

    // Assert
    assert_eq!(result, Ok(MissedFormat::V9SoD));
}

#[test]
fn resolve_class_name_given_an_unregistered_build_between_two_formats_returns_the_older_format() {
    // Act
    let result = MissedFormat::resolve(21_011_000_003);

    // Assert
    assert_eq!(result, Ok(MissedFormat::V20));
}

#[test]
fn resolve_class_name_given_a_version_older_than_its_lineage_supports_throws_invalid_argument_exception()
 {
    // Act
    let error = MissedFormat::resolve(19_009_002_007).unwrap_err();

    // Assert
    assert_eq!(error.php_class(), "InvalidArgumentException");
    assert!(
        error
            .to_string()
            .contains("has no retail format for combat log version 19009002007"),
        "{error}"
    );
}
