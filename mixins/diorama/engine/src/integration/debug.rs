fn fullscreen_debug(visible: bool, game: &crate::game::Game<'_>) -> bool {
    visible && !(game.on("diorama") && game.mod_screen() == Some("diorama"))
}
