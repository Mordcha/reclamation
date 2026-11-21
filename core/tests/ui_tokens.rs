//! The test screen's stylesheet has to use the same tones the contrast
//! unit test already checked, plus 48px tap targets and 17px body text.

#[test]
fn stylesheet_uses_checked_palette_and_tap_size() {
    let css = include_str!("../../ui/app.css").to_ascii_lowercase();
    for tone in reclamation_core::test_screen_tones() {
        assert!(
            css.contains(&tone.fg.to_ascii_lowercase()),
            "stylesheet missing {}",
            tone.fg
        );
        assert!(
            css.contains(&tone.bg.to_ascii_lowercase()),
            "stylesheet missing {}",
            tone.bg
        );
    }
    assert!(css.contains("min-height: 48px"));
    assert!(css.contains("min-width: 48px"));
    assert!(css.contains("font-size: 17px"));
    let html = include_str!("../../ui/index.html");
    assert!(!html.to_ascii_lowercase().contains("leaflet"));
    assert!(html.contains("Take photo"));
    assert!(html.contains("Map works offline"));
    assert!(html.contains("Home") && html.contains("Photos") && html.contains("Map"));
    let js = include_str!("../../ui/app.js");
    assert!(!js.contains("http://") && !js.contains("https://"));
    assert!(js.contains("leaflet: false"));
}
