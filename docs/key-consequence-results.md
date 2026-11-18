# An inherited chemical-key difference changes survival

**Result, October 7, 2026:** In a matched replay of the captured running world,
changing one transporter-key weight in cell 4,781,131 changes starvation into
positive funded work and biomass growth. This establishes a causal physiological
consequence of an inherited key alternative under the corrected binding law.

The original weight is +0.578; its living sibling's alternative is -0.772. These
values favor chemical 140 and 136 respectively. Only transporter-slot-3 weight 5
changes within the tested genetic background. Starting body, bound/free material,
usable work, damage, private controller state, actions and physical surroundings
remain identical. The genomic comparison finds exactly this scalar change plus
the counterfactual genotype's ID, parent and birth metadata.

## Physical consequence in the actual neighborhood

Restore the existing tick 161,638 checkpoint twice. Preserve all cells, reservoirs,
field chemistry, terrain and physical clocks. Freeze further mutation and inherited
assimilation equally; retain ordinary paid private learning. Run the shared native
World with four threads, stopping at 400 ticks, focal descendant-cohort extinction,
runtime failure or 180 wall seconds per arm. The existing pinned-cohort observer
records accepted transfers, reactions and expenses without introducing a physical
cohort label. No supply, cost, chemistry or controller parameters are tuned.

The original cell starves after 181 ticks, or 36.2 model seconds. The alternative
remains alive at 400 ticks, or 80 seconds, with 35.5% more biomass and positive
net funded work. Neither arm divides during its observed interval.

The common-time comparison, just before the original cell dies, identifies the
mechanism rather than comparing only unequal survival endpoints:

| At 36 model seconds | Original key | Sibling key |
| --- | ---: | ---: |
| Accepted import of 136 | 0.000499 | 0.001354 |
| Accepted import of 140 | 0.003796 | 0.000316 |
| Converted substrate 136 | 0.000529 | 0.001298 |
| Captured usable work | 0.09897 | 0.11175 |
| Living usable work | 0.000508 | 0.014287 |
| Net funded work | -0.00431 | +0.00904 |

The alternative imports 2.7 times as much 136 and processes 2.5 times as much of
it. The same existing enzyme has catalytic coefficient 0.07397 for 136 versus
0.00362 for 140, approximately a twentyfold difference. The new importer therefore
matches the cell's conversion machinery more effectively. Overall accepted intake
falls by 7.4%, yet captured usable work rises by 12.9%. More material is not the
benefit; the chemical relationship determines what the cell can obtain from it.

Maintenance, private learning, transport and repair remain paid. The work gain
cannot be explained by a waived expense, granted reserve or a larger initial body.
At the full endpoint, the alternative has increased living work from 0.02585 to
0.05676 and paid for an additional 0.06230 biomass. Net funded work is +0.06206.

Net funded work means living usable work plus cumulative paid assembly work minus
initial usable work. It excludes chemical potential and gross reaction throughput.
Conversions retain their accounted external illumination work; this result does
not attribute all captured work to substrate potential alone. Transfer totals are
accepted gross flows, not uniquely identified molecules.

## Negative isolated comparison and the reason to retain it

Before the neighborhood replay, eight single-cell probes compared both actual
sibling backgrounds, their own or substituted key, and the common captured field
mixture with or without initial 140. Each used a finite uniform pulse in a 32x32
world, original costs, retained age/private experience and no subsequent sources.
All starved after 51–67 ticks; none funded positive net work or a division.

Those probes reject sustaining operation in that isolated bath. Moving the cell
also changes its location and climate geometry; they do not isolate supply loss
as the cause of failure or reject the alternative in its real neighborhood. The neighborhood replay
preserves ongoing physical supply and environmental conditions and demonstrates
the consequence the isolated setup missed. The early preparation attempt also
failed the ancestral-age consistency check before any stepping; imported birth
history was corrected while retaining actual physical age.

## Conclusion and reproduction

The corrected key law does more than change affinity labels: an observed inherited
alternative changes a cell's ability to pay for its continued existence. Strong
recognition of an available chemical alone was misleading here; the complete
transport-and-conversion route determines the return. This is an individual
survival/growth result in a captured neighborhood, not a claim of persistent
complementary communities or mutation-frequency selection across the whole world.

The live server is unchanged. Reproduce with the existing local checkpoint:

```bash
cargo build --release --manifest-path engine/Cargo.toml --example key_consequence --example key_neighborhood
engine/target/release/examples/key_consequence frontend/harness/artifacts/keys-only-20261006/review-02/current.bin frontend/harness/artifacts/NEW-isolated
engine/target/release/examples/key_neighborhood frontend/harness/artifacts/keys-only-20261006/review-02/current.bin frontend/harness/artifacts/NEW-neighborhood
```

Original results remain local under `keys-only-20261006/key-causal-02/` and
`keys-only-20261006/key-neighborhood-01/`. Each archives its native runner, conditions,
zero-tick budgets and initial focal genotypes. The detailed registration is
`keys-only-20261006/KEY-CAUSAL-REGISTRATION.md`. The isolated runs also retain initial
and final checkpoints; the neighborhood runner references the unchanged source
checkpoint rather than duplicating the full world. No raw outputs are committed.

The probes advance 464 ticks; neighborhood arms advance 581. The neighborhood
stepping takes 26.3 and 56.3 wall seconds. Outputs occupy approximately 24 MiB.
Zero-tick budgets preserve snapshots, starting assets match, and physical account
checks pass. Both examples pass release Clippy. All six existing observer tests pass,
including unchanged physical continuation, accepted-flow reconciliation and pinned
descendant membership through birth and death.
