use super::*;
type RequestRow<'a> = (
    usize,
    (
        (
            ((&'a mut [f64; 256], &'a mut [f64; 256]), &'a mut u64),
            &'a mut Vec<(usize, f64)>,
        ),
        &'a mut Vec<Share>,
    ),
);

fn requests(
    cell: &Cell,
    c: &Config,
    local: &[f64; 256],
    (imports, exports): (&mut [f64; 256], &mut [f64; 256]),
    shares: &mut Vec<Share>,
) -> u64 {
    if cell.damage == 1. || (cell.energy == 0. && c.transport_energy > 0.) {
        return 0;
    }
    let mut mask = 0;
    let volume = cell.volume(c).max(1e-30);
    for (slot, recognition) in cell
        .operators
        .as_ref()
        .unwrap()
        .transporters
        .iter()
        .enumerate()
    {
        let effort = 2. * cell.action.transport[slot] - 1.;
        let capacity = c.dt
            * c.transporter_turnover
            * cell.body[7 + slot]
            * (1. - cell.damage)
            * effort.abs()
            * if effort < 0. {
                cell.interface.field
            } else {
                1.
            };
        if capacity == 0. {
            continue;
        }
        let available = |s| {
            if effort >= 0. {
                local[s]
            } else {
                cell.inventory.value(s) / volume
            }
        };
        let occupied: f64 = recognition
            .iter()
            .map(|a| a.value * available(a.species))
            .sum();
        let gain = capacity / (c.receptor_k + occupied);
        let destination = if effort >= 0. {
            &mut *imports
        } else {
            &mut *exports
        };
        for a in recognition.iter() {
            let q = gain * a.value * available(a.species);
            if q > 0. {
                destination[a.species] += q;
                mask |= 1 << (a.species / 4);
                shares.push((slot as u8, a.species as u8, effort.signum() * q));
            }
        }
    }
    let incoming: f64 = species(mask).map(|s| imports[s]).sum();
    let headroom = (cell.capacity(c) - cell.material()).max(0.);
    let room = if incoming > 0. {
        (headroom / incoming).min(1.)
    } else {
        1.
    };
    let mut requested = 0.;
    for s in species(mask) {
        imports[s] *= room;
        exports[s] = exports[s].min(cell.inventory.value(s));
        requested += imports[s] + exports[s];
    }
    let paid = if c.transport_energy * requested > 0. {
        (cell.energy / (c.transport_energy * requested)).min(1.)
    } else {
        1.
    };
    for s in species(mask) {
        imports[s] *= paid;
        exports[s] *= paid;
    }
    mask
}

impl Exchange {
    pub(super) fn prepare_requests(
        &mut self,
        cells: &[Cell],
        c: &Config,
        field: &Field,
        chemistry: &Chemistry,
        sites: &[crate::footprint::Row],
        graph: &crate::interfaces::Graph,
    ) {
        self.prepare_nodes(crate::spatial::Geometry::new(field.nx, field.ny), sites);
        // Each row keeps its previous mask until its own job clears those groups.
        self.imports.resize(cells.len(), [0.; 256]);
        self.exports.resize(cells.len(), [0.; 256]);
        self.masks.resize(cells.len(), 0);
        let exposed = graph.exposed && !self.passive;
        self.contact.begin(if exposed { cells.len() } else { 0 });
        self.contact_support.resize_with(cells.len(), Vec::new);
        self.shares.resize_with(cells.len(), Vec::new);
        let passive = self.passive;
        let exclusion = &self.diagnostic_import_exclusion;
        let request = |(i, ((((imports, exports), mask), support), shares)): RequestRow<'_>| {
            let cell = &cells[i];
            clear(imports, *mask);
            clear(exports, *mask);
            support.clear();
            shares.clear();
            if passive {
                *mask = super::passive::requests(
                    cell, c, field, chemistry, &sites[i], imports, exports,
                );
                exclude(cell.id, imports, *mask, exclusion);
                return;
            }
            let active = import_support(cell, c);
            let field_local = crate::numeric::mixture_masked(field, &sites[i], active);
            let local = graph.local_masked(i, cells, c, &field_local, active);
            *mask = requests(cell, c, &local, (imports, exports), shares);
            exclude(cell.id, imports, *mask, exclusion);
            if exposed {
                for s in species(*mask) {
                    if imports[s] > 0. && local[s] > 0. {
                        support.push((s, imports[s] / local[s]));
                    }
                    imports[s] = if local[s] > 0. {
                        imports[s] / local[s] * graph.field[i] * field_local[s] as f64
                    } else {
                        0.
                    };
                }
            }
        };
        if let Some(grain) = crate::parallel::grain(cells.len(), crate::parallel::cost::CELL_READ) {
            self.imports
                .par_iter_mut()
                .zip(self.exports.par_iter_mut())
                .zip(self.masks.par_iter_mut())
                .zip(self.contact_support.par_iter_mut())
                .zip(self.shares.par_iter_mut())
                .enumerate()
                .with_min_len(grain)
                .for_each(request);
        } else {
            self.imports
                .iter_mut()
                .zip(self.exports.iter_mut())
                .zip(self.masks.iter_mut())
                .zip(self.contact_support.iter_mut())
                .zip(self.shares.iter_mut())
                .enumerate()
                .for_each(request);
        }
        if !passive {
            for (i, support) in self.contact_support.iter().enumerate() {
                self.contact.request_intensity(i, graph, support);
            }
            self.contact
                .allocate(cells, &mut self.exports, graph, &self.masks);
        }
        self.project_requests();
        self.preparations += cells.len() as u64;
    }
}

/// Suppress requests before shared donors/contact work are allocated. Capacity and
/// occupancy remain as requested, so this does not redistribute excluded recognition.
fn exclude(
    id: u64,
    imports: &mut [f64; 256],
    mask: u64,
    intervention: &Option<(std::collections::BTreeSet<u64>, Box<[bool; 256]>)>,
) {
    if let Some((ids, excluded)) = intervention
        && ids.contains(&id)
    {
        for s in species(mask) {
            if excluded[s] {
                imports[s] = 0.;
            }
        }
    }
}
