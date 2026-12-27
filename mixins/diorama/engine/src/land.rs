use super::Input;
use crate::chunk::ChunkSnapshot;
use crate::looks::{BlockLooks, Kind, TintKind};
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

// The height is the top face, in world coordinates. Zero alpha denotes a void column.
pub type Surface = [(i32, u32); 256];
pub fn surface(chunk: &ChunkSnapshot, looks: &BlockLooks, roof: Option<i32>) -> Box<Surface> {
    let top = roof.map_or(chunk.top_y, |y| y.min(chunk.top_y));
    Box::new(std::array::from_fn(|i| {
        for y in (chunk.min_y()..top).rev() {
            let id = chunk.state((i % 16) as i32, y, (i / 16) as i32, 0);
            if matches!(looks.kind(id), Kind::Air | Kind::Plant) {
                continue;
            }
            let j = id as usize;
            let tint = match looks.tint[j] {
                TintKind::None => looks.constant_tint[j].unwrap_or(0xffffff),
                TintKind::Grass => chunk.tints.grass[i],
                TintKind::Foliage => chunk.tints.foliage[i],
                TintKind::DryFoliage => chunk.tints.dry_foliage[i],
                TintKind::Water => chunk.tints.water[i],
            };
            let w = looks.top_tint_weight[j];
            let channel = |shift: u32| {
                let c = |v: u32| ((v >> shift) & 255) as f32;
                (c(looks.top[j]) * (1. - w) + c(looks.top_tinted[j]) * c(tint) * w / 255.).round()
                    as u32
            };
            return (
                y + 1,
                0xff000000 | channel(16) | (channel(8) << 8) | (channel(0) << 16),
            );
        }
        (0, 0)
    }))
}
type Key = (i32, i32);
const RADIUS: i32 = 8;
const WINDOW: usize = (2 * RADIUS + 1).pow(2) as usize;

fn distance(a: Key, b: Key) -> u32 {
    a.0.abs_diff(b.0).max(a.1.abs_diff(b.1))
}

#[derive(Default)]
pub struct Land {
    dimension: String,
    pending: HashMap<Key, Instant>,
    next: Option<Instant>,
    ready: VecDeque<(Key, Vec<u8>)>,
    center: Key,
    surfaces: HashMap<Key, Box<Surface>>,
}
pub fn inflate(bytes: &[u8]) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut data = Vec::new();
    flate2::read::ZlibDecoder::new(bytes)
        .take(2_097_153)
        .read_to_end(&mut data)
        .ok()?;
    (data.len() <= 2_097_152).then_some(data)
}
impl Land {
    pub fn request(
        &mut self,
        dim: &str,
        center: Key,
        known: impl Fn(Key) -> bool,
    ) -> Option<Vec<u8>> {
        if dim.len() > 256 || !dim.is_ascii() {
            return None;
        }
        if self.dimension != dim {
            *self = Self {
                dimension: dim.into(),
                ..Default::default()
            };
        }
        self.center = center;
        let now = Instant::now();
        if self.next.is_some_and(|t| t > now) {
            return None;
        }
        self.next = Some(now + Duration::from_millis(500));
        self.pending
            .retain(|&key, t| *t > now && distance(key, center) <= RADIUS as u32);
        if self.ready.len() >= 8 {
            return None;
        }
        let mut out = vec![3];
        out.extend((dim.len() as u16).to_be_bytes());
        out.extend(dim.as_bytes());
        out.extend([1, 0, 0]);
        let n = out.len() - 1;
        for r in 0i32..=RADIUS {
            for dx in -r..=r {
                for dz in -r..=r {
                    if dx.abs().max(dz.abs()) != r {
                        continue;
                    }
                    let key = (center.0.checked_add(dx)?, center.1.checked_add(dz)?);
                    if self.pending.contains_key(&key)
                        || known(key)
                        || self.surfaces.contains_key(&key)
                        || self.ready.iter().any(|(k, _)| *k == key)
                    {
                        continue;
                    }
                    self.pending.insert(key, now + Duration::from_secs(30));
                    out.extend(key.0.to_be_bytes());
                    out.extend(key.1.to_be_bytes());
                    out[n] += 1;
                    if out[n] == 8 {
                        return Some(out);
                    }
                }
            }
        }
        (out[n] > 0).then_some(out)
    }
    pub(super) fn receive(&mut self, i: &mut Input<'_>) -> Option<()> {
        if i.utf(256)? != self.dimension {
            return None;
        }
        let key = (i32::from_be_bytes(i.read()?), i32::from_be_bytes(i.read()?));
        let stamp = i32::from_be_bytes(i.read()?);
        let len = u32::from_be_bytes(i.read()?) as usize;
        if !self.pending.contains_key(&key)
            || len != i.0.len()
            || len > 524288
            || self.ready.len() >= 16
        {
            return None;
        }
        if len > 0 && stamp != 0 {
            // Only missing or unanswered requests need a retry delay.
            self.pending.remove(&key);
            self.ready.push_back((key, i.0.to_vec()));
        }
        Some(())
    }
    pub fn take(&mut self, dim: &str) -> Option<(Key, Vec<u8>)> {
        if self.dimension != dim {
            return None;
        }
        self.ready.pop_front()
    }
    pub fn surfaces(&self, dim: &str) -> Option<&HashMap<Key, Box<Surface>>> {
        (self.dimension == dim).then_some(&self.surfaces)
    }
    pub fn forget_live(&mut self, known: impl Fn(Key) -> bool) {
        self.surfaces.retain(|&key, _| !known(key));
    }
    pub fn remember(&mut self, key: Key, surface: Box<Surface>) -> Option<Key> {
        self.surfaces.insert(key, surface);
        // All 17×17 tiles can be remote. When panning, retire a tile outside
        // the new window even if a delayed response just inserted it.
        if self.surfaces.len() > WINDOW {
            let old = *self
                .surfaces
                .keys()
                .max_by_key(|&&k| distance(k, self.center))?;
            self.surfaces.remove(&old);
            Some(old)
        } else {
            None
        }
    }
}
#[test]
fn scoped_requests() {
    let mut land = Land::default();
    let packet = land.request("x", (2, 3), |k| k == (2, 3)).unwrap();
    assert_eq!(&packet[..7], &[3, 0, 1, b'x', 1, 0, 8]);
    assert_eq!(land.pending.len(), 8);
    assert!(!land.pending.contains_key(&(2, 3)));
    assert!(land.request("x", (2, 3), |_| false).is_none());
    land.request("y", (100, 100), |_| true);
    assert!(land.pending.is_empty());
}

