#!/usr/bin/env python3
"""Writes tests/fixtures/conformance/synthetic.log: invented lines for every event the parser knows,
each with its full parameter list and with one or two parameters fewer or one more, after a
COMBAT_LOG_VERSION line for every format generation. All names and GUIDs are made up."""

import sys

TIMESTAMP = "7/19/2026 19:31:59.774-6"
YEARLESS_TIMESTAMP = "7/19 19:31:59.774"

VERSIONS = [
    "COMBAT_LOG_VERSION,9,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,1.14.4,PROJECT_ID,2",
    "COMBAT_LOG_VERSION,9,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,1.15.5,PROJECT_ID,2",
    "COMBAT_LOG_VERSION,20,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,10.1.0,PROJECT_ID,1",
    "COMBAT_LOG_VERSION,21,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,11.0.2,PROJECT_ID,1",
    "COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,11.0.5,PROJECT_ID,1",
    "COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,11.2.0,PROJECT_ID,1",
    "COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.0.5,PROJECT_ID,1",
    "COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,1.60.1,PROJECT_ID,18",
]

GENERIC = 'Player-1-0000000A,"Testplayer-Realm",0x511,0x0,Creature-0-1-2-3-4-0000000001,"Test Dummy",0xa48,0x0'
SPELL = '12345,"Test Spell",0x1'
OTHER = 'Player-1-0000000B,"Otherplayer-Realm",0x511,0x0'
ADVANCED_V20 = "Creature-0-1-2-3-4-0000000001,0000000000000000,100,200,0,0,0,0,0,0,0,0,-100.50,200.25,1,1.5708,70"
ADVANCED_V22 = "Creature-0-1-2-3-4-0000000001,0000000000000000,100,200,0,0,0,-1,1,0,0|3,100|50,200|100,0|0,-100.50,200.25,1,1.5708,70"

DAMAGE = "1000,1200,-1,1,0,0,0,1,nil,nil,ST"
DAMAGE_V20 = "1000,1200,-1,1,0,0,0,1,nil,nil"
SUFFIXES = {
    "DAMAGE": DAMAGE,
    "DAMAGE_LANDED": DAMAGE,
    "DAMAGE_SUPPORT": DAMAGE + ",Player-1-0000000B",
    "DAMAGE_LANDED_SUPPORT": DAMAGE + ",Player-1-0000000B",
    "MISSED": "ABSORB,nil,500,1000,1,ST",
    "HEAL": "500,600,100,0,nil",
    "HEAL_SUPPORT": "500,600,100,0,nil,Player-1-0000000B",
    "HEAL_ABSORBED": OTHER + ',23456,"Other Spell",0x2,300,400',
    "ABSORBED": OTHER + ',23456,"Other Spell",0x2,300,400,nil',
    "ENERGIZE": "10.0000,0.0000,0,100",
    "DRAIN": "10,0,5,100",
    "LEECH": "10,0,5",
    "INTERRUPT": '23456,"Other Spell",2',
    "EMPOWER_INTERRUPT": "3",
    "DISPEL": '23456,"Other Spell",2,BUFF',
    "DISPEL_FAILED": '23456,"Other Spell",2',
    "STOLEN": '23456,"Other Spell",2,BUFF',
    "EXTRA_ATTACKS": "1",
    "AURA_APPLIED": "BUFF,5,1",
    "AURA_REMOVED": "DEBUFF,5,1",
    "AURA_APPLIED_DOSE": "BUFF,2",
    "AURA_REMOVED_DOSE": "BUFF,1",
    "AURA_REFRESH": "DEBUFF",
    "AURA_BROKEN": "DEBUFF",
    "AURA_BROKEN_SPELL": '23456,"Other Spell",2,DEBUFF',
    "CAST_START": "",
    "CAST_SUCCESS": "",
    "CAST_FAILED": '"Not yet recovered"',
    "INSTAKILL": "0",
    "DURABILITY_DAMAGE": '12345,"Test Item"',
    "DURABILITY_DAMAGE_ALL": "",
    "CREATE": "",
    "SUMMON": "",
    "EMPOWER_START": "",
    "EMPOWER_END": "3",
}

# (prefix, suffix, whether the prefix has the spell fields)
COMBAT_EVENTS = (
    [("SWING_", suffix, False) for suffix in ("DAMAGE", "DAMAGE_LANDED", "MISSED")]
    + [("RANGE_", suffix, True) for suffix in ("DAMAGE", "MISSED")]
    + [("SPELL_", suffix, True) for suffix in SUFFIXES]
    + [("SPELL_PERIODIC_", suffix, True) for suffix in ("DAMAGE", "HEAL", "ENERGIZE", "DRAIN", "LEECH", "MISSED")]
    + [("SPELL_BUILDING_", "DAMAGE", True), ("SWING_", "DAMAGE_LANDED_SUPPORT", True)]
)

