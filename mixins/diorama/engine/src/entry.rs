use mod_api::{Hooks, KeyRegistration, Registrar, RegistrationContext};
#[derive(Default)]
struct Diorama;
#[mod_api::horizon_mod]
impl Hooks for Diorama {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_key_mapping(
            KeyRegistration::new("map", "key.keyboard.m").label("diorama.key.map"),
        );
        r.register_key_mapping(
            KeyRegistration::new("zoom_in", "key.keyboard.equal").label("diorama.key.zoom_in"),
        );
        r.register_key_mapping(
            KeyRegistration::new("zoom_out", "key.keyboard.minus").label("diorama.key.zoom_out"),
        );
        r.register_key_mapping(
            KeyRegistration::new("waypoint", "key.keyboard.j").label("diorama.key.waypoint"),
        );
        r.register_key_mapping(
            KeyRegistration::new("waypoints", "key.keyboard.u").label("diorama.key.waypoints"),
        );
        r.register_key_mapping(
            KeyRegistration::new("toggle_minimap", "key.keyboard.unknown")
                .label("diorama.key.toggle_minimap"),
        );
    }
}
