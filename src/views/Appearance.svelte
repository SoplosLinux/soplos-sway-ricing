<script lang="ts">
  import { onMount } from "svelte";
  import { _ } from "svelte-i18n";
  import { api } from "../lib/api";
  import { panel, heading } from "../lib/page";
  import Select from "../components/Select.svelte";
  import ApplyBar from "../components/ApplyBar.svelte";
  import StateNotices from "../components/StateNotices.svelte";
  import Notice from "../components/Notice.svelte";

  interface Look { icons: string; cursor: string; cursorSize: number; gtk: string; font: string; fontSize: number }
  interface State { look: Look; lists: { icons: string[]; cursors: string[]; gtk: string[]; fonts: string[] }; canApply: boolean }

  let state: State | null = null;
  let saved: Look | null = null;
  let draft: Look | null = null;
  let message: string | null = null;
  let failed = "";
  let busy = false;

  function take(next: State) {
    state = next;
    saved = { ...next.look };
    draft = { ...next.look };
  }
  onMount(async () => {
    try { take(await api.invoke<State>("read_appearance")); } catch (e) { failed = String(e); }
  });
  $: edited = !!draft && !!saved && JSON.stringify(draft) !== JSON.stringify(saved);

  // What is set now is always in the list, even when it is not installed any more.
  const withCurrent = (list: string[], now: string) => (now && !list.includes(now) ? [now, ...list] : list);

  async function apply() {
    if (busy || !draft) return;
    busy = true; failed = ""; message = null;
    try { take(await api.invoke<State>("apply_appearance", { look: draft })); message = $_("appearance.applied"); }
    catch (e) { failed = $_("common.failed", { values: { reason: String(e) } }); }
    finally { busy = false; }
  }
  const discard = () => saved && (draft = { ...saved });
</script>

<div class="flex flex-col gap-5 w-full">
  <StateNotices canApply={state?.canApply} {failed} />
  <Notice bind:message />
  {#if draft && state}
    <section class={panel}>
      <div class="grid grid-cols-2 gap-6">
        <div class="flex flex-col gap-1.5">
          <span class={heading}>{$_("appearance.icons.title")}</span>
          <Select bind:value={draft.icons} options={withCurrent(state.lists.icons, draft.icons)} label={$_("appearance.icons.title")} />
          <span class="text-[0.78rem] text-text-muted">{$_("appearance.icons.help")}</span>
        </div>
        <div class="flex flex-col gap-1.5">
          <span class={heading}>{$_("appearance.gtk.title")}</span>
          <Select bind:value={draft.gtk} options={withCurrent(state.lists.gtk, draft.gtk)} label={$_("appearance.gtk.title")} />
          <span class="text-[0.78rem] text-text-muted">{$_("appearance.gtk.help")}</span>
        </div>
      </div>
    </section>
    <section class={panel}>
      <div class="grid grid-cols-2 gap-6">
        <div class="flex flex-col gap-1.5">
          <span class={heading}>{$_("appearance.cursor.title")}</span>
          <Select bind:value={draft.cursor} options={withCurrent(state.lists.cursors, draft.cursor)} label={$_("appearance.cursor.title")} />
        </div>
        <label class="flex flex-col gap-1.5">
          <span class="flex items-baseline justify-between"><span class={heading}>{$_("appearance.cursor.size")}</span><span class="font-mono text-[0.82rem] text-text-bright">{draft.cursorSize} px</span></span>
          <input type="range" class="w-full accent-primary" min="16" max="64" step="2" bind:value={draft.cursorSize} />
        </label>
      </div>
    </section>
    <section class={panel}>
      <div class="grid grid-cols-2 gap-6">
        <div class="flex flex-col gap-1.5">
          <span class={heading}>{$_("appearance.font.title")}</span>
          <Select bind:value={draft.font} options={withCurrent(state.lists.fonts, draft.font)} label={$_("appearance.font.title")} />
        </div>
        <label class="flex flex-col gap-1.5">
          <span class="flex items-baseline justify-between"><span class={heading}>{$_("appearance.font.size")}</span><span class="font-mono text-[0.82rem] text-text-bright">{draft.fontSize}</span></span>
          <input type="range" class="w-full accent-primary" min="8" max="20" bind:value={draft.fontSize} />
        </label>
      </div>
      <p class="rounded border border-border px-4 py-3 text-text-bright" style="font-family:'{draft.font}';font-size:{draft.fontSize}px">{$_("appearance.font.sample")}</p>
    </section>
    <p class="text-[0.78rem] text-text-muted">{$_("appearance.note")}</p>
    <ApplyBar {edited} {busy} writable={state.canApply} onApply={apply} onDiscard={discard} />
  {/if}
</div>
