//! The SDK persists option indices. The map uses stable names and numeric scales.
pub const FIELDS: &[(&str, usize, &[&str])] = &[
    ("minimap", 1, &[]),
    (
        "corner",
        1,
        &["top_left", "top_right", "bottom_left", "bottom_right"],
    ),
    ("size", 1, &["0", "1", "2", "3"]),
    ("shape", 0, &["square", "round"]),
    (
        "zoom",
        5,
        &[
            "0.1875", "0.25", "0.375", "0.5", "0.75", "1", "1.5", "2", "3", "4",
        ],
    ),
    ("quality", 0, &["fine", "fast"]),
    ("facing", 0, &["north", "east", "south", "west"]),
    ("coordinates", 1, &[]),
    ("pins", 1, &[]),
    ("deaths", 1, &[]),
    ("radar_mobs", 0, &[]),
    ("radar", 1, &[]),
    ("radar_items", 1, &[]),
    ("biome", 1, &[]),
    ("clock", 0, &[]),
    ("grid", 0, &[]),
    ("opacity", 0, &["100", "80", "60", "40", "20"]),
    ("frame", 0, &["classic", "none"]),
    ("compass", 1, &[]),
    ("day_night", 0, &["follow", "day", "night"]),
    (
        "arrow_colour",
        0,
        &[
            "blue", "red", "green", "yellow", "orange", "purple", "pink", "white",
        ],
    ),
    (
        "clock_format",
        0,
        &["day_24h", "day_12h", "only_24h", "only_12h"],
    ),
];

fn values(key: &str) -> &'static [&'static str] {
    FIELDS.iter().find(|r| r.0 == key).map_or(&[], |r| r.2)
}

pub fn decode(key: &str, raw: String) -> Option<String> {
    let options = values(key);
    if options.is_empty() {
        return Some(raw);
    }
    options
        .get(raw.trim().parse::<usize>().ok()?)
        .map(|s| s.to_string())
}

pub fn encode(key: &str, value: &str) -> Option<String> {
    let options = values(key);
    if options.is_empty() {
        return Some(value.to_owned());
    }
    options
        .iter()
        .position(|&item| item == value)
        .map(|i| i.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_round_trip() {
        assert_eq!(FIELDS.len(), 22);
        for &(key, default, options) in FIELDS {
            assert_eq!(FIELDS.iter().filter(|row| row.0 == key).count(), 1);
            if options.is_empty() {
                assert!(default <= 1);
                continue;
            }
            assert!(default < options.len());
            for (i, value) in options.iter().enumerate() {
                let raw = encode(key, value).unwrap();
                assert_eq!(raw, i.to_string());
                assert_eq!(decode(key, raw).as_deref(), Some(*value));
            }
        }
    }
}
