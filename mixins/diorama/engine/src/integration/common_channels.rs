fn diorama_common_channels(channels: &mut Vec<String>) {
    if !horizon_client::mod_list::ModList::load(std::path::Path::new(".")).is_native_disabled("diorama") {
        channels.push(diorama_engine::server::CHANNEL.to_owned());
    }
}
