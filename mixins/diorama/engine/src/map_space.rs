// The map image fills the window. Controls stay in Horizon's inset GUI.
pub fn point(
    p: [f32; 2],
    gui: [f32; 2],
    screen: [u32; 2],
    scale: f32,
    [l, t, r, b]: [u32; 4],
) -> [f32; 2] {
    if [l, t, r, b] == [0; 4] {
        return p;
    }
    let available = [
        screen[0].saturating_sub(l.saturating_add(r)) as f32,
        screen[1].saturating_sub(t.saturating_add(b)) as f32,
    ];
    let factor = (available[0] / (gui[0] * scale)).min(available[1] / (gui[1] * scale));
    if factor <= 0. || !factor.is_finite() {
        return p;
    }
    let offset = [l, t];
    std::array::from_fn(|i| {
        (offset[i] as f32 + 0.5 * (available[i] - gui[i] * scale * factor)) / scale + p[i] * factor
    })
}
#[test]
fn notch_and_external() {
    assert_eq!(
        point([0.; 2], [600., 400.], [3000, 2000], 5., [0; 4]),
        [0.; 2]
    );
    assert_eq!(
        point([300., 200.], [600., 400.], [3000, 2000], 5., [0, 100, 0, 0]),
        [300., 210.]
    );
    assert_eq!(
        point([0., 0.], [600., 400.], [3000, 2000], 5., [0, 100, 0, 0]),
        [15., 20.]
    );
}
