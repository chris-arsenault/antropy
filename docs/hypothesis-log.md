# Evolution and ecology hypothesis log

**Status:** Current reference, frozen November 18, 2026 when the project went on hold. Open hypotheses with dated dispositions: H1's mutation law is implemented, H4 is partly implemented by v33 cellular exchange, H5–H7 have corrections installed, and H2, H3, H8 and H9 remain open questions.

Open hypotheses raised while observing the simulation. Entries preserve the question and its
evidence; they are not accepted explanations, implementation specifications or automatic experiment
orders. Append findings and decisions without erasing the original hypothesis.

## H7 — Preference mutations can erase binding strength before secondary use pays

**Raised:** November 3, 2026, during the user's sustaining chemical economy repair.
**Status:** coupling reproduced and corrected in v59; its contribution to ordinary populations'
continued starting-input dependence remains unresolved.

The competing binding partition made total occupied fraction depend on preference-weight
magnitudes as well as bias. Founder weights start at domain endpoints, so initial magnitude
changes reduce that contribution to strength. Reshaping recognition could therefore remove
functional capacity unless strength mutated in compensation, independently of the intended
tradeoff of sharing finite capacity across chemicals. At lambda6/bias-7, eight magnitudes0.75
give total binding0.002475 versus0.99753 at unit magnitude.

