//! Matched one-coordinate interventions in actual captured physiology; ordinary World stepping.
use antropy_engine::{
    accounting::Ledger, commands, controller, fixtures, footprint, observation, world::World,
};
use serde_json::{Value, json};
use std::{fs, path::Path, time::Instant};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn save(path: &Path, value: &Value) -> Result<()> {
    fs::write(path, serde_json::to_vec_pretty(value)?)?;
    Ok(())
}

fn prepare(
    source: &World,
    index: usize,
    donor: usize,
    bath: &[f64],
    omit: Option<usize>,
) -> Result<World> {
    let mut config = source.config.clone();
    config.width = 32.;
    config.height = 32.;
    config.founders = 1;
    config.source_count = 0;
    config.source_zones = None;
    config.source_epochs = None;
    config.source_priming = 0.;
    config.mutation_rate = 0.;
    config.physical_mutation_rate = 0.;
    config.learning_retention = 0.;
    config.transmission = "clonal".into();
    let mut w = World::new(27, config)?;
    w.tick = source.tick;
    let original = &source.cells[index];
    let mut genotype = source.genomes[&original.genome].clone();
    let donor_genotype = &source.genomes[&source.cells[donor].genome];
    if genotype.chromosomes.len() != donor_genotype.chromosomes.len() {
        return Err("Sibling chromosome multiplicity differs".into());
    }
    for (ch, other) in genotype
        .chromosomes
        .iter_mut()
        .zip(&donor_genotype.chromosomes)
    {
        let target = &mut ch
            .chemistry
            .keys
            .as_mut()
            .ok_or("Requires keys")?
            .transporters[3];
        let donor_key = &other
            .chemistry
            .keys
            .as_ref()
            .ok_or("Requires donor keys")?
            .transporters[3];
        for coordinate in 0..8 {
            if coordinate != 5 && target.weights[coordinate] != donor_key.weights[coordinate] {
                return Err("Selected key differs in more than the registered coordinate".into());
            }
        }
        if target.bias != donor_key.bias {
            return Err("Selected key bias also differs".into());
        }
        target.weights[5] = donor_key.weights[5];
    }
    genotype.id = 1;
    genotype.parent = None;
    genotype.born = w.tick;
    genotype.validate(&w.config)?;
    genotype.compile(&w.config, &w.chemistry);
    let mut cell = original.clone();
    cell.id = 1;
    cell.parent = None;
    cell.lineage = 1;
    cell.genome = 1;
    // Local ancestry starts a new diagnostic root; keep the actual born tick and age.
    cell.generation = 0;
    cell.x = 16.;
    cell.y = 16.;
    cell.flows = Default::default();
    cell.chemical_flows = Default::default();
    cell.contacts = [0.; 4];
    cell.interface = Default::default();
    // A new environment must refresh readings; acquired private controller state is retained.
    controller::invalidate(&mut cell.brain);
    let physical = json!({"body":cell.body,"bound":cell.bound_material,"inventory":cell.inventory,
        "energy":cell.energy,"damage":cell.damage});
    antropy_engine::physiology::express(&mut cell, genotype.compiled.as_ref().unwrap());
    if physical
        != json!({"body":cell.body,"bound":cell.bound_material,"inventory":cell.inventory,
        "energy":cell.energy,"damage":cell.damage})
    {
        return Err("Key substitution altered starting physical assets".into());
    }
    w.ancestry[0].genome = 1;
    w.ancestry[0].born = cell.born;
    w.cells[0] = cell;
    w.genomes.insert(1, genotype);
    let (initial_material, initial_energy) = w.held();
    w.ledger = Ledger {
        initial_material,
        initial_energy,
        ..Ledger::default()
    };
    let mixture: Vec<_> = bath
        .iter()
        .enumerate()
        .filter(|(s, q)| **q > 0. && Some(*s) != omit)
        .map(|(s, q)| (s, q * 1024.))
        .collect();
    fixtures::pulse(&mut w, &json!({"mixture":mixture}))?;
    w.validate()?;
    Ok(w)
}

fn sample(w: &mut World, initial_work: f64, initial_mass: f64) -> Result<Value> {
    let work: f64 = w.cells.iter().map(|c| c.energy).sum();
    let biomass: f64 = w.cells.iter().map(|c| c.mass()).sum();
    let summary = observation::summary(w);
    if summary["materialResidual"].as_f64().unwrap().abs() > 1e-6
        || summary["energyResidual"].as_f64().unwrap().abs() > 1e-5
    {
        return Err("Physical accounts failed to close".into());
    }
    let cells: Vec<_> = w
        .cells
        .iter()
        .map(|c| {
            let sites = footprint::sites(c, &w.config, &w.field);
            json!({"id":c.id,"parent":c.parent,"age":c.age(&w.config,w.tick),
            "energy":c.energy,"mass":c.mass(),"damage":c.damage,"action":c.action,
            "position":[c.x,c.y],"inventory":c.inventory,
            "field140":w.field.sample(140,&sites),"field136":w.field.sample(136,&sites)})
        })
        .collect();
    Ok(
        json!({"tick":w.tick,"population":w.cells.len(),"biomass":biomass,
        "netBiomass":biomass-initial_mass,"livingWork":work,
        "netFundedWork":work+w.ledger.flows.growth-initial_work,
        "summary":summary,"cells":cells,"trace":commands::execute(w,&json!({"op":"trace"}))?}),
    )
}

