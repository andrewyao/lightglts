#!/usr/bin/env bash
# Downloads the free Quaternius models the games bake their art from, and
# checks each against a pinned hash. Files already here are kept.
#
#   scripts/fetch-quaternius.sh                  # everything
#   scripts/fetch-quaternius.sh animals nature   # only these sets
#
# Sets: characters, animals, nature, packs. They go where the games' own
# bake scripts look: quaternius/, quaternius-animals/, quaternius-nature/,
# and quaternius-packs/ in this repository, or in $LIGHTGLTS if that is set.
# Git ignores all four. The Fantasy Races kit may be used in a game but not
# redistributed, so never commit them.
#
# Needs curl and shasum.

set -euo pipefail

ROOT="${LIGHTGLTS:-$(cd "$(dirname "$0")/.." && pwd)}"
UA="Mozilla/5.0 (asset fetch)"

# set | file | source | sha256. A source is itch:SLUG, a "name your own
# price" pack on quaternius.itch.io, or poly:ID, one model on poly.pizza.
FILES=(
  "characters|Universal Animation Library[Standard].zip|itch:universal-animation-library|cc73fc4e495b82958207316596317a3f40b9fa38065bde1027937452da537724"
  "characters|Characters - Fantasy Races Kit[Standard].zip|itch:characters-fantasy-races|c9cba9bc0e4ef9a06026c5454eaa9bdce7bccf88211fda843cbe34c1eff67bcd"
  "characters|Modular Character Outfits - Fantasy[Standard].zip|itch:modular-character-outfits-fantasy|d7d1196601ddeadedfb7288f8e5624c35ad1a7287fc68de97c223b6e8ce2b926"
  "characters|Universal Base Characters[Standard].zip|itch:universal-base-characters|fdbf1804c90dfc1ea03e992bff7da2dfd1a79318e13270a660180f9308455f40"
  "animals|Deer.glb|poly:4b6c2a41-43c7-404c-ae37-e8c4645ff93b|fabf360b22eaccccd056ee99d698a9562d15aa245821f96e4fbad6db3751604e"
  "animals|Stag.glb|poly:a9c69fbc-bf7c-4585-9a49-a82e0be1ac6b|3c2df7c13a3d37c8660684e46aa1e5a2bf7e91a9b279983921d48bd93d0b67ed"
  "animals|Fox.glb|poly:e18e86df-1692-48d8-ac6e-1e25ab4ad574|9917771e1414c46557b011cbaaee6de82a827605008227a364c3862f0be62ddc"
  "animals|Wolf.glb|poly:f1d12388-e39b-4157-b32a-646a1d089fc4|16ac96339d06f7def9af20d5d9b27622d61e53580dab43970c9edb1bffbe8f84"
)
# The nature and pack models, as the games' scripts pin them.
while IFS='|' read -r set name id want; do
  FILES+=("$set|$name.glb|poly:$id|$want")
done <<'MODELS'
nature|bush2|af83abca-9b41-4229-9652-e336a5f5eaba|a7f0e022aa77a70a4681d4d435ddada1992b36f32c762cf6c3d0cab794dcf13a
nature|rock1|aaf0aaa7-c244-430a-908b-2ac57567d81c|c2ab966f16264b4e77de53b61a8a310028eb0a0a74ee40603dba7cf23ca3f322
nature|rock2|be5fef3a-4fa1-4d08-b2d4-82e02284588d|99881282aa8ee2bc89ac782911b90909c84e33d693c3a9c2ef5085f1d8214ffe
nature|rock3|73b7e249-300d-4d4b-9c31-a610b8a1ffec|65b04ecd64ef97ce53d2143d26aeb54c23609e7a98a6264d2ea561938cfd246e
nature|mushroom|abade6e4-375f-457a-898e-66644673f54e|1fb94fcb913b9971e441c30799d8a60ff8277f1c0e2488bfcb7dcc9a25e4c4af
nature|fern|f94d836f-4eb4-4db0-aa53-3ecdddffa527|800c02671b865fd3f524a58fa72b498185a8f43dfe627ef546092027ee73d468
nature|clover|b03d60f5-bcfa-487b-9064-65f3b0f8ad6b|d3790041b2f1fb383fdccc840a1a4c4462d86ccafbf43b471992be8c68f496ff
nature|plant|35b5f5ed-871c-4b5b-8c92-80c06138d5b1|133117ea9c4e6b35ec5085ba73cd66a43e6befe31885f68fda359fa504b75d2d
nature|tree1|2c5938cb-4005-4958-829b-e191be39b3b9|f38d3e28803609be98fc0fe2d3315f505ae2cd338168f12fec1f93299b4d39b6
nature|tree2|856b5db4-21c1-406b-a800-d96843d1ec69|2bbb3d68b88f9d05cddcc1d6d9cd1ec83c8652eda62bc26e973dee2b870415a9
nature|tree3|7bf2aa94-cc44-40d9-a93c-9489eb09e008|b591827c6aad32ec9fd964d878f3925c302d2a144597f1d5e84068df99b880ba
nature|pine1|3fc02c15-0e5e-4757-a553-2d065e3d0f44|4902bbecd22a9503871f48e5815f33dd7d51f4077299c16e0dd968217e46d435
nature|pine2|712aaefa-ae7f-4cb3-8834-a1b8860df3b2|b2cc7f2e672f94a41925ba831af8b3db9cbe6621172fb6f2717881c81c074e18
packs|spider|4259fbdb-afb5-4d40-9108-363625dd6b6e|d759e35f6cf5adc7eb7e3f70135cd2a808787fc36337a523015592ba840ccd6d
MODELS

