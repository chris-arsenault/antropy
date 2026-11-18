//! Equal-assets focal substitution in the full captured world, not an observed birth.
use super::{Result, save};
use antropy_engine::{
    accounting::Ledger,
    ancestry::{self, Cause},
    controller,
    genetics::Genotype,
    observation,
    phenotype::{Observer, Pin, Selection},
    physiology,
    world::World,
};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, path::Path, sync::Arc, time::Instant};

fn insert(w: &mut World, id: u64, mut g: Genotype, lesion: bool) -> Result<()> {
    g.id = w.next_genome;
    g.compile(&w.config, &w.chemistry);
    if lesion {
        let excluded = super::starting(w).map(|s| !s);
        for enzyme in &mut g.compiled.as_mut().unwrap().operators.enzymes {
            Arc::make_mut(enzyme)
                .conversions
                .disable_substrates(&excluded);
        }
    }
    let cell = w
        .cells
        .iter_mut()
        .find(|c| c.id == id)
        .ok_or("Missing focal")?;
    let before = (
        cell.material(),
        cell.bound_material.material(),
        cell.energy,
        cell.born,
    );
    physiology::express(cell, g.compiled.as_ref().unwrap());
    if before
        != (
            cell.material(),
            cell.bound_material.material(),
            cell.energy,
            cell.born,
        )
    {
        return Err("Expression changed funded assets or age".into());
    }
    cell.genome = g.id;
    ancestry::get_mut(&mut w.ancestry, id)
        .ok_or("Missing ancestor")?
        .genome = g.id;
    w.next_genome += 1;
    w.genomes.insert(g.id, g);
    for c in &mut w.cells {
        controller::invalidate(&mut c.brain);
    }
    Ok(())
}

struct Totals {
    ledger: Ledger,
    captured: [f64; 256],
    spent: [f64; 256],
    imports: [f64; 256],
    external: [f64; 256],
}

impl Default for Totals {
    fn default() -> Self {
        Self {
            ledger: Ledger::default(),
            captured: [0.; 256],
            spent: [0.; 256],
            imports: [0.; 256],
            external: [0.; 256],
        }
    }
}

impl Totals {
    fn add(&mut self, w: &mut World) {
        let o = w.observer.as_mut().unwrap();
        let f = &o.current.groups[2];
        self.ledger.accumulate(&f.ledger.flows);
        self.ledger.overflow_heat += f.ledger.overflow_heat;
        self.ledger.division_heat += f.ledger.division_heat;
        for s in 0..256 {
            self.captured[s] += f.reaction_captured[s];
            self.spent[s] += f.reaction_spent[s];
            self.imports[s] += f.imports[s];
            self.external[s] += f.reaction_external[s];
        }
        o.reset(w.tick);
    }
}

fn sample(w: &World, t: &Totals, id: u64, initial: [f64; 3], first_new: u64) -> Value {
    let pin = w.observer.as_ref().unwrap().pin.as_ref().unwrap();
    let cells: Vec<_> = w
        .cells
        .iter()
        .filter(|c| pin.live.contains(&c.id))
        .collect();
    let mass: f64 = cells.iter().map(|c| c.mass()).sum();
    let energy: f64 = cells.iter().map(|c| c.energy).sum();
    let total_mass: f64 = w.cells.iter().map(|c| c.mass()).sum();
    let start = super::starting(w);
    let secondary = |x: &[f64; 256]| {
        x.iter()
            .enumerate()
            .filter(|(s, _)| !start[*s])
            .map(|(_, q)| q)
            .sum::<f64>()
    };
    let mut lineage = BTreeSet::from([id]);
    let (mut divisions, mut deaths, mut births) = (0, 0, 0);
    for a in &w.ancestry {
        if a.id >= first_new && lineage.contains(&a.parent) {
            lineage.insert(a.id);
            births += 1;
        }
        if lineage.contains(&a.id) {
            if matches!(a.cause, Cause::Division) {
                divisions += 1;
            } else if !matches!(a.cause, Cause::Alive) {
                deaths += 1;
            }
        }
    }
    json!({"tick":w.tick,"population":w.cells.len(),"cohortPopulation":cells.len(),
        "cohortMass":mass,"cohortEnergy":energy,"wholeMass":total_mass,"massShare":mass/total_mass.max(1e-30),
        "initialMassShare":initial[2],"netBiomass":mass-initial[0],
        "netFundedWork":energy+t.ledger.flows.growth-initial[1],"births":births,"divisions":divisions,"deaths":deaths,
        "secondaryCaptured":secondary(&t.captured),"secondarySpent":secondary(&t.spent),
        "secondaryImported":secondary(&t.imports),"secondaryExternal":secondary(&t.external),
        "ledger":t.ledger,"capturedByInput":t.captured.as_slice(),"spentByInput":t.spent.as_slice()})
}

fn prepare(w: &mut World, case: &str, id: u64, g: Genotype) -> Result<[f64; 3]> {
    w.config.mutation_rate = 0.;
    w.config.physical_mutation_rate = 0.;
    w.config.learning_retention = 0.;
    w.trace = None;
    w.ecology = None;
    insert(w, id, g, case == "secondary-off")?;
    let c = w.cells.iter().find(|c| c.id == id).unwrap();
    let initial = [
        c.mass(),
        c.energy,
        c.mass() / w.cells.iter().map(|c| c.mass()).sum::<f64>(),
    ];
    let mut observer = Observer::new(w.tick);
    observer.selection = Selection::Pin;
    observer.pin = Some(Pin {
        id: "access-candidate".into(),
        label: "Generated candidate descendants".into(),
        started: w.tick,
        roots: BTreeSet::from([id]),
        live: BTreeSet::from([id]),
    });
    w.observer = Some(Box::new(observer));
    Ok(initial)
}

