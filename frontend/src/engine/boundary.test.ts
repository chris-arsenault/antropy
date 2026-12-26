// @vitest-environment node
import { readFileSync } from "node:fs";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { IDBFactory, IDBObjectStore } from "fake-indexeddb";
import { Engine } from "./client";
import { Session } from "./session";
import { encodePackage, decodePackage } from "./package";
import { listRecoveries, loadRecovery, storeRecovery } from "./recovery";
import { type Definition, type Summary, type Genotype } from "./types";
import { validateAccounts } from "../../harness/lib/studyBudget";

const bytes = new Uint8Array(
  readFileSync(new URL("../../public/antropy-engine.wasm", import.meta.url))
);
beforeEach(() => vi.stubGlobal("indexedDB", new IDBFactory()));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});
const compact = { width: 24, height: 24, founders: 2, sourceCount: 2 };

it("starts the larger default world at mesh 2 and advances with valid accounts", async () => {
  const world = (await Engine.load(bytes)).create();
  try {
    const { config, sources, patchCenters } = world.command<Definition>("definition");
    expect([config.width, config.height, config.mesh]).toEqual([720, 540, 2]);
    expect(config).not.toHaveProperty("maxPopulation");
    expect(config.founders).toBe(48);
    expect(config.founderCircuit).toEqual([0, 128, 136, 8]);
    expect(config.sourceCount).toBe(240);
    expect(sources).toHaveLength(240);
    expect(patchCenters).toHaveLength(0);
    expect(config.terrain.placement).toBe("fractal");
    expect(config.terrain.seasons).toBe(true);
    expect(config.landscapeSpread).toBe(18);
    expect(config.landscapeRegionSpacing).toBeCloseTo(Math.sqrt((720 * 540) / 35));
    expect(config.terrain.featureWavelength).toBe(36);
    expect(config.sourceRadius).toBe(3);
    expect(config.sourceRate).toBeCloseTo(0.1, 12);
    expect(config.sourceLifetime).toBe(1200);
    expect(config.mortalityRecovery).toBe(true);
    expect(config.radialFounders).toBe(false);
    for (const id of [1, 2, 3, 4]) {
      const genotype = world.command<Genotype>("genotype", { id });
      expect(genotype.chromosomes.every((a) => a.chemistry.keys !== null)).toBe(true);
    }
    world.step(4);
    const summary = world.command<Summary>("summary");
    expect(summary.tick).toBe(4);
    expect(summary.stopReason).toBeNull();
    expect(summary.mortality?.enabled).toBe(true);
    validateAccounts(summary);
    const render = world.render();
    expect(render.field.buffer).toBe(render.cells.buffer);
  } finally {
    world.dispose();
  }
}, 30000);

it("keeps v5 chemical metadata bounded and rejects old physical bytes inside the unchanged package", async () => {
  const session = new Session(await Engine.load(bytes, true), compact);
  expect(() => session.restart(101, { ...compact, weatheringPeriod: 1200 })).toThrow(
    /unknown field.*weatheringPeriod/
  );
  session.restart(101, compact);
  const definition = session.world.command<Definition>("definition");
  expect(definition.version).toBe(59);
  expect(definition.chemistry.version).toBe(5);
  expect(definition.chemistry.properties).toHaveLength(256);
  expect(definition.chemistry.properties.every((p) => p.interaction.length === 2)).toBe(true);
  expect(definition.chemistry.profiles.coefficients).toHaveLength(2);
  expect(new TextEncoder().encode(JSON.stringify(definition)).length).toBeLessThan(2 * 1024 * 1024);
  const before = session.world.snapshot();
  const exported = await session.export();
  expect((await decodePackage(exported)).metadata.version).toBe(11);
  const old = before.slice();
  old.set(new TextEncoder().encode("ANTROPY18\0"));
  const incompatible = await encodePackage(old, {
    seed: 101,
    tick: 0,
    observation: session.observation,
  });
  await expect(session.restore(incompatible)).rejects.toThrow("v59 required");
  expect(session.world.snapshot()).toEqual(before);
  session.world.dispose();
});

