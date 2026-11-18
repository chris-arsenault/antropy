//! A pinned descendant cohort in a matched replay of an actual captured neighborhood.
use antropy_engine::{
    accounting::Ledger,
    ancestry, commands, footprint, observation,
    phenotype::{Observer, Pin, Selection},
    world::World,
};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, path::Path, time::Instant};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const CELL: u64 = 4781131;

fn save(path: &Path, value: &Value) -> Result<()> {
    fs::write(path, serde_json::to_vec_pretty(value)?)?;
    Ok(())
}

fn intervene(w: &mut World) -> Result<()> {
    let index = w
        .cells
        .iter()
        .position(|c| c.id == CELL)
        .ok_or("Missing focal cell")?;
    let donor = w
        .cells
        .iter()
        .find(|c| c.id == 4781132)
        .ok_or("Missing sibling")?;
    let other = w.genomes[&donor.genome].clone();
    let original = w.cells[index].genome;
    let mut g = w.genomes[&original].clone();
    for (ch, sibling) in g.chromosomes.iter_mut().zip(&other.chromosomes) {
        ch.chemistry
            .keys
            .as_mut()
            .ok_or("Missing keys")?
            .transporters[3]
            .weights[5] = sibling
            .chemistry
            .keys
            .as_ref()
            .ok_or("Missing donor key")?
            .transporters[3]
            .weights[5];
    }
    g.id = w.next_genome;
    g.parent = Some(original);
    g.born = w.tick;
    g.validate(&w.config)?;
    g.compile(&w.config, &w.chemistry);
    let before = json!({"brain":w.cells[index].brain,"body":w.cells[index].body,
        "inventory":w.cells[index].inventory,"bound":w.cells[index].bound_material,
        "energy":w.cells[index].energy,"action":w.cells[index].action});
    antropy_engine::physiology::express(&mut w.cells[index], g.compiled.as_ref().unwrap());
    if before
        != json!({"brain":w.cells[index].brain,"body":w.cells[index].body,
        "inventory":w.cells[index].inventory,"bound":w.cells[index].bound_material,
        "energy":w.cells[index].energy,"action":w.cells[index].action})
    {
        return Err("Key replacement altered physical or private state".into());
    }
    w.cells[index].genome = g.id;
    ancestry::get_mut(&mut w.ancestry, CELL).unwrap().genome = g.id;
    w.next_genome += 1;
    w.genomes.insert(g.id, g);
    Ok(())
}

fn sample(
    w: &World,
    total: &Ledger,
    imports: &[f64; 256],
    exports: &[f64; 256],
    routes: &[f64],
    initial_work: f64,
    initial_mass: f64,
) -> Value {
    let live = &w.observer.as_ref().unwrap().pin.as_ref().unwrap().live;
    let cells: Vec<_> = w
        .cells
        .iter()
        .filter(|c| live.contains(&c.id))
        .map(|c| {
            let sites = footprint::sites(c, &w.config, &w.field);
            json!({"id":c.id,"parent":c.parent,"genome":c.genome,"energy":c.energy,
            "mass":c.mass(),"damage":c.damage,"age":c.age(&w.config,w.tick),
            "inventory":c.inventory,"action":c.action,"position":[c.x,c.y],
            "field140":w.field.sample(140,&sites),"field136":w.field.sample(136,&sites)})
        })
        .collect();
    let work: f64 = w
        .cells
        .iter()
        .filter(|c| live.contains(&c.id))
        .map(|c| c.energy)
        .sum();
    let mass: f64 = w
        .cells
        .iter()
        .filter(|c| live.contains(&c.id))
        .map(|c| c.mass())
        .sum();
    let reactions: Vec<_> = routes
        .iter()
        .enumerate()
        .filter(|(_, q)| **q > 0.)
        .map(|(key, q)| json!({"species":key/256,"product":key%256,"amount":q}))
        .collect();
    json!({"tick":w.tick,"cohortPopulation":live.len(),"cohortWork":work,"cohortBiomass":mass,
        "netFundedWork":work+total.flows.growth-initial_work,"netBiomass":mass-initial_mass,
        "ledger":total,"imports":imports.as_slice(),"exports":exports.as_slice(),
        "reactions":reactions,"cells":cells})
}

