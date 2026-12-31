use super::*;

#[test]
fn catalog_capture_power_fields_match_the_native_recipe() {
    let body: Value =
        serde_json::from_str(include_str!("../../../../catalog/bodies/x70/body.json")).unwrap();
    let parts = body
        .pointer("/hardware/board/controllers/control_bus1/replies")
        .unwrap();
    assert!(
        parts["pwic_values"]
            .as_array()
            .unwrap()
            .contains(&json!([1, 0]))
    );
    assert!(
        parts["pwic_write_masks"]
            .as_array()
            .unwrap()
            .contains(&json!([1, 0x1f]))
    );
}

#[test]
fn capture_power_register_is_declared_for_both_native_and_browser_runs() {
    for overlays in [vec![], vec!["x70-110-browser-camera".into()]] {
        let prepared = prepare("x70-110-rec", &overlays).unwrap();
        let parts = &model(&prepared, "control_bus1")["options"]["parts"];
        assert!(
            parts["pwic_values"]
                .as_array()
                .unwrap()
                .contains(&json!([1, 0]))
        );
        assert!(
            parts["pwic_masks"]
                .as_array()
                .unwrap()
                .contains(&json!([1, 0x1f]))
        );
        assert!(
            parts["pwic_read_prefixes"]
                .as_array()
                .unwrap()
                .iter()
                .all(|row| row[0] != 1)
        );
    }
}

/// When POWER is turned on again before the supply is cut, the X70 writes power
/// IC registers 0x0e, 0x08 and 0x20 back. Each mask holds the fields the body's
/// own field table gives that register.
#[test]
fn power_registers_restored_by_a_wake_are_declared() {
    for overlays in [vec![], vec!["x70-110-browser-camera".into()]] {
        let prepared = prepare("x70-110-rec", &overlays).unwrap();
        let parts = &model(&prepared, "control_bus1")["options"]["parts"];
        for (register, mask) in [(0x0e, 0x01), (0x08, 0x77), (0x20, 0x1f)] {
            assert!(
                parts["pwic_values"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|row| row[0] == register)
            );
            assert!(
                parts["pwic_masks"]
                    .as_array()
                    .unwrap()
                    .contains(&json!([register, mask]))
            );
        }
        assert_eq!(parts["pwic_reply_bits"], json!([[0x20, 0x80]]));
    }
}
