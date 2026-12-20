<script lang="ts">
  import { onMount } from "svelte";
  import { _ } from "svelte-i18n";
  import { ArrowUp, ArrowDown, ArrowLeft, ArrowRight, Plus, X, Check, Save, RotateCcw, Info, AlertTriangle } from "lucide-svelte";
  import { api } from "../lib/api";
  import {
    ZONES, HEIGHT, MARGIN, SYSTEM, BARS_MAX, available, add, across, clone, isDock, newBar, pieceKey, remove, same, shift, toggleSystem, withDock,
    type BarSettings, type BarState,
  } from "../lib/bar";
  import BarPiece from "../components/BarPiece.svelte";
  import Modal from "../components/Modal.svelte";
  import Notice from "../components/Notice.svelte";

  // The bar of Waybar. What is on the screen is the draft; nothing is written until it is applied.
  let state: BarState | null = null;
  let drafts: BarSettings[] = [];
  let saved: BarSettings[] = [];
  let selected = 0;
  let message: string | null = null;
  let failed = "";
  let busy = false;
  let confirmReset = false;
  let previewWidth = 0;

  function take(next: BarState) {
    state = next;
    saved = clone(next.bars);
    drafts = clone(next.bars);
    selected = Math.min(selected, next.bars.length - 1);
  }

  onMount(async () => {
    try {
      take(await api.invoke<BarState>("read_bar"));
    } catch (error) {
      failed = String(error);
    }
  });

  // The bar the controls change.
  $: draft = drafts[selected] ?? null;
  $: edited = !!state && !same(drafts, saved);
  $: s = previewWidth / 1920;
  $: free = draft && state ? available(draft, state.pieces) : [];
  $: systemList = draft && state ? [...state.systemModules, ...draft.system.filter((m) => !state!.systemModules.includes(m))] : [];
  $: writable = !!state && state.canApply && !state.error;

  async function run(command: string, args: Record<string, unknown> = {}, done = "") {
    if (busy) return;
    busy = true;
    failed = "";
    message = null;
    try {
      take(await api.invoke<BarState>(command, args));
      if (done) message = done;
    } catch (error) {
      failed = $_("bar.failed", { values: { reason: String(error) } });
    } finally {
      busy = false;
    }
  }

  const apply = () => run("apply_bar", { bars: drafts }, $_("bar.applied"));
  const reset = () => {
    confirmReset = false;
    void run("reset_bar", {}, $_("bar.reset.done"));
  };
  const discard = () => {
    drafts = clone(saved);
    selected = Math.min(selected, drafts.length - 1);
  };

  /** Puts a changed bar in the place of the one on screen. */
  const set = (next: BarSettings) => (drafts[selected] = next);
  const patch = (change: Partial<BarSettings>) => draft && set({ ...draft, ...change });

  function addBar() {
    drafts = [...drafts, newBar(drafts)];
    selected = drafts.length - 1;
  }
  function addDock() {
    drafts = withDock(drafts);
    selected = drafts.length - 1;
  }
  function removeBar() {
    drafts = drafts.filter((_, i) => i !== selected);
    selected = Math.max(0, selected - 1);
  }

  const barLabel = (b: BarSettings, i: number, t: (key: string, o?: any) => string) =>
    isDock(b) ? t("bar.panels.dock") : t("bar.panels.bar", { values: { n: i + 1 } });
  // Two bars on the same edge are drawn one after the other, as Waybar stacks them.
  const offset = (bars: BarSettings[], i: number) =>
    bars.slice(0, i).filter((b) => b.position === bars[i].position).reduce((sum, b) => sum + b.height + b.margin, 0) + bars[i].margin;

  const label = (id: string, t: (key: string) => string) => {
    const key = pieceKey(id);
    return key ? t(`bar.piece.${key}`) : id;
  };
  const systemLabel = (id: string, t: (key: string) => string) => (state?.systemModules.includes(id) ? t(`bar.system.${id}`) : id);

  const iconButton =
    "grid place-items-center w-6 h-6 rounded text-text-muted hover:bg-primary/15 hover:text-primary disabled:opacity-25 disabled:pointer-events-none";
  const small = "flex items-center gap-1.5 px-3 py-1.5 rounded border border-border text-[0.78rem] text-text hover:border-primary hover:text-primary disabled:opacity-40 disabled:pointer-events-none";
  const panel = "rounded-lg border border-border bg-surface px-5 py-4 flex flex-col gap-3";
  const heading = "text-[0.72rem] font-semibold tracking-[0.08em] uppercase text-text-muted/80";
  const choice = (on: boolean) =>
    `flex-1 px-4 py-2.5 rounded border text-[0.85rem] transition-colors ${on ? "border-primary bg-primary/10 text-text-bright font-semibold" : "border-border text-text hover:border-primary/60"}`;
