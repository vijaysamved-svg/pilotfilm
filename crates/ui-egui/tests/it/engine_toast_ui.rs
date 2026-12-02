//! An engine toast (#2443) reaches the status bar, for a message and for an error.

use egui_kittest::Harness;
use pilotfilm_engine::Session;
use pilotfilm_ui_egui::PilotfilmApp;

fn harness() -> Harness<'static, PilotfilmApp> {
    let app = PilotfilmApp::new(Session::default());
    let mut harness = Harness::builder().with_size(egui::vec2(1200.0, 800.0)).with_max_steps(10_000).build_eframe(move |cc| {
        pilotfilm_ui_egui::framework::install_headless(&cc.egui_ctx);
        app
    });
    for _ in 0..3 {
        harness.step();
    }
    harness
}

#[test]
fn engine_toasts_show_in_the_status_bar() {
    let mut h = harness();
    h.state_mut().session.toast("Saved the thing");
    for _ in 0..2 {
        h.step();
    }
    assert_eq!(h.state().ui.status, "Saved the thing");
    h.state_mut().session.error_toast("test", "It failed");
    for _ in 0..2 {
        h.step();
    }
    assert_eq!(h.state().ui.status, "It failed");
}
