<script lang="ts">
  import { onMount } from "svelte";
  import { _ } from "svelte-i18n";
  import { Save, RotateCcw, Info, AlertTriangle } from "lucide-svelte";
  import { api } from "../lib/api";
  import Modal from "../components/Modal.svelte";
  import Notice from "../components/Notice.svelte";

  interface WindowSettings { border: number; gapsInner: number; gapsOuter: number; focusFollowsMouse: boolean }
  interface WindowState { settings: WindowSettings; exists: boolean; canApply: boolean; error: string | null }

  // The windows of Sway. What is on the screen is the draft; nothing is written until it is applied.
  let state: WindowState | null = null;
  let draft: WindowSettings | null = null;
  let saved: WindowSettings | null = null;
  let message: string | null = null;
  let failed = "";
  let busy = false;
  let confirmReset = false;
  let previewWidth = 0;

  const copy = (s: WindowSettings): WindowSettings => ({ ...s });
  function take(next: WindowState) {
    state = next;
    saved = copy(next.settings);
    draft = copy(next.settings);
  }

  onMount(async () => {
    try {
      take(await api.invoke<WindowState>("read_windows"));
    } catch (error) {
      failed = String(error);
    }
  });

  $: edited = !!draft && !!saved && JSON.stringify(draft) !== JSON.stringify(saved);
  $: s = previewWidth / 1920;
  $: writable = !!state && state.canApply && !state.error;

  async function run(command: string, args: Record<string, unknown> = {}, done = "") {
    if (busy) return;
    busy = true;
    failed = "";
    message = null;
    try {
      take(await api.invoke<WindowState>(command, args));
      if (done) message = done;
    } catch (error) {
      failed = $_("windows.failed", { values: { reason: String(error) } });
    } finally {
      busy = false;
    }
  }

  const apply = () => draft && run("apply_windows", { settings: draft }, $_("windows.applied"));
  const reset = () => {
    confirmReset = false;
    void run("reset_windows", {}, $_("windows.reset.done"));
  };
  const discard = () => saved && (draft = copy(saved));

  const panel = "rounded-lg border border-border bg-surface px-5 py-4 flex flex-col gap-3";
  const heading = "text-[0.72rem] font-semibold tracking-[0.08em] uppercase text-text-muted/80";
  const choice = (on: boolean) =>
    `flex-1 px-4 py-2.5 rounded border text-[0.85rem] transition-colors ${on ? "border-primary bg-primary/10 text-text-bright font-semibold" : "border-border text-text hover:border-primary/60"}`;
</script>

