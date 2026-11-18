# Backlog and future research directions

**Status:** Current reference. The project has been on hold since November 18, 2026. Nothing
below is selected or scheduled.

The [design directions registry](design/directions.md) lists implemented, superseded and
rejected directions. This page holds only unimplemented work. It opens with the ranked research
directions a resumed project should consider first, then lists the existing direction owners
and standing limits. Every proposal must follow the shared-mathematics and few-controls rule in
[AGENTS.md](../AGENTS.md), and must use the [experiment policy](design/experimentation.md)
before any long run.

<a id="backlog-where-stopped"></a>

## Where the project stopped

- **Implemented:** physical v59 has a 256-identity exact-action chemistry, funded genetic
  bodies, inherited key recognition with finite binding, a reflex RNN with paid plasticity and a
  slow strategic layer. It also has light, film, emission, speech, mortality recycling, fractal
  terrain, local seasons, multicore execution and a native server. The
  [composed laws](design/chemistry/composed-runtime.md) own the equations.
- **Observed:** inherited body differentiation, inherited new reaction programs with measured
  neighborhood benefit, divergent regional processing, content-dependent responses to
  messages, movement between reservoir neighborhoods, and repeated boom-bust cycles. The best
  case was the default-chemistry v57 world. It was still replacing itself at 41,602 cells after
  6.7 days, up to about 1,700 generations, when it was replaced on October 31 for the chemistry
  trials ([record](design/decisions-and-evidence.md#the-default-chemistry-v57-world-before-replacement)).
  The last world, 32/168, peaked at 17,010 cells and went extinct after about 3,400 generations
  ([server review](server-32-168-world-review.md)).
- **Never established:** a sustaining diet beyond the founding chemistry, waste feeding,
  cell-caused reservoir change, dispersal that founds new colonies, a profitable use of light,
  shelter, emission or speech, and a world that persists indefinitely. Every long world so far
  has gone extinct or been replaced.
- **Last diagnosis:** [H9](hypothesis-log.md#h9--food-chemistry-and-feeding-machinery-evolve-under-separate-unaligned-processes).
  Reservoir chemistry drifts under photochemistry without nutritional selection. Feeding and
  environmental influence are inherited separately. The last cells kept running an enzyme
  whose reverse direction lost work in dim light.

<a id="backlog-future-research"></a>

## Future research directions, ranked

The ranking follows the user's standing question: does a world keep evolving, with inherited
change, conditional specialization and cells reshaping their chemical environment? Each entry
names its evidence, a proposal within the existing mathematics, the smallest test that could
change the decision, and what it would change. None has been designed in detail.

Start a resumed project from the ordinary default chemistry (0/136), which was the best
persisting world. The 32/168 recipe should be used only where a direction needs it.

<a id="backlog-net-return-control"></a>

### 1. Make enzyme control respond to net return, not participation

- **Evidence:** the October 16 causal follow-up found a paid uphill enzyme sink in an ordinary
  cell ([checkpoint analysis](plans/CHECKPOINT-ANALYSIS-PLAN.md#october16-causal-findings)).
  In H9, the last cells kept about 94% effort on a program that lost work below illumination
  0.226. V56 activity reinforcement strengthens accepted participation whatever its energetic
  sign.
- **Proposal:** use the signed realized net work of each program as the activity-dependent
  update, or as a reflex input, inside the existing paid plasticity rule. Do not add a new
  controller, reward or per-chemical rule.
- **Smallest test:** the H9 causal test. Hold the late inherited strategy and the food fixed,
  vary light, and block 96 intake or 96 conversion independently. Then rerun the same fixture
  under the signed update.
- **Changes:** whether persistence failures come from controllers being unable to turn off
  costly chemistry. Two independent cases already point there.

<a id="backlog-decline-evidence"></a>

### 2. Retain evidence through population decline

- **Evidence:** the 17,010-cell peak and the whole decline left no retained checkpoint, and
  overview points 256,000 ticks apart could not resolve the biomass collapse. The causes of
  each past extinction stayed partly unrecoverable.
- **Proposal:** use the existing store and ecology history to keep a bounded checkpoint ladder
  triggered by population change, for example at each halving from the running maximum, plus
  finer history after a decline starts. This is an observation change only.
- **Smallest test:** a synthetic store test, plus one constructed die-off, checking that the
  ladder survives automatic expiry.
- **Changes:** whether later collapses can be diagnosed causally rather than reconstructed.

<a id="backlog-stationary-supply"></a>

### 3. Separate environmental drift from evolution with a stationary-supply control

- **Evidence:** the external boundary profile lost seeded 168 and kept drifting for the whole
  run under photochemical weathering, with no restoring process. Population decline began as
  168 vanished. Single-world observations cannot separate drift from selection.
- **Proposal:** a startup comparison that holds the boundary profile fixed while finite contents
  still evolve. This needs only a configuration switch on the existing operator, not a new law.
  If drift proves harmful, decide whether supply should relax toward its external source or
  respond to deposited material.
- **Smallest test:** matched 32/168 worlds with drifting and stationary boundaries, compared on
  replacement through renewals and on body-size and division trajectories.
- **Changes:** whether to treat non-stationary supply as part of the intended ecology or as a
  confound that hides evolutionary outcomes.

<a id="backlog-supply-construction"></a>

### 4. Give cells a heritable, selectable route to change their supply

- **Evidence:** one of the user's two target outcomes is cells modifying reservoirs to their own
  advantage. Recovery cannot write future supply. The membrane surface coupling exists, but
  removing it changed one interval's chemistry by only about 2.2% in the four-cell diagnostic.
  The traits that set it mutate independently of feeding (H9).
- **Proposal:** strengthen the existing physical coupling between exported material near a
  reservoir and the evolution of its boundary profile, using actual exported amounts and work.
  Do not add designated "engineer" traits or nutritional selection.
- **Smallest test:** a constructed two-lineage neighborhood where one exporter's product is
  useful to it. Measure whether the boundary shifts and whether the exporter's descendants gain
  through ordinary renewals.
- **Changes:** whether environment construction is reachable at all, as opposed to only weakly
  coupled.

<a id="backlog-life-history-drift"></a>

### 5. Find the life-history drift that precedes collapse

- **Evidence:** before the 32/168 collapse, mean biomass per cell rose from 0.92 to 5.2, newborn
  mass reached 4.34 against `birthMass` 1.0, and divisions fell from 2.94 to 0.11 per
  1,000 cell-ticks. Earlier worlds also showed boom-bust cycles. H5 and H6 corrected two
  inheritance ratchets, and this may be a third.
- **Proposal:** analyze the inherited division-size and core-fraction trajectory against the
  aging and maintenance laws. Check whether short-term competitive advantage selects bodies that
  cannot replace themselves through dim or lean periods.
- **Smallest test:** restore the last retained populated checkpoints and run matched cohorts
  with ancestral versus evolved division-size alleles through one illumination trough.
- **Changes:** whether selection systematically favors fragile life histories under the current
  growth and division laws.

<a id="backlog-reduced-world"></a>

### 6. A reduced research world with fewer mutation targets

- **Evidence:** light, film, emission, speech, strategy and learning have mechanisms and
  controls, but no shown return. They add cost and mutation targets. H5 showed that physical
  mutation load alone can erase viable function. The native `features` switches already remove
  them without changing other laws ([exploration ablation](exploration-ablation.md)).
- **Proposal:** run persistence and diet questions in the feature-reduced world first. Re-enable
  a feature group only to test its own question.
- **Smallest test:** a matched all-on versus reduced startup compared on replacement and
  generation rate.
- **Changes:** which world to use as the default research baseline. It does not remove any
  feature from ordinary startup without a user decision.

<a id="backlog-replicate-worlds"></a>

### 7. Shorter generations and replicate worlds over one long world

- **Evidence:** at 3,600–15,000 cells the server ran 3.9–9 ticks/s, so each world took days, and
  every conclusion rested on one history. The secondary-access study needed `q` and `p_est`,
  which only replicated establishment trials can estimate (H8).
- **Proposal:** use smaller worlds, or several concurrent native worlds, to get replicated
  evolutionary comparisons within hours. The goal stays near 30 ticks/s at about 2,000 cells.
  This is not a large-population performance target.
- **Smallest test:** the existing world at a quarter of the area, with the same density and
  supply per area, checked against one full-size history for qualitative agreement.
- **Changes:** whether evolutionary questions can get replicated evidence at all.

<a id="backlog-secondary-establishment"></a>

### 8. Measure establishment of secondary diets

- **Evidence:** H8 defines the waiting model `Lambda=integral(B*q*p_est*dt)`. Screens measured
  neither `q` for beneficial variants nor `p_est`, so long absences could not reject the
  mechanism.
- **Proposal:** rare-start invasion trials of screened candidates in their own neighborhoods,
  replicated through direction 7.
- **Changes:** whether secondary-diet adoption is slow but reachable or practically
  inaccessible under v59.

<a id="backlog-dispersal-founding"></a>

### 9. Dispersal and new colony founding

- **Evidence:** the v43 dispersal window recorded 360 departures, none completing an observed
  crossing to another reservoir system. Later worlds had no linked-movement history, so
  exchange and founding stayed unmeasured ([review guide](ecology-review-guide.md)).
- **Proposal:** add linked departure and arrival records to the existing ecology history before
  judging dispersal mechanisms.
- **Changes:** whether confinement is real or just unobserved.

<a id="backlog-feature-usefulness"></a>

### 10. Usefulness of light, emission, speech and strategy

The existing owners below carry these questions. Rank them last until directions 1–6 produce a
persisting, evolving world. Their constructed paths showed mechanisms, not returns.

<a id="backlog-existing-owners"></a>

## Existing direction owners

These sections keep their original anchors. Each points to the document that owns the design
and its evidence.

<a id="backlog-chemical-key-specialization"></a>

### Chemical keys and broad processing

Exploratory since October 5. Universal full-strength binding was fixed October 6, and v59
separated binding strength from preference. Finite-site specialization and broad composed
metabolism remain open ([direction](design/chemical-key-specialization.md),
[H7](hypothesis-log.md#h7--preference-mutations-can-erase-binding-strength-before-secondary-use-pays),
[H8](hypothesis-log.md#h8--the-limiting-materialwork-account-determines-selection-on-secondary-use)).

<a id="backlog-rugged-interaction"></a>

### Rugged chemical interaction

Ordinary keyed startup since v52, at shared steepness 6. Constructed cross-feeding, competition
-free harm and one inherited survival consequence are established
([specification](design/rugged-interaction.md), [key consequence](key-consequence-results.md),
[ecology plan](plans/RUGGED-ECOLOGY-PLAN.md)). Sustained complementary roles are not.

<a id="backlog-mortality-recycling"></a>

### Mortality-driven reservoir recycling

Enabled by default since v50. V54 separated finite contents from the external boundary profile
([design](design/mortality-recycling.md), [findings](mortality-recycling-results.md),
[startup correction](mortality-startup-correction.md)). Long-term rescue is unestablished.

<a id="backlog-local-mortality-feeding"></a>

### Local mortality feeding

Source-local severity has been the default since v55, with the global response as a live
ablation ([direction](design/local-mortality-feeding.md)). Survivor lifetime benefit remains
open.

<a id="backlog-reservoir-storage"></a>

### Reservoir storage and local depletion

Unselected buffering proposal from September 30 ([design](design/reservoir-storage.md)). It is
not the primary answer to replenishment sensitivity. Revisit it alongside research direction 3.

<a id="backlog-swarm-intelligence"></a>

### Swarm intelligence and local coordination

V56 implements experience-dependent allocation. Spatial commitment and abandonment, evolved
succession and sustainable communication remain open
([write-up](design/swarm-intelligence-directions.md),
[allocation plan](plans/SWARM-ALLOCATION-PLAN.md)). Research direction 1 revises the
reinforcement signal this direction relies on.

<a id="backlog-light-ecology"></a>

### Light ecology: shelter, emission and conditional activity

Shade, film and emission are installed. Constructed checks show sensing and physical effects,
but no whole-cell shelter or lamp return ([design](design/light-ecology.md),
[checks](light-ecology-results.md), [usefulness direction](design/light-usefulness.md)).

<a id="backlog-cell-utterances"></a>

### Directional cell communication

Paid byte broadcasts with 16-sector bearing, installed since v49
([specification](design/cell-utterances.md)). Natural use and sender return remain open.

<a id="backlog-strategic-controller"></a>

### Strategic controller

A slow heritable Elman layer feeding reflex inputs and learning gain, installed since v49
([specification](design/strategic-controller.md),
[evidence](utterances-and-strategy-results.md)).

<a id="backlog-vocalization-and-strategy-usefulness"></a>

### Vocalization and strategic controller usefulness

The paths and controls were delivered October 13. In the returned-material fixture, silence
outperformed speech ([direction](design/vocalization-and-strategy-usefulness.md)).

<a id="backlog-cell-interactions"></a>

### Cellular organization and interaction research

V33 mathematics owns retained composition, inward sensing, enzyme repertoires and shared
interfaces ([joint design](design/cellular-organization-and-exchange.md),
[results](cellular-organization-results.md)). Evolved cooperation, bonded attachment beyond
contact adhesion, direct consumption of living structure and larger reaction arity remain open.
Internal compartments were rejected.

<a id="backlog-dynamic-terrain"></a>

### Dynamic terrain

Separately specified September 30 and not implemented
([design](design/dynamic-terrain.md)): gradual geographic change, tectonics, bounded local
events and live physical switches.

<a id="backlog-terrain-refinement"></a>

### Seasonal ecology and terrain refinement

Static fractal terrain, local seasons and the v47 spatial hierarchy are installed
([spatial hierarchy](design/spatial-scale.md)). Seasonal relocation benefit and affordable
reservoir gaps remain refinement questions.

<a id="backlog-evolutionary-questions"></a>

### Evolutionary questions

[H1–H9](hypothesis-log.md) own the open evolutionary hypotheses. Several older questions remain
open as stated in their records: public-food specialization (the v32 consumer lost to its
control), the cost of donor export, the disturbance effect on diversity and the usefulness of
acquired-weight transmission. Change starting geometry only for a demonstrated delivery or
opportunity limit. Do not keep tuning until a desired role appears.

<a id="backlog-plan-carryover"></a>

### Requirements migrated from earlier plans

The [September 13 closeout](design/plan-closeout.md) carried over obligations from the ant-era
plans. Those that survive are useful displacement and travel costs, distinguishing inherited
benefit from drift, defining estimands before reporting heritability or mutation load, linked
demographic and spatial history, and honest motion interpretation. They are conditional
questions, not assays to run.

<a id="backlog-conditional-extensions"></a>

### Conditional extensions

Each needs a reviewed purpose and design.

| Extension | Missing decision |
| --- | --- |
| Outcrossing, seed/fertilize and multi-parent ancestry | Local lifecycle, costs and durable parentage |
| Environmental developmental reaction norms | Which local pressure changes expressed body proportions, and what pays for it |
| Evolvable mutation machinery or neural topology | A demonstrated representation or variation limitation |
| Bonded attachment beyond v41 contact adhesion | Attachment, detachment, forces and costs |
| Dormancy or additional life stages | An opportunity current physiology cannot express. Research direction 1 may show whether dim-period shutdown needs one |
| Rotational climate, multiple-substrate reactions and unrestricted genome structure | A measured limitation of the present shared fields and unary chemistry |

Chemical attack, recipient feeding and resource capture must use the generic shared substrate.
Living-cell gene transfer is removed.

<a id="backlog-multicore-scaling"></a>

## Future performance work

Unselected since September 30. Future performance work starts from ownership and avoidable work
under the structural-first rule in [AGENTS.md](../AGENTS.md), and from the
[scaling record](plans/archive/SCALING-PLAN.md). The open measurements are 16/32-core scaling,
larger-world costs and persistence limits. Research direction 7 is the only performance-related
item ranked above.

<a id="backlog-runtime-and-observation-limits"></a>

## Runtime and observation limits

Standing operating limits, recorded September 30 and updated November 18.

| Requirement | Current implementation and gap |
| --- | --- |
| Continue after interruption | The browser keeps up to six automatic and two manual compressed IndexedDB points within 256 MiB, plus file export. Real termination, quota and suspension behavior are untested. The server keeps same-format volume checkpoints, but automatic expiry can remove every populated save once a world is empty (research direction 2). |
| Bounded storage and memory | History keeps every living record plus up to two million ended records. A raw browser checkpoint is capped at 192 MiB; the [v33 observation](cellular-200k-review.md#demonstrated-browser-persistence-limit) reached 243.28 MiB at 6,975 cells. The server's eight manual slots fill with incompatible old formats until an operator deletes them. |
| Preserve observation | Bounded spatial frames, events and ecology history. Complete replay and unobserved history are unavailable. Neighborhood records do not link movement between colonies (research direction 9). |
| Sustained execution | A worker owns physics and rendering, and the server owns its world. An extinct server world keeps advancing environmental time at full speed until paused. |
| Useful throughput | The goal is about 30 ticks/s at 2,000 cells, at low priority. The server measured 13–44 ticks/s at 1,100–3,500 cells and 3.9–9 at 3,600–15,000 ([server review](server-32-168-world-review.md)). |
| Honest visual interpretation | Usable-energy colors and context layers describe current cells. Measured-flow route keys can repeat after zero-amount observations, and the runtime observer still needs that correction. |
| Meaningful continuation | Preserve physical state, random streams, conservation, ancestry semantics and source provenance across saves. No checkpoint migration exists between physical formats. |

Acceleration must keep one implementation per physical rule
([ADR 0020](adr/0020-complete-rust-kernel.md)). Do not add a backend, a second simulation or
hosted storage without review.
