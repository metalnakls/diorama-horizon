// Keys on the fullscreen map: caves, the slice, back to the player.
fn diorama_screen_key(
    repeat: bool,
    game: &crate::game::Game<'_>,
    screen: &mod_api::ScreenView<'_>,
    key: &str,
    canceled: &mut bool,
) {
    crate::game::diorama::screen_key(repeat, game, screen, key, canceled);
}