fn arm(input: &Path, root: &Path, case: &str, id: u64, g: Genotype) -> Result<Value> {
    let mut w = World::restore(&fs::read(input)?)?;
    let first_new = w.next_cell;
    let initial = prepare(&mut w, case, id, g)?;
    let from = w.tick;
    let mut totals = Totals::default();
    let mut samples = vec![sample(&w, &totals, id, initial, first_new)];
    let (timer, mut reason, mut pilot) = (Instant::now(), "horizon", false);
    while (w.tick - from) as f64 * w.config.dt < 80. {
        if timer.elapsed().as_secs_f64() > 240. {
            reason = "wall cap";
            break;
        }
        if case == "parent" && !pilot && timer.elapsed().as_secs_f64() > 90. {
            reason = "pilot wall cap";
            break;
        }
        if w.stop_reason.is_some() {
            return Err(format!("Physical execution failed: {:?}", w.stop_reason).into());
        }
        if case.ends_with("intake-off") {
            let live = w
                .observer
                .as_ref()
                .unwrap()
                .pin
                .as_ref()
                .unwrap()
                .live
                .clone();
            w.diagnostic_exclude_imports(live, super::starting(&w).map(|s| !s));
        }
        w.step();
        totals.add(&mut w);
        let extinct = w
            .observer
            .as_ref()
            .unwrap()
            .pin
            .as_ref()
            .unwrap()
            .live
            .is_empty();
        if (w.tick - from).is_multiple_of(25) || extinct {
            samples.push(sample(&w, &totals, id, initial, first_new));
        }
        if case == "parent" && !pilot && (w.tick - from) as f64 * w.config.dt >= 20. {
            pilot = true;
            let pilot_result = json!({"seconds":(w.tick-from) as f64*w.config.dt,"wallSeconds":timer.elapsed().as_secs_f64(),
                "projected80SecondWall":timer.elapsed().as_secs_f64()*4.,"question":"Cost of retained full-world continuation, not candidate outcome"});
            save(&root.join("pilot.json"), &pilot_result)?;
            println!("pilot {pilot_result}");
        }
        if extinct {
            reason = "focal extinction";
            break;
        }
    }
    w.validate()?;
    let result = json!({"arm":case,"fromTick":from,"endTick":w.tick,"modelSeconds":(w.tick-from) as f64*w.config.dt,
        "wallSeconds":timer.elapsed().as_secs_f64(),"reason":reason,"initial":initial,
        "final":sample(&w,&totals,id,initial,first_new),"samples":samples,"summary":observation::summary(&w)});
    save(&root.join(format!("{case}.json")), &result)?;
    println!(
        "{case}: {} model seconds, stop={reason}, wall={:.2}s",
        result["modelSeconds"],
        timer.elapsed().as_secs_f64()
    );
    Ok(result)
}

fn run_arms(input: &Path, candidate: &Path, root: &Path, arms: [&str; 3]) -> Result<()> {
    fs::create_dir(root)?;
    let selected: Value = serde_json::from_slice(&fs::read(candidate)?)?;
    let id = selected["parentCell"]
        .as_u64()
        .ok_or("Missing parentCell")?;
    save(
        &root.join("registration.json"),
        &json!({"checkpoint":input,"candidate":candidate,"focal":id,
        "modelSecondsPerArm":80,"wallSecondsPerArm":240,"arms":arms,
        "prediction":"An advantage dependent on secondary use is reduced by the declared secondary-reaction or external-intake intervention; primary machinery and supply remain.",
        "counterfactual":"Genotype expression at equal funded assets, age and private state; not a natural birth or an established invader.",
        "secondaryOff":"Catalytic coefficients alone are zeroed on nonstarting inputs. Binding, occupancy, recognition, costs and primary conversion definitions remain. No further mutation or birth assimilation; ordinary paid private learning enabled."}),
    )?;
    let parent: Genotype = serde_json::from_value(selected["control"].clone())?;
    let g: Genotype = serde_json::from_value(selected["genotype"].clone())?;
    arm(input, root, arms[0], id, parent)?;
    arm(input, root, arms[1], id, g.clone())?;
    arm(input, root, arms[2], id, g)?;
    Ok(())
}

pub fn run(input: &Path, candidate: &Path, root: &Path) -> Result<()> {
    run_arms(
        input,
        candidate,
        root,
        ["parent", "candidate", "secondary-off"],
    )
}

pub fn material(input: &Path, candidate: &Path, root: &Path) -> Result<()> {
    run_arms(
        input,
        candidate,
        root,
        ["parent", "candidate", "intake-off"],
    )
}

pub fn intake(input: &Path, candidate: &Path, root: &Path, parent: bool) -> Result<()> {
    let selected: Value = serde_json::from_slice(&fs::read(candidate)?)?;
    let id = selected["parentCell"]
        .as_u64()
        .ok_or("Missing parentCell")?;
    let g: Genotype =
        serde_json::from_value(selected[if parent { "control" } else { "genotype" }].clone())?;
    let case = if parent {
        "parent-intake-off"
    } else {
        "intake-off"
    };
    if !root.exists() {
        fs::create_dir(root)?;
    }
    save(
        &root.join(format!("{case}-registration.json")),
        &json!({"checkpoint":input,"candidate":candidate,
        "focal":id,"case":case,"modelSeconds":80,"wallSeconds":240,
        "prediction":"A benefit dependent on external secondary food is reduced when its import is blocked, even though intracellular secondary conversions remain.",
        "control":"Only inward nonstarting requests are blocked before donor allocation. No capacity is reassigned to primary inputs; no inventory is deleted; exports and residents remain."}),
    )?;
    arm(input, root, case, id, g)?;
    Ok(())
}