it("starts alternative founder chemistry through the same WASM configuration boundary", async () => {
  const engine = await Engine.load(bytes);
  const world = engine.create(27, {
    ...compact,
    founders: 4,
    founderCircuit: [17, 81, 85, 21],
    sourceSpecies: [17, 85],
  });
  try {
    expect(world.command<Definition>("definition").config.founderCircuit).toEqual([17, 81, 85, 21]);
    expect(() => world.command("configure", { patch: { founderCircuit: [1, 2, 3, 4] } })).toThrow();
    world.step(4);
    validateAccounts(world.command<Summary>("summary"));
  } finally {
    world.dispose();
  }
});

it("applies live comparison controls and restores them through the WASM boundary", async () => {
  const engine = await Engine.load(bytes);
  const world = engine.create(27, compact);
  const worlds = [world];
  try {
    const start = world.snapshot();
    const patch = { mortalityLocal: false, speech: false, opticalColumn: 0.2 };
    world.command("configure", { patch, revision: 0 });
    const controls = world.command<{ revision: number }>("runControls");
    expect(controls.revision).toBe(1);
    expect(world.command<Definition>("definition").config).toMatchObject(patch);
    world.step(8);
    validateAccounts(world.command<Summary>("summary"));
    const restored = engine.restore(world.snapshot());
    worlds.push(restored);
    expect(restored.command<Definition>("definition").config).toMatchObject(patch);
    const rewound = engine.restore(start);
    worlds.push(rewound);
    expect(rewound.command<{ revision: number }>("runControls").revision).toBe(0);
    expect(rewound.command<Summary>("summary").tick).toBe(0);
  } finally {
    for (const owned of worlds) owned.dispose();
  }
});

it("keeps Session configuration current after immediate and restored pending patches", async () => {
  const session = new Session(await Engine.load(bytes, true), compact);
  try {
    session.configure({ patch: { speech: false } });
    expect(session.definition.config.speech).toBe(false);
    session.step();
    session.configure({ patch: { speech: true } });
    expect(session.definition.config.speech).toBe(false);
    await session.restore(await session.export());
    expect(session.definition.config.speech).toBe(false);
    for (let i = 0; i < 4; i++) session.step();
    expect(session.definition.config.speech).toBe(true);
    validateAccounts(session.world.command<Summary>("summary"));
  } finally {
    session.world.dispose();
  }
});

it("borrows render storage and refreshes world and chemical selection without changing physics", async () => {
  const engine = await Engine.load(bytes);
  const a = engine.create(101, compact),
    b = engine.create(102, { ...compact, sourceCount: 0 });
  a.command("intervene", { deposit: { x: 12, y: 12, species: 128, amount: 2 } });
  const before = a.snapshot();
  const first = a.render(4, 128),
    buffer = first.cells.buffer;
  expect(first.field.buffer).toBe(buffer);
  expect(first.field.reduce((s, n) => s + n, 0)).toBeGreaterThan(0);
  const same = a.render(4, 128);
  expect(same.cells.buffer).toBe(buffer);
  expect(same.cells.byteOffset).toBe(first.cells.byteOffset);
  expect(b.render(4, 128, 0, false).field.every((n) => n === 0)).toBe(true);
  expect(a.render(4, 128, 0, false).field.some((n) => n > 0)).toBe(true);
  expect(a.render(4, 255, 0, false).field.every((n) => n === 0)).toBe(true);
  expect(a.snapshot()).toEqual(before);
  a.dispose();
  b.dispose();
  expect(() => a.render()).toThrow("disposed");
});

