# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

**Airport GPX Exporter** — a Rust CLI tool that queries the Overpass API (OpenStreetMap) to export airport coordinates as GPX waypoints across European countries. Users select a country, set a radius around fuel stations, and pick an OSM marker symbol. The tool sends an Overpass QL query, downloads JSON results, and writes a GPX file.

## Build & Run

```bash
cargo build          # Compile
cargo run            # Run interactively (terminal prompts)
cargo run --release  # Optimized build
```

No test harness is configured. The project has no unit tests or integration tests.

## Architecture

Single-file binary (`src/main.rs`, ~275 lines). No modules, no tests.

**Entry: `main()`** — parses CLI args via `clap::Parser`, walks through three interactive prompts (country select, max distance input, marker type select), builds an Overpass QL query from the template in `query.overpass`, POSTs to `https://overpass-api.de/api/interpreter`, parses JSON response, and writes a GPX file.

**Flow**:
1. Country selection → ISO3166-1 code substituted into `query.overpass` via `{{country}}` placeholder
2. Radius in metres → passed as `{{radius}}` for the `around.fuel:` filter query
3. Marker type → written as `<sym>` element in each GPX `<wpt>`

**Data extraction: `extract_coords()`** — parses Overpass JSON response via `serde_json`. Handles three element types:
- **Nodes**: `id`, `lat`, `lon` at top level
- **Ways/Relations**: extracts `center.lat` / `center.lon` for the centroid point

### Key constants

- **Countries**: 11 European countries in `COUNTRIES[]` — DE, FR, IT, ES, BE, NL, LU, AT, CH, PL, CZ
- **Markers**: 19 OSM `<sym>` values (Circle, Square, Diamond, Cross*, Dot variants, Flag variants)
- **Query template**: `query.overpass` — hardcoded `area["name"="Baden-Württemberg"]`; the `{{country}}` placeholder currently only appears in the commented-out line, so this needs attention for multi-country support.

### Dependencies

| Crate | Purpose |
|-------|---------|
| `clap` 4 (derive) | CLI argument parsing (`Cli` struct) |
| `dialoguer` 0.11 | Interactive prompts (Select, Input) |
| `indicatif` 0.17 | Spinner and progress bar during API request |
| `reqwest` 0.12 (blocking) | HTTP POST to Overpass API interpreter |
| `serde_json` 1 | Parse JSON response (`Value`, elements array) |

### Query behavior

The query finds airports within `{{radius}}` meters of fuel stations in a hardcoded German region (Baden-Württemberg). It stores airports and fuel nodes as named sets (`.airports`, `.fuel`), then queries:

```
node.airports(around.fuel:<radius>);
way.airports(around.fuel:<radius>);
relation.airports(around.fuel:<radius>);
```

This means **the tool currently only searches around fuel stations in Baden-Württemberg**, regardless of the selected country. The `{{country}}` variable is substituted into the commented-out ISO3166-1 query line but has no effect at runtime.

## Notable TODOs in code

- **Hardcoded region**: `query.overpass` uses `"Baden-Württemberg"` with `admin_level=4` — selecting different countries does nothing since that area name is literal, not parameterized
- **Verbose output only at v2**: Raw API response body and query are dumped via `eprintln!` when `-vv` is passed; no separate logging config needed
