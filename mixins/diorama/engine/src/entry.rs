use mod_api::{Hooks, KeyRegistration, Registrar, RegistrationContext};
#[derive(Default)]
struct Diorama;
#[mod_api::horizon_mod]
impl Hooks for Diorama {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for &(key, default, options) in preferences::FIELDS {
            let label = format!("diorama.setting.{key}");
            let spec = if options.is_empty() {
                mod_api::SettingSpec::toggle(key, label, default != 0)
            } else {
                let names = (0..options.len()).map(|i| format!("{label}.{i}"));
                mod_api::SettingSpec::choice(key, &label, names, default)
            };
            let _ = r.register_setting(spec);
        }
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
