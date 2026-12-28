use crate::ui::{app_icon, icon_payload};

#[test]
fn embedded_icon_has_a_valid_small_resource() {
    let payload = app_icon(16, 16).unwrap();
    assert!(payload.starts_with(b"\x89PNG\r\n\x1a\n") || payload.starts_with(&40u32.to_le_bytes()));
    let icon_bytes = include_bytes!("../../../assets/bo_music.ico");
    assert!(icon_payload(&icon_bytes[..8], 16, 16).is_none());
    let sidebar = app_icon(32, 32).unwrap();
    assert!(sidebar.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert_eq!(&sidebar[16..24], &[0, 0, 0, 32, 0, 0, 0, 32]);
}