<div class="flex flex-col gap-5 w-full">
  {#if state && state.error}
    <p class="flex items-start gap-2 rounded border border-danger/50 bg-danger/10 px-4 py-2.5 text-[0.82rem] text-danger">
      <AlertTriangle size={16} class="shrink-0 mt-0.5" />
      {$_("windows.broken", { values: { reason: state.error } })}
    </p>
  {:else if state && !state.canApply}
    <p class="flex items-start gap-2 rounded border border-warning/40 bg-warning/10 px-4 py-2.5 text-[0.82rem] text-warning">
      <Info size={16} class="shrink-0 mt-0.5" />
      {$_("windows.notSway")}
    </p>
  {:else if state && !state.exists}
    <p class="flex items-start gap-2 rounded border border-border bg-surface px-4 py-2.5 text-[0.82rem] text-text">
      <Info size={16} class="shrink-0 mt-0.5 text-primary" />
      {$_("windows.noFile")}
    </p>
  {/if}
  {#if failed}
    <p class="rounded border border-danger/50 bg-danger/10 px-4 py-2.5 text-[0.82rem] text-danger whitespace-pre-wrap">{failed}</p>
  {/if}
  <Notice bind:message />

  {#if draft && state}
    <section class={panel}>
      <h3 class={heading}>{$_("windows.preview")}</h3>
      <div
        bind:clientWidth={previewWidth}
        class="relative w-full max-w-[760px] mx-auto overflow-hidden rounded-lg border border-border"
        style="aspect-ratio:16/9;background-image:url('/assets/preview/wallpaper.jpg');background-size:cover;background-position:center;"
      >
        {#if s > 0}
          <!-- Three windows tiled: one on the left, two on the right; the middle one has the focus. -->
          <div class="absolute inset-0 flex" style="padding:{draft.gapsOuter * s}px;gap:{draft.gapsInner * s}px;">
            <div class="flex-1 bg-surface-2/95" style="border:{draft.border * s}px solid #4a4a4a;"></div>
            <div class="flex-1 flex flex-col" style="gap:{draft.gapsInner * s}px;">
              <div class="flex-1 bg-surface-2/95" style="border:{draft.border * s}px solid #f08a24;"></div>
              <div class="flex-1 bg-surface-2/95" style="border:{draft.border * s}px solid #4a4a4a;"></div>
            </div>
          </div>
        {/if}
      </div>
    </section>

    <section class={panel}>
      <div class="grid grid-cols-3 gap-6">
        <label class="flex flex-col gap-1.5">
          <span class="flex items-baseline justify-between">
            <span class={heading}>{$_("windows.border.title")}</span>
            <span class="font-mono text-[0.82rem] text-text-bright">{draft.border} px</span>
          </span>
          <input type="range" class="w-full accent-primary" min="0" max="8" step="1" bind:value={draft.border} />
          <span class="text-[0.78rem] text-text-muted">{$_("windows.border.help")}</span>
        </label>
        <label class="flex flex-col gap-1.5">
          <span class="flex items-baseline justify-between">
            <span class={heading}>{$_("windows.inner.title")}</span>
            <span class="font-mono text-[0.82rem] text-text-bright">{draft.gapsInner} px</span>
          </span>
          <input type="range" class="w-full accent-primary" min="0" max="40" step="1" bind:value={draft.gapsInner} />
          <span class="text-[0.78rem] text-text-muted">{$_("windows.inner.help")}</span>
        </label>
        <label class="flex flex-col gap-1.5">
          <span class="flex items-baseline justify-between">
            <span class={heading}>{$_("windows.outer.title")}</span>
            <span class="font-mono text-[0.82rem] text-text-bright">{draft.gapsOuter} px</span>
          </span>
          <input type="range" class="w-full accent-primary" min="0" max="40" step="1" bind:value={draft.gapsOuter} />
          <span class="text-[0.78rem] text-text-muted">{$_("windows.outer.help")}</span>
        </label>
      </div>
    </section>

    <section class={panel}>
      <div class="flex flex-col gap-1">
        <h3 class={heading}>{$_("windows.focus.title")}</h3>
        <p class="text-[0.78rem] text-text-muted">{$_("windows.focus.help")}</p>
      </div>
      <div class="flex gap-3">
        <button class={choice(!draft.focusFollowsMouse)} on:click={() => draft && (draft.focusFollowsMouse = false)}>{$_("windows.focus.click")}</button>
        <button class={choice(draft.focusFollowsMouse)} on:click={() => draft && (draft.focusFollowsMouse = true)}>{$_("windows.focus.follow")}</button>
      </div>
    </section>

    <div class="sticky -bottom-6 z-10 flex flex-wrap items-center gap-3 rounded-lg border border-border bg-panel px-5 py-3">
      <button
        class="flex items-center gap-2 px-3 py-2 rounded border border-border text-text hover:bg-surface-2 text-[0.82rem] disabled:opacity-40"
        disabled={busy || !writable}
        on:click={() => (confirmReset = true)}
      >
        <RotateCcw size={14} />
        {$_("windows.reset.button")}
      </button>
      <span class="flex-1 text-[0.78rem] {edited ? 'text-warning' : 'text-text-muted'}">{edited ? $_("windows.unsaved") : ""}</span>
      {#if edited}
        <button class="px-3 py-2 rounded border border-border text-text hover:bg-surface-2 text-[0.82rem]" disabled={busy} on:click={discard}>{$_("windows.discard")}</button>
      {/if}
      <button
        class="flex items-center gap-2 px-4 py-2 rounded bg-primary hover:bg-primary-hover text-text-bright font-semibold text-[0.85rem] disabled:opacity-40"
        disabled={!edited || busy || !writable}
        on:click={apply}
      >
        <Save size={14} />
        {$_("windows.apply")}
      </button>
    </div>
  {/if}
</div>

{#if confirmReset}
  <Modal variant="warning" title={$_("windows.reset.title")} confirmLabel={$_("windows.reset.confirm")} onClose={() => (confirmReset = false)} onConfirm={reset}>
    {$_("windows.reset.text")}
  </Modal>
{/if}
