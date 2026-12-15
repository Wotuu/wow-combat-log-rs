//! The dump against the PHP package's `bin/wow-combat-log dump` output for the same lines. The
//! `.php.ndjson` files are that tool's output, written by it; `scripts/conformance.sh` regenerates
//! the comparison for any log.

use std::fs;
use std::path::Path;

use wow_combat_log::dump::dump_contents;

fn assert_dump_matches_php(name: &str) {
    // Arrange
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/conformance");
    let contents = fs::read_to_string(directory.join(format!("{name}.log"))).unwrap();
    let expected = fs::read_to_string(directory.join(format!("{name}.php.ndjson"))).unwrap();

    // Act
    let dump = dump_contents(&contents);

    // Assert
    assert_eq!(dump.lines().count(), expected.lines().count());
    for (index, (line, expected_line)) in dump.lines().zip(expected.lines()).enumerate() {
        assert_eq!(line, expected_line, "line {}", index + 1);
    }
    assert_eq!(dump, expected);
}

#[test]
fn dump_contents_given_php_test_suite_lines_returns_php_dump() {
    assert_dump_matches_php("php-tests");
}

#[test]
fn dump_contents_given_synthetic_lines_for_every_format_returns_php_dump() {
    assert_dump_matches_php("synthetic");
}

#[test]
fn dump_contents_given_documented_example_returns_documented_dump() {
    // Arrange
    let contents = concat!(
        "5/15/2024 21:20:13.0450  COMBAT_LOG_VERSION,20,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,10.1.0,PROJECT_ID,1\n",
        "5/15/2024 21:20:13.0450  UNIT_DIED,0000000000000000,nil,0x80000000,0x80000000,Creature-0-4242-1754-18905-36830-000045142C,\"Wrathbone Laborer\",0xa48,0x0,0\n",
    );

    // Act
    let dump = dump_contents(contents);

    // Assert
    let unit_died = dump.lines().nth(1).unwrap();
    assert_eq!(
        unit_died,
        concat!(
            r#"{"event":"UnitDied","getCombatLogVersion":20010001000,"#,
            r#""getTimestamp":{"raw":"5/15/2024 21:20:13.0450","iso":"2024-05-15T21:20:13.045"},"#,
            r#""getEventName":"UNIT_DIED","getRawEvent":"5/15/2024 21:20:13.0450  UNIT_DIED,0000000000000000,nil,0x80000000,0x80000000,Creature-0-4242-1754-18905-36830-000045142C,\"Wrathbone Laborer\",0xa48,0x0,0","#,
            r#""getOptionalParameterCount":0,"#,
            r#""getGenericData":{"class":"GenericDataAll","getSourceGuidRaw":"0000000000000000","getSourceGuid":null,"getSourceName":"nil","getSourceFlags":"0x80000000","getSourceRaidFlags":"0x80000000","getDestGuidRaw":"Creature-0-4242-1754-18905-36830-000045142C","#,
            r#""getDestGuid":{"class":"Creature","getGuid":"Creature-0-4242-1754-18905-36830-000045142C","getUnitType":"Creature","getUnknown1":0,"getServerId":4242,"getInstanceId":1754,"getZoneUID":18905,"getId":36830,"getSpawnUID":"000045142C"},"#,
            r#""getDestName":"Wrathbone Laborer","getDestFlags":"0xa48","getDestRaidFlags":"0x0","getParameterCount":8,"getOptionalParameterCount":0},"#,
            r#""isUnconsciousOnDeath":false,"getParameterCount":9}"#,
        )
    );
}
