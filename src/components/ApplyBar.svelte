<script lang="ts">
  import { _ } from "svelte-i18n";
  import { Save, RotateCcw } from "lucide-svelte";

  // The bar at the bottom of a page: back to the look of Soplos, discard, apply.
  export let edited: boolean;
  export let busy: boolean;
  export let writable: boolean;
  export let onApply: () => void;
  export let onDiscard: () => void;
  export let onReset: (() => void) | null = null;
  export let resetLabel = "";
</script>

<div class="sticky -bottom-6 z-10 flex flex-wrap items-center gap-3 rounded-lg border border-border bg-panel px-5 py-3">
  {#if onReset}
    <button
      class="flex items-center gap-2 px-3 py-2 rounded border border-border text-text hover:bg-surface-2 text-[0.82rem] disabled:opacity-40"
      disabled={busy || !writable}
      on:click={onReset}
    >
      <RotateCcw size={14} />
      {resetLabel}
    </button>
  {/if}
  <span class="flex-1 text-[0.78rem] {edited ? 'text-warning' : 'text-text-muted'}">{edited ? $_("common.unsaved") : ""}</span>
  {#if edited}
    <button class="px-3 py-2 rounded border border-border text-text hover:bg-surface-2 text-[0.82rem]" disabled={busy} on:click={onDiscard}>{$_("common.discard")}</button>
  {/if}
  <button
    class="flex items-center gap-2 px-4 py-2 rounded bg-primary hover:bg-primary-hover text-text-bright font-semibold text-[0.85rem] disabled:opacity-40"
    disabled={!edited || busy || !writable}
    on:click={onApply}
  >
    <Save size={14} />
    {$_("common.apply")}
  </button>
</div>
