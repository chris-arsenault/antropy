//! Direct composition of recognition, shared donor allocation and physical commitment.
use crate::{
    accounting::Ledger,
    chemistry::Chemistry,
    config::Config,
    contact_exchange::{clear, species},
    field::Field,
    organism::Cell,
};
use rayon::prelude::*;
#[path = "transport_compose.rs"]
mod compose;
#[path = "transport_membership.rs"]
mod membership;
#[path = "transport_passive.rs"]
pub(crate) mod passive;
#[path = "transport_projection.rs"]
mod projection;

#[derive(Clone, Debug, Default)]
pub struct Exchange {
    /// Native experiment intervention; ordinary worlds leave this absent.
    diagnostic_import_exclusion: Option<(std::collections::BTreeSet<u64>, Box<[bool; 256]>)>,
    passive: bool,
    demand: Vec<f64>,
    changes: Vec<f64>,
    nodes: Vec<(usize, u64)>,
    slots: crate::spatial_slots::Slots,
    masks: Vec<u64>,
    imports: Vec<[f64; 256]>,
    exports: Vec<[f64; 256]>,
    contact_support: Vec<Vec<(usize, f64)>>,
    /// Signed request of each transporter slot for each species (import positive).
    shares: Vec<Vec<Share>>,
    /// Receivers of every donor node, contiguous per node; `offsets` has one extra entry.
    delivery: Vec<(usize, f64)>,
    offsets: Vec<usize>,
    /// Exact geometry dependency shared by passive and active solves of the same interval.
    sites: Vec<crate::footprint::Row>,
    contact: crate::contact_exchange::Allocation,
    preparations: u64,
    pub profile: bool,
    pub preparation_ms: f64,
}

/// Transporter slot, species and signed requested amount.
pub(crate) type Share = (u8, u8, f64);

/// Accepted transfer of each species is shared among slots in proportion to their requests;
/// each slot also accrues its full-effort capacity for this step.
fn attribute(cell: &mut Cell, c: &Config, shares: &[Share], accepted: impl Fn(usize, bool) -> f64) {
    for slot in 0..4 {
        let capacity = c.dt * c.transporter_turnover * cell.body[7 + slot];
        cell.activity
            .add(crate::activity::TRANSPORTERS + slot, 0., capacity);
    }
    for &(slot, s, q) in shares {
        let import = q > 0.;
        let requested: f64 = shares
            .iter()
            .filter(|e| e.1 == s && (e.2 > 0.) == import)
            .map(|e| e.2.abs())
            .sum();
        let fraction = (accepted(s as usize, import) / requested).min(1.);
        cell.activity.add(
            crate::activity::TRANSPORTERS + slot as usize,
            q * fraction,
            0.,
        );
    }
}

/// Only funded inward machinery can consume an external chemical projection.
fn import_support(cell: &Cell, c: &Config) -> u64 {
    if (cell.energy == 0. && c.transport_energy > 0.)
        || cell.damage == 1.
        || c.transporter_turnover == 0.
        || cell.material() >= cell.capacity(c)
    {
        return 0;
    }
    let mut mask = 0;
    for (slot, recognition) in cell
        .operators
        .as_ref()
        .unwrap()
        .transporters
        .iter()
        .enumerate()
    {
        if cell.body[7 + slot] == 0. || cell.action.transport[slot] <= 0.5 {
            continue;
        }
        for a in recognition.iter() {
            mask |= 1 << (a.species / 4);
        }
    }
    mask
}

