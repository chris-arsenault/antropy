//! Conditional incoming-mixture throughput estimate, not a viability or fitness verdict.
use antropy_engine::{
    config::Config, genetics::Genotype, metabolism, organism::Cell, physiology, world::World,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Estimate {
    pub primary_import: f64,
    pub secondary_import: f64,
    pub primary_work: f64,
    pub secondary_work: f64,
    pub secondary_captured: f64,
    pub maintenance: f64,
    pub transport: f64,
    pub surplus: f64,
}

pub struct Context {
    pub local: [f64; 256],
    pub external: [f64; 2],
    pub illumination: f64,
    pub starting: [bool; 256],
}

fn imports(cell: &Cell, local: &[f64; 256], config: &Config) -> [f64; 256] {
    let mut incoming = [0.; 256];
    for (slot, row) in cell
        .operators
        .as_ref()
        .unwrap()
        .transporters
        .iter()
        .enumerate()
    {
        let occupied: f64 = row.iter().map(|a| a.value * local[a.species]).sum();
        let capacity = cell.body[7 + slot] * config.transporter_turnover * (1. - cell.damage);
        for a in row.iter() {
            incoming[a.species] +=
                capacity * a.value * local[a.species] / (config.receptor_k + occupied);
        }
    }
    incoming
}

fn returns(cell: &Cell, w: &World, context: &Context) -> ([f64; 256], [f64; 256], [f64; 256]) {
    let c = &w.config;
    let drive = antropy_engine::illumination::drive(
        metabolism::light_environment(cell, c, &w.chemistry, context.external),
        context.illumination,
    );
    let mixture = metabolism::retained_response(cell, c, &w.chemistry);
    let (mut rate, mut work, mut capture) = ([0.; 256], [0.; 256], [0.; 256]);
    for (slot, op) in cell.operators.as_ref().unwrap().enzymes.iter().enumerate() {
        let occupied: f64 = op
            .engagement
            .iter()
            .map(|a| a.value * cell.inventory.value(a.species))
            .sum();
        let factor = c.enzyme_turnover
            * cell.body[antropy_engine::organism::enzyme_stock(slot)]
            * (1. - cell.damage)
            / (c.receptor_k * cell.volume(c) + occupied).max(1e-30);
        for edge in &op.conversions {
            let q = factor
                * edge.catalytic
                * cell.inventory.value(edge.substrate)
                * metabolism::response(edge.work_coefficient, mixture);
            let yield_ = edge.energy(c, drive)[0];
            rate[edge.substrate] += q;
            work[edge.substrate] += q * yield_;
            capture[edge.substrate] += q * yield_.max(0.);
        }
    }
    (rate, work, capture)
}

pub fn evaluate(w: &World, original: &Cell, g: &Genotype, context: &Context) -> Estimate {
    let mut cell = original.clone();
    physiology::express(&mut cell, g.compiled.as_ref().unwrap());
    let incoming = imports(&cell, &context.local, &w.config);
    let total: f64 = incoming.iter().sum();
    let material = original.material();
    // Same conditional mixture assumption as resource-economy: admitted proportions,
    // current inventory amount, no accumulated products. All machinery runs at full effort.
    cell.inventory = incoming
        .map(|q| if total > 0. { material * q / total } else { 0. })
        .to_vec()
        .into();
    let (rate, work, capture) = returns(&cell, w, context);
    let mut out = Estimate {
        maintenance: cell.basal(&w.config, w.tick),
        transport: total * w.config.transport_energy,
        ..Default::default()
    };
    for s in 0..256 {
        let limit = if rate[s] > 0. {
            (incoming[s] / rate[s]).min(1.)
        } else {
            0.
        };
        if context.starting[s] {
            out.primary_import += incoming[s];
            out.primary_work += work[s] * limit;
        } else {
            out.secondary_import += incoming[s];
            out.secondary_work += work[s] * limit;
            out.secondary_captured += capture[s] * limit;
        }
    }
    out.surplus = out.primary_work + out.secondary_work - out.maintenance - out.transport;
    out
}

pub fn growth_constraints(w: &World) -> serde_json::Value {
    let mut rows = Vec::new();
    let mut counts = std::collections::BTreeMap::<&str, usize>::new();
    for cell in &w.cells {
        let g = w.genomes[&cell.genome].compiled.as_ref().unwrap();
        let target = (2. * g.body.iter().sum::<f64>() - cell.mass()).max(0.);
        let rate =
            w.config.physiology_interval * w.config.growth_rate * cell.mass() * (1. - cell.damage);
        let free = (cell.material()
            - cell.capacity(&w.config) * w.config.protected_inventory_fraction)
            .max(0.);
        let requested = target.min(rate).min(free);
        let proposed = physiology::body(g, cell.mass() + requested);
        let reserve =
            antropy_engine::accounting::interval_reserve(cell, &proposed, &w.config, w.tick);
        let funded = (cell.energy - reserve).max(0.) / w.config.growth_energy;
        let label = if target == 0. {
            "size"
        } else if funded < requested {
            "work"
        } else if free <= rate.min(target) {
            "material"
        } else {
            "rate"
        };
        *counts.entry(label).or_default() += 1;
        rows.push(
            serde_json::json!({"cell":cell.id,"bound":label,"sizeRequest":target,
            "rateRequest":rate,"freeMaterial":free,"workFundedMaterial":funded,
            "energy":cell.energy,"capacity":cell.energy_capacity(&w.config),"reserve":reserve,
            "prospectiveGrowth":requested.min(funded),"age":cell.age(&w.config,w.tick)}),
        );
    }
    serde_json::json!({"tick":w.tick,"population":w.cells.len(),"ledger":w.ledger,
        "prospectiveGrowthBounds":counts,"cells":rows,
        "meaning":"Zero-tick quote of ordinary next-interval growth bounds in the retained state, before intervening uptake/reactions/repair. Not a record of the prior limiting bound or proof of future fitness."})
}
