use super::Input;
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};
type Key = (i32, i32);
#[derive(Default)]
pub struct Land {
    dimension: String,
    pending: HashMap<Key, Instant>,
    next: Option<Instant>,
    ready: VecDeque<(Key, Vec<u8>)>,
    held: VecDeque<Key>,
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
        let now = Instant::now();
        if self.next.is_some_and(|t| t > now) {
            return None;
        }
        self.next = Some(now + Duration::from_millis(500));
        self.pending.retain(|_, t| *t > now);
        if self.pending.len() >= 256 || self.ready.len() >= 8 {
            return None;
        }
        let mut out = vec![3];
        out.extend((dim.len() as u16).to_be_bytes());
        out.extend(dim.as_bytes());
        out.extend([1, 0, 0]);
        let n = out.len() - 1;
        for r in 0i32..=8 {
            for dx in -r..=r {
                for dz in -r..=r {
                    if dx.abs().max(dz.abs()) != r {
                        continue;
                    }
                    let key = (center.0.checked_add(dx)?, center.1.checked_add(dz)?);
                    if self.pending.contains_key(&key) || known(key) || self.held.contains(&key) {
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
    pub fn remember(&mut self, key: Key) -> Option<Key> {
        self.held.push_back(key);
        if self.held.len() > 192 {
            self.held.pop_front()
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
    assert_eq!(inflate(&body).unwrap(), b"payload");
}
