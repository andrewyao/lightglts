//! Real city streets from OpenStreetMap, for any game: building outlines and
//! heights, roads, parks, water, and street trees, in metres round a
//! landmark. `cities/README.md` describes what each field means.
//!
//! Beside the maps are the parts every game needs to build one: `boxes` cuts
//! an outline into boxes that block, `sights` shapes the famous structures,
//! and `sydney` says which buildings `crates/cityart`'s baked model holds.
//! Colours, cover, and what is in play belong to the game. `crates/osmbake`
//! makes the maps.
//!
//! ```
//! use lightcity::{Landmark, Streets, baked};
//! let city = Streets::decode(baked(Landmark::Sydney)).expect("the maps here decode");
//! assert!(city.buildings.len() > 100);
//! ```
//!
//! Map data © OpenStreetMap contributors, under the ODbL. Show that credit
//! in any game that uses it.

mod cut;
pub mod sights;
pub mod sydney;

pub use cut::boxes;
pub use lightmath::geom::Vec2;
use serde::{Deserialize, Serialize};

/// A place whose streets are here, its map centred on it. WIRE STABILITY: append-only.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Landmark {
    UnionSquare,
    Rockefeller,
    /// Circular Quay, between the Opera House, the Harbour Bridge, and
    /// Darling Harbour.
    Sydney,
}

impl Landmark {
    pub const ALL: [Landmark; 3] = [
        Landmark::UnionSquare,
        Landmark::Rockefeller,
        Landmark::Sydney,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Landmark::UnionSquare => "Union Square",
            Landmark::Rockefeller => "Rockefeller Center",
            Landmark::Sydney => "Sydney Harbour",
        }
    }

    /// Its file name in `cities`, and its name to the bake tool.
    pub fn slug(self) -> &'static str {
        match self {
            Landmark::UnionSquare => "union-square",
            Landmark::Rockefeller => "rockefeller",
            Landmark::Sydney => "sydney",
        }
    }

    /// The map's origin, as latitude and longitude.
    pub fn lat_lon(self) -> (f64, f64) {
        match self {
            // The middle of the square, by the Dewey Monument.
            Landmark::UnionSquare => (37.787_98, -122.407_47),
            // The plaza over the rink, where the tree goes up each year.
            Landmark::Rockefeller => (40.758_75, -73.978_67),
            // Circular Quay, on the water between the Opera House and the
            // Harbour Bridge.
            Landmark::Sydney => (-33.860_6, 151.210_4),
        }
    }

    /// Half the side of the square played in, in metres round the origin:
    /// Sydney's reaches the bridge and Darling Harbour.
    pub fn play(self) -> f32 {
        match self {
            Landmark::UnionSquare | Landmark::Rockefeller => 480.0,
            Landmark::Sydney => 1000.0,
        }
    }
}

/// The encoded map of `landmark`.
pub fn baked(landmark: Landmark) -> &'static [u8] {
    match landmark {
        Landmark::UnionSquare => include_bytes!("../../../cities/union-square.bin"),
        Landmark::Rockefeller => include_bytes!("../../../cities/rockefeller.bin"),
        Landmark::Sydney => include_bytes!("../../../cities/sydney.bin"),
    }
}

/// Why `Streets::decode` refused a map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MapError {
    Version { got: u8 },
    Malformed,
}

impl std::fmt::Display for MapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MapError::Version { got } => {
                write!(f, "map format {got}, not {STREETS_VERSION}")
            }
            MapError::Malformed => f.write_str("malformed map"),
        }
    }
}

impl std::error::Error for MapError {}

/// The first byte of an encoded `Streets`.
pub const STREETS_VERSION: u8 = 2;
/// The largest encoded map `decode` reads.
pub const MAX_STREETS_BYTES: usize = 4 << 20;
pub const MAX_BUILDINGS: usize = 4096;
pub const MAX_ROADS: usize = 16384;
pub const MAX_AREAS: usize = 4096;
pub const MAX_TREES: usize = 2048;
/// Points in one outline or line.
pub const MAX_POINTS: usize = 512;
/// No point lies farther out than this, along either axis.
pub const MAX_STREETS_REACH: f32 = 1600.0;
/// The smallest and largest play square, by its half side.
pub const PLAY_RANGE: std::ops::RangeInclusive<f32> = 100.0..=1200.0;
pub const MAX_ICONS: usize = 16;
/// The tallest a building may stand.
pub const MAX_STOREY_HEIGHT: f32 = 300.0;
const MAX_NAME: usize = 64;