SPECIAL_EVENTS = [
    "UNIT_DIED," + GENERIC + ",0",
    "UNIT_DESTROYED," + GENERIC + ",1",
    "PARTY_KILL," + GENERIC + ",0",
    "UNIT_DISSIPATES," + GENERIC + ",0",
    "SPELL_RESURRECT," + GENERIC + "," + SPELL,
    "ZONE_CHANGE,2290,\"Test Zone\",8",
    "MAP_CHANGE,2093,\"Test Map\",-1234.5,1234.5,-678.25,678.25",
    "CHALLENGE_MODE_START,\"Test Zone\",2290,375,12,[9,10,147,152]",
    "CHALLENGE_MODE_END,2290,1,12,1423854,42.612125,63.918190",
    "ENCOUNTER_START,2111,\"Test Boss\",8,5,2290",
    "ENCOUNTER_END,2111,\"Test Boss\",8,5,1,123456",
    "EMOTE,Creature-0-1-2-3-4-0000000001,\"Test Dummy\",0000000000000000,nil,Test Dummy shouts, loudly!",
    "ENCHANT_APPLIED,Player-1-0000000A,\"Testplayer-Realm\",0x511,0x0,Player-1-0000000A,\"Testplayer-Realm\",0x511,0x0,\"Test Enchant\",12345,\"Test Item\"",
    "WORLD_MARKER_PLACED,2290,1,-1234.56,789.01",
    "WORLD_MARKER_REMOVED,1",
    "STAGGER_CLEAR,Player-1-0000000A,1234.5",
    "STAGGER_PREVENTED,Player-1-0000000A,124671,1234.5",
    "DAMAGE_SHIELD," + GENERIC + "," + SPELL + "," + ADVANCED_V22 + "," + DAMAGE,
    "DAMAGE_SHIELD_MISSED," + GENERIC + "," + SPELL + ",ABSORB,nil,500,1000,1",
    "DAMAGE_SPLIT," + GENERIC + "," + SPELL + "," + ADVANCED_V22 + "," + DAMAGE,
    "SPELL_ABSORBED," + GENERIC + "," + SPELL + "," + OTHER + ',23456,"Other Spell",0x2,300,400,0',
    "SPELL_ABSORBED_SUPPORT," + GENERIC + "," + SPELL + "," + OTHER + ',23456,"Other Spell",0x2,300,400,0,Player-1-0000000B',
    "ENVIRONMENTAL_DAMAGE," + GENERIC + "," + ADVANCED_V22 + ",Falling," + DAMAGE,
    "UNIT_DISSIPATES",
    "SPELL_PERIODIC_ABSORBED," + GENERIC + "," + SPELL,
    "DAMAGE_SHIELD," + GENERIC + "," + SPELL + "," + ADVANCED_V20 + "," + DAMAGE_V20,
    "DAMAGE_SPLIT," + GENERIC + "," + SPELL + "," + ADVANCED_V20 + "," + DAMAGE_V20,
    "ENVIRONMENTAL_DAMAGE," + GENERIC + "," + ADVANCED_V20 + ",Falling," + DAMAGE_V20,
]
SPECIAL_EVENTS += [
    "UNIT_DIED,0000000000000000,nil,0x80000000,0x80000000," + guid + ',"Test Unit",0xa48,0x0,0'
    for guid in ("BattlePet-0-00000000000A", "BNetAccount-0-00000000000A", "Cast-3-1-2-3-12345-0000000001",
                 "ClientActor-1-2-3", "Follower-0-1-2-3-4-0000000001", "GameObject-0-1-2-3-4-0000000001",
                 "Pet-0-1-2-3-4-0000000001", "Vehicle-0-1-2-3-4-0000000001", "Item-1-0-0000000000000001",
                 "Vignette-0-1-2-3-4-0000000001", "Unknown-1-2", "Creature-0-1")
]
SPECIAL_EVENTS += [
    "SPELL_MISSED," + GENERIC + "," + SPELL + "," + miss_type + ",nil,500,1000,1,ST"
    for miss_type in ("BLOCK", "DEFLECT", "DODGE", "EVADE", "IMMUNE", "MISS", "PARRY", "REFLECT", "RESIST", "NOPE")
]
SPECIAL_EVENTS += [
    "COMBATANT_INFO,Player-1-0000000A,1,100,200,300,400,0,0,0,10,20,30,40,50,60,70,80,90,100,110,120,130,140,150,262,"
    "[(1,2,1),(3,4,2)],(0,0,0,0),[(12345,480,(),(1,2,3),()),(23456,0,(),(),())],[Player-1-0000000A,1459],0,0,0,0",
]


def variants(event):
    """The event with its full parameter list, one and two parameters fewer, and one more."""
    fields = event.split(",")
    yield event
    for drop in (1, 2):
        if len(fields) > drop + 1:
            yield ",".join(fields[:-drop])
    yield event + ",1"


def events():
    for prefix, suffix, has_spell in COMBAT_EVENTS:
        for advanced in ("", ADVANCED_V20, ADVANCED_V22):
            parts = [prefix + suffix, GENERIC] + ([SPELL] if has_spell else []) + ([advanced] if advanced else [])
            if SUFFIXES[suffix]:
                parts.append(SUFFIXES[suffix])
            yield ",".join(parts)
    yield from SPECIAL_EVENTS


def main():
    lines = []
    for version in VERSIONS:
        lines.append(TIMESTAMP + "  " + version)
        for event in events():
            for variant in variants(event):
                lines.append(TIMESTAMP + "  " + variant)
    lines.append(YEARLESS_TIMESTAMP + "  ZONE_CHANGE,2290,\"Test Zone\",8")
    lines.append("not a combat log line")
    lines.append("")
    sys.stdout.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
