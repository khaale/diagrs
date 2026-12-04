use std::{
    env, fs,
    path::{Path, PathBuf},
    time::Instant,
};

use diagrs::graphics::{ExportOptions, Exporter};
use diagrs_tala_evaluation::{Fixture, Layout, Variant, geometry, svg};
use serde_json::{Value, json};

const REPEATS: usize = 3;
const RASTER_LIMIT: f64 = 128.0 * 1024.0 * 1024.0;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let output = PathBuf::from(args.next().ok_or("expected output directory")?);
    fs::create_dir_all(&output)?;
    let mut fixtures = Vec::new();
    while let Some(name) = args.next() {
        let name = name.to_str().ok_or("bad fixture name")?;
        if !matches!(
            name,
            "layered" | "nested" | "anchor" | "fan" | "styles" | "spring" | "enterprise"
        ) {
            return Err(format!("unknown fixture: {name}").into());
        }
        let path = PathBuf::from(args.next().ok_or("expected path after fixture name")?);
        let bundled = name == "spring";
        eprintln!("{name}");
        let fixture = Fixture::parse(name, fs::read_to_string(&path)?, bundled)?;
        fixtures.push(evaluate(&output, name, &fixture)?);
    }
    if fixtures.is_empty() {
        return Err("expected at least one PlantUML fixture".into());
    }
    fs::write(
        output.join("runs.json"),
        serde_json::to_vec_pretty(&fixtures)?,
    )?;
    Ok(())
}

fn evaluate(output: &Path, name: &str, fixture: &Fixture) -> Result<Value, String> {
    let production = fixture.production_elk_svg();
    let mut elk = None;
    let mut runs = Vec::new();
    let mut variants = Variant::ALL.to_vec();
    if matches!(name, "fan" | "styles") {
        variants.push(Variant::SelectedHybrid);
    }
    for variant in variants {
        let key = variant.name();
        let (layout, mut result) = compare(fixture, variant, elk.as_ref());
        if let Some(layout) = layout {
            let scene = fixture.paint(&layout.placed, variant.fit());
            let svg = svg(&scene)?;
            let svg_file = format!("{name}-{key}.svg");
            fs::write(output.join(&svg_file), &svg).map_err(|error| error.to_string())?;
            let bytes = 4.0 * scene.size.width.ceil() * scene.size.height.ceil();
            let scale = if bytes > RASTER_LIMIT {
                // A fixed preview scale with margin for rounding and varied aspect ratios.
                0.9 * (RASTER_LIMIT / bytes).sqrt()
            } else {
                1.0
            };
            let png = diagrs::png::Png::default()
                .export(
                    &scene,
                    &ExportOptions {
                        scale,
                        ..Default::default()
                    },
                )
                .map_err(|error| error.to_string())?;
            fs::write(output.join(format!("{name}-{key}.png")), png.bytes)
                .map_err(|error| error.to_string())?;
            result["svg"] = json!(svg_file);
            result["png_scale"] = json!(scale);
            result["native_raster_bytes"] = json!(bytes as u64);
            if variant.is_hybrid() {
                let elk_samples: Vec<f64> = runs
                    .first()
                    .and_then(|run: &Value| run["ms"].as_array())
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_f64)
                    .collect();
                let increments = result["ms"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(Value::as_f64);
                result["total_ms"] = json!(
                    elk_samples
                        .into_iter()
                        .zip(increments)
                        .map(|(elk, increment)| elk + increment)
                        .collect::<Vec<_>>()
                );
            }
            result["canvas"] = json!([scene.size.width, scene.size.height]);
            if matches!(variant, Variant::Elk) {
                result["matches_production"] = json!(
                    production
                        .as_ref()
                        .map(|bytes| bytes == &svg)
                        .map_err(String::as_str)
                );
                if !matches!(production, Ok(ref bytes) if bytes == &svg) {
                    return Err(format!(
                        "matched measurement ELK differs from production for {name}"
                    ));
                }
                elk = Some(layout);
            }
        }
        eprintln!(
            "  {key}: {}",
            result["error"].as_str().unwrap_or("rendered")
        );
        runs.push(result);
    }
    Ok(json!({"fixture": name, "runs": runs, "authored_notes": fixture.measured.annotations.len()}))
}

fn compare(fixture: &Fixture, variant: Variant, elk: Option<&Layout>) -> (Option<Layout>, Value) {
    let mut samples = Vec::new();
    let mut first = None;
    let mut first_geometry = Value::Null;
    let mut errors = Vec::new();
    let mut repeat_matches = true;
    for _ in 0..REPEATS {
        let start = Instant::now();
        let run = variant.place(fixture, elk);
        samples.push(start.elapsed().as_secs_f64() * 1000.0);
        match run
            .and_then(|layout| geometry(&fixture.measured, &layout.placed).map(|g| (layout, g)))
        {
            Ok((layout, geometry)) if first.is_none() => {
                first = Some(layout);
                first_geometry = geometry;
            }
            Ok((_, geometry)) => repeat_matches &= first_geometry == geometry,
            Err(error) => errors.push(error),
        }
    }
    let mut result = json!({"variant": variant.name(), "ms": samples, "errors": errors});
    if let Some(layout) = &first {
        result["geometry"] = first_geometry;
        result["repeat_matches"] = json!(repeat_matches && errors.is_empty());
        result["warnings"] = json!(layout.warnings);
        result["tala_report"] = json!(layout.tala_report);
        result["imported_label_residuals_px"] = json!(layout.label_projection_errors);
        result["frozen_max_delta"] = json!(layout.frozen_max_delta);
    } else {
        result["error"] = json!(errors[0]);
    }
    (first, result)
}