/// What a building is, which picks its look.
/// WIRE STABILITY: append-only.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Use {
    Plain,
    Shop,
    Hotel,
    Office,
    Home,
    Church,
    Civic,
    /// An upper section of a mapped building. Bottom in whole metres.
    TowerPart {
        base: u16,
    },
}

/// How big a street is, which sets its width and look.
/// WIRE STABILITY: append-only.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Class {
    /// A main road with lanes.
    Major,
    /// A side street.
    Minor,
    /// An alley or service road.
    Lane,
    /// A footpath across a park or plaza.
    Path,
}

/// WIRE STABILITY: append-only.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ground {
    Park,
    Plaza,
    Water,
    Parking,
}

/// A building's footprint, as a simple polygon, and how tall it stands.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Building {
    pub outline: Vec<Vec2>,
    pub height: f32,
    pub kind: Use,
}

impl Building {
    /// Where it starts above the ground, in metres: an upper section of a
    /// tower stands on the one below.
    pub fn base(&self) -> f32 {
        match self.kind {
            Use::TowerPart { base } => f32::from(base),
            _ => 0.0,
        }
    }
}

/// A street's centreline.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Road {
    pub line: Vec<Vec2>,
    pub class: Class,
}

/// A patch of ground, as a simple polygon.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Area {
    pub outline: Vec<Vec2>,
    pub kind: Ground,
}

/// A famous structure drawn as itself rather than as a block.
/// WIRE STABILITY: append-only.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sight {
    /// Shells like sails on a podium, along its axis from `a` to `b`.
    OperaHouse,
    /// A steel arch springing from pylons at `a` and `b`, a deck hung
    /// from it.
    ArchBridge,
}

/// Where a `Sight` stands: its axis, end to end.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Icon {
    pub sight: Sight,
    pub a: Vec2,
    pub b: Vec2,
}

/// A neighbourhood in local metres: X east and Y south along the street
/// grid, the landmark at the origin.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Streets {
    /// The landmark, as people call it.
    pub name: String,
    /// Half the side of the square played in; what lies beyond it is
    /// skyline.
    pub play: f32,
    pub buildings: Vec<Building>,
    pub roads: Vec<Road>,
    pub areas: Vec<Area>,
    /// Street trees.
    pub trees: Vec<Vec2>,
    pub icons: Vec<Icon>,
}