fn run(mut w: World, root: &Path, name: &str) -> Result<Value> {
    let dir = root.join(name);
    fs::create_dir(&dir)?;
    let initial_checkpoint = w.snapshot()?;
    fs::write(dir.join("initial.bin"), &initial_checkpoint)?;
    let start_tick = w.tick;
    let initial_work = w.cells[0].energy;
    let initial_mass = w.cells[0].mass();
    let initial_state = json!({"cell":w.cells[0],"genotype":w.genomes[&1],"config":w.config});
    save(&dir.join("initial.json"), &initial_state)?;
    let budget = commands::execute(&mut w, &json!({"op":"bindingBudget","cell":1}))?;
    if w.snapshot()? != initial_checkpoint {
        return Err("Budget changed physical state".into());
    }
    save(&dir.join("budget.json"), &budget)?;
    commands::execute(&mut w, &json!({"op":"traceStart"}))?;
    let mut samples = vec![sample(&mut w, initial_work, initial_mass)?];
    let start = Instant::now();
    let mut stop = "horizon";
    while w.tick < start_tick + 1200 {
        if w.cells.is_empty() {
            stop = "extinction";
            break;
        }
        if w.stop_reason.is_some() {
            return Err(format!("Runtime failure: {:?}", w.stop_reason).into());
        }
        if start.elapsed().as_secs_f64() > 30. {
            stop = "wall cap";
            break;
        }
        if w.cells.len() > 64 {
            stop = "population cap";
            break;
        }
        w.step();
        if (w.tick - start_tick).is_multiple_of(20) {
            samples.push(sample(&mut w, initial_work, initial_mass)?);
        }
    }
    let final_state = sample(&mut w, initial_work, initial_mass)?;
    fs::write(dir.join("final.bin"), w.snapshot()?)?;
    let result = json!({"name":name,"startTick":start_tick,"elapsedTicks":w.tick-start_tick,
        "elapsedSeconds":start.elapsed().as_secs_f64(),"stop":stop,
        "initialWork":initial_work,"initialMass":initial_mass,"final":final_state,"samples":samples});
    save(&dir.join("result.json"), &result)?;
    println!(
        "{name}: {stop}, {} ticks, work={:.6}, mass={:.6}, divisions={}, deaths={}",
        w.tick - start_tick,
        result["final"]["netFundedWork"].as_f64().unwrap(),
        result["final"]["netBiomass"].as_f64().unwrap(),
        w.ledger.divisions,
        w.ledger.deaths
    );
    Ok(result)
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        return Err("Expected checkpoint and NEW output directory".into());
    }
    let source = World::restore(&fs::read(&args[0])?)?;
    let indices: Vec<_> = [4781131, 4781132]
        .iter()
        .map(|id| {
            source
                .cells
                .iter()
                .position(|c| c.id == *id)
                .ok_or("Registered sibling absent")
        })
        .collect::<std::result::Result<_, _>>()?;
    if source.cells[indices[0]].parent != source.cells[indices[1]].parent {
        return Err("Registered individuals are not siblings".into());
    }
    let mut bath = vec![0.; 256];
    for &index in &indices {
        let sites = footprint::sites(&source.cells[index], &source.config, &source.field);
        for (s, q) in bath.iter_mut().enumerate() {
            *q += source.field.sample(s, &sites) / 2.;
        }
    }
    let root = Path::new(&args[1]);
    fs::create_dir(root)?;
    fs::copy(std::env::current_exe()?, root.join("runner"))?;
    save(
        &root.join("conditions.json"),
        &json!({"checkpoint":args[0],"sourceTick":source.tick,
        "siblings":[4781131,4781132],"bath":bath,"keySite":"transporter3","coordinate":5,
        "mutation":false,"assimilation":false,"privateLearning":"original paid setting retained",
        "environment":"32x32 finite uniform mean field pulse; original costs and climate; original age retained",
        "horizonTicks":1200,"wallSecondsPerArm":30,"populationCap":64}),
    )?;
    let mut rows = vec![];
    for omit in [None, Some(140)] {
        for background in 0..2 {
            let own = prepare(
                &source,
                indices[background],
                indices[background],
                &bath,
                omit,
            )?;
            let swapped = prepare(
                &source,
                indices[background],
                indices[1 - background],
                &bath,
                omit,
            )?;
            let state = |w: &World| {
                json!({"cell": {
                "body":w.cells[0].body,"bound":w.cells[0].bound_material,"inventory":w.cells[0].inventory,
                "energy":w.cells[0].energy,"brain":w.cells[0].brain,"action":w.cells[0].action,
                "born":w.cells[0].born,"heading":w.cells[0].heading},"held":w.held(),"ledger":w.ledger})
            };
            if state(&own) != state(&swapped) {
                return Err("Initial matched state differs".into());
            }
            for (arm, w) in [("own", own), ("swapped", swapped)] {
                let name = format!(
                    "background{background}-{arm}-{}",
                    if omit.is_some() { "omit140" } else { "full" }
                );
                rows.push(run(w, root, &name)?);
            }
        }
    }
    save(&root.join("results.json"), &json!({"rows":rows}))?;
    Ok(())
}
