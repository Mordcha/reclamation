//! The product screens use Face's locked Paper tokens, not the spike palette.

#[test]
fn stylesheet_uses_locked_paper_tokens() {
    let css = format!(
        "{}\n{}\n{}\n{}",
        include_str!("../../ui/shared/base.css"),
        include_str!("../../ui/shared/layout.css"),
        include_str!("../../ui/style.css"),
        include_str!("../../ui/ops.css"),
    );
    let css_lower = css.to_ascii_lowercase();
    for tone in reclamation_core::test_screen_tones() {
        assert!(
            css_lower.contains(&tone.fg.to_ascii_lowercase()),
            "stylesheet missing {}",
            tone.fg
        );
        assert!(
            css_lower.contains(&tone.bg.to_ascii_lowercase()),
            "stylesheet missing {}",
            tone.bg
        );
    }
    assert!(css.contains("min-height:48px") || css.contains("min-height: 48px"));
    assert!(css.contains("min-width:48px") || css.contains("min-width: 48px"));
    assert!(css.contains("font-size:16px") || css.contains("font-size: 16px"));
    assert!(css.contains("font-size:17px") || css.contains("font-size: 17px"));
    for invented in ["#0f4c81", "#6b3e00", "#7a2e22", "#4b4a47"] {
        assert!(
            !css_lower.contains(invented),
            "spike color {invented} is still in the stylesheet"
        );
    }
    let html = include_str!("../../ui/index.html");
    assert!(!html.to_ascii_lowercase().contains("leaflet"));
    assert!(html.contains("shared/app.js"));
    assert!(html.contains("fonts/inter.css"));
    let js = include_str!("../../ui/shared/app.js");
    for banned in [
        "Measure scroll",
        "p95",
        "Load 500",
        "DEMO",
        "Share log",
        "Open this sample",
        "disclaimer",
        "leaflet",
        "Project name 1",
    ] {
        assert!(!js.contains(banned), "product script contains {banned}");
        assert!(!html.contains(banned), "product page contains {banned}");
    }
}
