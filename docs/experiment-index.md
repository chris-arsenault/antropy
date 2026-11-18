# Experiment index, October–November 2026

**Status:** Historical record, compiled November 18, 2026 when the project went on hold.

This index maps each experiment from October 1 to the hold to its authored record and its
local data. Data stays under the ignored `frontend/harness/artifacts/` directory
([storage policy](evidence/README.md)), so a fresh checkout has none of the paths below. The
SQLite ledger `frontend/harness/artifacts/ledger.db` holds 4,543 runs from September 1 to
October 6. Nothing after October 6 wrote to it. Later native examples, operator captures and
server reviews keep their own files instead.

The index was built by comparing every artifact directory and ledger row with the
documentation, and by reviewing the session history behind the last commits. Experiments
before October 1 are recorded in the
[historical studies](README.md#historical-studies-by-era) and the
[plan archive](plans/README.md). Their remaining unreferenced directories are September
operating captures.

## October

| Date | Experiment | Authored record | Local data |
| --- | --- | --- | --- |
| Oct 1 | Utterance and strategy cost checks (ledger 4433–4436) | [Utterances and strategy results](utterances-and-strategy-results.md) | ledger |
| Oct 1 | Read-only directions review of the v48 world, about 21,000 cells at tick 64,000; its withdrawn premises produced the review guide | [Ecology review guide](ecology-review-guide.md); full text local only | `research-review-20261001/FINDINGS.md` |
| Oct 1 | First deployed v49 window: 260→5,285 cells, 465,353 utterances, speech 0.0745% of captured work (ledger 4437) | Local only | `world-v49-monitor-20261001/FINDINGS.md` |
| Oct 1 | v48 departure and exchange monitor: registration and scripts, no findings written | None | `world-monitor-20261001/` |
| Oct 1–2 | Mortality spill and recovery mechanisms, startup correction, operating tuning, overnight run (ledger 4438–4463) | [Mortality results](mortality-recycling-results.md), [startup correction](mortality-startup-correction.md), [tuning](mortality-configuration-tuning.md) | ledger |
| Oct 2 | Rugged binding candidate and qualitative chemical consequences (ledger 4464–4493) | [Rugged binding](rugged-binding-results.md), [chemical consequences](chemical-consequence-results.md) | ledger |
| Oct 2–3 | Rugged ordinary world, community iterations, calibration and attribution, ecology (ledger 4494–4534) | [Rugged interaction](rugged-interaction-results.md), [community](rugged-community-results.md), [calibration](rugged-ordinary-calibration-results.md), [ecology](rugged-ecology-results.md) | ledger, `rugged-community-*` |
| Oct 3 | Ten-minute v52 live window: 1,288→1,013→1,147 cells, 90.7% of final cells born during observation | Local only; context in the [rugged ecology results](rugged-ecology-results.md) | `live-rugged-20261003/FINDINGS.md` |
| Oct 4–5 | Two-hour and twenty-minute full-factor live analyses, late world at tick 2.67M with median processing breadth about 225 identities | [Chemical keys](design/chemical-key-specialization.md), [local mortality feeding](design/local-mortality-feeding.md) | `live-full-20261004/`, `live-full-20261005-1725/` |
| Oct 6 | Binding-competition correction (ledger 4535–4543) | [Binding correction](key-binding-correction.md) | ledger |
| Oct 6 | Corrected keys with explorations disabled | [Keys-only world](keys-only-world.md) | `keys-only-20261006/` |
| Oct 7 | One transporter-key weight changes starvation into funded growth | [Key consequence](key-consequence-results.md) | `keys-only-20261006/key-causal-02/`, `key-neighborhood-01/` |
| Oct 11 | Corrected-key world replacement review and collapse replay: scripts only, outputs absent | Outcome unverified; see the [refill correction](design/mortality-recycling.md#october-12-correction-finite-contents-and-external-supply) | `live-review-20261011/`, `collapse-investigation-20261011/` |
| Oct 12–13 | Recovery refill-amplification fix and live observation | [Mortality recycling](design/mortality-recycling.md#october-12-correction-finite-contents-and-external-supply) | The cited `recovery-fix-20261012-*` capture directories are missing locally; only the monitor script remains |
| Oct 13 | V55 conditional paths M0–M6 | [Conditional ecology plan](plans/CONDITIONAL-ECOLOGY-PLAN.md) | No artifact path is named; the bounded fixtures are Rust and Vitest checks |
| Oct 14–16 | Checkpoint analysis: 19 contrasts, structural starts, replacement replays, six-arm causal follow-up | [Checkpoint analysis plan](plans/CHECKPOINT-ANALYSIS-PLAN.md) | The cited `checkpoint-analysis-20261014/` and `causal-20261016/` are missing locally |
| Oct 14 | V56 swarm allocation fixtures | [Allocation plan](plans/SWARM-ALLOCATION-PLAN.md) | No artifact path is named; the fixtures are repository tests |
| Oct 22–24 | Mutation-load and reinforcement-inheritance repairs | [H5](hypothesis-log.md#h5--physical-mutation-load-can-erase-viable-inherited-function), [H6](hypothesis-log.md#h6--activity-assimilation-permanently-amplifies-inherited-output-bias) | `persistence-20261022/` |
| Oct 31 | Default-chemistry v57 world at 41,602 cells, 6.7 days, before replacement | [Decision record](design/decisions-and-evidence.md#the-default-chemistry-v57-world-before-replacement) | `live-review-20261031/` (about 4.1 GB) |
| Oct 31 | First alternative chemistry, 17/85 and 1/137 | [Decision record](design/decisions-and-evidence.md#founder-circuit-configuration-and-trials) | `alternative-chemistry-20261031/` |

## November

| Date | Experiment | Authored record | Local data |
| --- | --- | --- | --- |
| Nov 3 | Server captures of the 1/137, 255/164, 32/168 v58 and fresh 32/168 v59 worlds | [Decision record](design/decisions-and-evidence.md#next-matched-recipe--november-3) | `server-review-1793681484785`, `-1793682011541`, `-1793684224172`, `-1793716592829`, `-1793722299412`, `-1793725549113` |
| Nov 3 | Matched recipes 255/164, 255/119, 32/168 and offline 2/138; evolved 32→212 and 32→177 programs | [Decision record](design/decisions-and-evidence.md#continuing-selection-and-evolutionary-departure--november-3) | `chemistry-comparison-20261103/`, `chemistry-evolution-20261103/` |
| Nov 3 | Binding-strength repair, constructed waste feeding, reservoir coupling, ordinary matched pair | [Decision record](design/decisions-and-evidence.md#binding-strength-and-secondary-food--november-3) | `secondary-economy-*-20261103/` |
| Nov 3 | Secondary-food evolutionary access: 8,192 paired proposals and 13 arms | [Study](plans/SECONDARY-ACCESS-STUDY.md), [H8](hypothesis-log.md#h8--the-limiting-materialwork-account-determines-selection-on-secondary-use) | `evolutionary-access-{capture,pilot,sample,contest-0,contest-1,material-contest}-20261103/` |
| Nov 8 | Extinction diagnosis and food/feeding separation | [H9](hypothesis-log.md#h9--food-chemistry-and-feeding-machinery-evolve-under-separate-unaligned-processes) | `multiday-review-20261108/` |
| Nov 17 | Server health and extinct-world review, then pause | [Server review](server-32-168-world-review.md) | `server-review-1794957955299/` |

## Reproduction sources

The native examples that produced the October–November records are tracked under
`engine/examples/`: `key_consequence`, `key_neighborhood`, `secondary_economy` and
`evolutionary_access`, plus the alternative founder configurations
`config/alternative-founder-chemistry*.json`. Each record states its own command. Ad hoc capture
scripts inside artifact directories are not maintained tools.
