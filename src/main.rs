use clap::Parser;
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

// -------- COLOR CONSTANTS --------------------------------------------------

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const CYAN: &str = "\x1b[36m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const MAGENTA: &str = "\x1b[35m";

/// Wrap `text` in ANSI color codes.
fn c(color: &str, text: &str) -> String {
    format!("{color}{text}{RESET}")
}

// -------- CLI ARGS -------------------------------------------------------

#[derive(Parser)]
#[command(about = "Export airport GPX waypoints from the Overpass API")]
struct Cli {
    /// Output file path (default: airports_{{COUNTRY}}_{{METERS}}m.gpx)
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
}

// -------- MAIN -----------------------------------------------------------

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let verbosity = cli.verbose;

    // Banner ---------------------------------------------------------------
    println!();
    let w = 40;
    println!("{MAGENTA}╭{}─╮{RESET}", "─".repeat(w));

    // Bars as single visible-char string literals — no ANSI codes → format! padding is accurate
    let b = "❘";
    println!("{MAGENTA}{b}{RESET}           {BOLD}Airport GPX Exporter{RESET}          {MAGENTA}{b}{RESET}");
    println!("{MAGENTA}{b}{RESET}                   {GREEN}◉◉◉{RESET}                   {MAGENTA}{b}{RESET}");

    println!("{MAGENTA}╰{}─╯{RESET}", "─".repeat(w));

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

    // Compute default output filename from country and distance -----------
    let default_name = format!("airports_{}_{max_dist}m.gpx", selected.iso);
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
        println!("{DIM}╭─ Configuration ──────────────────────────────────────────────{RESET}");
        println!(
            "{}   {BOLD}{}{RESET}  {DIM}radius: {} m              {RESET}",
            selected.flag, selected.iso, max_dist
        );
        println!("{}   {}  {:<37}{RESET}", sel.icon, BOLD, sel.label);
        println!("{DIM}╰───────────────────────────────────────────────────────{RESET}");
    }

    // Build query --------------------------------------------------------
    let query = QUERY_TEMPLATE
        .replace("{{country}}", selected.iso)
        .replace("{{radius}}", &max_dist.to_string());

    if verbosity >= 2 {
        eprintln!(
            "\n{}",
            c(YELLOW, "╭─ Query ──────────────────────────────────────╮")
        );
        eprintln!("{}", c(DIM, &query));
        eprintln!(
            "{}\n",
            c(YELLOW, "╰──────────────────────────────────────────────╯")
        );
    }

    // Send request with spinner ------------------------------------------
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.yellow} {msg}")?
            .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]),
    );
    pb.set_message(format!(
        "{} searching airports around fuel stations …",
        c(YELLOW, "✈"),
    ));
    pb.enable_steady_tick(std::time::Duration::from_millis(80));

    let http_resp = Client::builder()
        .build()?
        .post("https://overpass-api.de/api/interpreter")
        .header("User-Agent", "airport-gpx-exporter/0.1")
        .body(query.clone())
        .timeout(std::time::Duration::from_secs(600))
        .send()
        .map_err(|e| c(DIM, &format!("❌ Network error: {e}")));

    pb.finish_and_clear();

    let http_resp = match http_resp {
        Ok(r) => r,
        Err(e) => return Err(e.into()),
    };

    let status = http_resp.status();
    let body = http_resp.text()?;

    if !status.is_success() {
        eprintln!("\n{} Overpass API error: {}", c(DIM, "❌"), status);
        if verbosity >= 2 {
            eprintln!("Query sent:\n{}", c(DIM, &query));
            eprintln!("Response:\n{}", c(DIM, &body));
        }
        return Err("Aborted".into());
    }

    let resp: Value = serde_json::from_str(&body).map_err(|e| {
        c(
            DIM,
            &format!("❌ JSON parse error: {e}\nResponse body:\n{body}"),
        )
    })?;

    if verbosity >= 1 {
        let bytes = format!("{} bytes", body.len());
        println!(
            "\n  {} Received {} ◀ {}",
            c(GREEN, "✔"),
            c(CYAN, &bytes),
            c(YELLOW, "\x1b[1mcounting\x1b[0m"),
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
        if let Some((name, id, lat, lon)) = extract_coords(el) {
            points.push(Point { name, id, lat, lon });
        }
    }

    // Emit GPX (always written regardless of verbosity) ------------------
    let mut gpx = gpreamble(max_dist);
    for p in &points {
        gpx.push_str(&gpx_waypoint(&p.name, p.id, p.lat, p.lon, sym));
    }
    gpx.push_str(gpreamble_tail());

    std::fs::write(&output_path, &gpx)?;

    let count_str = format!(
        "{} airport{} found",
        points.len(),
        if points.len() == 1 { "" } else { "s" },
    );
    // Final result — rainbow celebration box --------------------------------
    let d = c(DIM, "─");
    let box_w = count_str.chars().count() + 8;
    println!();
    println!(
        "{GREEN}✔{RESET} {BOLD}{}{RESET} {}",
        c(YELLOW, &count_str),
        selected.flag
    );
    println!(
        "{MAGENTA}╭{}{YELLOW} → {}{RESET}",
        d.repeat(box_w),
        output_path,
    );

    Ok(())
}

// -------- GPX helpers ----------------------------------------------------

fn gpreamble(max_dist: u32) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <gpx xmlns=\"http://www.topografix.com/GPX/1/1\" version=\"1.1\">\n  \
         <metadata>\n    \
         <desc>Aerodromes within {max_dist} m of fuel stations (Overpass API)</desc>\n  \
         </metadata>",
    )
}

fn gpx_waypoint(name: &str, _id: i64, lat: f64, lon: f64, sym: &str) -> String {
    format!(
        "<wpt lat=\"{lat:.8}\" lon=\"{lon:.8}\">\n    \
             <name>{name}</name>\n    \
             <sym>{sym}</sym>\n  \
             </wpt>",
    )
}

fn gpreamble_tail() -> &'static str {
    "</gpx>\n"
}

/// Extract (name, id, lat, lon) from an Overpass JSON element.
/// Returns `None` if the element has no valid coordinates.
fn extract_coords(el: &Value) -> Option<(String, i64, f64, f64)> {
    let name = match el.get("tags")?.get("name") {
        Some(v) if v.is_string() => v.as_str().unwrap_or("<Unknown>").to_string(),
        _ => "<Unknown>".to_string(),
    };
    let id = el["id"].as_i64()?;
    // Nodes have id/lat/lon directly at the top level.
    if let (Some(lat), Some(lon)) = (el["lat"].as_f64(), el["lon"].as_f64()) {
        return Some((name, id, lat, lon));
    }

    // Ways and relations store the first valid center point.
    for key in ["way", "relation"] {
        if el.get("type") == Some(&Value::String(key.to_string())) {
            if let Some(center) = el.get("center") {
                if let (Some(lat), Some(lon)) = (center["lat"].as_f64(), center["lon"].as_f64()) {
                    return Some((name, id, lat, lon));
                }
            }
        }
    }

    None
}