impl Streets {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = vec![STREETS_VERSION];
        out.extend(postcard::to_allocvec(self).expect("in-memory encode cannot fail"));
        out
    }

    /// Reads a map, which may come from the network, and holds it to the
    /// caps above so building a world from it stays bounded.
    pub fn decode(bytes: &[u8]) -> Result<Streets, MapError> {
        if bytes.len() > MAX_STREETS_BYTES {
            return Err(MapError::Malformed);
        }
        let (&version, body) = bytes.split_first().ok_or(MapError::Malformed)?;
        if version != STREETS_VERSION {
            return Err(MapError::Version { got: version });
        }
        let streets: Streets = match postcard::take_from_bytes(body) {
            Ok((s, [])) => s,
            _ => return Err(MapError::Malformed),
        };
        if streets.within_limits() {
            Ok(streets)
        } else {
            Err(MapError::Malformed)
        }
    }

    /// This map with every place times `k` and every height times `up`.
    pub fn scaled(&self, k: f32, up: f32) -> Streets {
        let line = |ps: &[Vec2]| ps.iter().map(|&p| p * k).collect();
        Streets {
            name: self.name.clone(),
            play: self.play * k,
            icons: self
                .icons
                .iter()
                .map(|i| Icon {
                    sight: i.sight,
                    a: i.a * k,
                    b: i.b * k,
                })
                .collect(),
            buildings: self
                .buildings
                .iter()
                .map(|b| Building {
                    outline: line(&b.outline),
                    height: b.height * up,
                    kind: b.kind,
                })
                .collect(),
            roads: self
                .roads
                .iter()
                .map(|r| Road {
                    line: line(&r.line),
                    class: r.class,
                })
                .collect(),
            areas: self
                .areas
                .iter()
                .map(|a| Area {
                    outline: line(&a.outline),
                    kind: a.kind,
                })
                .collect(),
            trees: line(&self.trees),
        }
    }

    fn within_limits(&self) -> bool {
        let near = |p: &Vec2| {
            p.x.is_finite()
                && p.y.is_finite()
                && p.x.abs() <= MAX_STREETS_REACH
                && p.y.abs() <= MAX_STREETS_REACH
        };
        let line = |ps: &[Vec2], least: usize| {
            (least..=MAX_POINTS).contains(&ps.len()) && ps.iter().all(near)
        };
        self.name.len() <= MAX_NAME
            && PLAY_RANGE.contains(&self.play)
            && self.icons.len() <= MAX_ICONS
            && self
                .icons
                .iter()
                .all(|i| near(&i.a) && near(&i.b) && i.a.distance(i.b) > 1.0)
            && self.buildings.len() <= MAX_BUILDINGS
            && self.roads.len() <= MAX_ROADS
            && self.areas.len() <= MAX_AREAS
            && self.trees.len() <= MAX_TREES
            && self
                .buildings
                .iter()
                .all(|b| line(&b.outline, 3) && (b.base()..=MAX_STOREY_HEIGHT).contains(&b.height))
            && self.roads.iter().all(|r| line(&r.line, 2))
            && self.areas.iter().all(|a| line(&a.outline, 3))
            && self.trees.iter().all(near)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> Streets {
        Streets {
            name: "Test Square".into(),
            play: 200.0,
            buildings: vec![Building {
                outline: vec![
                    Vec2::new(30.0, 30.0),
                    Vec2::new(50.0, 30.0),
                    Vec2::new(50.0, 60.0),
                    Vec2::new(30.0, 60.0),
                ],
                height: 20.0,
                kind: Use::Shop,
            }],
            roads: vec![Road {
                line: vec![Vec2::new(-100.0, 20.0), Vec2::new(100.0, 20.0)],
                class: Class::Major,
            }],
            areas: Vec::new(),
            trees: vec![Vec2::new(10.0, 25.0)],
            icons: vec![Icon {
                sight: Sight::ArchBridge,
                a: Vec2::new(-40.0, -80.0),
                b: Vec2::new(40.0, -80.0),
            }],
        }
    }

    #[test]
    fn a_map_round_trips_and_a_bad_one_is_refused() {
        let s = square();
        assert_eq!(Streets::decode(&s.encode()), Ok(s.clone()));

        let mut far = s.clone();
        far.trees.push(Vec2::new(1e6, 0.0));
        let mut tall = s.clone();
        tall.buildings[0].height = 1e4;
        let mut point = s.clone();
        point.roads[0].line.truncate(1);
        let mut many = s.clone();
        many.trees = vec![Vec2::ZERO; MAX_TREES + 1];
        let mut cramped = s.clone();
        cramped.play = 10.0;
        let mut dot = s.clone();
        dot.icons[0].b = dot.icons[0].a;
        for bad in [far, tall, point, many, cramped, dot] {
            assert_eq!(Streets::decode(&bad.encode()), Err(MapError::Malformed));
        }
        let mut wrong = s.encode();
        wrong[0] = 99;
        assert_eq!(Streets::decode(&wrong), Err(MapError::Version { got: 99 }));
        assert_eq!(Streets::decode(&[]), Err(MapError::Malformed));
        let mut trailing = s.encode();
        trailing.push(0);
        assert_eq!(Streets::decode(&trailing), Err(MapError::Malformed));
        let huge = vec![STREETS_VERSION; MAX_STREETS_BYTES + 1];
        assert_eq!(Streets::decode(&huge), Err(MapError::Malformed));
    }

    #[test]
    fn a_scaled_map_keeps_its_shape_and_takes_its_heights_apart() {
        let s = square().scaled(0.5, 0.25);
        assert_eq!(s.play, 100.0);
        assert_eq!(s.buildings[0].outline[2], Vec2::new(25.0, 30.0));
        assert_eq!(s.buildings[0].height, 5.0);
        assert_eq!(s.roads[0].line[1], Vec2::new(50.0, 10.0));
        assert_eq!(s.trees[0], Vec2::new(5.0, 12.5));
        assert_eq!(s.icons[0].b, Vec2::new(20.0, -40.0));
    }

    #[test]
    fn every_map_here_decodes_to_its_landmark() {
        for l in Landmark::ALL {
            let s = Streets::decode(baked(l)).expect("decodes");
            assert_eq!((s.name.as_str(), s.play), (l.name(), l.play()));
        }
    }
}
