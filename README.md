# Airport GPX Exporter

CLI tool that queries the Overpass API (OpenStreetMap) to export airport coordinates as GPX waypoints across European countries.

## Features

- Interactive country selection with fuzzy search (46 European countries + dependencies)
- Configurable search radius around fuel stations
- 19 OSM marker symbol options with emoji picker
- ANSI color output and terminal banner
- Fuzzy select — only the top 5 results visible at a time, scroll through all 46

## Build & Run

```bash
cargo build --release
./target/release/airport-gpx-exporter
```

## Usage

1. Select a country from the list (type to fuzzy-search)
2. Set search radius in metres (default: 500 m)
3. Pick a waypoint marker symbol
4. GPX file is written to disk automatically

### CLI flags

| Flag | Description |
|------|-------------|
| `-v, -vv` | Verbose output (`-v` = status summary, `-vv` = raw API query) |
| `-o FILE` | Custom output filename (default: `airports_{CODE}_{RANGE}m.gpx`) |

## Building for Windows

A GitHub Actions workflow is provided — push to trigger a build or use the **Actions** tab → **Build Windows Binary** → **Run workflow**, then download the artifact.

Alternatively, install the Windows target locally:

```bash
rustup target add x86_64-pc-windows-msvc
cargo build --release
```

## Data source

OpenStreetMap via the Overpass API. Requires an active internet connection during execution.
