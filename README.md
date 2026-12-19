# lightglts

The models and maps that several games share.

## Cities

Sydney Harbour, Union Square, and Rockefeller Center, from OpenStreetMap:
building outlines and heights, roads, parks, water, and street trees.
[cities/README.md](cities/README.md) describes the data.

A Rust game depends on the `lightcity` crate, at a fixed revision:

```toml
lightcity = { git = "https://github.com/andrewyao/lightglts", rev = "…" }
```

```rust
use lightcity::{Landmark, Streets, baked};

let city = Streets::decode(baked(Landmark::UnionSquare))?;
for b in &city.buildings {
    // Extrude b.outline from b.base() to b.height, in metres.
}
```

Its points are lightmath's `Vec2`. A game that uses lightmath itself must pin
the same lightrender revision as `crates/lightcity/Cargo.toml`, or the two
`Vec2` types won't match.

Any other game copies `cities/<name>.json` into its own repository.

## Quaternius models

```sh
scripts/fetch-quaternius.sh                 # everything, about 500 MB
scripts/fetch-quaternius.sh animals nature  # only these sets
```

| Set | Folder | Holds |
|---|---|---|
| `characters` | `quaternius/` | Animation library, elves, outfits, and base characters |
| `animals` | `quaternius-animals/` | Deer, stag, fox, and wolf |
| `nature` | `quaternius-nature/` | Trees, bushes, rocks, and plants |
| `packs` | `quaternius-packs/` | Spider |

The games' own bake scripts look in these folders, in `~/lightglts` unless
`LIGHTGLTS` says otherwise.

**Never commit the downloaded models.** The Quaternius Asset License allows
the Fantasy Races kit in a game but forbids redistributing it, and this
repository is public. `.gitignore` tracks only the files it lists, so a new
folder stays out until it is added there.

## Commands

```sh
just check               # every gate a commit must pass
just bake [landmark]     # fetch a city again from OpenStreetMap
just export              # write the cities' JSON again
just quaternius [sets]   # the same as scripts/fetch-quaternius.sh
```

## Licences

The code is MIT or Apache-2.0. The maps are © OpenStreetMap contributors,
under the [ODbL](https://opendatacommons.org/licenses/odbl/1-0/): any game
that uses them must show that credit.
