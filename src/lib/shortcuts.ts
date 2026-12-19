// The shortcuts the page shows: names for the commands, and the keys as they are written in
// the file of Sway (`$mod+Shift+q`) and as a person reads them (`Super + Shift + Q`).

export interface Shortcut { line: number; keys: string; command: string; defaultKeys: string | null }

export const readable = (keys: string): string[] =>
  keys.split("+").map((k) => (k === "$mod" || k.toLowerCase() === "mod4" ? "Super" : k.length === 1 ? k.toUpperCase() : k));

const DIRS = ["left", "right", "up", "down"];

/** The i18n key (and its values) that names a command, or null to show the command itself. */
export function describe(command: string): { key: string; values?: Record<string, string> } | null {
  const c = command.trim();
  const fixed: Record<string, string> = {
    kill: "kill", reload: "reload", fullscreen: "fullscreen", "floating toggle": "floating", "focus mode_toggle": "focusToggle",
    "focus parent": "focusParent", "scratchpad show": "scratchShow", "move scratchpad": "scratchMove", splith: "splitH", splitv: "splitV",
    "layout stacking": "stacking", "layout tabbed": "tabbed", "layout toggle split": "toggleSplit", 'mode "resize"': "resize",
    "exec $menu": "launcher", "exec $lock": "lock", "exec $term": "terminal", "exec /usr/bin/soplos-terminal": "terminal",
    "exec /usr/bin/soplos-powermenu": "powermenu", "exec soplos-shortcuts": "shortcuts", "exec soplos-wallpaper": "wallpaper",
    "exec thunar": "files", "exec firefox": "browser", "exec soplos-screenshot": "screenshot", "exec soplos-screenshot region": "screenshotRegion",
    "exec soplos-color-picker": "colorPicker",
    "exec swayosd-client --output-volume mute-toggle": "mute", "exec swayosd-client --output-volume lower": "volumeDown",
    "exec swayosd-client --output-volume raise": "volumeUp", "exec swayosd-client --input-volume mute-toggle": "micMute",
    "exec swayosd-client --brightness lower": "brightnessDown", "exec swayosd-client --brightness raise": "brightnessUp",
  };
  if (fixed[c]) return { key: fixed[c] };
  let m = /^focus (left|right|up|down)$/.exec(c);
  if (m) return { key: "focus", values: { dir: m[1] } };
  m = /^move (left|right|up|down)$/.exec(c);
  if (m) return { key: "move", values: { dir: m[1] } };
  m = /^workspace number (\d+)$/.exec(c);
  if (m) return { key: "workspace", values: { n: m[1] } };
  m = /^move container to workspace number (\d+)$/.exec(c);
  if (m) return { key: "carry", values: { n: m[1] } };
  return null;
}
export { DIRS };

// The key of the keyboard, by its position (`event.code`), as Sway names it.
const NAMED: Record<string, string> = {
  Enter: "Return", NumpadEnter: "KP_Enter", Escape: "Escape", Space: "space", Tab: "Tab", Backspace: "BackSpace", Delete: "Delete",
  Minus: "minus", Equal: "equal", Comma: "comma", Period: "period", Slash: "slash", Backslash: "backslash", Semicolon: "semicolon",
  Quote: "apostrophe", Backquote: "grave", BracketLeft: "bracketleft", BracketRight: "bracketright", Home: "Home", End: "End",
  PageUp: "Prior", PageDown: "Next", ArrowLeft: "Left", ArrowRight: "Right", ArrowUp: "Up", ArrowDown: "Down", PrintScreen: "Print",
  NumpadSubtract: "KP_Subtract", NumpadAdd: "KP_Add",
};

export function swayKey(code: string): string | null {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3).toLowerCase();
  if (/^Digit\d$/.test(code)) return code.slice(5);
  if (/^F([1-9]|1\d|2[0-4])$/.test(code)) return code;
  return NAMED[code] ?? null;
}
