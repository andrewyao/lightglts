// The contract is lightrender's `custom.wgsl`.

// Coverage of the box `lo..hi` at `p`, softened by `aa`, a pixel's size in
// the same units, so edges don't crawl.
fn custom_waterfront_mask(p: vec2<f32>, lo: vec2<f32>, hi: vec2<f32>, aa: vec2<f32>) -> f32 {
    let a = smoothstep(lo - aa, lo + aa, p);
    let b = 1.0 - smoothstep(hi - aa, hi + aa, p);
    return a.x * a.y * b.x * b.y;
}

// One building may be assembled from many thin boxes. Anchor the bays
// to the street grid so their frames continue across those joins.
fn custom_waterfront(s: CustomIn) -> CustomOut {
    // The centre is in world units, the local offset in building metres.
    let pos = s.p.xz + s.seed.xz * 8.0;
    if abs(s.n.y) > 0.5 {
        let tin = mix(s.base, vec3<f32>(0.27, 0.31, 0.35), 0.47);
        let panel = abs(fract(pos / 16.0) - 0.5);
        let seam = smoothstep(0.45, 0.49, max(panel.x, panel.y)) * (1.0 - smoothstep(1.0, 7.0, s.fw));
        return CustomOut(tin * (1.0 - 0.17 * seam), vec3<f32>(0.0), 0.0);
    }
    let along = select(pos.x, pos.y, abs(s.n.x) > 0.5);
    let floors = max(round(s.size.y / 3.6), 1.0);
    let pitch = vec2<f32>(3.0, s.size.y / floors);
    let q = vec2<f32>(along, s.p.y + s.size.y * 0.5) / pitch;
    let cell = vec2<i32>(floor(q));
    let aa = vec2<f32>(s.fw * 0.4) / pitch;
    let detail = 1.0 - smoothstep(0.31, 1.1, aa.y);
    let margin = vec2<f32>(0.18, 0.17);
    let window = custom_waterfront_mask(fract(q), margin, 1.0 - margin, aa);
    let group = custom_hash(vec2<i32>(cell.x / 3, cell.y));
    let lit = step(0.68, group) * step(0.15, custom_hash(cell));
    let glow = mix(vec3<f32>(1.0, 0.53, 0.21), vec3<f32>(0.65, 0.89, 1.0), step(0.92, group));
    let glass = mix(vec3<f32>(0.026, 0.06, 0.09), s.base * 0.66, q.y / floors);
    let area = 0.42;
    let pane = mix(area, window, detail);
    let light = mix(vec3<f32>(0.045, 0.03, 0.02) * area, lit * glow * window * 0.72, detail);
    return CustomOut(mix(s.base, glass, pane), light, pane * 0.08);
}
