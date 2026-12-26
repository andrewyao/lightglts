# Every gate a commit must pass.
check: fmt test clippy wasm scripts

fmt:
    cargo fmt --check

test:
    cargo test --workspace

clippy:
    cargo clippy --workspace --all-targets -- -D warnings

wasm:
    cargo check -p lightcity -p cityart --target wasm32-unknown-unknown

scripts:
    bash -n scripts/*.sh

# Fetch a landmark's streets from OpenStreetMap into cities (union-square, rockefeller, sydney, or all).
bake landmark="all":
    cargo run -p osmbake -- {{landmark}}

# Write cities/*.json again from cities/*.bin. No network.
export landmark="all":
    cargo run -p osmbake -- export {{landmark}}

# Draw Sydney's ground and skyline again from cities/sydney.bin.
props:
    cargo run --release -p cityart --example bake -- crates/cityart/assets/sydney.bin

# Download the Quaternius models the games bake from (characters, animals, nature, packs, or all of them).
quaternius *sets:
    scripts/fetch-quaternius.sh {{sets}}
