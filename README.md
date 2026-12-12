# Welcome to another Rust port!

I ported SunkenInTime's Diorama mod into rust to be able to use it in the minecraft Horixon launcher!

View the original mod: https://github.com/SunkenInTime/diorama
View horizon launcher: https://github.com/horizon-rust/horizon

## Local development

The native package is in `mixins/diorama/engine`. Horizon loads the engine library separately from the client. The package manifest binds client events to the map in `src/integration/runtime.rs`. The engine handles chunk snapshots, tile storage, map composition and waypoints. Build from the MCR workspace with `./dev mods diorama`. Test with a disposable profile, then check M, B and U, minimap zoom, map dragging and return to gameplay. Never commit map data.

Run `cargo test --locked --lib` for the standalone engine. The local port uses the working tile store from 97cfc4f while the upstream DTL2 and context menu drafts are incomplete. The SDK reads only the package manifest under `engine/`.
