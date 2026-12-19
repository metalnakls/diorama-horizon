//! Clientbound Diorama v0.13 messages. Only the server determines which
//! distant players and operator waypoints are visible. Never persist either.
#[path="land.rs"]
pub mod land;
use crate::waypoint::{Kind, Waypoint};
use std::collections::HashSet;

pub const CHANNEL: &str = "diorama:share";
#[derive(Default)]
pub struct Restrictions {
    pub no_radar: bool,
    pub no_teleport: bool,
    pub no_caves: bool,
    hidden: HashSet<String>,
}
#[derive(Default)]
pub struct Session {
    pub land: land::Land,
    pub restrictions: Restrictions,
    pub players: Vec<(u128, String, [i32; 3])>,
    pub pins: Vec<Waypoint>,
    pub terrain: Option<(bool, u8, u32)>,
}
struct Input<'a>(&'a [u8]);
impl Input<'_> {
    fn read<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (a, b) = self.0.split_at_checked(N)?;
        self.0 = b;
        a.try_into().ok()
    }
    fn short(&mut self) -> Option<usize> {
        Some(u16::from_be_bytes(self.read()?) as usize)
    }
    fn position(&mut self) -> Option<[i32; 3]> {
        let pos = [
            i32::from_be_bytes(self.read()?),
            i32::from_be_bytes(self.read()?),
            i32::from_be_bytes(self.read()?),
        ];
        (pos[0].unsigned_abs() <= 30_000_000
            && pos[2].unsigned_abs() <= 30_000_000
            && pos[1].unsigned_abs() <= 20_000)
            .then_some(pos)
    }
    // DataOutputStream.writeUTF counts encoded bytes, with surrogate pairs
    // encoded separately for characters outside the BMP.
    fn utf(&mut self, limit: usize) -> Option<String> {
        let n = self.short()?;
        if n > limit {
            return None;
        }
        let (s, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        let mut it = s.iter().copied();
        let mut units = Vec::with_capacity(n);
        let continuation = |x: u8| (x & 192 == 128).then_some(u16::from(x & 63));
        while let Some(b) = it.next() {
            units.push(match b {
                1..=127 => u16::from(b),
                192..=223 => {
                    let n = u16::from(b & 31) << 6 | continuation(it.next()?)?;
                    if n != 0 && n < 128 {
                        return None;
                    }
                    n
                }
                224..=239 => {
                    let n = u16::from(b & 15) << 12
                        | continuation(it.next()?)? << 6
                        | continuation(it.next()?)?;
                    if n < 2048 {
                        return None;
                    }
                    n
                }
                _ => return None,
            });
        }
        String::from_utf16(&units).ok()
    }
}
impl Session {
    pub fn visible(&self, dimension: &str) -> bool {
        !self.restrictions.hidden.contains(dimension)
    }
    pub fn receive(&mut self, bytes: &[u8]) -> Option<()> {
        if bytes.len() > 1 << 20 {
            return None;
        }
        let mut input = Input(bytes);
        let [kind] = input.read()?;
        match kind {
            0 => {
                let version = input.short()?;
                let [enabled, land] = input.read()?;
                let rate = u32::from_be_bytes(input.read()?);
                if !input.0.is_empty() || enabled > 1 {
                    return None;
                }
                self.terrain = (version == 2).then_some((enabled == 1, land, rate));
            }
            3 => self.land.receive(&mut input)?,
            5 => {
                let text = input.utf(65535)?;
                if !input.0.is_empty() {
                    return None;
                }
                let mut r = Restrictions::default();
                for line in text.lines() {
                    let Some((k, v)) = line.split_once('=') else {
                        continue;
                    };
                    match k.trim() {
                        "radar-allowed" => r.no_radar = v.trim() != "true",
                        "teleport-allowed" => r.no_teleport = v.trim() != "true",
                        "cave-maps-allowed" => r.no_caves |= v.trim() != "true",
                        // Until cave exploration masks are supported use surface only.
                        "cave-fog-of-war" => r.no_caves |= v.trim() == "true",
                        "map-off-dimensions" => {
                            for dim in v.split(',').map(str::trim).filter(|v| !v.is_empty()) {
                                r.hidden.insert(if dim.contains(':') {
                                    dim.to_owned()
                                } else {
                                    format!("minecraft:{dim}")
                                });
                            }
                        }
                        _ => {}
                    }
                }
                self.restrictions = r;
            }
            6 | 7 => {
                if input.short()? != 0 {
                    return None;
                }
                let count = input.short()?;
                if count > 4096 {
                    return None;
                }
                let mut players = Vec::new();
                let mut pins = Vec::new();
                for _ in 0..count {
                    if kind == 6 {
                        players.push((
                            u128::from_be_bytes(input.read()?),
                            input.utf(512)?,
                            input.position()?,
                        ));
                    } else {
                        let name = input.utf(1024)?;
                        let dimension = input.utf(512)?;
                        if name.chars().any(char::is_control) {
                            return None;
                        }
                        pins.push(Waypoint::new(
                            &name,
                            input.position()?,
                            &dimension,
                            0xffffd35c,
                        ));
                    }
                }
                if !input.0.is_empty() {
                    return None;
                }
                if kind == 6 {
                    self.players = players
                } else {
                    // Two pins in one packet can otherwise receive identical timestamps.
                    let mut stamp = self.pins.iter().map(|p| p.created).max().unwrap_or_default();
                    for pin in &mut pins {
                        stamp = pin.created.max(stamp.saturating_add(1));
                        pin.created = stamp;
                    }
                    self.pins = pins
                }
            }
            _ => return None,
        }
        Some(())
    }
}
/// Operator edits use the server command source position. Only send a rename's
/// removal after the server echoes the requested destination and the unchanged original.
pub fn command(old: Option<&Waypoint>, new: Option<&Waypoint>, pins: &[Waypoint]) -> Result<String, &'static str> {
    for w in old.into_iter().chain(new) {
        if w.kind != Kind::Manual || w.name.trim().is_empty() || w.name.trim() != w.name
            || w.name.chars().any(char::is_control) || w.name.encode_utf16().count() > 48 {
            return Err("Invalid shared waypoint name");
        }
    }
    if let Some(before) = old && !pins.iter().any(|w| same(w, before)) {
        return Err("Waypoint changed. Reopen the map.");
    }
    let Some(w) = new else {
        return Ok(format!("/diorama-server waypoint remove {}", old.ok_or("Missing waypoint")?.name));
    };
    if pins.iter().any(|p| p.name.to_lowercase() == w.name.to_lowercase()
        && !old.is_some_and(|o| o.name == w.name && same(o,p))) {
        return Err("Waypoint name already in use");
    }
    if w.dimension.is_empty() || !w.dimension.bytes().all(|c| c.is_ascii_lowercase()
        || c.is_ascii_digit() || b"_:/.-".contains(&c)) || w.x.unsigned_abs() > 30_000_000
        || w.z.unsigned_abs() > 30_000_000 || w.y.unsigned_abs() > 20_000 {
        return Err("Invalid waypoint position");
    }
    Ok(format!("/execute in {} positioned {} {} {} run diorama-server waypoint add {}",
               w.dimension,w.x,w.y,w.z,w.name))
}

