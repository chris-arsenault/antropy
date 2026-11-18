use super::{
    Result,
    budget::{self, Context, Estimate},
    save,
};
use antropy_engine::{
    footprint,
    genetics::{Genotype, repertoire},
    optics,
    world::World,
};
use serde_json::{Value, json};
use std::{fs, io::Write, path::Path, time::Instant};

fn controls(w: &World, index: usize) -> Genotype {
    let cell = &w.cells[index];
    let mut config = w.config.clone();
    config.mutation_rate = 0.;
    config.physical_mutation_rate = 0.;
    w.genomes[&cell.genome].inherit(
        w.next_genome,
        w.tick,
        &cell.brain,
        &mut w.genetic_rng.clone(),
        &config,
        &w.chemistry,
    )
}

fn counts(rows: &[Estimate], references: &[Estimate]) -> Value {
    let count = |f: fn(&Estimate, &Estimate) -> bool| {
        rows.iter().zip(references).filter(|(a, b)| f(a, b)).count()
    };
    json!({"proposals":rows.len(),
        "secondaryImportIncreased":count(|a,b|a.secondary_import>b.secondary_import+1e-12),
        "secondaryNetWorkIncreased":count(|a,b|a.secondary_work>b.secondary_work+1e-12),
        "secondaryIncreaseWithPositiveTotal":count(|a,b|a.secondary_work>b.secondary_work+1e-12 && a.surplus>0.),
        "secondaryAndTotalImproved":count(|a,b|a.secondary_work>b.secondary_work+1e-12 && a.surplus>b.surplus+1e-12),
        "secondaryAloneCoversMaintenanceAndPumps":count(|a,_|a.secondary_work>a.maintenance+a.transport),
        "meanSecondaryWork":rows.iter().map(|a|a.secondary_work).sum::<f64>()/rows.len() as f64,
        "meaning":"Conditional full-effort calculations, not viable-mutant probabilities or ecological establishment."})
}

fn paired(w: &World, cell: usize, g: &Genotype, ctx: &Context) -> [Estimate; 2] {
    let mut old = g.clone();
    let mut config = w.config.clone();
    config.binding_independent_strength = false;
    old.compile(&config, &w.chemistry);
    // Evaluation uses compiled coefficients; other configuration is identical in both modes.
    [
        budget::evaluate(w, &w.cells[cell], &old, ctx),
        budget::evaluate(w, &w.cells[cell], g, ctx),
    ]
}

struct Sample {
    rows: [Vec<Estimate>; 2],
    references: [Vec<Estimate>; 2],
    file: fs::File,
}

fn propose(
    w: &World,
    index: usize,
    ctx: &Context,
    count: usize,
    rng: &mut antropy_engine::random::Random,
    sample: &mut Sample,
    timer: Instant,
) -> Result<(f64, Value)> {
    let cell = &w.cells[index];
    let reference = controls(w, index);
    let baseline = paired(w, index, &reference, ctx);
    let mut best = (f64::NEG_INFINITY, Value::Null);
    for proposal in 0..count {
        if timer.elapsed().as_secs_f64() > 120. {
            return Err("Sampling wall allowance exhausted; preserve partial data".into());
        }
        let mut g = w.genomes[&cell.genome].inherit(
            w.next_genome,
            w.tick,
            &cell.brain,
            rng,
            &w.config,
            &w.chemistry,
        );
        repertoire::mutate(&mut g, rng, &w.config, &w.chemistry);
        let estimate = paired(w, index, &g, ctx);
        let score = (estimate[1].secondary_work - baseline[1].secondary_work)
            .min(estimate[1].surplus - baseline[1].surplus);
        writeln!(
            sample.file,
            "{}",
            json!({"parent":cell.id,"proposal":proposal,"coupled":estimate[0],"independent":estimate[1],"reference":baseline,"score":score})
        )?;
        if score > best.0 {
            best = (
                score,
                json!({"parentCell":cell.id,"proposal":proposal,"score":score,"genotype":g,"control":reference,"estimate":estimate,"reference":baseline}),
            );
        }
        for mode in 0..2 {
            sample.rows[mode].push(estimate[mode].clone());
            sample.references[mode].push(baseline[mode].clone());
        }
    }
    println!(
        "parent={} proposals={count} best_score={:.6} elapsed={:.2}s",
        cell.id,
        best.0,
        timer.elapsed().as_secs_f64()
    );
    Ok(best)
}

pub fn run(input: &Path, root: &Path, count: &str) -> Result<()> {
    let count: usize = count.parse()?;
    if ![128, 1024].contains(&count) {
        return Err("Registered proposal counts are128 or1024 per parent".into());
    }
    let w = World::restore(&fs::read(input)?)?;
    if !w.config.binding_independent_strength || w.cells.len() < 8 {
        return Err("Needs repaired populated checkpoint".into());
    }
    fs::create_dir(root)?;
    save(
        &root.join("registration.json"),
        &json!({"checkpoint":input,"tick":w.tick,"config":w.config,
        "parentSampling":"eight evenly spaced cells in sorted living-ID order; hypothetical births, not birth-weighted",
        "proposalsPerParent":count,"wallSeconds":120,"geneticSeed":w.genetic_rng.0,
        "prediction":"Identical inherited DNA retains more secondary throughput without erasing primary return under independent binding.",
        "selection":"Two largest min(secondary-work improvement,total-surplus improvement), distinct parents; diagnostic winners, no live installation.",
        "limitations":"Full-effort incoming-mixture screening excludes competition, passive exchange, storage, most control and non-pump/non-maintenance expenses; not a fitness or viability estimate."}),
    )?;
    let sites: Vec<_> = w
        .cells
        .iter()
        .map(|c| footprint::sites(c, &w.config, &w.field))
        .collect();
    let exposures = optics::observed_cell_exposures(&w, &sites);
    let mut rng = w.genetic_rng.clone();
    let output = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(root.join("proposals.jsonl"))?;
    let mut sample = Sample {
        rows: Default::default(),
        references: Default::default(),
        file: output,
    };
    let mut candidates: Vec<(f64, Value)> = Vec::new();
    let timer = Instant::now();
    for stratum in 0..8 {
        let index = stratum * w.cells.len() / 8;
        let ctx = Context {
            local: std::array::from_fn(|s| w.field.sample(s, &sites[index])),
            external: exposures[index].0,
            illumination: exposures[index].1.drive(),
            starting: super::starting(&w),
        };
        candidates.push(propose(
            &w,
            index,
            &ctx,
            count,
            &mut rng,
            &mut sample,
            timer,
        )?);
    }
    candidates.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (i, (_, candidate)) in candidates.iter().take(2).enumerate() {
        save(&root.join(format!("candidate-{i}.json")), candidate)?;
    }
    save(
        &root.join("summary.json"),
        &json!({"coupled":counts(&sample.rows[0],&sample.references[0]),"independent":counts(&sample.rows[1],&sample.references[1]),"wallSeconds":timer.elapsed().as_secs_f64(),"selected":candidates.iter().take(2).map(|r|r.1["parentCell"].clone()).collect::<Vec<_>>()}),
    )?;
    Ok(())
}
