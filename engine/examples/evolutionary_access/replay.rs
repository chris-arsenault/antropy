//! Reproduce a selected member of the existing proposal stream; no additional sample.
use super::{Result, save};
use antropy_engine::{genetics::repertoire, world::World};
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader},
    path::Path,
};

pub fn material(input: &Path, sample: &Path, output: &Path) -> Result<()> {
    let mut selected = (f64::NEG_INFINITY, Value::Null);
    for line in BufReader::new(fs::File::open(sample.join("proposals.jsonl"))?).lines() {
        let row: Value = serde_json::from_str(&line?)?;
        let estimate = &row["independent"];
        let score = estimate["secondaryImport"]
            .as_f64()
            .ok_or("Missing import")?
            - row["reference"][1]["secondaryImport"]
                .as_f64()
                .ok_or("Missing reference")?;
        if estimate["surplus"].as_f64().ok_or("Missing surplus")? > 0. && score > selected.0 {
            selected = (score, row);
        }
    }
    let w = World::restore(&fs::read(input)?)?;
    let mut rng = w.genetic_rng.clone();
    for stratum in 0..8 {
        let cell = &w.cells[stratum * w.cells.len() / 8];
        for proposal in 0..1024 {
            let mut g = w.genomes[&cell.genome].inherit(
                w.next_genome,
                w.tick,
                &cell.brain,
                &mut rng,
                &w.config,
                &w.chemistry,
            );
            repertoire::mutate(&mut g, &mut rng, &w.config, &w.chemistry);
            if selected.1["parent"] == cell.id && selected.1["proposal"] == proposal {
                let mut c = w.config.clone();
                c.mutation_rate = 0.;
                c.physical_mutation_rate = 0.;
                let control = w.genomes[&cell.genome].inherit(
                    w.next_genome,
                    w.tick,
                    &cell.brain,
                    &mut w.genetic_rng.clone(),
                    &c,
                    &w.chemistry,
                );
                return save(
                    output,
                    &json!({"parentCell":cell.id,"proposal":proposal,"genotype":g,"control":control,
                    "materialScore":selected.0,"originalProposal":selected.1,
                    "meaning":"Material-ranked selection from the already measured8192 proposal stream. No new variants or seed search."}),
                );
            }
        }
    }
    Err("Selected proposal absent from registered stream".into())
}