pub fn same(a: &Waypoint,b: &Waypoint) -> bool {
    a.name == b.name && a.dimension == b.dimension && [a.x,a.y,a.z] == [b.x,b.y,b.z]
}

#[cfg(test)]
mod edits {
    use super::*;
    #[test]
    fn server_edits() {
        let mut w = Waypoint::new("One", [-9,64,3], "minecraft:the_nether", 0);
        let pins = vec![w.clone()];
        assert!(command(None, Some(&w), &pins).is_err());
        w.name = "Two words".into();
        assert_eq!(command(Some(&pins[0]), Some(&w), &pins).unwrap(),
            "/execute in minecraft:the_nether positioned -9 64 3 run diorama-server waypoint add Two words");
        assert!(command(Some(&w),None,&pins).is_err());
        w.dimension = "overworld run say hello".into();
        assert!(command(None,Some(&w),&pins).is_err());
        w.kind = Kind::Death;
        assert!(command(Some(&w),None,&[w.clone()]).is_err());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn utf(v: &mut Vec<u8>, s: &str) {
        v.extend((s.len() as u16).to_be_bytes());
        v.extend(s.as_bytes())
    }
    #[test]
    fn players_replace_atomically() {
        let mut s = Session::default();
        let mut data = vec![6, 0, 0, 0, 1];
        data.extend(9u128.to_be_bytes());
        utf(&mut data, "minecraft:overworld");
        for i in [-8i32, 1058, 16] {
            data.extend(i.to_be_bytes());
        }
        s.receive(&data).unwrap();
        assert_eq!(
            s.players[0],
            (9, "minecraft:overworld".into(), [-8, 1058, 16])
        );
        for n in 0..data.len() {
            assert!(s.receive(&data[..n]).is_none());
            assert_eq!(s.players.len(), 1)
        }
        s.receive(&[6, 0, 0, 0, 0]).unwrap();
        assert!(s.players.is_empty());
    }
    #[test]
    fn server_settings_and_pins() {
        let mut s = Session::default();
        s.receive(&[0, 0, 2, 1, 0, 0, 0, 1, 244]).unwrap();
        assert_eq!(s.terrain, Some((true, 0, 500)));
        let mut data = vec![5];
        utf(
            &mut data,
            "radar-allowed=false\ncave-fog-of-war=true\nteleport-allowed=false\nmap-off-dimensions=the_end,test:mine",
        );
        s.receive(&data).unwrap();
        assert!(!s.visible("minecraft:the_end") && !s.visible("test:mine"));
        assert!(s.restrictions.no_caves && s.restrictions.no_radar && s.restrictions.no_teleport);
        let mut data = vec![7, 0, 0, 0, 1];
        utf(&mut data, "Дом");
        utf(&mut data, "minecraft:overworld");
        data.extend([0; 12]);
        s.receive(&data).unwrap();
        assert_eq!(s.pins[0].name, "Дом");
        assert_eq!(
            Input(&[0, 6, 237, 160, 189, 237, 184, 128])
                .utf(6)
                .unwrap()
                .chars()
                .next()
                .unwrap() as u32,
            0x1f600
        );
    }
}
