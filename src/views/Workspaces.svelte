<script lang="ts">
  import { onMount } from "svelte";
  import { _ } from "svelte-i18n";
  import { Minus, Plus } from "lucide-svelte";
  import { api } from "../lib/api";
  import { panel, heading } from "../lib/page";
  import ApplyBar from "../components/ApplyBar.svelte";
  import StateNotices from "../components/StateNotices.svelte";
  import Notice from "../components/Notice.svelte";

  interface State { count: number; max: number; active: number[]; canApply: boolean }

  let state: State | null = null;
  let count = 10;
  let message: string | null = null;
  let failed = "";
  let busy = false;

  const take = (next: State) => { state = next; count = next.count; };
  onMount(async () => {
    try { take(await api.invoke<State>("read_workspaces")); } catch (e) { failed = String(e); }
  });

  $: edited = !!state && count !== state.count;
  // The keys of workspace k: 1..9, 0 for 10, and the same with Ctrl for 11..20.
  const keys = (k: number) => `${k > 10 ? "Super + Ctrl" : "Super"} + ${(k > 10 ? k - 10 : k) % 10}`;

  async function apply() {
    if (busy) return;
    busy = true; failed = ""; message = null;
    try { take(await api.invoke<State>("apply_workspaces", { count })); message = $_("workspaces.applied"); }
    catch (e) { failed = $_("common.failed", { values: { reason: String(e) } }); }
    finally { busy = false; }
  }
  const discard = () => state && (count = state.count);
  const stepper = "grid place-items-center w-9 h-9 rounded border border-border text-text hover:border-primary hover:text-primary disabled:opacity-30 disabled:pointer-events-none";
</script>

<div class="flex flex-col gap-5 w-full">
  <StateNotices canApply={state?.canApply} {failed} />
  <Notice bind:message />
  {#if state}
    <section class={panel}>
      <div class="flex flex-col gap-1">
        <h3 class={heading}>{$_("workspaces.count.title")}</h3>
        <p class="text-[0.78rem] text-text-muted">{$_("workspaces.count.help")}</p>
      </div>
      <div class="flex items-center gap-4">
        <button class={stepper} aria-label={$_("workspaces.count.less")} disabled={count <= 1} on:click={() => count--}><Minus size={16} /></button>
        <span class="min-w-10 text-center font-mono text-[1.4rem] text-text-bright">{count}</span>
        <button class={stepper} aria-label={$_("workspaces.count.more")} disabled={count >= state.max} on:click={() => count++}><Plus size={16} /></button>
      </div>
    </section>
    <section class={panel}>
      <h3 class={heading}>{$_("workspaces.keys.title")}</h3>
      <p class="text-[0.78rem] text-text-muted">{$_("workspaces.keys.help")}</p>
      {#if state.active.length}<p class="text-[0.78rem] text-primary">{$_("workspaces.keys.active")}</p>{/if}
      <div class="grid grid-cols-4 gap-2">
        {#each Array.from({ length: count }, (_, i) => i + 1) as k (k)}
          {@const on = state.active.includes(k)}
          <div class="rounded border bg-surface-2 px-3 py-2 flex items-baseline gap-2 {on ? 'border-primary' : 'border-border'}">
            <span class="font-mono text-[0.95rem] text-text-bright">{k}</span>
            <span class="text-[0.72rem] text-text-muted truncate">{keys(k)}</span>
          </div>
        {/each}
      </div>
    </section>
    <p class="text-[0.78rem] text-text-muted">{$_("workspaces.barNote")}</p>
    <ApplyBar {edited} {busy} writable={state.canApply} onApply={apply} onDiscard={discard} />
  {/if}
</div>
