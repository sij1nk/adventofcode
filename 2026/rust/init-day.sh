#!/bin/sh

set -e

rootdir="$(dirname $(realpath $0))"

day=$1
day_padded=$(printf "%02d" "$day")
id="day$day_padded"

cleanup() {
  [ $? -eq 0 ] && exit
  echo "Cleaning up"
  cd "$rootdir"
  rm -rf "$id"
  git restore Cargo.*
}

api_key=$(cat .api-key)

if ! [ -d "$id" ]; then
  trap cleanup EXIT

  cp -r .template "$id"
  cd "$id" || exit 1

  if which fd; then
    fd="fd"
  else
    fd="fdfind"
  fi

  eval "$fd -t f -x sed -i \"s/%DAY%/$id/g;s/%DAY_NICE%/Day $day_padded/g;s/%DAY_NICE_BENCH%/day $day/g\""

  cd "$rootdir"
  dasel put -f Cargo.toml -r toml -t string -v "$id" 'workspace.members.append()'

  # dasel formats toml in a weird way, let's fix it by hand
  sed -Ei 's/\s+(.*)/\1/g' Cargo.toml
fi

input_filename="${id}/${id}.txt"

if ! [ -f "$input_filename" ]; then
  wget "https://adventofcode.com/2026/day/${day}/input" \
    --header="Cookie: session=$api_key" \
    -O "$input_filename"
fi