V59 separates conditional chemical preference from the occupied fraction using the shared
factorized partition and unit-weight reference. Common-law weight mutations preserve total
strength at fixed bias. The matched constructed waste consumer now funds growth and division;
coupled, donor-off and enzyme-off controls starve. A bounded ordinary-start renewal comparison
retains funded reproduction, without demonstrating an evolved secondary economy. Mutation,
prices and supply remain unchanged. The [decision record](design/decisions-and-evidence.md#binding-strength-and-secondary-food--november-3)
owns the conditions, negative findings and limits. This finding does not settle H2 or establish
that all viable consumer combinations are accessible or selectively advantageous.

## H8 — The limiting material/work account determines selection on secondary use

**Raised:** November 3, 2026, while testing H7 through ordinary inherited proposals.
**Status:** local access, growth-budget and intake controls implemented; short comparisons
support context-dependent benefits and costs. The continuing 32/168 world went extinct on
November 7 at tick 2,307,159, before anyone tested the longer prediction. Its last cells
consumed a nonstarting identity, 96, by cycling it under light (H9). That is not establishment
of a secondary diet. The prediction remains untested and the project is on hold.

The installed growth law is `q=min(q_size, q_rate, q_free, max(E-R,0)/growthEnergy)`.
Here `R` is the ordinary age-, body- and action-dependent interval reserve. Additional energy
has zero immediate marginal growth value when another bound stays smaller. Conversely, food
can increase growth by supplying material without yielding conversion work. Secondary use
therefore needs a context-dependent payoff, not merely an energetically favorable reaction.
Stored energy can still become useful during later deprivation; immediate flat growth is not
proof of no lifetime advantage.

Eight actual living cells at the retained v59 tick 220,464 anchor supply 8,192 hypothetical
daughter proposals through ordinary inheritance, assimilation and repertoire mutation. Exactly
the same daughter DNA is priced under both binding laws. The repaired law gives 181 proposals
improving modeled secondary net work and total surplus versus 158 under the coupled law;
49 are repaired-only and 26 coupled-only. These are full-effort incoming-mixture screens,
conditional on eight sampled cells, not measured beneficial-mutant or establishment rates.
The binding repair has a measurable effect on the opportunity distribution without predicting
an evolved feeding population on its own.

Two selected intermediates increase actual nonstarting processing in 80-model-second full-world
counterfactuals, but neither exceeds its parental control in biomass or divisions. Removing
only their nonstarting reactions produces different consequences: the first mostly loses
overflow heat, while the second retains less usable energy. A zero-tick quote of the next
ordinary growth bounds marks 6,906 of 7,650 cells material-bound and 468 work-bound. This is a
retained-state opportunity measurement, not a temporal classification of the population.
The [registered study](plans/SECONDARY-ACCESS-STUDY.md) preserves controls, costs, limits and
the material-access correction; it does not judge multi-day evolution by this early outcome.

Direct intake controls reveal a distinction the energy screen missed. Blocking external
nonstarting intake reduces the first candidate's biomass gain from about 0.162 to 0.093.
Its parental control falls from about 0.166 to 0.098 under the same restriction. Thus useful
secondary material was already supporting growth; the sampled mutation barely changes that
dietary growth benefit. Low conversion-work share did not establish negligible nutritional
use. This identifies a local benefit of external inputs, not their producer or population-wide
prevalence.

The second parental lineage likewise gains about 0.608 biomass with ordinary intake versus
0.222 with external nonstarting intake blocked; divisions fall from three to one. Its selected
mutant gains about 0.553 versus 0.251. The mutation's dietary growth interaction is negative
in this comparison, not evidence of improved secondary feeding. Existing parental nutrition
and adoption of a new inherited process are separate claims. The experiment does not identify
how much of the nonstarting input was cell waste or cell-caused reservoir transformation.

The material-ranked proposal has no modeled secondary work capture. Its parental and candidate
lineages disappear at 53.6 and 49 model seconds, respectively; blocking secondary intake leaves
two candidate descendants alive at 80 seconds. Secondary material can accelerate growth while
failing to support continued replacement in that particular context. Initial growth, greater
intake and a positive full-effort estimate are therefore insufficient predictors. The specific
roles of controller expression, retention, inhibition and later energetic demand remain
competing explanations, not reasons to label every nonstarting input harmful. Unequal ending
times are retained, not used to compare cumulative intake as a rate.

The evolutionary waiting model is `Lambda=integral(B*q*p_est*dt)`, with a rare-event
approximation `P(no establishment)=exp(-Lambda)`. The screen measures neither `q` for truly
beneficial mutations nor `p_est`. Equal-assets adult substitutions do not measure natural
newborn establishment, and candidate selection is not random replication. Use accumulated
birth opportunities and conditional predictions; do not convert these screens into a promised
calendar deadline or interpret early absence as a rejection of H7.

For scale only, assume the sampled screen rate 181/8,192 applies to future births and let
`theta` be the unmeasured probability that a screen-positive proposal is both beneficial and
establishes. After 100,000 births, `1-exp(-N*q_screen*theta)` is about 19.8% at theta 1e-4,
but 0.22% at theta 1e-6. These are sensitivity calculations, not measured probabilities; both the
birth-parent distribution and ecological conditions can change. Neither the two selected
mutants nor the short controls estimate theta. Days without establishment cannot adjudicate
this mechanism without that missing link.

**Prediction for the continuing world:** energy-processing variants should gain most where
work constrains survival/growth; material-access variants should gain where usable material
constrains replacement. If extra secondary capture repeatedly appears without either benefit,
chemical novelty can increase while secondary-food dependence stays weak. Test actual external
intake and descendant replacement, including the different consequences of reserves and growth.
No new growth law, reward, multiplier or directed mutation is selected by this hypothesis.

## H9 — Food chemistry and feeding machinery evolve under separate, unaligned processes

**Raised:** November 8, 2026, when the user asked why food and feeding would evolve separately
after the 32/168 world's extinction. **Status:** open. It is a mechanism analysis of retained
state and code, without a causal test. The project went on hold November 18.

Context: the [server world review](server-32-168-world-review.md) records the run. Population
peaked at 17,010 cells on November 5, and the last cell died November 7 at tick 2,307,159. The
external supply never ran short. Over the same period, reservoir boundary profiles lost seeded
identity 168 entirely.

Three separations were identified, from `engine/src/sources.rs`, the genetics modules and the
retained last-living state (local `frontend/harness/artifacts/multiday-review-20261108/`):

1. **Reservoir chemistry changes without nutritional selection.** The local illuminated
   weathering operator evolves both finite contents and the external boundary profile
   (`sources.rs` `convert_medium`). Nothing in that update favors identities that nearby cells
   can use. Recovery changes only finite contents. In the terminal reservoirs, substantial 96
   stock coexisted with zero 96 in the refill profile.
2. **The traits that feed a cell and the traits that steer its surroundings are inherited
   separately.** Transporter keys set imports and enzyme programs set processing. A cell's
   direct surface influence on public chemistry comes from its membrane recognition profile,
   which mutates independently. Better uptake of 96 does not make a reservoir supply more 96.
   In the existing four-cell diagnostic, removing the cells' surface contribution changed one
   interval's chemical update by about 2.2%. The coupling exists but was weak there.
3. **The evolved feeding process turns costly in dim light.** In the late cells, about 99.5%
   of the dominant enzyme's product from 32 was 96, and about 99.5% of its product from 96 was 32.
   The 96→32 direction raises chemical potential. Under the installed work equation, it cannot
   yield positive usable work below illumination 0.226, even in the most favorable normalized
   environment. A reconstruction of the solar field puts the final 23 deaths at illumination
   0.192–0.222, against 0.83 at the last living checkpoint. Those cells had no emitter capacity,
   and their effort on this enzyme stayed near 94%.

Interpretation: cells imported substantial nonstarting material, then kept running an
energy-consuming conversion on it in dim conditions. The same enzyme also processed their
starting food, so silencing it would also lose useful processing. Separating the two functions
needs different specificity, another program or effective conditional control. Activity
reinforcement rewards realized participation, not net profit, so it can reinforce an enzyme
whose reactions partly consume work. That contribution has not been isolated. This explains
the terminal energy failure. It does not explain the whole decline from the November 5 peak,
during which bodies grew and division rates fell.

**Next causal test, if resumed:** hold the inherited late-world feeding strategy and food
availability fixed, vary light, and block 96 intake or 96 conversion independently. That
separates useful nutrition from material that triggers an unaffordable reaction.

## Disposition update — September 30

V43 replaced machinery construction and
allocation with genetic body proportions expressed at current biomass; the September 26
ecological incentives added crowding costs, passive membrane exchange and private
light-supported metabolism. H4's shared crowding, paid exchange and injured-neighbour access
were implemented by the v33 [cellular exchange design](design/cellular-organization-and-exchange.md);
whether a strategy using them repays its costs remains open.

## Disposition — September 20

The dated descriptions below retain their original equations and evidence. They are not all
current runtime behavior. H1 led to the shared heavy-tail law and geometric mutation now
documented in [funded inheritance](design/funded-bodies.md#bodies-policy-composition-and-mutation);
the first formula's suppressed physical changes and later excessive domain scaling remain
failed steps in the [decision record](design/decisions-and-evidence.md). Accessible large changes
are implemented, but mutation alone did not establish waste feeding.

H2 remains open as a question about inherited extraction differences. Shared local external
work now changes reaction returns with the medium and illumination; conversion efficiency for
an otherwise identical transition remains shared. This is not implementation of a heritable
efficiency gene. The v31 [200k review](integrated-200k-review.md) found feedstock dependence;
the v32 [user checkpoint](material-habitats-review.md) broadens uptake but still has feedstock-heavy
net flow. H3 keeps its original history-dependent conclusion; H4 remains deferred.

## Context: September 16, 2026

The [default seed 27 run](default-seed-cycles-study.md) produced an interesting positive result:
population die-offs and recovery, replacement by an evolved branch, different diets, changed
metabolic products and increased material recycling. Evolution is occurring. The questions below
concern access to more distinct ecological roles and a food web, not whether that evolution counts.

The user expects most observations to carry over after the microclimate correction. That work
must bring the climate/ecology additions into the established mathematical architecture; it is
not a mandate to rewrite the mathematical foundation. These hypotheses do not expand that work.
Explaining individual phenotypes will eventually support better UI legibility.

## H1 — Mutation magnitude may prevent major evolutionary departures

**Raised by:** user, September 16, 2026. **Status:** heavy-tail mutation mechanism
implemented; waste feeding unestablished.

The concern is the magnitude and distribution of individual mutations, not simply how often
mutation happens. If changes are effectively confined to small steps, cells may keep refining an
existing phenotype while rarely or never reaching a substantially different one. Drastic mutations
should be possible, including changes large enough to open a different chemical input neighborhood.
Increasing the overall mutation frequency would not by itself answer this concern.

### Evidence and current implementation

- In the 50,000-tick run, none of the 3,843 sampled genomes had enzymes recognizing the main
  waste chemicals 170, 185, 186, 187 or 202. Complete reaction accounting recorded no metabolic
  consumption of those chemicals. Sampled genomes exclude variants born and lost between samples.
- Enzyme recognition reaches three chemical-coordinate units; the closest observed enzyme to
  those wastes was still more than ten units away. Cells could import waste without burning it.
- Chemical-coordinate mutation in [genetics.rs](../engine/src/genetics.rs) uses Gaussian steps
  scaled by `physicalMutationScale`, currently 0.12, with coordinates reflected into the domain.
  It does not explicitly clamp each jump to 0.12. The hypothesis concerns the effective absence
  of substantial jumps under this distribution, rather than an established literal step clamp.
- The run contained 2,318 divisions and reached maximum living generation 104. This observation
  does not distinguish insufficient opportunity from an ineffective mutation distribution.

**Question to retain:** Can mutation produce viable, substantially different chemical machinery
on useful observation timescales, or does its magnitude distribution practically trap descendants
near the founder's roles? Consider the frequency of rare large changes separately from ordinary
small changes. No replacement distribution or parameter value is selected here.

## H2 — Universal energy yield may favor the same chemical transitions

**Raised by:** user, September 16, 2026. **Status:** open.

If every cell extracts the same energy per unit from a given resource-to-product transition,
there may always be a universally preferable transition. Evolution could repeatedly converge
on the same processing choices instead of supporting organisms that obtain different returns
from the same resources and leave different opportunities for other organisms.

The concern is cell-dependent extraction yield and its tradeoffs, not merely different uptake
rates, enzyme quantities, food availability or preferences. Those can change how much a cell
processes without changing the energy it extracts from each unit of the same transition.

### Evidence and current implementation

- [Reaction accounting](../engine/src/chemistry.rs) derives yield from the fixed chemical
  potential difference and the world-wide `conversionEfficiency`, currently 0.8.
  [Compiled enzyme operators](../engine/src/chemical_operators.rs) also account for the shared
  conversion charge. There is no inherited cell-specific efficiency for an identical transition.
- Cells do inherit substrate recognition, product mappings and body-capacity proportions. Their
  processing rates, operating costs and net returns can therefore differ. The unresolved concern
  is whether those differences are enough to prevent convergence driven by the shared yield rule.
- The observed cells diversified their products, but continued drawing metabolic energy from
  the original food neighborhood. They reimported waste as material without evolving waste-fueled
  metabolism. This motivates the hypothesis; it does not establish a universal optimum.

**Question to retain:** Does fixed yield make the same resource-processing outcome preferable
across phenotypes? Could inherited differences in extraction, with explicit costs or tradeoffs,
support different uses of the same food and leave usable resources for other organisms?
No efficiency mechanism, energy-account change or mathematical redesign is selected here.

## H3 — Escape from the founder's waste product depends on early evolutionary history

**Raised by:** investigation requested by the user, September 18, 2026.
**Status:** supported for the measured 20k histories; general reliability remains unresolved.

The symmetry version's larger #186 stock may primarily reflect which metabolic variants
establish, rather than a new chemical preference for #186. Chemical mutation now consumes a
different number of shared genetic random draws, changing subsequent neural/body mutations
despite their unchanged formulas. The same world seed therefore does not pair the same
genetic opportunities across versions.

The [causal investigation](186-symmetry-causality.md) finds a specific old-run enzyme mutation
at tick 2960 whose descendants redirect production toward #218. Removing just that inherited
scalar under the original mathematics increases 20k #186 share from 17.13% to 25.18%; the
symmetry control is 26.30%. Keeping all new rules unchanged but skipping one initial genetic
draw gives 37.27%. Alternative pathways remain accessible, and #218 has a measured conditional
advantage when intracellular #186 inhibits the original enzyme.

These interventions support sensitivity to successful early metabolic branches. They do not
prove that symmetry has no systematic effect across repeated histories, or that the same
explanation accounts for every later snapshot. Preserve the distinction between removing the
forced death-product sink and reliably evolving away from the founder's inherited metabolism.

## H4 — Local cell interactions may support additional conditional strategies

**Raised by:** user, September 19, 2026. **Status:** partly implemented in v33 (crowded
access, paid exchange, injured-neighbour access); strategic payoff untested.

Close neighbors may impose consequential pressure and offer opportunities for chemically
selective harm or feeding. Current pressure, contact, stress, repair and death-release rules
provide parts of that pathway. It remains unestablished whether harming a neighbor repays
its costs, whether the beneficiary is the producer or a bystander, and whether current contact
inputs support useful behavior. Different phenotypes should interact through actual chemical
susceptibility and machinery, rather than an explicit same/different-phenotype rule.

The [research design](design/cell-interaction-research.md) owns proposed shared operations,
conditional damaged-membrane access, accounting constraints and future bounded checks.
This hypothesis does not advance that work ahead of ecology/climate or authorize a campaign.

## H5 — Physical mutation load can erase viable inherited function

**Raised by:** the user's repeated-extinction repair request, October22,2026.
**Status:** supported as a contributor in a matched late-world comparison; weeks-long persistence
remains unestablished. This concerns mutation frequency, independently of H1's requirement that
large changes remain accessible.

The v56 world repeatedly recovers population while losing occupied reservoir neighborhoods,
then goes extinct at tick2,524,755. Its final parent still divides; both daughters starve within
19 model seconds and change13 and10 recognition sites respectively. Extinction alone does not
establish that selection favors maladaptation. The represented genome receives an expected20.6
physical mutation opportunities per haploid birth at the old per-coordinate probability0.1.
Useful inherited combinations can be disrupted across multiple sites before selection acts.

From the same329-cell late checkpoint,600-model-second controls end at114 cells in reference,
267 with all new mutation off,260 with physical mutation alone off, and136 with birth assimilation
off. Ordinary behavioral mutation and paid private learning remain active in the physical-only
control. At3,600 model seconds, a nonzero physical probability1/206 ends with526 cells versus101
in reference,6,423 versus3,169 divisions, and4,118.5 versus1,323.8 funded biomass growth. The
selected branch has197 more living cells than it started with; reference loses228. These are
one checkpoint's trajectories, not independent ecological replicates or a complete cause of
every earlier extinction.

The selected default averages one physical opportunity per daughter in the current keyed
representation. It changes neither the common heavy-tail magnitude law nor the possibility of
large recognition and transformation innovations. Existing saved configurations retain their
settings; prospective operator patches affect only future births. No frozen evolution, survivor
promotion, assigned chemical role, automatic reseeding or free material/work is introduced.
The [execution registration](plans/CHECKPOINT-ANALYSIS-PLAN.md#october22-sustained-evolution-repair-registration)
owns the comparison and its limits. Resource accessibility, environmental change and unmeasured
long-run population exchange remain possible additional constraints.

## H6 — Activity assimilation permanently amplifies inherited output bias

**Raised by:** the user's October24 correction that the goal is indefinite evolving persistence,
not a longer extinction horizon. **Status:** a directional inheritance defect is reproduced and
corrected in physical v57; its share of whole-world extinction remains unresolved.

The October22 change adjusted physical mutation probability. It did not repair this mechanism.
V56 adds each permitted acquired actuator bias to an ordinary neural output weight at birth.
Private response relaxes when activity stops, but the earlier additions are now immutable
genotype values and cannot relax. Enzyme activity is nonnegative, so its repeated assimilation
pushes inherited bias upward even without random mutation or evidence of useful return.
This can persistently favor costly processing and reduce conditional control. Accepted activity
is participation, not a measure of benefit; the selected uphill-loss cases from October16 remain
relevant consequences rather than evidence that every uphill reaction is waste.
A live v56 reinforcement ablation could remove current private influence but could not remove
ancestral additions already stored in ordinary weights. Those earlier contrasts therefore do
not isolate the mechanism's complete inherited history.

The retained final21 ending records of the extinct v56 world have enzyme-policy bias median14.21
across168 stored slots, including inactive slots; two active biases of the final dividing parent
are at16. This is a selected terminal history, not a prevalence estimate or an isolated causal
intervention. A controller regression separates the mechanism from ecology:32 identical paid
activity/birth cycles with no mutation move an initially zero policy bias to16 in v56. Inactivity
cannot remove it in descendants. No world advancement is needed to reproduce the defect.

V57 stores the assimilated responsiveness separately in the immutable birth genotype. New private
response starts at that bounded vector and follows the existing paid affine update. Birth copies
the retained current response instead of adding it to ordinary policy weights. Repeated identical
experience converges to the same response, and withdrawal removes the inherited response through
ordinary paid relaxation. Diploid expression, recombination, common behavioral mutation, enzyme
program changes, physical birth and checkpoint persistence include the vector. No new reward,
successful-mutant filter, population repair, resource multiplier or independent control is added.
Recurrent plasticity and its separate assimilation remain unchanged.

The regression first fails against v56 with actual bias16 versus expected0. After correction it
covers repeated births and withdrawal; physical fission/budding checks preserve material and work
while transmitting responsiveness without rewriting policy. The goal is a repair of a known
directional failure, not a declaration of indefinite survival from another finite trajectory.
