# Server world review: 32/168 chemistry, November 17

**Status:** Historical record (v59) — read-only review of the native server's November 3 world,
captured November 17, 2026 at 23:25 UTC, followed by an operator pause.

The selected 32/168 world went extinct at tick 2,307,159 on November 7 at 02:27 UTC, after
3.4 days and about 3,400 generations. The server process stayed healthy and kept stepping the
empty world at maximum speed for another 10.9 days, reaching tick 137,478,088. Material supply
never failed. Over the populated run, reservoir chemistry drifted away from the seeded identities,
and the cells moved from the founder circuit to a light-driven 32⇄96 interconversion. Cells grew
larger and divided less often until the population could no longer replace its deaths.

Raw capture: `frontend/harness/artifacts/server-review-1794957955299/` (local, ignored), from
`with-cred -- pnpm harness server-review --checkpoint none`. All ticks come from that capture.

## Server health

| Item | Reading |
| --- | --- |
| Process | One boot since 2026-11-03 17:51 UTC, uptime 14.2 days; no panic record; 0 OOM kills |
| Memory | RSS 4.23 GB, peak 4.99 GB, container limit 16 GiB |
| Execution | Generation 1, running, maximum speed, 16 threads, revision 0 (no live patches) |
| World | Population 0 since tick 2,307,159; about 140 ticks/s when empty |
| Autosave | Every 1,800 s; last at 23:21:58 UTC, tick 137,443,211, `ok` |
| Ecology history | Last persisted at extinction (02:27:36 Nov 7); nothing changed afterwards |
| Checkpoint store | 698 MB of the 4 GiB automatic budget; 15 records, 8 compatible (v59) |

Three boots on November 3 (17:24, 17:37, 17:51 UTC) each recorded a recent previous heartbeat
and no panic, which matches the two deployments that day. They are not crashes.

Store findings that affect future operation:

- All six automatic checkpoints now hold the empty world. The newest living save is the retained
  automatic `automatic-1794018115157-t2271181` (one cell, 02:21 Nov 7). The only populated v59
  manual save is `manual-1793725523099-t1313` (41 cells, tick 1,313). No retained checkpoint covers
  the 17,010-cell peak or the long decline.
- The manual slots are full: one v59 save plus seven incompatible v53–v56 saves (about 505 MB).
  A ninth manual save returns 507 until an obsolete one is deleted.

Throughput for reference, not as a target: 7.8–9.0 ticks/s at 3,600–6,000 cells, 3.9 at about
15,000, 13 at about 3,500 and 44 at about 1,100.

## Environment

The configuration is the ordinary v59 ecology preset with seed 27 and chemistry seed 101. Runtime
settings stayed unchanged for the whole run:

- 720 × 540 periodic plane, mesh 2, 240 reservoirs, fractal terrain and placement, local seasons
  (period 3,000), geographic shade 0.8, illumination periods 6,000/18,000/62,000 model seconds,
  contrast 0.8.
- `founderCircuit` 32→160→168→40→32 and `sourceSpecies` [32, 168], from
  `config/alternative-founder-chemistry-4.json`.
- Reservoir economy: `sourceRate` 0.1, `sourceLifetime` 1,200, `sourceGap` 600, local mortality
  recovery on. All five features and activities on. `bindingIndependentStrength` true.
- Mutation: rate 0.0015, scale 0.08; physical rate 0.00485, physical scale 0.12.

The supply amount held steady. Between overview points, external supply stayed at 3.01–3.06
material per tick and washout at 1.67–2.04 per tick. Reservoir stock stayed between 9,200 and
11,500, and 155–178 of 240 reservoirs held material. At the capture, stock was 8,574 and 166
reservoirs were nonempty.

### Reservoir supply drift

The external boundary condition (the `topSupplyCondition` of each neighborhood) changed
substantially. The table averages the top-eight supply shares over occupied neighborhoods:

| Tick | Neighborhoods | 32 | 168 | Share of {32, 160, 168, 40} in top eight | Other leading identities |
| --- | --- | --- | --- | --- | --- |
| 139,074 | 104 | 0.53 | 0.26 | 0.83 | 170, 172, 169, 136 |
| 587,074 | 158 | 0.43 | 0.09 | 0.59 | 170, 172, 136, 36 |
| 1,035,074 | 193 | 0.38 | 0.03 | 0.49 | 44, 42, 36, 136 |
| 1,291,074 | 216 | 0.36 | 0.02 | 0.45 | 44, 42, 36, 140 |
| 1,931,074 | 87 | 0.30 | 0.00 | 0.37 | 44, 42, 0, 36 |
| 2,307,159 | 1 | 0.27 | 0.00 | 0.33 | 0, 8, 36, 12 |

Identity 168, half of the seeded supply, disappeared from every observed boundary profile.
Mean mixture breadth rose from 3.3 to 9–13. The drift does not come from the cells.
`engine/src/sources.rs:261` evolves `supply_condition` with the same illuminated weathering
operator as the finite contents, scaled by `weatheringRate × sourceProcessing × exposure`.
Recovery deposits never assign it. This is environmental photochemistry of the imported
boundary. It is not the "cells modify reservoirs" path named in the
[sustaining-economy plan](plans/SUSTAINING-CHEMICAL-ECONOMY-PLAN.md).

The drift kept going for the whole observation, with no sign of a stationary profile. It
removes the seeded 168→40 opportunity from imports after roughly 1.5 million ticks. The empty
world has since advanced another 135 million ticks under the same operator. The present
reservoir composition is unmeasured, because neighborhoods are reported only around living cells.

