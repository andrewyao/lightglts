//! The famous structures the maps only mark with an axis (`Icon`), as plain
//! parts for a game to draw its own way.
//!
//! Lengths are world units, `scale` of them to the metre, with Y up and the
//! ground at zero. A yaw is lightmath's: zero faces +Z.

use lightmath::geom::{Footprint, Vec2, Vec3, yaw_toward};

/// The longest one strip of bridge deck is, in world units.
const STRIP: f32 = 50.0;

/// The solid a `Part` is, filling its size.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Form {
    Box,
    /// One vault of the Opera House, rising toward its +Z end: `cityart`'s
    /// `shell` model.
    Shell,
    /// The two steel ribs of a bridge along Z: `arch` lists their beams.
    Arch,
}

/// What a `Part` is made of.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Finish {
    /// Glazed cream tiles.
    Sails,
    /// Sandstone-coloured slabs.
    Podium,
    Bronze,
    /// Painted steel.
    Girder,
    Deck,
    Granite,
}

impl Finish {
    /// Its colour, in sRGB.
    pub const fn color(self) -> [u8; 3] {
        match self {
            Finish::Sails => [244, 242, 232],
            Finish::Podium => [196, 168, 132],
            Finish::Bronze => [69, 58, 52],
            Finish::Girder => [112, 120, 128],
            Finish::Deck => [82, 84, 90],
            Finish::Granite => [204, 188, 160],
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Part {
    pub form: Form,
    pub center: Vec3,
    pub size: Vec3,
    /// Turned about Y by this.
    pub yaw: f32,
    pub finish: Finish,
}

impl Part {
    /// Capsules side by side along its longer side, none wider than
    /// `widest`, that cover its plan but for their rounded ends: what blocks,
    /// for a game whose footprints cannot turn.
    pub fn footprints(&self, widest: f32) -> impl Iterator<Item = Footprint> + use<> {
        let (w, d) = (self.size.x, self.size.z);
        let ahead = Vec2::new(self.yaw.sin(), self.yaw.cos());
        let aside = Vec2::new(ahead.y, -ahead.x);
        let (along, across) = if d >= w {
            (ahead, aside)
        } else {
            (aside, ahead)
        };
        let (long, thick) = (w.max(d), w.min(d));
        let n = (thick / widest).ceil().clamp(1.0, 64.0);
        let radius = thick / n / 2.0;
        let reach = along * (long / 2.0 - radius);
        let c = Vec2::new(self.center.x, self.center.z);
        (0..n as usize).map(move |i| {
            let c = c + across * ((2 * i + 1) as f32 * radius - thick / 2.0);
            Footprint::Segment {
                a: c - reach,
                b: c + reach,
                radius,
            }
        })
    }
}

/// Something that blocks from the ground up to `height`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Block {
    pub shape: Footprint,
    pub center: Vec2,
    pub height: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Structure {
    pub parts: Vec<Part>,
    /// The least that must block: the Opera House's podium, a bridge's
    /// pylons. `Part::footprints` gives the rest.
    pub blocks: Vec<Block>,
}

impl Structure {
    fn part(&mut self, form: Form, center: Vec3, size: Vec3, yaw: f32, finish: Finish) {
        self.parts.push(Part {
            form,
            center,
            size,
            yaw,
            finish,
        });
    }
}

/// The Opera House on its podium along `a` to `z`, the shells' mouths toward
/// the origin: two halls side by side and a restaurant's small pair at the
/// front.
pub fn opera_house(a: Vec2, z: Vec2, scale: f32) -> Structure {
    let metres = |m: f32| m * scale;
    let mut out = Structure::default();
    // The front is the end nearer the origin.
    let (front, back) = if a.length() < z.length() {
        (a, z)
    } else {
        (z, a)
    };
    let len = front.distance(back);
    let along = (back - front) * (1.0 / len);
    let across = Vec2::new(along.y, -along.x);
    let wide = len * 0.62;
    let yaw = yaw_toward(along);
    let rise = metres(8.0);
    let mid = front.lerp(back, 0.5);
    out.blocks.push(Block {
        shape: Footprint::Segment {
            a: front + along * (wide / 2.0),
            b: back - along * (wide / 2.0),
            radius: wide / 2.0,
        },
        center: mid,
        height: rise,
    });
    out.part(
        Form::Box,
        Vec3::new(mid.x, rise / 2.0, mid.y),
        Vec3::new(wide, rise, len),
        yaw,
        Finish::Podium,
    );
    // Bronze strip, projecting terrace and a broad flight of sandstone
    // steps down to the forecourt.
    for (y, h, grown, finish) in [
        (rise * 0.66, metres(2.88), 1.006, Finish::Bronze),
        (rise, metres(1.12), 1.025, Finish::Podium),
    ] {
        out.part(
            Form::Box,
            Vec3::new(mid.x, y, mid.y),
            Vec3::new(wide * grown, h, len * grown),
            yaw,
            finish,
        );
    }
    // Mullions along the podium's waterfront galleries.
    for i in 0..36 {
        for side in [-0.5, 0.5] {
            let c = front + along * (len * (i as f32 + 0.5) / 36.0) + across * (wide * side);
            out.part(
                Form::Box,
                Vec3::new(c.x, rise * 0.66, c.y),
                Vec3::new(metres(1.44), metres(3.12), metres(0.52)),
                yaw,
                Finish::Podium,
            );
        }
    }
    for i in 0..8 {
        let c = front - along * (i as f32 * metres(2.08));
        let h = rise * (1.0 - i as f32 / 8.0);
        out.part(
            Form::Box,
            Vec3::new(c.x, h / 2.0, c.y),
            Vec3::new(wide * 0.69, h, metres(2.32)),
            yaw,
            Finish::Podium,
        );
    }
    // A pair of halls, staggered, each culminating in two opposing vaults.
    // The small restaurant sits beside the forecourt.
    for (off, start, k) in [(-0.19, 0.14, 0.95), (0.2, 0.12, 0.85), (-0.32, 0.0, 0.31)] {
        for (t, tall, long, reverse) in [
            (0.15, 28.0, 0.25, true),
            (0.34, 50.0, 0.34, true),
            (0.57, 58.0, 0.38, false),
            (0.77, 31.0, 0.24, false),
        ] {
            let c = front + along * (len * (start + k * t)) + across * (wide * off);
            let h = metres(tall) * k;
            out.part(
                Form::Shell,
                Vec3::new(c.x, rise + h / 2.0, c.y),
                Vec3::new(wide * 0.41 * k, h, len * long * k),
                yaw + if reverse { std::f32::consts::PI } else { 0.0 },
                Finish::Sails,
            );
        }
    }
    out
}

/// A steel arch bridge whose arch springs from `a` and `z`: two ribs of top
/// and bottom chords, a deck hung under them and carried on past the granite
/// pylons at each end. Sized as the Harbour Bridge is to its 503 m arch.
pub fn arch_bridge(a: Vec2, z: Vec2, scale: f32) -> Structure {
    let mut out = Structure::default();
    let span = a.distance(z);
    let along = (z - a) * (1.0 / span);
    let metres = |m: f32| (m * scale) * span / (503.0 * scale);
    let across = Vec2::new(along.y, -along.x);
    let yaw = yaw_toward(along);
    let deck_y = metres(49.0);
    let deck_w = metres(49.0);
    let mid = a.lerp(z, 0.5);
    let height = metres(134.0);
    out.part(
        Form::Arch,
        Vec3::new(mid.x, height / 2.0, mid.y),
        Vec3::new(deck_w, height, span),
        yaw,
        Finish::Girder,
    );
    // The deck, on over the approaches, in strips no longer than `STRIP`.
    let run = span * 0.3;
    let (start, end) = (a - along * run, z + along * run);
    let length = span + 2.0 * run;
    let strips = (length / STRIP).ceil().max(1.0);
    for k in 0..strips as usize {
        let c = start.lerp(end, (k as f32 + 0.5) / strips);
        out.part(
            Form::Box,
            Vec3::new(c.x, deck_y, c.y),
            Vec3::new(deck_w, metres(6.0), length / strips),
            yaw,
            Finish::Deck,
        );
    }
    // Parapets catch the light along each side of the deck.
    for side in [-0.48, 0.48] {
        let c = mid + across * (deck_w * side);
        out.part(
            Form::Box,
            Vec3::new(c.x, deck_y + metres(3.7), c.y),
            Vec3::new(metres(1.0), metres(1.5), length),
            yaw,
            Finish::Granite,
        );
    }
    // Piers under the approaches.
    for end in [a, z] {
        let out_of = if end == a { -along } else { along };
        for k in 1..4 {
            let c = end + out_of * (run * k as f32 / 4.0 + metres(30.0));
            out.part(
                Form::Box,
                Vec3::new(c.x, deck_y / 2.0, c.y),
                Vec3::new(deck_w * 0.8, deck_y, metres(6.0)),
                yaw,
                Finish::Granite,
            );
        }
    }
    // A pair of pylons at each end, either side of the deck.
    for end in [a, z] {
        let out_of = if end == a { -along } else { along };
        for side in [-1.0f32, 1.0] {
            let c = end + out_of * metres(12.0) + across * (side * deck_w * 0.42);
            let tall = metres(89.0);
            out.blocks.push(Block {
                shape: Footprint::Circle {
                    center: c,
                    radius: metres(14.0),
                },
                center: c,
                height: tall,
            });
            for (y, w, h) in [
                (tall / 2.0, 26.0, tall),
                (tall + metres(4.0), 20.0, metres(8.0)),
            ] {
                out.part(
                    Form::Box,
                    Vec3::new(c.x, y, c.y),
                    Vec3::new(metres(w), h, metres(w)),
                    yaw,
                    Finish::Granite,
                );
            }
        }
    }
    out
}

/// A piece of a `Form::Arch`, from the middle of its foot, before its yaw.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum ArchPiece {
    /// A square steel beam `width` thick.
    Beam { a: Vec3, b: Vec3, width: f32 },
    /// A light `across` wide on the top chord.
    Lamp { at: Vec3, across: f32 },
}

/// The straight beams between the joints of the two parabolic ribs of an
/// arch filling `size`, and the lights along its top. Always the same few
/// hundred pieces, whatever the size.
pub fn arch(size: Vec3) -> Vec<ArchPiece> {
    const PANELS: usize = 28;
    let unit = size.y / 134.0;
    let point = |i: usize, side: f32, top: bool| {
        let t = 2.0 * i as f32 / PANELS as f32 - 1.0;
        let crest = 1.0 - t * t;
        let h = if top {
            57.0 + 77.0 * crest
        } else {
            118.0 * crest
        };
        Vec3::new(side * size.x * 0.38, h * unit, t * size.z * 0.5)
    };
    let beam = |a: Vec3, b: Vec3, width: f32| ArchPiece::Beam {
        a,
        b,
        width: width * unit,
    };
    let mut out = Vec::new();
    for i in 0..PANELS {
        out.push(beam(point(i, -1.0, true), point(i, 1.0, true), 1.6));
        for side in [-1.0, 1.0] {
            let a = point(i, side, false);
            let b = point(i, side, true);
            let c = point(i + 1, side, false);
            let d = point(i + 1, side, true);
            out.push(beam(a, c, 3.8));
            out.push(beam(b, d, 3.8));
            out.push(beam(a, b, 1.6));
            out.push(if i % 2 == 0 {
                beam(a, d, 2.0)
            } else {
                beam(b, c, 2.0)
            });
            if a.y > 49.0 * unit {
                out.push(beam(a, Vec3::new(a.x, 49.0 * unit, a.z), 1.0));
            }
            if i % 2 == 0 {
                out.push(ArchPiece::Lamp {
                    at: Vec3::new(b.x, b.y + 2.0 * unit, b.z),
                    across: 2.6 * unit,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_parts_footprints_cover_its_plan_however_it_is_turned() {
        let part = |size, yaw| Part {
            form: Form::Box,
            center: Vec3::new(5.0, 1.0, 0.0),
            size,
            yaw,
            finish: Finish::Granite,
        };
        let covers = |p: Part, x: f32, y: f32| {
            p.footprints(1.0)
                .any(|f| f.distance(Vec2::new(x, y)) <= 1e-4)
        };
        let long = part(Vec3::new(4.0, 1.0, 10.0), 0.0);
        assert_eq!(long.footprints(1.0).count(), 4);
        assert_eq!(long.footprints(f32::INFINITY).count(), 1);
        // Near a corner, which one capsule as wide as the part would miss.
        assert!(covers(long, 6.8, 4.6) && !covers(long, 7.2, 0.0));
        let wide = part(Vec3::new(10.0, 1.0, 4.0), 0.0);
        assert!(covers(wide, 9.6, 1.8) && !covers(wide, 5.0, 2.2));
        let turned = part(long.size, std::f32::consts::FRAC_PI_2);
        assert!(covers(turned, 9.6, 1.8) && !covers(turned, 5.0, 2.2));
    }

    #[test]
    fn the_opera_house_opens_toward_the_origin_from_either_end() {
        let (near, far) = (Vec2::new(40.0, -40.0), Vec2::new(30.0, -60.0));
        let house = opera_house(near, far, 0.125);
        assert_eq!(house, opera_house(far, near, 0.125));
        let shells = house.parts.iter().filter(|p| p.form == Form::Shell);
        assert_eq!(shells.count(), 12);
        assert_eq!(house.blocks.len(), 1);
    }

    #[test]
    fn the_bridge_stands_on_four_pylons_and_its_arch_clears_the_deck() {
        let (a, z) = (Vec2::new(0.0, 0.0), Vec2::new(0.0, 62.875));
        let bridge = arch_bridge(a, z, 0.125);
        assert_eq!(bridge.blocks.len(), 4);
        let ribs = bridge
            .parts
            .iter()
            .find(|p| p.form == Form::Arch)
            .expect("ribs");
        // 134 m at an eighth.
        assert!((ribs.size.y - 16.75).abs() < 1e-4);
        let top = arch(ribs.size)
            .iter()
            .map(|p| match p {
                ArchPiece::Beam { a, b, .. } => a.y.max(b.y),
                ArchPiece::Lamp { .. } => 0.0,
            })
            .fold(0.0, f32::max);
        assert!((top - 16.75).abs() < 1e-3, "{top}");
    }
}
