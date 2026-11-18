//! Sole production state and schedule. Browser stepping and every assay execute this owner.
pub use crate::ancestry::Ancestor;
use crate::{
    accounting::Ledger, chemistry::Chemistry, config::Config, field::Field,
    genetics::GenotypeStore, organism::Cell, random::Random, sources::Source,
};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
#[path = "world_base.rs"]
mod base;
#[path = "world_physiology.rs"]
mod physiology;
#[cfg(test)]
#[path = "world_restore_tests.rs"]
mod restore_tests;
pub const VERSION: u32 = 59;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub tick: u64,
    pub kind: String,
    pub cell: u64,
    pub values: Vec<u64>,
    pub location: Option<[f64; 3]>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct World {
    pub version: u32,
    pub seed: u64,
    pub tick: u64,
    pub config: Config,
    pub run_control: crate::run_control::State,
    pub rng: Random,
    pub environment_rng: Random,
    pub genetic_rng: Random,
    pub chemistry: Chemistry,
    pub field: Field,
    pub shade: std::sync::Arc<crate::terrain::Shade>,
    pub cover: Field,
    pub incident: crate::optics::Incident,
    pub cells: Vec<Cell>,
    pub sources: Vec<Source>,
    pub mortality: crate::mortality::History,
    pub local_mortality: crate::mortality_local::State,
    #[serde(skip)]
    pub(crate) recovery_recipients: crate::mortality_recovery::Recipients,
    pub patch_centers: Vec<[f64; 2]>,
    pub genomes: GenotypeStore,
    pub ancestry: Vec<Ancestor>,
    pub next_cell: u64,
    pub next_genome: u64,
    pub ledger: Ledger,
    pub events: Vec<Event>,
    pub stop_reason: Option<String>,
    pub field_elapsed: f64,
    #[serde(skip)]
    pub trace: Option<crate::trace::Trace>,
    #[serde(skip)]
    pub observer: Option<Box<crate::phenotype::Observer>>,
    #[serde(skip)]
    pub ecology: Option<Box<crate::ecology_observation::Observer>>,
    #[serde(skip)]
    exchange: crate::transport::Exchange,
    #[serde(skip)]
    pub(crate) contact_cache: crate::movement::geometry::Cache,
    #[serde(skip)]
    reactions: crate::metabolism::Executor,
    #[serde(skip)]
    physiology_jobs: Vec<physiology::Job>,
    #[serde(skip)]
    utterances: crate::utterances::Delivery,
    #[serde(skip)]
    pub(crate) strategy_sources: crate::strategic_local::Reservoirs,
    #[serde(skip)]
    step_positions: Vec<[f64; 2]>,
    #[serde(skip)]
    sites: Vec<crate::footprint::Row>,
    #[serde(skip)]
    footprints: crate::footprint::Projection,
    #[serde(skip)]
    pub(crate) climate: crate::climate::Climate,
}
impl World {
    pub fn new(seed: u64, mut config: Config) -> Result<Self, String> {
        config.validate()?;
        let chemistry = Chemistry::new(config.chemistry_seed)?;
        if config.source_species.is_empty() {
            config.source_species = chemistry.source_species();
        }
        let mut rng = Random::new(seed);
        let mut environment_rng = Random::new(seed ^ 0x656e765f726e67);
        let mut field = Field::new(config.width, config.height, config.mesh);
        let shade = crate::terrain::Shade::generate(seed, &config, field.nx, field.ny);
        field.illumination.shade = shade.clone();
        field.pressure_strength = config.pressure_strength;
        field
            .illumination
            .prepare(seed, 0, &config, field.nx, field.ny);
        let (patch_centers, habitats) =
            crate::terrain_placement::landscape(seed, &config, &mut environment_rng);
        let mut source_rng = Random::new(crate::terrain::noise::channel(
            seed,
            "source-initialization",
        ));
        let mut sources: Vec<_> = habitats
            .into_iter()
            .map(|h| Source::new(h, 0, &config, &mut source_rng, &field))
            .collect();
        let mut ledger = Ledger::default();
        for s in &mut sources {
            s.release(config.source_priming, &mut field, &chemistry, &mut ledger);
        }
        crate::initial_ecology::prime(&sources, &config, &chemistry, &mut field);
        let genomes: GenotypeStore = (0..config.founders.clamp(1, 4))
            .map(|i| {
                let g = crate::genetics::founder::circuit(&config, &chemistry, i);
                (g.id, g)
            })
            .collect();
        let first = sources
            .first()
            .map(|s| [s.habitat.x, s.habitat.y])
            .unwrap_or([config.width * 0.25, config.height * 0.5]);
        let second = sources
            .iter()
            .max_by(|a, b| {
                crate::movement::distance(first, [a.habitat.x, a.habitat.y], &config).total_cmp(
                    &crate::movement::distance(first, [b.habitat.x, b.habitat.y], &config),
                )
            })
            .map(|s| [s.habitat.x, s.habitat.y])
            .unwrap_or([config.width * 0.75, config.height * 0.5]);
        let mut cells = Vec::new();
        let mut ancestry = Vec::new();
        for i in 0..config.founders {
            let genome = (i % genomes.len()) as u64 + 1;
            let compiled = genomes[&genome].compiled.as_ref().unwrap();
            let center = if i < config.founders.div_ceil(2) {
                first
            } else {
                second
            };
            let angle = rng.unit() * std::f64::consts::TAU;
            let reach = 3. * rng.unit().sqrt();
            let mut cell = Cell::new(
                i as u64 + 1,
                genome,
                compiled,
                &config,
                &chemistry,
                [
                    (center[0] + angle.cos() * reach).rem_euclid(config.width),
                    (center[1] + angle.sin() * reach).rem_euclid(config.height),
                ],
                rng.unit() * std::f64::consts::TAU,
            );
            crate::initial_ecology::fund(&mut cell, &config, i % 4);
            crate::sensing::initialize(&mut cell, compiled, &config, &field);
            ancestry.push(Ancestor {
                id: cell.id,
                parent: 0,
                lineage: cell.id,
                genome,
                born: 0,
                ended: crate::ancestry::ALIVE,
                cause: crate::ancestry::Cause::Alive,
            });
            cell.brain = crate::controller::strategic::seed_state(
                &compiled.chromosome.behavior,
                environment_rng.next_u64(),
            );
            cells.push(cell);
        }
        let next_cell = cells.len() as u64 + 1;
        let climate = crate::climate::Climate::new(&config, &chemistry);
        let next_genome = genomes.len() as u64 + 1;
        let cover = Field::new(config.width, config.height, config.mesh);
        let mut world = Self {
            mortality: crate::mortality::History::new(cells.iter().map(|c| c.mass()).sum()),
            recovery_recipients: Default::default(),
            version: VERSION,
            seed,
            tick: 0,
            config,
            rng,
            environment_rng,
            genetic_rng: Random::new(seed ^ 0x67656e655f726e67),
            chemistry,
            field,
            shade,
            cover,
            incident: Default::default(),
            cells,
            sources,
            patch_centers,
            genomes,
            ancestry,
            next_cell,
            next_genome,
            ledger: Ledger::default(),
            events: vec![],
            stop_reason: None,
            field_elapsed: 0.,
            run_control: Default::default(),
            local_mortality: Default::default(),
            trace: None,
            observer: None,
            ecology: None,
            exchange: Default::default(),
            contact_cache: Default::default(),
            reactions: Default::default(),
            physiology_jobs: Vec::new(),
            utterances: Default::default(),
            strategy_sources: Default::default(),
            step_positions: Vec::new(),
            sites: Vec::new(),
            footprints: Default::default(),
            climate,
        };
        let (m, e) = world.held();
        world.ledger.initial_material = m;
        world.ledger.initial_energy = e;
        crate::source_medium::project(&mut world);
        world
            .local_mortality
            .sync(world.cells.iter(), &world.config, &world.field, 0.);
        Ok(world)
    }
    pub fn held(&self) -> (f64, f64) {
        let (mut matter, mut energy) = self.field.totals(&self.chemistry);
        let covered = self.cover.totals(&self.chemistry);
        matter += covered.0;
        energy += covered.1;
        for c in &self.cells {
            matter += c.mass() + c.material();
            energy += c.energy;
            energy += c.inventory.projection(&self.chemistry).potential
                + c.bound_material.projection(&self.chemistry).potential;
        }
        for s in &self.sources {
            for (q, p) in s.inventory().zip(&self.chemistry.properties) {
                matter += q;
                energy += q * p.potential;
            }
        }
        (matter, energy)
    }
    pub fn step(&mut self) {
        self.advance(None);
    }
    /// Local native experiment only. Excludes inward requests, including passive
    /// and contact intake, without deleting inventory or changing source chemistry.
    /// The caller supplies descendant membership before each step. Not persisted.
    pub fn diagnostic_exclude_imports(
        &mut self,
        ids: std::collections::BTreeSet<u64>,
        species: [bool; 256],
    ) {
        self.exchange.exclude_imports(ids, species);
    }
    pub fn execution_work(&self) -> serde_json::Value {
        let mut expiry = [0_u64; 6];
        for cell in &self.cells {
            for (total, count) in expiry
                .iter_mut()
                .zip(crate::controller::expiry_counts(&cell.brain))
            {
                *total += count;
            }
        }
        serde_json::json!({
            "geography":self.field.structural_counts(),
            "cover":self.cover.structural_counts(),
            "optics":{"lateralNodes":self.incident.lateral.len(),
                "upwardNodes":self.incident.upward.len(),"emitters":self.incident.emitters.len()},
            "controllerExpiry": expiry,
            "reactions": self.reactions.counts(),
            "transport": self.exchange.counts(),
            "footprints": {"preparations": self.footprints.preparations,
                "reuses": self.footprints.reuses},
            "motion": {"preparations": self.contact_cache.motion.preparations,
                "geometry": self.contact_cache.local.counts(),
                "contactPreparations": self.contact_cache.motion.contact_preparations},
        })
    }
    pub fn step_measured(&mut self, clock: impl Fn() -> f64) -> [f64; 9] {
        let stages = self.advance(Some(&clock));
        std::array::from_fn(|i| stages[i])
    }
    /// Full phase timings; entries 9..12 subdivide phase 5 into cover, optics and cells.
    pub fn step_profiled(&mut self, clock: impl Fn() -> f64) -> [f64; 12] {
        self.advance(Some(&clock))
    }
    fn advance(&mut self, clock: Option<&dyn Fn() -> f64>) -> [f64; 12] {
        let mut stages = [0.; 12];
        if self.stop_reason.is_some() {
            return stages;
        }
        if self.field_elapsed == 0. {
            crate::run_control::commit(self);
        }
        let now = || clock.map_or(0., |f| f());
        let mut started = now();
        if let Some(observer) = &mut self.ecology {
            observer.before(&self.cells, self.tick);
        }
        self.field.pressure_strength = self.config.pressure_strength;
        self.field.illumination.shade = self.shade.clone();
        self.field.attraction_length = self.config.attraction_length;
        if !self.cells.is_empty()
            || !self.sources.is_empty()
            || self.field.has_active_material()
            || self.cover.has_active_material()
        {
            self.field.illumination.prepare(
                self.seed,
                self.tick,
                &self.config,
                self.field.nx,
                self.field.ny,
            );
        }
        if let Some(o) = self.observer.as_mut().filter(|o| o.active()) {
            o.begin(&self.cells);
        }
        if let Some(t) = &mut self.trace {
            t.before(&self.cells, &self.config, &self.field);
        }
        stages[0] = now() - started;
        started = now();
        self.field_elapsed += self.config.dt;
        self.mortality
            .advance(self.config.dt, self.config.mortality_memory);
        let physiology = self.field_elapsed + 1e-12 >= self.config.physiology_interval;
        let mut sites = std::mem::take(&mut self.sites);
        self.footprints
            .prepare(&self.cells, &self.config, &mut self.field, &mut sites);
        self.field.freeze_mechanical_stage();
        crate::source_medium::advance_scheduled(self, physiology);
        if physiology {
            crate::cover::advance(self);
            self.climate.prepare(&self.config);
            let balance = self.field.advance_weathered(
                &self.chemistry,
                self.field_elapsed,
                self.config.washout,
                self.config.diffusion_impedance,
                None,
            );
            self.ledger.washed_out += balance.matter;
            self.ledger.washout_energy += balance.energy;
            self.ledger.numerical_material += balance.roundoff_matter;
            self.ledger.numerical_energy += balance.roundoff_energy;
            self.ledger.weathering_heat += balance.weathering_heat;
            self.ledger.weathering_work += balance.weathering_work;
            self.ledger.weathered_material += balance.weathered_material;
            self.ledger.sheltered_conversion += balance.sheltered_conversion;
        }
        stages[1] = now() - started;
        started = now();
        self.contact_cache.prepare_local(&self.cells, &self.config);
        if physiology || self.tick == 0 {
            self.sense();
        }
        stages[2] = now() - started;
        started = now();
        self.advance_local(&sites, physiology);
        stages[3] = now() - started;
        started = now();
        if physiology {
            self.footprints
                .prepare(&self.cells, &self.config, &mut self.field, &mut sites);
            let mut interval_config = self.config.clone();
            interval_config.dt = self.field_elapsed;
            self.exchange.profile = clock.is_some();
            self.exchange.diffuse_prepared(
                &mut self.cells,
                &interval_config,
                &mut self.field,
                &self.chemistry,
                &sites,
                (
                    &mut self.contact_cache,
                    &mut self.ledger,
                    self.observer.as_deref_mut().filter(|o| o.active()),
                ),
            );
            let diffusion_ms = self.exchange.preparation_ms;
            self.exchange.advance_prepared(
                &mut self.cells,
                &interval_config,
                &mut self.field,
                &self.chemistry,
                &sites,
                (
                    &mut self.contact_cache,
                    &mut self.ledger,
                    self.observer.as_deref_mut().filter(|o| o.active()),
                ),
            );
            stages[4] = now() - started;
            stages[8] = diffusion_ms + self.exchange.preparation_ms;
            started = now();
            crate::cover::exchange(self, &sites, self.field_elapsed);
            let covered = now();
            let signals = crate::optics::prepare(self, &sites, self.field_elapsed);
            let lit = now();
            self.physiology(self.field_elapsed, &signals);
            let grown = self.cells.iter().map(|c| c.flows.grown).sum();
            self.mortality.grow(grown, self.config.mortality_memory);
            self.local_mortality.grow(
                &self.cells,
                &self.config,
                &self.field,
                (self.tick + 1) as f64 * self.config.dt,
            );
            stages[9] = covered - started;
            stages[10] = lit - covered;
            stages[11] = now() - lit;
            let captured: f64 = self.cells.iter().map(|c| c.flows.recycled_work).sum();
            self.ledger.optical_captured += captured;
            self.ledger.optical_heat -= captured;
            self.field_elapsed = 0.;
        }
        self.sites = sites;
        stages[5] = now() - started;
        started = now();
        if physiology {
            self.finish_cells();
        }
        self.tick += 1;
        if let Some(observer) = &mut self.ecology {
            for cell in &self.cells {
                observer.capture(cell, self.tick);
            }
        }
        crate::lifecycle::advance(self);
        self.mortality.living = self.cells.iter().map(|c| c.mass()).sum();
        self.local_mortality.sync(
            self.cells.iter(),
            &self.config,
            &self.field,
            self.tick as f64 * self.config.dt,
        );
        if let Some(o) = self.observer.as_mut().filter(|o| o.active()) {
            o.finish(self.tick);
        }
        if self.tick.is_multiple_of(128) {
            self.prune_genotypes();
        }
        stages[6] = now() - started;
        self.field.finish_mechanical_stage();
        started = now();
        if let Some(t) = &mut self.trace {
            t.finish(&self.cells, &self.config, self.tick);
            if let Some(s) = &mut t.study {
                s.genomes(&self.genomes);
            }
        }
        stages[7] = now() - started;
        stages
    }
    fn sense(&mut self) {
        let interface = self.contact_cache.graph_prepared(&self.cells, &self.config);
        interface.prepare(&mut self.cells, &self.config, &self.chemistry);
        let cost = crate::parallel::cost::CELL_READ;
        crate::parallel::for_each(&mut self.cells, cost, |_, cell| {
            crate::sensing::observe_external(cell, &self.config, &self.field);
        });
    }
    pub(crate) fn observed_reactions(&self, group: usize) -> &[f64] {
        self.observer
            .as_ref()
            .map_or(&[], |o| &o.interval().groups[group].routes)
    }
    pub fn intervention_budget(&self) -> Result<(), String> {
        if self.events.iter().filter(|e| durable(&e.kind)).count() >= 4096 {
            Err("Manual intervention history limit reached".into())
        } else {
            Ok(())
        }
    }
    fn prune_genotypes(&mut self) {
        if self.genomes.len() <= self.cells.len() * 2 + 64 {
            return;
        }
        self.compact_genotypes();
    }
    /// Drops genotypes no live cell, founder or catalog entry references, unconditionally;
    /// the amortized prune above applies the same rule once the backlog doubles.
    pub fn compact_genotypes(&mut self) {
        let mut retained: BTreeSet<_> = self.cells.iter().map(|c| c.genome).collect();
        for e in self.events.iter().filter(|e| e.kind == "catalog") {
            retained.extend(e.values.iter().copied());
        }
        self.genomes
            .retain(|id, g| g.parent.is_none() || retained.contains(id));
    }
    pub fn event(&mut self, kind: &str, cell: u64, values: Vec<u64>) {
        let location = self
            .cells
            .iter()
            .find(|c| c.id == cell)
            .map(|c| [c.x, c.y, c.radius(&self.config)]);
        self.events.push(Event {
            tick: self.tick,
            kind: kind.into(),
            cell,
            values,
            location,
        });
        let mut recent = self.events.iter().filter(|e| !durable(&e.kind)).count();
        self.events.retain(|e| {
            if !durable(&e.kind) && recent > 512 {
                recent -= 1;
                false
            } else {
                true
            }
        });
    }
    pub fn release_cell(&mut self, cell: &Cell, cause: crate::ancestry::Cause) {
        crate::lifecycle::release(self, cell, cause);
        crate::mortality::rebase(self);
    }
    pub fn snapshot(&self) -> Result<Vec<u8>, String> {
        postcard::to_extend(self, format!("ANTROPY{VERSION}\0").into_bytes())
            .map_err(|e| e.to_string())
    }
    pub fn restore(bytes: &[u8]) -> Result<Self, String> {
        let bytes = bytes
            .strip_prefix(format!("ANTROPY{VERSION}\0").as_bytes())
            .ok_or_else(|| format!("Unsupported physical checkpoint; v{VERSION} required"))?;
        let (mut world, tail): (Self, &[u8]) =
            postcard::take_from_bytes(bytes).map_err(|e| e.to_string())?;
        if !tail.is_empty() || world.version != VERSION {
            return Err("Unsupported or trailing physical checkpoint data".into());
        }
        // Site projections are derived state: recompute them before validating the world.
        world.config.validate()?;
        world.chemistry.validate()?;
        world.field.validate()?;
        world.field.refresh_features(&world.chemistry);
        world.cover.validate()?;
        world.cover.refresh_features(&world.chemistry);
        for g in world.genomes.values_mut() {
            g.validate(&world.config)?;
            g.compile(&world.config, &world.chemistry);
        }
        for cell in &mut world.cells {
            let g = world
                .genomes
                .get(&cell.genome)
                .ok_or("Missing cell genotype")?;
            crate::physiology::express(cell, g.compiled.as_ref().unwrap());
        }
        world.validate()?;
        crate::ancestry::compact(&mut world);
        if matches!(
            world.stop_reason.as_deref(),
            Some("ancestry-limit" | "extinction")
        ) {
            world.stop_reason = None;
        }
        world.field.pressure_strength = world.config.pressure_strength;
        std::sync::Arc::make_mut(&mut world.shade)
            .geography
            .rebuild();
        world.field.illumination.shade = world.shade.clone();
        world.field.illumination.prepare(
            world.seed,
            world.tick,
            &world.config,
            world.field.nx,
            world.field.ny,
        );
        crate::cover::refresh(&mut world);
        world.climate = crate::climate::Climate::new(&world.config, &world.chemistry);
        for s in &mut world.sources {
            s.rebuild(&world.config, &world.field);
            // Local seasonal accrual and renewal randomness are canonical source state.
        }
        crate::source_medium::project(&mut world);
        Ok(world)
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.version != VERSION {
            return Err("Unsupported physical checkpoint version".into());
        }
        self.config.validate()?;
        crate::run_control::validate(self)?;
        self.local_mortality
            .validate(&self.field, self.tick as f64 * self.config.dt)?;
        self.chemistry.validate()?;
        self.field.validate()?;
        self.field.validate_reductions(&self.chemistry)?;
        self.shade.validate(self.field.nx * self.field.ny)?;
        self.shade.geography.validate(&self.config)?;
        self.incident.validate(self.field.nx * self.field.ny)?;
        self.cover.validate()?;
        self.cover.validate_reductions(&self.chemistry)?;
        if (self.cover.nx, self.cover.ny, self.cover.spacing)
            != (self.field.nx, self.field.ny, self.field.spacing)
        {
            return Err("Cover and world dimensions disagree".into());
        }
        if self.ancestry.len()
            > self
                .config
                .max_ancestry_records
                .saturating_add(self.cells.len())
            || self.next_cell == 0
            || self.ancestry.last().is_some_and(|a| a.id >= self.next_cell)
            || !self.field_elapsed.is_finite()
            || self.field_elapsed < 0.
            || self.field_elapsed >= self.config.physiology_interval
        {
            return Err("Invalid world capacity or schedule".into());
        }
        if self.field.spacing != self.config.mesh
            || self.field.nx as f64 * self.field.spacing != self.config.width
            || self.field.ny as f64 * self.field.spacing != self.config.height
        {
            return Err("Field and world dimensions disagree".into());
        }
        let mut living = BTreeSet::new();
        for (id, g) in &self.genomes {
            if *id != g.id
                || *id == 0
                || *id >= self.next_genome
                || g.parent.is_some_and(|p| p == 0 || p >= g.id)
                || g.born > self.tick
                || !g.learned.is_finite()
                || g.learned < 0.
            {
                return Err("Invalid genotype history".into());
            }
            g.validate(&self.config)?;
        }
        for cell in &self.cells {
            cell.validate(&self.config)?;
            if !living.insert(cell.id)
                || cell.id == 0
                || cell.id >= self.next_cell
                || !self.genomes.contains_key(&cell.genome)
            {
                return Err("Invalid living identity".into());
            }
            let a = crate::ancestry::get(&self.ancestry, cell.id)
                .ok_or("Missing living history record")?;
            if a.parent() != cell.parent || a.lineage != cell.lineage || a.genome != cell.genome {
                return Err("Body and ancestry disagree".into());
            }
        }
        crate::world_validation::history(self, &living)?;
        crate::world_validation::environment(self)
    }
}
fn durable(kind: &str) -> bool {
    matches!(
        kind,
        "override"
            | "strategy-ablation"
            | "intervention"
            | "authored-founders"
            | "external-pulse"
            | "study-policy"
            | "replace-lineage"
            | "catalog-append"
            | "catalog"
            | "counterfactual"
            | "scheduled-source"
    )
}
