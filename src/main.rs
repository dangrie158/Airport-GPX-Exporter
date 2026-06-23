use clap::Parser;
use console::style;
use dialoguer::{FuzzySelect, Input};
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::blocking::Client;
use serde_json::Value;

mod data {
    include!("../src/countries.rs");
}

mod markers {
    include!("../src/markers.rs");
}

// -------- CLI ARGS -------------------------------------------------------

#[derive(Parser)]
#[command(about = "Export airport GPX waypoints from the Overpass API")]
struct Cli {
    /// Output file path (default: fuel_stations_{{COUNTRY}}_{{METERS}}m.gpx)
    output: Option<String>,

    /// Verbosity (0 = quiet, 1 = status, 2 = debug)
    #[arg(short, action = clap::ArgAction::Count)]
    verbose: u8,
}

/// Overpass query template, baked into the binary at compile time.
const QUERY_TEMPLATE: &str = include_str!("../query.overpass");

/// A geographic coordinate returned by the Overpass API.
#[derive(Debug)]
struct Point {
    name: String,
    id: i64,
    lat: f64,
    lon: f64,
    opening_hours: String,
}

// -------- MAIN -----------------------------------------------------------

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let verbosity = cli.verbose;

    // Banner ---------------------------------------------------------------
    println!();
    let top_line = format!("╭{:─^40}╮", "");
    let bot_line = format!("╰{:─^40}╯", "");

    println!("{}", style(&top_line).magenta().to_string());
    println!("│{:^40}│", "Airport GPX Exporter");
    println!("│{:^40}│", "◉◉◉");
    println!("{}", style(&bot_line).magenta().to_string());

    // Step 1 — country (fuzzy-select, max 5 visible rows) -----------------
    let countries = &data::COUNTRIES;
    let picker_countries: Vec<String> = countries
        .iter()
        .map(|c| format!("{} {}", c.flag, c.name))
        .collect();

    let selected: &data::Country = {
        let idx = FuzzySelect::new()
            .with_prompt("Select country")
            .items(&picker_countries)
            .max_length(5)
            .default(0)
            .interact()?;
        &countries[idx]
    };

    // Step 2 — max distance in metres -----------------------------------
    let max_dist: u32 = Input::new()
        .with_prompt("Max distance in metres")
        .default(500)
        .interact_text()?;

    // Clamp to sensible range
    let max_dist = max_dist.clamp(50, 50_000);

    // Compute default output filename from country and distance -----------
    let default_name = format!("fuel_stations_{}_{max_dist}m.gpx", selected.iso);
    let output_path = cli.output.unwrap_or(default_name);

    // Step 3 — marker type (fuzzy-select, emoji-driven) -------------------
    let picker_markers: Vec<String> = markers::MARKERS
        .iter()
        .map(|m| format!("{} {}", m.icon, m.label))
        .collect();

    let marker_idx = FuzzySelect::new()
        .with_prompt("Select marker type")
        .items(&picker_markers)
        .default(0)
        .interact()?;
    let sel = markers::MARKERS[marker_idx];
    let sym = sel.sym;

    // Summary card ----------------------------------------------------------
    if verbosity >= 1 {
        println!();
        let top_cfg = "╭───────────────────────────────────────────────────╮";
        let bot_cfg = "╰───────────────────────────────────────────────────╯";
        println!("{}", style(&top_cfg).dim());
        println!(
            "   {}  radius: {} m              ",
            style(&selected.iso).bold().to_string(),
            max_dist
        );
        println!("   {}  {:<35}", style(&sel.label).bold().to_string(), "");
        println!("{}", style(&bot_cfg).dim());
    }

    // Build query --------------------------------------------------------
    let query = QUERY_TEMPLATE
        .replace("{{country}}", selected.iso)
        .replace("{{radius}}", &max_dist.to_string());

    if verbosity >= 2 {
        println!(
            "\n{}",
            style("╭─ Query ──────────────────────────────────────╮")
                .yellow()
                .to_string()
        );
        println!("{}", style(&query).dim().to_string());
        println!(
            "{}",
            style("╰──────────────────────────────────────────────╯")
                .yellow()
                .to_string()
        );
    }

    // Send request with spinner ------------------------------------------
    let timeout_secs: u64 = 10 * 60; // 10 minutes

    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner().template("{spinner:.yellow} {msg}: {elapsed_precise}")?,
    );

    // Hidden bar — {eta} automatically counts down from this length ----------
    pb.set_length(timeout_secs);

    // Label shown alongside the countdown -----------------------------------
    pb.set_message(format!(
        "{} querying Overpass API …",
        style("✈").yellow().to_string()
    ));

    // Ticker advances the progress bar so {eta} ticks during blocking send ----
    pb.enable_steady_tick(std::time::Duration::from_millis(50));

    let http_resp = Client::builder()
        .build()?
        .post("https://overpass-api.de/api/interpreter")
        .header("User-Agent", "airport-gpx-exporter/0.1")
        .body(query.clone())
        .timeout(std::time::Duration::from_secs(timeout_secs))
        .send();

    let elapsed = pb.elapsed();
    pb.finish_and_clear();

    let http_resp = match http_resp {
        Ok(r) => r,
        Err(e) => return Err(e.into()),
    };

    let status = http_resp.status();
    let body = http_resp.text()?;

    if !status.is_success() {
        eprintln!(
            "\n{} Overpass API error: {}",
            style("❌").dim().to_string(),
            status
        );
        if verbosity >= 2 {
            eprintln!("Query sent:\n{}", style(&query).dim().to_string());
            eprintln!("Response:\n{}", style(&body).dim().to_string());
        }
        return Err("Aborted".into());
    }

    let resp: Value = serde_json::from_str(&body)
        .map_err(|e| format!("{} JSON parse error: {}\nResponse body:\n{}", "❌", e, body))?;

    if verbosity >= 1 {
        let bytes = format!("{} bytes", body.len());
        println!(
            "\n  {} Received {} ◀ {}",
            style("✔").green().to_string(),
            style(&bytes).cyan().to_string(),
            style("counting").bold().to_string()
        );
    }

    // Process results with progress bar ----------------------------------
    let elements = resp
        .get("elements")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    // Collect coordinates from the response -------------------------------
    let mut points: Vec<Point> = Vec::with_capacity(elements.len());
    for el in &elements {
        if let Some((name, id, lat, lon, opening_hours)) = extract_coords(el) {
            points.push(Point {
                name,
                id,
                lat,
                lon,
                opening_hours,
            });
        }
    }

    // Emit GPX (always written regardless of verbosity) ------------------
    let mut gpx = gpreamble(max_dist);
    for p in &points {
        gpx.push_str(&gpx_waypoint(
            &p.name,
            p.id,
            p.lat,
            p.lon,
            sym,
            &p.opening_hours,
        ));
    }
    gpx.push_str(gpreamble_tail());

    std::fs::write(&output_path, &gpx)?;

    let count_str = format!(
        "{} fuel station{} found",
        points.len(),
        if points.len() == 1 { "" } else { "s" },
    );
    // Final result — rainbow celebration box --------------------------------
    println!();
    let elapsed_str = indicatif::HumanDuration(elapsed).to_string();
    let extra = if points.len() > 0 {
        format!(" ({elapsed_str})")
    } else {
        String::new()
    };
    println!(
        "{} {}{} {}",
        style("✔").green().to_string(),
        style(&count_str).bold().yellow().to_string(),
        extra,
        selected.flag
    );
    let dashes = style("─".repeat(count_str.chars().count() + 8))
        .magenta()
        .to_string();
    println!("{} → {}", dashes, style(&output_path).cyan().to_string());

    Ok(())
}