sha256() { shasum -a 256 "$1" | cut -d' ' -f1; }

JAR="$(mktemp)"
trap 'rm -f "$JAR"' EXIT

# itch_url SLUG NAME: a link to one file of a free pack, good for about a
# minute. It makes the requests the page's own "No thanks, just take me to
# the downloads" button makes.
itch_url() {
  local pack="https://quaternius.itch.io/$1" name="$2" csrf dl_page upload_id url
  csrf="$(curl -fsS -A "$UA" -c "$JAR" "$pack" \
    | sed -n 's/.*<meta name="csrf_token" value="\([^"]*\)".*/\1/p')"
  csrf="${csrf%%$'\n'*}"
  [[ -n "$csrf" ]] || { echo "error: no csrf token on $pack" >&2; return 1; }

  # The pack page hides its uploads; the download page it links to lists them.
  dl_page="$(curl -fsS -A "$UA" -b "$JAR" -X POST --data-urlencode "csrf_token=$csrf" \
    "$pack/download_url" | sed -n 's/.*"url":"\([^"]*\)".*/\1/p' | sed 's|\\/|/|g')"
  [[ -n "$dl_page" ]] || { echo "error: $pack gave no download page" >&2; return 1; }
  upload_id="$(curl -fsS -A "$UA" -b "$JAR" "$dl_page" \
    | awk -v RS='data-upload_id="' -v t="title=\"$name\"" \
      'NR > 1 && !id && index($0, t) { id = $0; sub(/".*/, "", id) } END { print id }')"
  [[ -n "$upload_id" ]] || { echo "error: no upload named '$name' on $pack" >&2; return 1; }

  # The link is the answer's top-level "url": first, after "external", or
  # last. The download lightbox nested beside it has "url"s of its own.
  url="$(curl -fsS -A "$UA" -b "$JAR" -X POST --data-urlencode "csrf_token=$csrf" \
    "$pack/file/$upload_id?source=view_game&as_props=1&after_download_lightbox=true" \
    | sed -n -e 's/^{"url":"\([^"]*\)".*/\1/p' -e 's/^{"external":[a-z]*,"url":"\([^"]*\)".*/\1/p' \
      -e 's/.*,"url":"\([^"]*\)"}$/\1/p' | sed 's|\\/|/|g')"
  [[ -n "$url" ]] || { echo "error: no file URL for '$name'" >&2; return 1; }
  echo "${url%%$'\n'*}"
}

for set in "$@"; do
  case "$set" in
    characters | animals | nature | packs) ;;
    *) echo "error: no set '$set'; the sets are characters, animals, nature, packs" >&2; exit 1 ;;
  esac
done

changed=0
for file in "${FILES[@]}"; do
  IFS='|' read -r set name from want <<<"$file"
  [[ $# -eq 0 || " $* " == *" $set "* ]] || continue
  dir="$ROOT/quaternius-$set"
  [[ "$set" != characters ]] || dir="$ROOT/quaternius"
  dest="$dir/$name"
  if [[ -f "$dest" && "$(sha256 "$dest")" == "$want" ]]; then
    echo "==> Have $name"
    continue
  fi
  echo "==> Downloading $name"
  mkdir -p "$dir"
  case "$from" in
    itch:*) url="$(itch_url "${from#itch:}" "$name")" ;;
    poly:*) url="https://static.poly.pizza/${from#poly:}.glb" ;;
  esac
  curl -fL --progress-bar -A "$UA" -o "$dest.part" "$url"
  # Checked before it is moved into place, so a changed download never
  # replaces a good file.
  got="$(sha256 "$dest.part")"
  if [[ "$got" != "$want" ]]; then
    echo "error: $name has sha256 $got, expected $want" >&2
    echo "       Quaternius may have updated it. Look over $dest.part," >&2
    echo "       then update the hash in $0" >&2
    changed=1
    continue
  fi
  mv "$dest.part" "$dest"
done
exit "$changed"
