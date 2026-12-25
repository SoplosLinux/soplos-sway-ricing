// The shortcuts the page shows: names for the commands, and the keys as they are written in
// the file of Sway (`$mod+Shift+q`) and as a person reads them (`Super + Shift + Q`).

export interface Shortcut { line: number; keys: string; command: string; defaultKeys: string | null }

export const readable = (keys: string): string[] =>
  keys.split("+").map((k) => (k === "$mod" || k.toLowerCase() === "mod4" ? "Super" : k.length === 1 ? k.toUpperCase() : (SIGNS[k] ?? accented(k) ?? k)));

// The keys whose name is not what is printed on them.
const SIGNS: Record<string, string> = {
  plus: "+", minus: "-", equal: "=", comma: ",", period: ".", slash: "/", backslash: "\\", semicolon: ";", colon: ":", apostrophe: "'",
  quotedbl: '"', grave: "`", bracketleft: "[", bracketright: "]", braceleft: "{", braceright: "}", parenleft: "(", parenright: ")",
  less: "<", greater: ">", ampersand: "&", asterisk: "*", at: "@", numbersign: "#", dollar: "$", percent: "%", exclam: "!", question: "?",
  underscore: "_", bar: "|", asciitilde: "~", asciicircum: "^", exclamdown: "¡", questiondown: "¿", masculine: "º", ordfeminine: "ª",
  section: "§", degree: "°", twosuperior: "²", sterling: "£", guillemotleft: "«", guillemotright: "»", ssharp: "ß", ae: "Æ", oe: "Œ",
  oslash: "Ø", lstroke: "Ł", dstroke: "Đ", eth: "Ð", thorn: "Þ", idotless: "ı",
  dead_acute: "´", dead_grave: "`", dead_circumflex: "^", dead_diaeresis: "¨", dead_tilde: "~", dead_cedilla: "¸", dead_caron: "ˇ",
  dead_abovering: "°",
  ...Object.fromEntries(
    ("a:А be:Б ve:В ghe:Г de:Д ie:Е io:Ё zhe:Ж ze:З i:И shorti:Й ka:К el:Л em:М en:Н o:О pe:П er:Р es:С te:Т u:У ef:Ф ha:Х " +
      "tse:Ц che:Ч sha:Ш shcha:Щ hardsign:Ъ yeru:Ы softsign:Ь e:Э yu:Ю ya:Я").split(" ").map((p) => [`Cyrillic_${p.split(":")[0]}`, p.split(":")[1]]),
  ),
};

const ACCENTS: Record<string, string> = {
  acute: "\u0301", grave: "\u0300", circumflex: "\u0302", tilde: "\u0303", diaeresis: "\u0308", ring: "\u030a", cedilla: "\u0327",
  caron: "\u030c", breve: "\u0306", ogonek: "\u0328", abovedot: "\u0307", doubleacute: "\u030b", macron: "\u0304",
};

/** `ntilde` is Ñ. */
function accented(key: string): string | null {
  const m = /^([a-z])([a-z]+)$/.exec(key);
  return m && ACCENTS[m[2]] ? (m[1].toUpperCase() + ACCENTS[m[2]]).normalize("NFC") : null;
}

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