fn run(mut w: World, root: &Path, arm: &str) -> Result<Value> {
    let dir = root.join(arm);
    fs::create_dir(&dir)?;
    let c = w
        .cells
        .iter()
        .find(|c| c.id == CELL)
        .ok_or("Missing focal cell")?;
    let (initial_work, initial_mass) = (c.energy, c.mass());
    let start_tick = w.tick;
    save(
        &dir.join("initial.json"),
        &json!({"cell":c,"genotype":w.genomes[&c.genome],"config":w.config}),
    )?;
    let before = w.snapshot()?;
    let budget = commands::execute(&mut w, &json!({"op":"bindingBudget","cell":CELL}))?;
    if before != w.snapshot()? {
        return Err("Budget changed physics".into());
    }
    drop(before);
    save(&dir.join("budget.json"), &budget)?;
    let mut observer = Observer::new(w.tick);
    observer.selection = Selection::Pin;
    observer.pin = Some(Pin {
        id: "key-causal".into(),
        label: "Matched key consequence".into(),
        started: w.tick,
        roots: BTreeSet::from([CELL]),
        live: BTreeSet::from([CELL]),
    });
    w.observer = Some(Box::new(observer));
    w.trace = None;
    let mut ledger = Ledger::default();
    let (mut imports, mut exports) = ([0.; 256], [0.; 256]);
    let mut routes = vec![0.; 65536];
    let mut samples = vec![sample(
        &w,
        &ledger,
        &imports,
        &exports,
        &routes,
        initial_work,
        initial_mass,
    )];
    let start = Instant::now();
    let mut stop = "horizon";
    while w.tick < start_tick + 400 {
        if start.elapsed().as_secs_f64() > 180. {
            stop = "wall cap";
            break;
        }
        if w.stop_reason.is_some() {
            return Err(format!("Runtime failure: {:?}", w.stop_reason).into());
        }
        w.step();
        let observer = w.observer.as_mut().unwrap();
        let flux = &observer.current.groups[2];
        ledger.accumulate(&flux.ledger.flows);
        ledger.division_heat += flux.ledger.division_heat;
        ledger.overflow_heat += flux.ledger.overflow_heat;
        for s in 0..256 {
            imports[s] += flux.imports[s];
            exports[s] += flux.exports[s];
        }
        for &key in &flux.touched {
            routes[key] += flux.routes[key];
        }
        let extinct = observer.pin.as_ref().unwrap().live.is_empty();
        observer.reset(w.tick);
        if (w.tick - start_tick).is_multiple_of(20) || extinct {
            samples.push(sample(
                &w,
                &ledger,
                &imports,
                &exports,
                &routes,
                initial_work,
                initial_mass,
            ));
            println!(
                "{arm}: {} ticks, cohort={}, elapsed={:.1}s",
                w.tick - start_tick,
                w.observer
                    .as_ref()
                    .unwrap()
                    .pin
                    .as_ref()
                    .unwrap()
                    .live
                    .len(),
                start.elapsed().as_secs_f64()
            );
        }
        if extinct {
            stop = "cohort extinction";
            break;
        }
    }
    let final_state = sample(
        &w,
        &ledger,
        &imports,
        &exports,
        &routes,
        initial_work,
        initial_mass,
    );
    let summary = observation::summary(&w);
    if summary["materialResidual"].as_f64().unwrap().abs() > 1e-4
        || summary["energyResidual"].as_f64().unwrap().abs() > 1e-3
    {
        return Err("Neighborhood accounts failed to close".into());
    }
    let mut descended = BTreeSet::from([CELL]);
    let mut life = vec![];
    for a in &w.ancestry {
        if a.born > start_tick && descended.contains(&a.parent) {
            descended.insert(a.id);
        }
        if descended.contains(&a.id) {
            life.push(a.clone());
        }
    }
    let result = json!({"arm":arm,"startTick":start_tick,"ticks":w.tick-start_tick,"stop":stop,
        "elapsedSeconds":start.elapsed().as_secs_f64(),"initialWork":initial_work,
        "initialMass":initial_mass,"final":final_state,"samples":samples,"life":life,"summary":summary});
    save(&dir.join("result.json"), &result)?;
    Ok(result)
}

fn execute(args: &[String]) -> Result<()> {
    if args.len() != 2 {
        return Err("Expected captured checkpoint and NEW output directory".into());
    }
    let mut source = World::restore(&fs::read(&args[0])?)?;
    source.config.mutation_rate = 0.;
    source.config.physical_mutation_rate = 0.;
    source.config.learning_retention = 0.;
    source.config.transmission = "clonal".into();
    let root = Path::new(&args[1]);
    fs::create_dir(root)?;
    fs::copy(std::env::current_exe()?, root.join("runner"))?;
    save(
        &root.join("conditions.json"),
        &json!({"checkpoint":args[0],"tick":source.tick,"cell":CELL,
        "intervention":"transporter3 weight5 replaced by sibling4781132 value",
        "ticksPerArm":400,"wallSecondsPerArm":180,"mutation":false,"assimilation":false,
        "physicalEnvironment":"full captured neighborhood retained","config":source.config}),
    )?;
    let baseline = source.clone();
    let mut swapped = source;
    intervene(&mut swapped)?;
    let rows = vec![run(baseline, root, "own")?, run(swapped, root, "swapped")?];
    save(&root.join("results.json"), &json!({"rows":rows}))?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()?
        .install(|| execute(&args).map_err(|e| e.to_string()))?;
    Ok(())
}
