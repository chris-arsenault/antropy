use crate::{chemistry::SPECIES, config::Config, economy, genetics::Genotype, world::World};
use serde_json::{Value, json};

fn cases(w: &World) -> Vec<Value> {
    let g = w.genomes[&1].compiled.as_ref().unwrap();
    let mut rows = vec![];
    for scale in [1., 2.] {
        for concentration in [0.01, 0.03, 0.1, 0.3, 1.] {
            for share in [0., 0.5, 1.] {
                let mut local = [0.; SPECIES];
                local[w.config.source_species[0]] = concentration * share;
                local[w.config.source_species[1]] += concentration * (1. - share);
                rows.push(
                    json!({"bodyScale":scale,"concentration":concentration,"firstShare":share,
                    "budget":economy::budget(&w.config,&w.chemistry,g,scale,&local,0.4,0.5)}),
                );
            }
        }
    }
    rows
}
fn investments(w: &World) -> Vec<Value> {
    let mut rows = vec![];
    for source in &w.config.source_species {
        for concentration in [0.03, 0.1] {
            let mut local = [0.; SPECIES];
            local[*source] = concentration;
            for locus in [7, 8, 11, 12] {
                for change in [0., 0.12] {
                    let mut g: Genotype = w.genomes[&1].clone();
                    g.chromosomes[0].physical[locus] += change;
                    g.compile(&w.config, &w.chemistry);
                    let b = economy::budget(
                        &w.config,
                        &w.chemistry,
                        g.compiled.as_ref().unwrap(),
                        1.,
                        &local,
                        0.4,
                        0.5,
                    );
                    rows.push(json!({"species":source,"concentration":concentration,
                        "locus":locus,"change":change,"budget":b}));
                }
            }
        }
    }
    rows
}
fn source_budget(w: &World) -> Value {
    let c = &w.config;
    let lifetime = c.source_lifetime;
    let mean_rate = |rate: f64| rate * lifetime / (lifetime + c.source_gap);
    let release: f64 = w.sources.iter().map(|s| mean_rate(s.rate)).sum();
    let sites: Vec<_> = w
        .sources
        .iter()
        .map(|s| {
            json!({"habitat":s.habitat,
        "initialReleaseRate":s.rate,"meanReleaseRate":mean_rate(s.rate),
        "remainingBatchMaterial":s.amount})
        })
        .collect();
    let mut mean_local = [0.; SPECIES];
    if c.washout > 0. {
        for source in &w.sources {
            let q = mean_rate(source.rate) / (c.washout * c.width * c.height);
            for (mean, share) in mean_local.iter_mut().zip(&source.mixture) {
                *mean += q * share;
            }
        }
    }
    let uniform = economy::budget(
        c,
        &w.chemistry,
        w.genomes[&1].compiled.as_ref().unwrap(),
        2.,
        &mean_local,
        0.4,
        0.5,
    );
    json!({"meanBatchLifetime":lifetime,"meanGap":c.source_gap,
        "activeFraction":lifetime/(lifetime+c.source_gap),"meanReleaseRate":release,
        "noConsumerMeanFieldMaterial":(c.washout>0.).then_some(release/c.washout),
        "noConsumerMeanConcentration":(c.washout>0.).then_some(release/c.washout/c.width/c.height),
        "washoutHalfLife":(c.washout>0.).then(||2_f64.ln()/c.washout),"sites":sites,
        "uniformMeanConcentrations":mean_local.to_vec(),
        "hypotheticalUniformMeanBudget":(c.washout>0.).then_some(uniform)})
}
pub fn report(seed: u64, config: Config) -> Result<Value, String> {
    let w = World::new(seed, config)?;
    if w.config.source_species.len() != 2 {
        return Err("Economy report currently requires two supplied species".into());
    }
    if w.config.source_epochs.is_some() || w.config.source_zones.is_some() {
        return Err(
            "Renewal model requires fixed per-site mixtures; zones/epochs are not modeled".into(),
        );
    }
    let g = w.genomes[&1].compiled.as_ref().unwrap();
    let limits: Vec<_> = w.config.source_species.iter().map(|s| {
        let p = &w.chemistry.properties[*s];
        let full = economy::budget(&w.config, &w.chemistry, g, 2., &[0.; SPECIES], 1., 0.);
        let cap = g.operators.transporters.iter().enumerate().map(|(i,r)| 2.*g.body[7+i]*w.config.transporter_turnover*r.iter().find(|a|a.species==*s).map_or(0.,|a|a.value)).sum::<f64>();
        let yield_per_unit = economy::conversion_work_ceiling(g, *s);
        json!({"species":s,"properties":p,"fullParentRadius":full.radius,
            "installedTransportCeiling":cap,"terminalConversionWorkCeiling":cap*yield_per_unit,
            "parentMaintenance":full.maintenance,
            "unimpededWashoutLength":(w.config.washout>0.).then(||(p.diffusion/w.config.washout).sqrt())})
    }).collect();
    let startup: Vec<_> = w
        .cells
        .iter()
        .map(|cell| {
            let g = w.genomes[&cell.genome].compiled.as_ref().unwrap();
            let sites = crate::footprint::sites(cell, &w.config, &w.field);
            let local = std::array::from_fn(|s| w.field.sample(s, &sites));
            json!({"cell":cell.id,"position":[cell.x,cell.y],
            "concentrations":w.config.source_species.iter().map(|s|local[*s]).collect::<Vec<_>>(),
            "budget":economy::budget(&w.config,&w.chemistry,g,1.,&local,0.4,0.5)})
        })
        .collect();
    Ok(
        json!({"schemaVersion":2,"physicalVersion":w.version,"ticksAdvanced":0,"seed":seed,"config":w.config,
        "chemistry":w.chemistry,"sourceLimits":limits,"renewal":source_budget(&w),
        "environmentalOpportunity":crate::weathering_budget::report(&w.config,&w.chemistry),
        "reservoirResponse":crate::source_medium::observe(&w),
        "cases":cases(&w),"investments":investments(&w),"startup":startup,
        "assumptions":["Newborn age-zero undamaged bodies; import effort one; motor effort 0.5 in budget cases. Older cells pay the core-protected aging maintenance law",
            "sourceLimits terminalConversionWorkCeiling is a zero-medium reference for founder 1, not an upper bound on environmentally driven work",
            "Budget work uses uniform unit illumination and the stated free-field plus conditional private mixture; geographic reservoir and surrounding-body projections are omitted",
            "Active-pump budget only: no passive membrane exchange, shared depletion, export, repair or movement through gradients",
            "grossWork uses the best installed conversion per imported species without throughput limits; processingWork applies installed enzyme throughput to the assumed internal mixture",
            "growthCeiling uses processingSurplus; action reserves and omitted expenses can reduce it further",
            "Closure holds internal inventory fixed and removes a proportional mixture as construction",
            "Renewal average excludes initial priming transient and timestep overshoot",
            "Uniform budgets freeze the current replenishment distribution; evolving supply, material redistribution and weathering change actual local delivery",
            "Positive calculated surplus is conditional; actual delivery, controller expression and product occupancy must be measured"]}),
    )
}