#[test]
fn accepts_only_requested_chunks_in_this_dimension() {
    use std::io::Write;
    let mut land = Land::default();
    land.request("x", (-9, 1), |_| false).unwrap();
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(b"payload").unwrap();
    let data = encoder.finish().unwrap();
    let mut msg = vec![0, 1, b'x'];
    for v in [-9i32, 1, 7, data.len() as i32] {
        msg.extend(v.to_be_bytes());
    }
    msg.extend(data);
    assert!(land.receive(&mut Input(&msg[..msg.len() - 1])).is_none());
    let mut other = msg.clone();
    other[2] = b'y';
    assert!(land.receive(&mut Input(&other)).is_none());
    land.receive(&mut Input(&msg)).unwrap();
    assert!(land.take("y").is_none());
    let (key, body) = land.take("x").unwrap();
    assert_eq!(key, (-9, 1));
    assert!(!land.pending.contains_key(&key));
    assert_eq!(inflate(&body).unwrap(), b"payload");
}

#[test]
fn shared_surface_lifetime() {
    let mut land = Land::default();
    land.request("a", (0, 0), |_| true);
    let flat = || Box::new([(67, 0xff008800); 256]);
    for x in -RADIUS..=RADIUS {
        for z in -RADIUS..=RADIUS {
            assert!(land.remember((x, z), flat()).is_none());
        }
    }
    assert_eq!(land.surfaces("a").unwrap().len(), 289);
    land.request("a", (1, 0), |_| false);
    for z in -RADIUS..=RADIUS {
        assert_eq!(land.remember((9, z), flat()).unwrap().0, -8);
    }
    assert_eq!(land.remember((-8, 0), flat()), Some((-8, 0)));
    assert_eq!(land.surfaces("a").unwrap().len(), 289);
    assert!(land.surfaces("a").unwrap().contains_key(&(0, 0)));
    assert!(land.surfaces("b").is_none());
    land.forget_live(|k| k == (2, 0));
    assert!(!land.surfaces("a").unwrap().contains_key(&(2, 0)));
    land.request("b", (0, 0), |_| true);
    assert!(land.surfaces("b").unwrap().is_empty());
}

#[test]
fn orbit_surface_uses_top_faces_and_leaves_void_empty() {
    use crate::chunk::{Blocks, ColumnTints, Light, Section};
    let mut ids = [0; 4096];
    ids[1] = 1;
    ids[(7 << 8) + 1] = 1;
    ids[(10 << 8) + 1] = 6;
    let chunk = ChunkSnapshot::new(
        -1,
        0,
        -1,
        vec![Section {
            blocks: Blocks::from_ids(&ids),
            light: Light::Uniform(240),
        }],
        std::sync::Arc::new(ColumnTints::plains()),
        |id| id == 0,
    );
    let looks = crate::looks::tests::test_looks();
    let map = surface(&chunk, &looks, None);
    assert_eq!(map[0], (0, 0));
    assert_eq!(map[1], (-8, 0xff7f7f7f));
    assert_eq!(surface(&chunk, &looks, Some(-10))[1].0, -15);
}
