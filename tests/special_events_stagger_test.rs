use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event};

#[test]
fn parse_event_given_stagger_event_returns_source_and_amount() {
    let rows = [
        (
            "Clear",
            CombatLogVersion::RETAIL_11_0_2,
            "8/14/2024 23:32:54.6402  STAGGER_CLEAR,Player-4184-00C9CE4F,81892.343750",
            "StaggerClear",
            "Player-4184-00C9CE4F",
            81892.34375,
        ),
        (
            "Prevented, before 11.1.0",
            CombatLogVersion::RETAIL_11_0_2,
            "8/27/2024 20:59:34.5502  STAGGER_PREVENTED,Player-1084-0A912E3E,76280.429688",
            "StaggerPrevented",
            "Player-1084-0A912E3E",
            76280.429688,
        ),
        (
            "Prevented, 11.1.0 and up",
            CombatLogVersion::RETAIL_11_1_0,
            "3/11/2025 19:41:15.9521  STAGGER_PREVENTED,Player-1084-0A912E3E,451253,171505.781250",
            "StaggerPrevented",
            "Player-1084-0A912E3E",
            171505.78125,
        ),
    ];

    for (name, combat_log_version, line, expected_class, expected_source_guid, expected_amount) in
        rows
    {
        // Arrange
        let mut entry = CombatLogEntry::new(line);

        // Act
        let event = entry
            .parse_event(&[], Some(combat_log_version))
            .unwrap()
            .unwrap();

        // Assert
        assert_eq!(event.class_name(), expected_class, "{name}");
        let (Event::StaggerClear(event) | Event::StaggerPrevented(event)) = event else {
            panic!("{name}");
        };
        assert_eq!(
            event.data.source_guid.as_ref().map(|guid| guid.guid()),
            Some(expected_source_guid),
            "{name}"
        );
        assert!(
            (event.data.amount - expected_amount).abs() < 0.0001,
            "{name}: {}",
            event.data.amount
        );
    }
}