impl Exchange {
    pub(crate) fn exclude_imports(
        &mut self,
        ids: std::collections::BTreeSet<u64>,
        species: [bool; 256],
    ) {
        self.diagnostic_import_exclusion = Some((ids, Box::new(species)));
    }
    /// Reuse the ordinary field donor solve without pump work or private contact donors.
    pub(crate) fn diffuse_prepared(
        &mut self,
        cells: &mut [Cell],
        c: &Config,
        field: &mut Field,
        chemistry: &Chemistry,
        sites: &[crate::footprint::Row],
        stage: (
            &mut crate::movement::geometry::Cache,
            &mut Ledger,
            Option<&mut crate::phenotype::Observer>,
        ),
    ) {
        self.passive = true;
        self.advance_prepared(cells, c, field, chemistry, sites, stage);
        self.passive = false;
    }
    pub fn counts(&self) -> serde_json::Value {
        serde_json::json!({"owners":self.imports.len(),"preparations":self.preparations,
            "execution":"directComposition","fieldDonors":self.nodes.len(),
            "scratchBytes":8*(self.demand.capacity()+self.changes.capacity())
                +2048*(self.imports.capacity()+self.exports.capacity())})
    }
    pub fn advance(
        &mut self,
        cells: &mut [Cell],
        c: &Config,
        field: &mut Field,
        chemistry: &Chemistry,
        sites: &[crate::footprint::Row],
        accounting: (&mut Ledger, Option<&mut crate::phenotype::Observer>),
    ) {
        self.advance_cached(
            cells,
            c,
            field,
            chemistry,
            sites,
            (
                &mut crate::movement::geometry::Cache::default(),
                accounting.0,
                accounting.1,
            ),
        );
    }
    pub fn advance_cached(
        &mut self,
        cells: &mut [Cell],
        c: &Config,
        field: &mut Field,
        chemistry: &Chemistry,
        sites: &[crate::footprint::Row],
        stage: (
            &mut crate::movement::geometry::Cache,
            &mut Ledger,
            Option<&mut crate::phenotype::Observer>,
        ),
    ) {
        stage.0.prepare_local(cells, c);
        self.advance_prepared(cells, c, field, chemistry, sites, stage);
    }
    /// Geometry is frozen by the shared step. Requests read actual current material.
    pub fn advance_prepared(
        &mut self,
        cells: &mut [Cell],
        c: &Config,
        field: &mut Field,
        chemistry: &Chemistry,
        sites: &[crate::footprint::Row],
        stage: (
            &mut crate::movement::geometry::Cache,
            &mut Ledger,
            Option<&mut crate::phenotype::Observer>,
        ),
    ) {
        if c.dt == 0. {
            return;
        }
        let (cache, ledger, observer) = stage;
        let started = if self.profile {
            crate::abi::clock()
        } else {
            0.
        };
        let graph = cache.graph_prepared(cells, c);
        graph.prepare_exchange(cells, c, chemistry);
        self.prepare_requests(cells, c, field, chemistry, sites, graph);
        self.preparation_ms = if self.profile {
            crate::abi::clock() - started
        } else {
            0.
        };
        let solve = |(slot, (demand, changes)): (usize, (&mut [f64], &mut [f64]))| {
            let (node, mask) = self.nodes[slot];
            crate::exchange_vector::donors(
                demand,
                changes,
                &field.amounts()[node * 256..(node + 1) * 256],
                mask,
            );
        };
        let cost = crate::parallel::cost::EXCHANGE_NODE;
        if let Some(grain) = crate::parallel::grain(self.nodes.len(), cost) {
            self.demand
                .par_chunks_mut(256)
                .zip(self.changes.par_chunks_mut(256))
                .enumerate()
                .with_min_len(grain)
                .for_each(solve);
        } else {
            self.demand
                .chunks_mut(256)
                .zip(self.changes.chunks_mut(256))
                .enumerate()
                .for_each(solve);
        }
        self.commit(cells, c, sites, observer);
        let loss = field.apply_rows(&mut self.changes, &self.nodes, chemistry);
        ledger.numerical_material += loss[0];
        ledger.numerical_energy += loss[1];
    }
    fn commit(
        &mut self,
        cells: &mut [Cell],
        c: &Config,
        sites: &[crate::footprint::Row],
        observer: Option<&mut crate::phenotype::Observer>,
    ) {
        let demand = &self.demand;
        let slots = &self.slots;
        let masks = &self.masks;
        let passive = self.passive;
        let cost = crate::parallel::cost::CELL_READ;
        crate::parallel::for_each(&mut self.imports, cost, |i, imports| {
            *imports = crate::exchange_vector::gather(demand, &sites[i], slots, imports, masks[i]);
        });
        crate::parallel::for_each(cells, cost, |i, cell| {
            let accepted = &self.imports[i];
            let mut incoming = 0.;
            let mut outgoing = 0.;
            for s in species(self.masks[i] | self.contact.mask(i)) {
                let contact = self.contact.received.get(i).map_or(0., |row| row[s]);
                let lost = self.contact.withdrawn.get(i).map_or(0., |row| row[s]);
                let q = accepted[s] + contact;
                let export = self.exports[i][s];
                if q == 0. && export == 0. && lost == 0. {
                    continue;
                }
                cell.inventory
                    .set(s, (cell.inventory.value(s) - export - lost).max(0.) + q);
                cell.chemical_flows.imported.add(s, q);
                cell.chemical_flows.exported.add(s, export + lost);
                cell.flows.contact_imported += contact;
                cell.flows.contact_lost += lost;
                incoming += q;
                outgoing += export;
            }
            cell.flows.imported += incoming;
            cell.flows.exported += outgoing;
            if !passive {
                cell.flows.transport += cell.pay((incoming + outgoing) * c.transport_energy);
                let received = self.contact.received.get(i);
                attribute(cell, c, &self.shares[i], |s, import| {
                    if import {
                        accepted[s] + received.map_or(0., |row| row[s])
                    } else {
                        self.exports[i][s]
                    }
                });
            }
        });
        if let Some(o) = observer {
            for (i, cell) in cells.iter().enumerate() {
                o.transfers(cell.id, self.masks[i] | self.contact.mask(i), |s| {
                    let incoming =
                        self.imports[i][s] + self.contact.received.get(i).map_or(0., |row| row[s]);
                    let outgoing =
                        self.exports[i][s] + self.contact.withdrawn.get(i).map_or(0., |row| row[s]);
                    (incoming, outgoing)
                });
            }
        }
    }
}

#[cfg(test)]
#[path = "transport_flux_tests.rs"]
mod flux_tests;
#[cfg(test)]
#[path = "transport_notification_tests.rs"]
mod notification_tests;
#[cfg(test)]
#[path = "transport_passive_tests.rs"]
mod passive_tests;
#[cfg(test)]
#[path = "transport_execution_tests.rs"]
mod tests;
