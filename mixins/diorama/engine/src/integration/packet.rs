fn diorama_packet(game: &Game<'_>, packet: &horizon_protocol::packets::play::Clientbound) {
    if let horizon_protocol::packets::play::Clientbound::CustomPayload(p) = packet
        && p.channel == diorama_engine::server::CHANNEL
        && game.on("diorama")
    {
        crate::game::diorama::receive(&p.data);
    }
}
