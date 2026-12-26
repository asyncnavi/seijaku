import type { Seed } from "@seijaku/audio-controller";
import { OPEN, type Plan, parsePlan } from "./timer.ts";

export interface Settings {
  /** Kept during silence, so that the same session can continue. */
  readonly presetId: string;
  /** The chosen variation of each soundscape, counted from 0. One that is missing plays the first. */
  readonly variations: Readonly<Record<string, number>>;
  readonly silent: boolean;
  readonly volume: number;
  readonly seed: Seed;
  readonly timer: Plan;
}

/** The seed is random on a first visit. */
export const DEFAULTS = { presetId: "midnight-kernel", variations: {}, silent: false, volume: 0.6, timer: OPEN } as const;

const DATABASE = "seijaku";
/** The name before the product was renamed. */
const OLD_DATABASE = "flowctl";
const STORE = "settings";
const KEY = "current";

/** What the settings need to know about each soundscape. */
export interface Known {
  readonly id: string;
  readonly variations: number;
}

const isUint32 = (x: unknown): x is number => Number.isInteger(x) && (x as number) >= 0 && (x as number) <= 0xffffffff;

/** Saved data may come from an older version, so check every field. */
export function parseSettings(value: unknown, defaults: Settings, known: readonly Known[]): Settings {
  if (typeof value !== "object" || value === null) return defaults;
  const { presetId, variations, silent, volume, seed, timer } = value as Record<string, unknown>;
  return {
    presetId: known.find((p) => p.id === presetId)?.id ?? defaults.presetId,
    variations: parseVariations(variations, known),
    // The first version stored silence as a missing preset.
    silent: typeof silent === "boolean" ? silent : presetId === undefined,
    volume: typeof volume === "number" && volume >= 0 && volume <= 1 ? volume : defaults.volume,
    seed: Array.isArray(seed) && seed.length === 2 && isUint32(seed[0]) && isUint32(seed[1]) ? [seed[0], seed[1]] : defaults.seed,
    timer: parsePlan(timer),
  };
}

function parseVariations(value: unknown, known: readonly Known[]): Record<string, number> {
  if (typeof value !== "object" || value === null) return {};
  const saved = value as Record<string, unknown>;
  return Object.fromEntries(
    known.flatMap(({ id, variations }) => {
      const n = saved[id];
      return isUint32(n) && n > 0 && n < variations ? [[id, n]] : [];
    }),
  );
}

function request<T>(name: string, mode: IDBTransactionMode, run: (store: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    const open = indexedDB.open(name, 1);
    open.onupgradeneeded = () => {
      if (name === OLD_DATABASE) open.transaction?.abort();
      else open.result.createObjectStore(STORE);
    };
    open.onerror = () => reject(open.error);
    open.onsuccess = () => {
      const db = open.result;
      const transaction = db.transaction(STORE, mode);
      const result = run(transaction.objectStore(STORE));
      transaction.oncomplete = () => {
        db.close();
        resolve(result.result);
      };
      transaction.onabort = () => {
        db.close();
        reject(transaction.error);
      };
    };
  });
}

/** Undefined when there is nothing to move. */
async function moveOldSettings(): Promise<unknown> {
  const old = await request(OLD_DATABASE, "readonly", (store) => store.get(KEY)).catch(() => undefined);
  if (old === undefined) return undefined;
  await request(DATABASE, "readwrite", (store) => store.put(old, KEY));
  indexedDB.deleteDatabase(OLD_DATABASE);
  return old;
}

/** Private windows can block storage. The app works without it. */
export async function loadSettings(defaults: Settings, known: readonly Known[]): Promise<Settings> {
  try {
    const saved = (await request(DATABASE, "readonly", (store) => store.get(KEY))) ?? (await moveOldSettings());
    return parseSettings(saved, defaults, known);
  } catch {
    return defaults;
  }
}

export async function saveSettings(settings: Settings): Promise<void> {
  try {
    await request(DATABASE, "readwrite", (store) => store.put(settings, KEY));
  } catch {
    // Nothing useful to do: the next visit starts from the defaults.
  }
}
