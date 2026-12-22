// The settings of the bar as the backend gives them (src-tauri/src/bar_model.rs), and what the
// page does with the lists of pieces. Every function gives a new object: the old one is not changed.

export type Zone = "left" | "center" | "right";
export const ZONES: Zone[] = ["left", "center", "right"];

export type Position = "top" | "bottom" | "left" | "right";
export const POSITIONS: Position[] = ["top", "bottom", "left", "right"];

/** A bar at the left or the right is a column: it has a width instead of a height. */
export const isVertical = (p: Position): boolean => p === "left" || p === "right";

export interface BarSettings {
  name: string;
  /** Its place in the file; null for a bar that is not there yet. */
  origin: number | null;
  position: Position;
  style: "bar" | "islands";
  /** How thick the bar is: its height in a row, its width in a column. */
  height: number;
  margin: number;
  left: string[];
  center: string[];
  right: string[];
  system: string[];
}

export interface BarState {
  bars: BarSettings[];
  workspaces: number;
  exists: boolean;
  canApply: boolean;
  error: string | null;
  pieces: string[];
  systemModules: string[];
}

export const HEIGHT = { min: 24, max: 56 };
export const WIDTH = { min: 24, max: 96 };
/** The range of the thickness of a bar, by the way it lies. */
export const thickness = (p: Position) => (isVertical(p) ? WIDTH : HEIGHT);
export const MARGIN = { min: 0, max: 24 };
export const SYSTEM = "group/stats";
export const BARS_MAX = 4;
export const TASKBAR = "wlr/taskbar";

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
  "wlr/taskbar": "taskbar",
  "custom/terminal": "terminal",
  "custom/files": "files",
  "custom/browser": "browser",
};

/** The word the interface has for a piece, or null when it is one of the user's own. */
export const pieceKey = (id: string): string | null => KEYS[id] ?? null;

export const clone = <T>(s: T): T => JSON.parse(JSON.stringify(s));
export const same = <T>(a: T, b: T): boolean => JSON.stringify(a) === JSON.stringify(b);

export const isDock = (s: BarSettings): boolean => [...s.left, ...s.center, ...s.right].includes(TASKBAR);

/** A second bar, on the edge the first one leaves free. */
export const newBar = (bars: BarSettings[]): BarSettings => ({
  name: "panel",
  origin: null,
  position: bars[0]?.position === "top" ? "bottom" : "top",
  style: "bar",
  height: 32,
  margin: 6,
  left: ["sway/workspaces", "sway/window"],
  center: ["clock"],
  right: ["group/stats"],
  system: ["pulseaudio", "tray", "battery"],
});

/** A dock at the bottom: the launchers and the open windows. The bars that were there go up. */
export const withDock = (bars: BarSettings[]): BarSettings[] => [
  ...bars.map((b) => ({ ...clone(b), position: "top" as const })),
  {
    name: "dock",
    origin: null,
    position: "bottom",
    style: "islands",
    height: 44,
    margin: 6,
    left: [],
    center: ["custom/logo", "custom/terminal", "custom/files", "custom/browser", TASKBAR],
    right: [],
    system: [],
  },
];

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