it("restores physical state and observations paused, then continues with valid accounts", async () => {
  const session = new Session(await Engine.load(bytes), compact);
  session.restart(101, compact);
  session.world.step(3);
  session.status();
  const observation = structuredClone(session.observation);
  const checkpoint = await session.export(),
    original = session.world.snapshot();
  session.world.step(5);
  await session.restore(checkpoint);
  expect(session.running).toBe(false);
  expect(session.observation).toEqual(observation);
  expect(session.observation.history.at(-1)?.tick).toBe(3);
  expect(session.world.snapshot()).toEqual(original);
  session.world.step(5);
  const summary = session.world.command<Summary>("summary");
  expect(summary.tick).toBe(8);
  expect(summary.population).toBeGreaterThan(0);
  validateAccounts(summary);
  session.world.dispose();
});

it("rejects corrupt or mismatched packages without discarding the current world", async () => {
  const session = new Session(await Engine.load(bytes), compact);
  session.restart(101, compact);
  const before = session.world.snapshot();
  await expect(session.restore(new Blob(["invalid"]))).rejects.toThrow();
  const mismatch = await encodePackage(before, {
    seed: 999,
    tick: 0,
    observation: session.observation,
  });
  await expect(session.restore(mismatch)).rejects.toThrow("disagrees");
  expect(session.world.snapshot()).toEqual(before);
  session.world.dispose();
});

it("does not let a pending import overwrite a newer restart", async () => {
  const session = new Session(await Engine.load(bytes), compact);
  session.restart(101, compact);
  const blob = await session.export(),
    restore = session.restore(blob);
  session.restart(102, compact);
  await expect(restore).rejects.toThrow("superseded");
  expect(session.world.command<Definition>("definition").seed).toBe(102);
  session.world.dispose();
});

it("retains six automatic and two manual saves and works without randomUUID", async () => {
  vi.stubGlobal("crypto", { getRandomValues: crypto.getRandomValues.bind(crypto) });
  const metadata = { seed: 101, runId: "run", rawBytes: 4 };
  for (let tick = 0; tick < 12; tick++) {
    await storeRecovery(new Blob([String(tick)]), {
      ...metadata,
      tick,
      reason: tick < 3 ? "manual" : "automatic",
    });
  }
  const records = await listRecoveries();
  expect(records.map((r) => r.tick)).toEqual([11, 10, 9, 8, 7, 6, 2, 1]);
  expect(await (await loadRecovery()).text()).toBe("11");
  vi.spyOn(IDBObjectStore.prototype, "put").mockImplementation(() => {
    throw new Error("quota unavailable");
  });
  await expect(
    storeRecovery(new Blob(["next"]), { ...metadata, tick: 12, reason: "automatic" })
  ).rejects.toThrow("quota unavailable");
  expect(await (await loadRecovery()).text()).toBe("11");
});

it("keeps running on failed recovery and preserves the last successful physical checkpoint", async () => {
  const session = new Session(await Engine.load(bytes), compact);
  session.restart(101, compact);
  session.world.step(1);
  await session.save("manual");
  const first = (await decodePackage(await loadRecovery())).snapshot;
  session.world.step(1);
  session.setRunning(true);
  vi.spyOn(IDBObjectStore.prototype, "put").mockImplementation(() => {
    throw new Error("quota unavailable");
  });
  await expect(session.save("automatic")).rejects.toThrow("quota unavailable");
  expect(session.running).toBe(true);
  expect(session.recovery).toContain("Recovery failed; simulation continues");
  expect((await decodePackage(await loadRecovery())).snapshot).toEqual(first);
  session.world.dispose();
});

it("keeps running and restores the latest save when large recovery points fill the budget", async () => {
  const session = new Session(await Engine.load(bytes), compact);
  session.restart(27, compact);
  session.setRunning(true);
  // Model the uploaded checkpoint's compressed size without allocating six large blobs.
  vi.spyOn(Blob.prototype, "size", "get").mockReturnValue(55_419_868);
  try {
    for (let tick = 1; tick <= 6; tick++) {
      session.world.step(1);
      await session.save("automatic");
      expect(session.running).toBe(true);
    }
    expect((await listRecoveries()).map((r) => r.tick)).toEqual([6, 5, 4, 3]);
    expect((await decodePackage(await loadRecovery())).snapshot).toEqual(session.world.snapshot());
  } finally {
    session.world.dispose();
  }
});
