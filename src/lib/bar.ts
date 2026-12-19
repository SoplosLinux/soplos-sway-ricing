// The settings of the bar as the backend gives them (src-tauri/src/bar_model.rs), and what the
// page does with the lists of pieces. Every function gives a new object: the old one is not changed.

export type Zone = "left" | "center" | "right";
export const ZONES: Zone[] = ["left", "center", "right"];

export interface BarSettings {
  position: "top" | "bottom";
  style: "bar" | "islands";
  height: number;
  margin: number;
  left: string[];
  center: string[];
  right: string[];
  system: string[];
}

export interface BarState {
  settings: BarSettings;
  exists: boolean;
  canApply: boolean;
  error: string | null;
  pieces: string[];
  systemModules: string[];
}

export const HEIGHT = { min: 24, max: 56 };
export const MARGIN = { min: 0, max: 24 };
export const SYSTEM = "group/stats";

const KEYS: Record<string, string> = {
  "custom/logo": "logo",
  "sway/workspaces": "workspaces",
  "sway/scratchpad": "scratchpad",
  "sway/window": "window",
  "group/stats": "stats",
  clock: "clock",
  "custom/power": "power",
  "sway/mode": "mode",
  "sway/language": "language",
  bluetooth: "bluetooth",
  backlight: "backlight",
  temperature: "temperature",
  disk: "disk",
  idle_inhibitor: "idle",
};

/** The word the interface has for a piece, or null when it is one of the user's own. */
export const pieceKey = (id: string): string | null => KEYS[id] ?? null;

export const clone = (s: BarSettings): BarSettings => JSON.parse(JSON.stringify(s));
export const same = (a: BarSettings, b: BarSettings): boolean => JSON.stringify(a) === JSON.stringify(b);

/** Every piece that is in the bar, in the order of the zones. */
export const placed = (s: BarSettings): string[] => [...s.left, ...s.center, ...s.right];

/** The pieces the page knows that are not in the bar. */
export const available = (s: BarSettings, known: string[]): string[] => known.filter((id) => !placed(s).includes(id));

export function remove(s: BarSettings, id: string): BarSettings {
  const next = clone(s);
  for (const zone of ZONES) next[zone] = next[zone].filter((p) => p !== id);
  return next;
}

export function add(s: BarSettings, id: string, zone: Zone): BarSettings {
  const next = remove(s, id);
  next[zone].push(id);
  return next;
}

/** Moves a piece up or down inside its zone. */
export function shift(s: BarSettings, zone: Zone, index: number, delta: -1 | 1): BarSettings {
  const next = clone(s);
  const to = index + delta;
  if (to < 0 || to >= next[zone].length) return next;
  [next[zone][index], next[zone][to]] = [next[zone][to], next[zone][index]];
  return next;
}

/** Moves a piece to the zone beside it; it goes to the end (or the start, going left). */
export function across(s: BarSettings, zone: Zone, index: number, delta: -1 | 1): BarSettings {
  const target = ZONES[ZONES.indexOf(zone) + delta];
  if (!target) return clone(s);
  const next = clone(s);
  const [id] = next[zone].splice(index, 1);
  if (delta < 0) next[target].push(id);
  else next[target].unshift(id);
  return next;
}

/** A module of the system block in or out of it, keeping the order the page knows. */
export function toggleSystem(s: BarSettings, id: string, known: string[]): BarSettings {
  const next = clone(s);
  if (next.system.includes(id)) next.system = next.system.filter((m) => m !== id);
  else next.system = [...known.filter((m) => m === id || next.system.includes(m)), ...next.system.filter((m) => !known.includes(m))];
  return next;
}
