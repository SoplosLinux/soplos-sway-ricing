<script lang="ts">
  // One piece of the bar, drawn small for the preview. Sizes are those of a 1920 px screen,
  // multiplied by `s`, the scale of the preview.
  export let id: string;
  /** The modules inside the block of the system. */
  export let system: string[] = [];
  export let s = 1;
  /** The thickness of the bar (height of a row, width of a column), in the pixels of the screen. */
  export let barHeight = 36;
  /** A bar at the left or the right lays its pieces in a column. */
  export let vertical = false;
  /** In the style of islands every block has a background of its own. */
  export let islands = false;
  /** The workspaces the bar always shows. */
  export let workspaces = 5;

  // In the bar of Soplos these have a block of their own; the logo and the workspaces do not.
  const BLOCKS = ["sway/window", "sway/scratchpad", "group/stats", "clock", "custom/power", "sway/mode", "sway/language", "bluetooth", "backlight", "temperature", "disk", "idle_inhibitor", "wlr/taskbar", "custom/terminal", "custom/files", "custom/browser"];
  $: block = islands || BLOCKS.includes(id);
  $: height = Math.max(barHeight - 10, 8) * s;
  // In a column what is wide is tall: the drawing of a piece is turned a quarter.
  const dot = (w: number, h: number, color: string, round = 3) =>
    vertical ? `width:${h * s}px;height:${w * s}px;border-radius:${round * s}px;background:${color};` : `width:${w * s}px;height:${h * s}px;border-radius:${round * s}px;background:${color};`;
  $: box = vertical ? `width:${height}px;flex-direction:column;` : `height:${height}px;`;
  $: pad = vertical ? `${8 * s}px 0` : `0 ${8 * s}px`;
  $: padPlain = vertical ? `${3 * s}px 0` : `0 ${3 * s}px`;
</script>

<div
  class="flex items-center justify-center shrink-0"
  style="{box}gap:{4 * s}px;{block ? `background:#2a2a2a;border-radius:${10 * s}px;padding:${pad};` : `padding:${padPlain};`}"
>
  {#if id === "custom/logo"}
    <span style="width:{18 * s}px;height:{18 * s}px;border-radius:{5 * s}px;background:linear-gradient(#ffc21f,#ff7a12);"></span>
  {:else if id === "sway/workspaces"}
    {#each Array.from({ length: workspaces || 1 }, (_, i) => i) as n}
      <span style={dot(14, 14, n === 0 ? "#ff7d2e" : "#8a8a8a66", 5)}></span>
    {/each}
  {:else if id === "sway/scratchpad"}
    <span style={dot(10, 10, "#ff7d2e", 3)}></span>
    <span style={dot(8, 6, "#e8e8e8aa", 2)}></span>
  {:else if id === "sway/window"}
    <span style={dot(90, 6, "#ff7d2e", 3)}></span>
  {:else if id === "group/stats"}
    {#each system as module}
      <span style={dot(14, 8, "#e8e8e8aa", 3)} title={module}></span>
    {/each}
    {#if system.length === 0}
      <span style={dot(14, 8, "#8a8a8a44", 3)}></span>
    {/if}
  {:else if id === "clock"}
    <span style={dot(34, 6, "#fec431", 3)}></span>
  {:else if id === "custom/power"}
    <span style="width:{12 * s}px;height:{12 * s}px;border-radius:50%;border:{Math.max(2 * s, 1)}px solid #ff7d2e;"></span>
  {:else if id === "wlr/taskbar"}
    {#each [0, 1, 2] as n}
      <span style={dot(18, 18, n === 0 ? "#ff7d2e" : "#e8e8e8aa", 5)}></span>
    {/each}
  {:else if id === "custom/terminal" || id === "custom/files" || id === "custom/browser"}
    <span style={dot(16, 16, "#e8e8e8aa", 4)}></span>
  {:else}
    <span style="width:{26 * s}px;height:{8 * s}px;border-radius:{3 * s}px;border:1px dashed #8a8a8a;"></span>
  {/if}
</div>
