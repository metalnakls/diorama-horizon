// The minimap in its corner.
fn diorama_hud(
    game: &crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    corners: &mut horizon_client::extras_hud::Corners,
) {
    crate::game::diorama::hud(game, batch, corners);
}
