<script lang="ts">
  import { _ } from "svelte-i18n";
  import { Info } from "lucide-svelte";

  // The warnings every page shows on top: not a Sway session, and an error of the last action.
  export let canApply: boolean | undefined;
  export let failed = "";
</script>

{#if canApply === false}
  <p class="flex items-start gap-2 rounded border border-warning/40 bg-warning/10 px-4 py-2.5 text-[0.82rem] text-warning">
    <Info size={16} class="shrink-0 mt-0.5" />
    {$_("common.notSway")}
  </p>
{/if}
{#if failed}
  <p class="rounded border border-danger/50 bg-danger/10 px-4 py-2.5 text-[0.82rem] text-danger whitespace-pre-wrap">{failed}</p>
{/if}
