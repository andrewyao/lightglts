# City maps

Real streets and buildings from OpenStreetMap, as plain JSON that any game
or engine can read. They hold shapes only: no textures, materials, or 3D
models.

| File | Place | Play area |
|---|---|---|
| `sydney.json` | Sydney Harbour, round Circular Quay | 2 km square |
| `union-square.json` | Union Square, San Francisco | 960 m square |
| `rockefeller.json` | Rockefeller Center, New York | 960 m square |

Buildings and roads carry on past the play area, to give it a skyline.

## Use one in a game

A Rust game can depend on the `lightcity` crate instead (see the README at the
root of this repository). In any other game:

1. Copy the JSON file into the game's own repository. Don't read this
   folder when the game runs: players won't have it.
2. Load the file, or convert it to the game's own format at build time.
3. Show "© OpenStreetMap contributors" in the game.

## Format

| Field | Meaning |
|---|---|
| `format` | Version of this format, now 1 |
| `slug` | The file's name |
| `lat_lon` | Latitude and longitude of the map's origin |
| `attribution`, `license` | The credit to show, and the data's licence |
| `map` | The city, described below |

All lengths are in metres. A point is `{"x": …, "y": …}` on the ground, with
the landmark at the origin. `x` runs roughly east and `y` roughly south. Each
map is turned so that its main street grid runs along the axes, so these are
not exact compass directions. In an engine with Y up, place a point at
`(x, height, y)`.

| In `map` | Holds |
|---|---|
| `name` | The landmark's name |
| `play` | Half the side of the play area |
| `buildings` | `outline`, `height`, and `kind` |
| `roads` | `line` (the centre line) and `class` |
| `areas` | `outline` and `kind`: `Park`, `Plaza`, `Water`, or `Parking` |
| `trees` | Points where street trees stand |
| `icons` | Famous structures: `sight`, with its axis from `a` to `b` |

**Outlines** are polygons. The last point joins back to the first, which is
not repeated. They may wind either way.

**Buildings.** Extrude `outline` from the ground to `height`. `kind` is
`Plain`, `Shop`, `Hotel`, `Office`, `Home`, `Church`, or `Civic`. It can also
be `{"TowerPart": {"base": 24}}`, an upper section of a tower: extrude that
one from `base` to `height`. Only Sydney has tower parts. They can overlap the
building they belong to.

**Roads** have no width of their own. These work well:

| `class` | Width |
|---|---|
| `Major` | 14 m |
| `Minor` | 9 m |
| `Lane` | 5 m |
| `Path` | 3 m |

## What is missing

- Buildings with a corner within 24 m of the origin, or standing over it.
  lightandxmas puts its tree there.
- 30 Rockefeller Plaza, the tower just west of the origin in
  `rockefeller.json`. Its block is empty, so a game set there must add it.
- Height above 300 m. Taller buildings are cut to that.
- Road bridges and tunnels.
- Fine detail on the sea's edge, which is in 8 m steps.
- Real heights for some buildings. One with no height or storey count in
  OpenStreetMap stands 9 m tall.
- Shapes for the Sydney Opera House and the Harbour Bridge. `icons` gives
  only where each stands, and `lightcity::sights` builds them in Rust.

## Licence

Map data © OpenStreetMap contributors
(<https://www.openstreetmap.org/copyright>), under the Open Database License
1.0 (<https://opendatacommons.org/licenses/odbl/1-0/>). Credit it wherever it
is used. An adapted version of the data that you make public must be offered
under the same licence.

## Refresh

The `.bin` files are the same maps in the form the `lightcity` crate reads,
and the JSON is made from them, so don't edit either by hand. From the
repository root:

```sh
just bake [landmark]   # fetch from OpenStreetMap again, and write both
just export            # write the JSON again from the .bin files
just props             # after sydney.bin changes, draw its model again
```