## Chemistry the cells used

Detailed ending records give each cell's consumed, produced, imported and exported material by
identity. There are 47, 45 and 24 retained records in the three coverage segments.
Starting identities are {32, 160, 168, 40}.

| Segment and ticks | Consumed | Produced | Imported | Starting share of imports |
| --- | --- | --- | --- | --- |
| 103k–115k (generations 63–135) | 32: 99.8% | 160: 51%, 212: 20%, 211: 6% | 32: 87%, 168: 10% | 98.5% |
| 128k–139k (generations 94–204) | 32: 99.1% | 160: 24%, 212: 22%, 205: 7% | 32: 71%, 168: 19% | 95.5% |
| 2,306,715–2,307,159 (generations 3,391–3,404) | 32: 51%, 96: 48% | 96: 51%, 32: 48% | 32: 48%, 96: 35%, 0: 3% | 48.8% |

Early cells ran the founder 32→160 step and exported 160 and side products. The final cells
consumed and produced 32 and 96 in nearly equal amounts: 174 vs 182 material units of 96 across
the 24 records. Identity 96 differs from 32 by a single bit, the same kind of exact action as
the founder steps, and is not a starting identity. Cells also imported 70 units of 96 and
exported 53. So some 96 passed between cells through the medium, but most of it went round the
interconversion inside each cell.

The global accounts show what powered this. Captured work was 0.94–0.96 of external work before
tick 843,074. After that it stayed at 0.80–0.82, which is `conversionEfficiency`. From then on,
nearly all usable energy came from externally driven transformation, not from downhill
substrate chemistry. In the final 128,000
ticks, external work per cell oscillated with a period of about 20,000–22,000 ticks, between
about 5.6 and 15 per cell per 250 ticks. Population followed it. Both late collapses fell in a
trough: 85→1 cells at tick 2,265,574, then 88→0 at tick 2,307,159.

This partly matches the sustaining-economy question. A nonstarting identity made up about half
of consumption in the final cells. But it was an energetic carrier cycled under light, not
another population's waste supporting a distinct consumer. The 24 records come from one
neighborhood set in the last 450 ticks, all from dying or dividing cells. They are not a
population census.

## Population trajectory and failure

| Tick | Cells | Biomass | Biomass per cell | Divisions per 1,000 cell-ticks (to next point) | Maintenance per 1,000 cell-ticks |
| --- | --- | --- | --- | --- | --- |
| 139,074 | 1,008 | 1,130 | 1.12 | 2.94 | 1.06 |
| 587,074 | 4,869 | 1,129 | 0.23 | 1.48 | 0.58 |
| 1,035,074 | 13,806 | 8,661 | 0.63 | 0.49 | 1.27 |
| 1,291,074 | 17,010 | 15,600 | 0.92 | 0.33 | 1.45 |
| 1,547,074 | 9,582 | 10,169 | 1.06 | 0.49 | 3.34 |
| 1,931,074 | 2,148 | 11,169 | 5.20 | 0.11 | 6.07 |
| 2,187,074 | 69 | 461 | 6.68 | 0.25 | 24.0 |
| 2,307,159 | 0 | 0 | — | — | — |

The population peaked at 17,010 cells on November 5 at 22:45 UTC. After that, cell count fell
while total biomass stayed near 10,000–11,000 until tick 1,931,074. Mean biomass per cell rose
from 0.92 to 5.20. Divisions fell from 2.94 to 0.11 per 1,000 cell-ticks, and maintenance rose
from 1.45 to 6.07. Biomass then collapsed from 11,169 to 461 between ticks 1,931,074 and
2,187,074. Overview points are 256,000 ticks apart, so that interval is unresolved. In the last
segment, newborns had a median birth mass of 4.34 against `birthMass` 1.0. The starved cells had
a median age of 467 ticks, and 23 of the 24 records were starvation.

The evidence supports one explanation, which is unverified. Selection favored large, slowly
dividing bodies whose maintenance needed sustained light-driven capture. The decline in cell
count started while 168 was leaving the supply. Small residual populations then could not ride
out the troughs in external work. The capture cannot separate supply drift, body-size evolution
and the illumination cycle as causes. Doing that would need the unretained mid-decline
checkpoints or a bounded constructed comparison.

The November 8 analysis of the last living state (recorded as
[H9](hypothesis-log.md#h9--food-chemistry-and-feeding-machinery-evolve-under-separate-unaligned-processes))
gives a specific terminal mechanism. The dominant late enzyme converts 32 into 96 and 96 back
into 32. The 96→32 direction cannot yield positive usable work below illumination 0.226, and the
final 23 deaths fell at a reconstructed illumination of 0.192–0.222 while enzyme effort stayed
near 94%.

Departures, inter-colony exchange and new colony founding are unmeasured here. The ecology
history keeps neighborhood counts, not linked movement.

## Shutdown

On November 17, after the capture, the operator API paused the world with
`native_run.py --running false`. A readback 5 seconds later showed generation 1 at tick
137,519,099, `running: false`, population 0. The pause stops stepping. The container,
`/health`, `/stream` and `/api` stay up, and the stored checkpoints are unchanged. The API has
no endpoint that stops the process. Stopping the container is a Komodo or TrueNAS action that
was not taken from the terminal. On November 18 the deployment gained `BIOTROPY_DISABLED=true`. Once
that deploys, the container idles without loading a world and serves only `/health`; the
stored checkpoints, including the empty world, stay on the volume
([disabled server](server-management.md#disabled-server)).