</script>

<div class="flex flex-col gap-5 w-full">
  {#if state && state.error}
    <p class="flex items-start gap-2 rounded border border-danger/50 bg-danger/10 px-4 py-2.5 text-[0.82rem] text-danger">
      <AlertTriangle size={16} class="shrink-0 mt-0.5" />
      {$_("bar.broken", { values: { reason: state.error } })}
    </p>
  {:else if state && !state.canApply}
    <p class="flex items-start gap-2 rounded border border-warning/40 bg-warning/10 px-4 py-2.5 text-[0.82rem] text-warning">
      <Info size={16} class="shrink-0 mt-0.5" />
      {$_("bar.notSway")}
    </p>
  {:else if state && !state.exists}
    <p class="flex items-start gap-2 rounded border border-border bg-surface px-4 py-2.5 text-[0.82rem] text-text">
      <Info size={16} class="shrink-0 mt-0.5 text-primary" />
      {$_("bar.noFile")}
    </p>
  {/if}
  {#if failed}
    <p class="rounded border border-danger/50 bg-danger/10 px-4 py-2.5 text-[0.82rem] text-danger whitespace-pre-wrap">{failed}</p>
  {/if}
  <Notice bind:message />

  {#if draft && state}
    <!-- What the bar looks like with the draft, on a small screen. -->
    <section class={panel}>
      <h3 class={heading}>{$_("bar.preview")}</h3>
      <div
        bind:clientWidth={previewWidth}
        class="relative w-full max-w-[760px] mx-auto overflow-hidden rounded-lg border border-border"
        style="aspect-ratio:16/9;background-image:url('/assets/preview/wallpaper.jpg');background-size:cover;background-position:center;"
      >
        {#if s > 0}
          {#each drafts as b, n}
          <div
            class="absolute grid items-center"
            style="{b.position}:{offset(drafts, n) * s}px;left:{b.margin * s}px;right:{b.margin * s}px;height:{b.height * s}px;grid-template-columns:1fr auto 1fr;gap:{6 * s}px;{b.style === 'bar'
              ? `background:rgba(26,26,26,0.95);border-radius:${12 * s}px;`
              : ''}"
          >
            <div class="flex items-center min-w-0" style="gap:{4 * s}px;padding:0 {4 * s}px;">
              {#each b.left as id (id)}<BarPiece {id} system={b.system} {s} barHeight={b.height} islands={b.style === "islands"} workspaces={state.workspaces} />{/each}
            </div>
            <div class="flex items-center justify-center" style="gap:{4 * s}px;">
              {#each b.center as id (id)}<BarPiece {id} system={b.system} {s} barHeight={b.height} islands={b.style === "islands"} workspaces={state.workspaces} />{/each}
            </div>
            <div class="flex items-center justify-end min-w-0" style="gap:{4 * s}px;padding:0 {4 * s}px;">
              {#each b.right as id (id)}<BarPiece {id} system={b.system} {s} barHeight={b.height} islands={b.style === "islands"} workspaces={state.workspaces} />{/each}
            </div>
          </div>
          {/each}
        {/if}
      </div>
    </section>

    <section class={panel}>
      <div class="flex flex-col gap-1">
        <h3 class={heading}>{$_("bar.panels.title")}</h3>
        <p class="text-[0.78rem] text-text-muted">{$_("bar.panels.help")}</p>
      </div>
      <div class="flex gap-3">
        {#each drafts as b, i}
          <button class={choice(selected === i)} on:click={() => (selected = i)}>{barLabel(b, i, $_)}</button>
        {/each}
      </div>
      <div class="flex flex-wrap gap-2">
        <button class={small} disabled={drafts.length >= BARS_MAX} on:click={addBar}><Plus size={13} />{$_("bar.panels.addBar")}</button>
        <button class={small} disabled={drafts.length >= BARS_MAX || drafts.some(isDock)} on:click={addDock}><Plus size={13} />{$_("bar.panels.addDock")}</button>
        <button class={small} disabled={drafts.length <= 1} on:click={removeBar}><X size={13} />{$_("bar.panels.remove")}</button>
      </div>
    </section>

    <section class={panel}>
      <div class="flex flex-col gap-1">
        <h3 class={heading}>{$_("bar.position.title")}</h3>
        <p class="text-[0.78rem] text-text-muted">{$_("bar.position.help")}</p>
      </div>
      <div class="flex gap-3">
        <button class={choice(draft.position === "top")} on:click={() => patch({ position: "top" })}>{$_("bar.position.top")}</button>
        <button class={choice(draft.position === "bottom")} on:click={() => patch({ position: "bottom" })}>{$_("bar.position.bottom")}</button>
      </div>
    </section>

    <section class={panel}>
      <div class="flex flex-col gap-1">
        <h3 class={heading}>{$_("bar.style.title")}</h3>
        <p class="text-[0.78rem] text-text-muted">{$_("bar.style.help")}</p>
      </div>
      <div class="flex gap-3">
        <button class={choice(draft.style === "bar")} on:click={() => patch({ style: "bar" })}>{$_("bar.style.bar")}</button>
        <button class={choice(draft.style === "islands")} on:click={() => patch({ style: "islands" })}>{$_("bar.style.islands")}</button>
      </div>
    </section>

    <section class={panel}>
      <div class="grid grid-cols-2 gap-6">
        <label class="flex flex-col gap-1.5">
          <span class="flex items-baseline justify-between">
            <span class={heading}>{$_("bar.height.title")}</span>
            <span class="font-mono text-[0.82rem] text-text-bright">{draft.height} px</span>
          </span>
          <input type="range" class="w-full accent-primary" min={HEIGHT.min} max={HEIGHT.max} step="1" bind:value={drafts[selected].height} />
          <span class="text-[0.78rem] text-text-muted">{$_("bar.height.help")}</span>
        </label>
        <label class="flex flex-col gap-1.5">
          <span class="flex items-baseline justify-between">
            <span class={heading}>{$_("bar.margin.title")}</span>
            <span class="font-mono text-[0.82rem] text-text-bright">{draft.margin} px</span>
          </span>
          <input type="range" class="w-full accent-primary" min={MARGIN.min} max={MARGIN.max} step="1" bind:value={drafts[selected].margin} />
          <span class="text-[0.78rem] text-text-muted">{$_("bar.margin.help")}</span>
        </label>
      </div>
    </section>

    <section class={panel}>
      <div class="flex flex-col gap-1">
        <h3 class={heading}>{$_("bar.pieces.title")}</h3>
        <p class="text-[0.78rem] text-text-muted">{$_("bar.pieces.help")}</p>
      </div>
      <div class="grid grid-cols-3 gap-3 items-start">
        {#each ZONES as zone (zone)}
          <div class="flex flex-col gap-2 rounded-lg border border-border bg-dark/30 p-2.5">
            <h4 class="text-[0.7rem] font-semibold uppercase tracking-wide text-text-muted">{$_(`bar.pieces.${zone}`)}</h4>
            {#if draft[zone].length === 0}
              <p class="text-[0.78rem] text-text-muted px-1 py-2">{$_("bar.pieces.none")}</p>
            {/if}
            {#each draft[zone] as id, i (id)}
              <div class="rounded border border-border bg-surface-2 px-2 py-1.5 flex flex-col gap-1.5">
                <div class="flex items-center gap-0.5">
                  <span class="flex-1 min-w-0 truncate text-[0.82rem] text-text-bright" title={id}>{label(id, $_)}</span>
                  <button class={iconButton} title={$_("bar.pieces.moveUp")} disabled={i === 0} on:click={() => draft && set(shift(draft, zone, i, -1))}><ArrowUp size={13} /></button>
                  <button class={iconButton} title={$_("bar.pieces.moveDown")} disabled={i === draft[zone].length - 1} on:click={() => draft && set(shift(draft, zone, i, 1))}><ArrowDown size={13} /></button>
                  <button class={iconButton} title={$_("bar.pieces.moveLeft")} disabled={zone === "left"} on:click={() => draft && set(across(draft, zone, i, -1))}><ArrowLeft size={13} /></button>
                  <button class={iconButton} title={$_("bar.pieces.moveRight")} disabled={zone === "right"} on:click={() => draft && set(across(draft, zone, i, 1))}><ArrowRight size={13} /></button>
                  <button class={iconButton} title={$_("bar.pieces.remove")} on:click={() => draft && set(remove(draft, id))}><X size={13} /></button>
                </div>
                {#if id === SYSTEM}
                  <div class="flex flex-wrap gap-1 pt-0.5" title={$_("bar.system.help")}>
                    {#each systemList as module (module)}
                      {@const on = draft.system.includes(module)}
                      <button
                        class="flex items-center gap-1 px-2 py-0.5 rounded-full border text-[0.7rem] transition-colors {on
                          ? 'border-primary/50 bg-primary/15 text-primary'
                          : 'border-border text-text-muted hover:text-text-bright'}"
                        on:click={() => draft && state && set(toggleSystem(draft, module, state.systemModules))}
                      >
                        {#if on}<Check size={10} />{/if}
                        {systemLabel(module, $_)}
                      </button>
                    {/each}
                  </div>
                {/if}
              </div>
            {/each}
          </div>
        {/each}
      </div>

      {#if free.length}
        <div class="flex flex-col gap-2 rounded-lg border border-dashed border-border p-3">
          <h4 class="text-[0.7rem] font-semibold uppercase tracking-wide text-text-muted">{$_("bar.pieces.available")}</h4>
          {#each free as id (id)}
            <div class="flex items-center gap-2">
              <span class="flex-1 min-w-0 truncate text-[0.82rem] text-text">{label(id, $_)}</span>
              <span class="text-[0.72rem] text-text-muted">{$_("bar.pieces.add")}</span>
              {#each ZONES as zone (zone)}
                <button
                  class="px-2.5 py-1 rounded border border-border text-[0.74rem] text-text hover:border-primary hover:text-primary"
                  on:click={() => draft && set(add(draft, id, zone))}
                >
                  {$_(`bar.pieces.${zone}`)}
                </button>
              {/each}
            </div>
          {/each}
        </div>
      {/if}
    </section>

    <!-- Apply, discard, and back to the look of Soplos. -->
    <div class="sticky -bottom-6 z-10 flex flex-wrap items-center gap-3 rounded-lg border border-border bg-panel px-5 py-3">
      <button
        class="flex items-center gap-2 px-3 py-2 rounded border border-border text-text hover:bg-surface-2 text-[0.82rem] disabled:opacity-40"
        disabled={busy || !writable}
        on:click={() => (confirmReset = true)}
      >
        <RotateCcw size={14} />
        {$_("bar.reset.button")}
      </button>
      <span class="flex-1 text-[0.78rem] {edited ? 'text-warning' : 'text-text-muted'}">{edited ? $_("bar.unsaved") : ""}</span>
      {#if edited}
        <button class="px-3 py-2 rounded border border-border text-text hover:bg-surface-2 text-[0.82rem]" disabled={busy} on:click={discard}>{$_("bar.discard")}</button>
      {/if}
      <button
        class="flex items-center gap-2 px-4 py-2 rounded bg-primary hover:bg-primary-hover text-text-bright font-semibold text-[0.85rem] disabled:opacity-40"
        disabled={!edited || busy || !writable}
        on:click={apply}
      >
        <Save size={14} />
        {$_("bar.apply")}
      </button>
    </div>
  {/if}
</div>

{#if confirmReset}
  <Modal
    variant="warning"
    title={$_("bar.reset.title")}
    confirmLabel={$_("bar.reset.confirm")}
    onClose={() => (confirmReset = false)}
    onConfirm={reset}
  >
    {$_("bar.reset.text")}
  </Modal>
{/if}
