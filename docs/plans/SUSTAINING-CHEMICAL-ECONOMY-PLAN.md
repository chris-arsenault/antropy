# Sustaining chemical economy repair

**Closed November 18, 2026 (project hold):** the selected 32/168 world went extinct on
November 7 at tick 2,307,159; see the [server review](../server-32-168-world-review.md).
Statements below that the world is running describe November 3.

**Status:** Implementation and authorized deployment completed November 3, 2026. Physical v59
is published as `238db80`; the selected 32/168 world is running with the repair enabled and a
durable v59 save. Ordinary evolved secondary feeding was not observed in the bounded comparison.
**Sulion:** `4bc73211-ab2a-4b41-8907-aa6f68d10396`.

**Delivery follow-on:** `dd823206-43aa-432c-8013-3c35864186d6` completed the stale public-query
cache repair found during final readback. Server patch `f9f3a52` is deployed; short queries now
refresh across headless publications while preserving the selected populated world.

## Outcome and controlling corrections

Identify and repair what prevents cells from creating and exploiting a sustaining chemical
economy beyond their starting inputs. The user identifies two acceptable ecological paths:

- A significant portion of cells sustains itself on other cells' waste.
- Cells modify reservoirs so their actual supply changes from the initial chemistry, and cells
  sustain themselves on that changed supply.

Examine both paths; the outcome does not require both to emerge. Do not assign chemical roles,
seed a specialist population as the solution, or prescribe a community composition.
“Nonstarting” is relative to the resolved world's initial supply **and** finite founder/priming
chemistry. Reusing an initially primed circuit member is not departure from that initial economy.
For the current 32/168 world, retain the full starting set 32, 160, 168 and 40 when classifying it.

The user's November 3 correction controls this plan: explain and address why these strategies
do not become sustaining alternatives. A new monitoring exercise is not the requested repair.
Different reaction products, greater conversion volume, nonstarting imports, total population
and survival alone are not evidence of the intended ecological outcome. Better extraction from
the original food can be beneficial without accomplishing this goal.

## Evidence read before planning