// -------- GPX helpers ----------------------------------------------------

fn gpreamble(max_dist: u32) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <gpx xmlns=\"http://www.topografix.com/GPX/1/1\" version=\"1.1\">\n  \
         <metadata>\n    \
         <desc>Fuel stations within {max_dist} m of Aerodromes</desc>\n  \
         </metadata>",
    )
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn gpx_waypoint(
    name: &str,
    _id: i64,
    lat: f64,
    lon: f64,
    sym: &str,
    opening_hours: &str,
) -> String {
    let safe = escape_xml(name);
    if opening_hours.is_empty() {
        format!(
            "<wpt lat=\"{lat:.8}\" lon=\"{lon:.8}\">\n    \
                 <name>{safe}</name>\n    \
                 <sym>{sym}</sym>\n  \
                 </wpt>",
        )
    } else {
        let desc = escape_xml(opening_hours);
        format!(
            "<wpt lat=\"{lat:.8}\" lon=\"{lon:.8}\">\n    \
                 <name>{safe}</name>\n    \
                 <sym>{sym}</sym>\n    \
                 <desc>Opening hours: {desc}</desc>\n  \
                 </wpt>",
        )
    }
}

fn gpreamble_tail() -> &'static str {
    "</gpx>\n"
}

/// Extract (name, id, lat, lon, opening_hours) from an Overpass JSON element.
/// Returns `None` if the element has no valid coordinates.
fn extract_coords(el: &Value) -> Option<(String, i64, f64, f64, String)> {
    let (name, id) = match (el.get("tags")?.get("name"), el["id"].as_i64()) {
        (Some(v), Some(id)) if v.is_string() => (v.as_str().unwrap_or("n/a").to_string(), id),
        (_, Some(id)) => (format!("Fuel Station {}", id), id),
        _ => return None,
    };
    let opening_hours = el
        .get("tags")?
        .get("opening_hours")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    // Nodes have id/lat/lon directly at the top level.
    if let (Some(lat), Some(lon)) = (el["lat"].as_f64(), el["lon"].as_f64()) {
        return Some((name, id, lat, lon, opening_hours));
    }

    // Ways and relations store the first valid center point.
    for key in ["way", "relation"] {
        if el.get("type") == Some(&Value::String(key.to_string())) {
            if let Some(center) = el.get("center") {
                if let (Some(lat), Some(lon)) = (center["lat"].as_f64(), center["lon"].as_f64()) {
                    return Some((name, id, lat, lon, opening_hours));
                }
            }
        }
    }

    None
}
