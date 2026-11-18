//! Ordinary inherited proposals and local counterfactual selection; no live-world writes.
use antropy_engine::world::World;
use serde_json::Value;
use std::{fs, io::Write, path::Path};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[path = "evolutionary_access/budget.rs"]
mod budget;
#[path = "evolutionary_access/contest.rs"]
mod contest;
#[path = "evolutionary_access/replay.rs"]
mod replay;
#[path = "evolutionary_access/sample.rs"]
mod sample;

fn save(path: &Path, value: &Value) -> Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    serde_json::to_writer(&mut file, value)?;
    file.write_all(b"\n")?;
    Ok(())
}

fn starting(w: &World) -> [bool; 256] {
    let mut result = [false; 256];
    for s in w
        .config
        .founder_circuit
        .iter()
        .chain(&w.config.source_species)
    {
        result[*s] = true;
    }
    result
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() == 3 && args[0] == "context" {
        let w = World::restore(&fs::read(&args[1])?)?;
        return save(Path::new(&args[2]), &budget::growth_constraints(&w));
    }
    if args.len() != 4 {
        return Err("Usage: evolutionary_access sample CHECKPOINT NEW_DIR COUNT | contest CHECKPOINT CANDIDATE_JSON NEW_DIR".into());
    }
    rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()?
        .install(|| {
            let result = match args[0].as_str() {
                "sample" => sample::run(Path::new(&args[1]), Path::new(&args[2]), &args[3]),
                "contest" => contest::run(
                    Path::new(&args[1]),
                    Path::new(&args[2]),
                    Path::new(&args[3]),
                ),
                "intake" => contest::intake(
                    Path::new(&args[1]),
                    Path::new(&args[2]),
                    Path::new(&args[3]),
                    false,
                ),
                "parent-intake" => contest::intake(
                    Path::new(&args[1]),
                    Path::new(&args[2]),
                    Path::new(&args[3]),
                    true,
                ),
                "material" => replay::material(
                    Path::new(&args[1]),
                    Path::new(&args[2]),
                    Path::new(&args[3]),
                ),
                "material-contest" => contest::material(
                    Path::new(&args[1]),
                    Path::new(&args[2]),
                    Path::new(&args[3]),
                ),
                _ => Err("Unknown assay".into()),
            };
            result.map_err(|e| e.to_string())
        })?;
    Ok(())
}