- [Current work order](../design/README.md) and the November 3
  [continuing comparison](../design/decisions-and-evidence.md#continuing-selection-and-evolutionary-departure--november-3):
  inherited processing changes benefit a matched cohort, while starting-substrate dependence
  remains. That benefit does not establish secondary consumers or changed reservoir supply.
- [Failed fuel assay](../chemical-consequence-results.md): stronger recognition and much more
  136→8 conversion still fail to fund the cell. Gross conversion and external transformation
  work cannot stand in for usable return after expenses.
- [Constructed cross-feeding](../rugged-community-results.md): an authored producer supplies
  136, an authored recipient uses 136→128 to grow and divide, and donor controls remove that
  benefit. This is a historical positive control for physical possibility, not evidence that
  ordinary evolution reaches or maintains the relationship in the current world.
- [Captured-neighborhood recognition comparison](CHECKPOINT-ANALYSIS-PLAN.md#october16-causal-findings):
  selective enzyme recognition changes starvation into funded growth while blanket enzyme
  shutdown makes the same cell worse. Preserve spatial context and isolate the actual process.
- [Hypotheses H1, H2, H5 and H6](../hypothesis-log.md): heavy-tail mutation already exists;
  mutation load and irreversible activity assimilation were addressed previously. Fixed-yield
  convergence remains a hypothesis, not a justification to add an efficiency gene now.
- [Reservoir laws](../design/chemistry/composed-runtime.md#mobile-resource-reservoirs) and the
  [refill amplification correction](../design/mortality-recycling.md#october-12-correction-finite-contents-and-external-supply):
  finite contents and future external supply are distinct. Both undergo local public conversion;
  corpse deposits change finite contents, not the future-supply profile directly.

These findings narrow the diagnosis. Neither “cross-feeding is impossible” nor “the machinery
already works, so just wait longer” follows from them. Historical fixtures must be checked
against current laws before being reused as controls.

## Approach and boundaries

Trace the connected chain: available material → local delivery and retention → recognition and
transport → conversion → all physical expenses → growth and replacement → altered local supply.
For a failed link, identify its implementation owner, isolate the cause and repair it, then
recalculate downstream consequences. Do not select a new mechanism from an attractive name.

Use the [shared mathematical foundation](../design/chemistry/computational-foundation.md),
[transformation algebra](../design/chemistry/transformation-algebra.md),
[composed laws](../design/chemistry/composed-runtime.md) and funded birth-fixed physiology.
Any change must state the shared state and operation, units, material/work bounds and cost.
No chemical-specific rewards, waste-consumer mutation, fallback controller, free work, parental
function buffer, machinery construction or hidden environmental rescue is allowed.

Use the existing [resource-economy method](../design/chemistry/resource-economy.md) before stepping.
Its current `engine/src/economy.rs` calculation uses imported proportions for retained material
and age-zero maintenance; it excludes several live expenses and losses. Extend only the missing
calculation needed for a repair decision, using production operators. A positive ceiling is not
a sustaining consumer. Examine actual retained mixtures, age, light, passive exchange, injury,
repair, learning, growth and division costs in neighborhood continuations.

Bound diagnostic work by the decision, modeled renewal/reserve times and wall cost; do not bake
in a tick target. Use existing checkpoints, intervention controls and local harness artifacts.
No seed sweep, horizon extension or search for an impressive endpoint replaces a causal result.
Handcrafted genotypes/controllers may isolate a physical link; label them diagnostic and do not
deliver them as evolved strategies. Keep all raw artifacts and the ledger ignored and local.

## 1. Repair secondary-substrate viability

**Change to deliver:** correct the shared physical constraints that prevent available
nonstarting material from sustaining a consumer, where those constraints are demonstrated.

Start with the current world's actual waste, local concentrations and cell physiology. Price
the complete material and work budget for a consumer and the producer supplying it. Determine
whether useful substrate survives local loss and competition, can enter at a sufficient rate,
and leaves enough return after conversion and expenses to fund continued growth and replacement.
Distinguish an energetically exhausted end product from an intermediate with remaining usable
potential, and distinguish both from material made useful by accounted external work.

Compare the ordinary consumer, a diagnostic viable candidate and a control lacking the relevant
uptake or conversion in the same captured neighborhood. Preserve initial reserves, light,
source clocks and competing cells. Follow repeated operation rather than spending a starting
energy packet once. Where initial chemistry contributes, account for its contribution explicitly.

If no candidate can pay under the local supply, identify the governing limitation before changing
it: exhausted potential, inaccessible external drive, delivery/retention, binding-capacity
dilution, inhibition, susceptibility or competing expenses. Implement the shared-law correction
that addresses the demonstrated cause. If viable consumers already work, preserve the law and
carry the accessibility or competition barrier into phase 3. Do not make output look nutritious
by granting work or waiving costs.

**Embedded checks:** actual nonstarting uptake/conversion supports paid maintenance and biomass
replacement; removing the responsible process removes the benefit under matched conditions.
For waste reuse, isolate producer-derived availability from ordinary abiotic production and
death spills. Preserve material/work accounts and ordinary production-founder viability.

## 2. Repair cell-driven reservoir feedback

**Change to deliver:** repair the path by which cell activity changes usable reservoir supply,
where the existing coupling cannot produce a consequential benefit.

Trace cell material and paid actions through local interaction/light signals into reservoir
conversion, held inventory, future-supply composition, refill, release and cell intake. Start
with `engine/src/source_medium.rs`, `source_lifecycle.rs`, the source conversion owner and shared
public chemistry. Check actual magnitudes against source turnover and living-cell costs.

Separate three mechanisms: transient mixing of recovered material into held stock; public
conversion of that stock; and evolution of the external boundary used for future imports.
Read released mixtures, not just normalized profiles. A changed reservoir that supplies unusable
material is not advantageous environmental modification.

Use matched local continuations to separate cell-caused changes from reservoir self-influence,
abiotic weathering and initial conditions. Isolate the responsible chemical or optical
contribution while retaining the other physical effects needed by the comparison. Removing all
cells or all food is not by itself an interpretable test of cell-driven chemical influence.

If the feedback is absent, too weak, self-dominated or cannot return a benefit, repair the shared
coupling and its physical cost. Derive the required influence and timescale from ordinary cell
and source budgets. Do not add a reservoir occupation bonus, special conversion destination,
unbounded persistent mark or a trace-deposit assignment to all future imports. Check who
receives the benefit: the modifier, descendants or other local consumers. A costly effect
captured entirely by competitors may be an evolutionary barrier rather than missing conversion.

**Embedded checks:** cell activity causes changed actual release, that nonstarting release
supports beneficiary growth/replacement, and a matched contribution control removes the causal
link. Include ordinary refill and empty/full-source behavior; retain the no-amplification,
conservation and work-account regressions.

## 3. Repair evolutionary access and selection

**Change to deliver:** repair the demonstrated barriers between a viable physical strategy and
its acquisition, expression and retention through ordinary evolution.

For the viable strategies identified above, trace the genetic and behavioral changes required
from actual cells. Examine transporter/enzyme alignment, membrane susceptibility, body allocation,
program duplication and transformed products, conditional activity and inherited learning.
Use the production mutation operator to distinguish proposals that never occur, variants that
are born but fail to express, and variants that express but lose their ecological advantage.
Existing broad mutation tails alone do not show that a viable combination is accessible.

Test intermediate changes as well as a complete diagnostic consumer. Identify whether uptake,
conversion and control require an unsupported simultaneous jump or destroy the parent's viable
function before secondary use can pay. Do not restore parental-function buffers or directed
mutation. Fix a representation or shared-operator defect if demonstrated; do not increase mutation
rates or suppress evolution merely to obtain a longer-lived population.

Compare returns under actual primary-food competition, local waste availability and producer
turnover. Determine why secondary use would pay rather than merely supplement abundant original
food. If no selective advantage exists, repair the shared physical tradeoff creating that absence;
do not force a niche by starving all founders, rewarding novelty or imposing species quotas.
Evaluate broad recognition, specialization and environmental modification through the same
finite capacities and expenses. Conditional advantages must come from physical circumstances.

**Embedded checks:** the relevant inherited changes can be produced and expressed by ordinary
birth operations, retain funded viability, and improve growth/replacement in the conditions
where the alternative resource exists. Controls distinguish resource benefit from founder
reserves, generic cost reduction and unrelated mutations. A diagnostic endpoint or single
beneficial locus is not evidence that an ordinary population has established a secondary economy.

## 4. Integrate controls and deliver the repaired world

**Change to deliver:** connected repairs in ordinary native/browser startup, with usable
comparisons and the necessary account-preserving observations, followed by normal deployment.

Reuse existing configuration, atomic operator API, checkpoint/rewind, pinned-cohort observers and
source inspection. Keep new physical mechanisms independently ablatable when useful and expose
their settings through the existing validated configuration path. Use live changes for prospective
settings where supported; classify birth-fixed and startup-only settings honestly. Add no parallel
control system or browser settings expansion. Required physics/checkpoint changes update every
consumer together; reject incompatible formats without migration.

Only extend bounded observations where a specific repair decision needs it: per-cell/cohort
nonstarting intake and processing, all paid expenses and funded replacement; reservoir imported
and released mixtures; and the size/contribution of benefiting populations. Reconcile them with
existing aggregate accounts. Gross flows do not identify unique molecules; use causal controls
and report attribution limits instead of adding universal molecule provenance or ancestry tags.
Observation supports repair and subsequent interpretation; a dashboard is not the repair.

Run appropriate account, mutation/inheritance, restore/control, browser/native and build checks
as part of integration. Update governing designs and authored decisions to describe the actual
repairs and negative findings. When execution/publication is authorized, commit only owned changes
on the current branch and deliver through normal CI/CD. Select a justified populated configuration
and leave it evolving; standing tuning authorization permits replacing an unsuitable world and
does not require preserving old saves. Never leave an extinct trial as the operating result.

Report separately what was fixed, which sustaining opportunities were causally demonstrated,
and whether ordinary evolving cells actually established substantial nonstarting-input use.
Implementation completion does not establish the ecological outcome, and an unresolved concrete
defect cannot be closed as “needs more observation.” Do not turn weeks of ecological observation
into a deployment gate or claim the user's objective is achieved from constructed consumers.

## Execution decisions and reassessment

November 3 execution identifies unintended coupling between recognition preference and binding
strength. A preference normalization preserves total binding strength at fixed bias while still
dividing finite capacity across recognized chemicals. Founder profiles are unchanged. The
`bindingIndependentStrength` startup switch retains the coupled law for explicit comparisons;
the repair is enabled in ordinary startup. This changes neither mutation input nor energy prices.

The waste-reuse comparison supports a sustaining consequence of this repair for a constructed
preference intermediate. The reservoir comparison isolates existing cell-caused changes to held
chemistry and future supply, but does not establish advantageous evolved reservoir modification.
Current reservoirs already supply substantial nonstarting material that cells poorly exploit.
Accordingly phase 2 retains the existing reservoir laws and the finite-deposit correction; no
additional reservoir feature is justified. The selected implementation addresses access to
secondary food, with waste reuse as the demonstrated sustaining path. This preserves the user's
either-path outcome; it does not relabel reservoir profile changes as ecological success.

The implementing agent owns causal diagnosis, formulas within the governing principles and
bounded diagnostic choices. No new mechanism is selected by this plan in advance of that work.
If existing laws already support an advantageous, reachable strategy, identify and address the
remaining selection barrier rather than rewriting those laws. If a result contradicts the
approach, update the affected phases before proceeding; branch concrete multi-step prerequisites
with `sulion plan branch` and return when repaired.

The user subsequently authorized execution of every phase on November 3, including ordinary
implementation, bounded experiments, live configuration and normal pipeline delivery. Read
`sulion plan current` and its source material on resume. Close delivery work when it lands,
keeping ecological outcomes distinct from implementation status.

Delivery used the [normal CI/CD pipeline](https://github.com/chris-arsenault/antropy/actions/runs/41678490020).
The live operator readback confirms the 32→160→168→40→32 circuit, 32/168 supply, ordinary
nonzero mutation, enabled features and `bindingIndependentStrength=true`. A compatible manual
checkpoint retains that configuration; one obsolete v53 manual save was deleted to free a slot.
The public measured chemical window exposes the new input-work reductions and classifies all
four starting identities correctly. This closes implementation and delivery, not the ecological
question of whether significant evolved populations will sustain themselves on secondary food.

The later final query returned the earlier tick4,751 window while authenticated status had
advanced past24,000. Read-only query caching expired during ordinary display publication but
not the cheap no-viewer health path. The follow-on repair expires the existing cache at both
publication paths, preserving same-publication request sharing and headless execution cost.
No new physical format, chemistry change or fresh-world cutover is required. The regression
checks unchanged physical state and no generated display scenes. Patch `f9f3a52` passed CI and
deployed through the [normal pipeline](https://github.com/chris-arsenault/antropy/actions/runs/41682251581).
After deployment, separate short public queries returned ticks 116,332 and 116,851 with advancing
completed windows and no persistent viewer. Operator readback retained the 32/168 configuration,
enabled repair and running populated world. The latter window attributes only about 0.002% of
captured work to nonstarting inputs; fresh observation does not establish secondary-food adoption.
