# Welcome to another Rust port!

I ported SunkenInTime's Diorama mod into rust to be able to use it in the minecraft Horixon launcher!

View the original mod: https://github.com/SunkenInTime/diorama
View horizon launcher: https://github.com/horizon-rust/horizon

## Local development

The native package is in `mixins/diorama/engine`. Horizon loads the engine library separately from the client. The package manifest binds client events to the map in `src/integration/runtime.rs`. The engine handles chunk snapshots, tile storage, map composition and waypoints. Build from the MCR workspace with `./dev mods diorama`. Test with a disposable profile, then check K (map), J (add waypoint) and U (waypoint list), minimap zoom, map dragging and return to gameplay. Never commit map data.

Run `cargo test --locked --lib` for the standalone engine. The local port uses the working tile store from 97cfc4f while the upstream DTL2 and context menu drafts are incomplete. The SDK reads only the package manifest under `engine/`.

### Java server integration

The common channel hook offers `diorama:share` during configuration when the server also declares it. Fabric checks receivers at join. The play registration remains for older servers. Verify settings and pins arrive after login before sending edits. `src/server.rs` reads version 2 settings, server restrictions, distant players and operator pins. The server decides which players to share. Remote positions are filtered by dimension and UUID, then replaced on each complete update and cleared on disconnect. The server owns multiplayer pins. Both maps use Diorama’s live list. Operators edit through positioned server commands. A rename waits for the replacement pin before removing the unchanged original. Death markers and legacy files stay local. Verify two clients, rejected writes and reconnects.

The current map bakes full chunks seen by the client. On a compatible dedicated server the fullscreen map requests missing chunks near the view center. Shared snapshots use the map cache only. Live chunks take precedence. Shared tiles use plains tint and daylight for now. Importing a Distant Horizons database is pending. A cave fog restriction selects the surface view until the exploration mask is supported.

Waypoints appear on the map and optional minimap only. Old world overlay preferences are ignored. Death markers stay local.

Show mobs defaults to off for both maps. The master Radar and item settings still apply. The mob filter leaves all permitted players visible regardless of team.

The map binding opens and closes the fullscreen map. Holding it does not immediately close the map. The waypoint editor keeps typing priority. Movement bindings pan the map. Space recenters it.

Use `/diorama waypoint import` to list old regular pins locally. Append a number to preview the current destination. Use `/diorama waypoint import confirm` within one minute to submit that pin. Reconnecting clears confirmation. Existing names are protected.

Fullscreen terrain fills the physical window. Controls use the safe GUI. Map input converts back to the terrain coordinate system. F3 debug text stays hidden while the full map is open and returns with the previous setting on close.

DHMaps shares the dedicated-server session and supplies its orbit center when active. Only the server’s allowed snapshots are exposed. The cache fits the 17×17 orbit window. A live client chunk supersedes a shared tile when its mesh is ready to draw. Pin commands wait for a compatible server handshake. The dedicated server stores operator pins in the world root in `diorama-web-markers.json`. Local files keep death markers and preexisting pins for confirmed import.
