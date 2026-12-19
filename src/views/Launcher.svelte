<script lang="ts">
  import { onMount } from "svelte";
  import { _ } from "svelte-i18n";
  import { api } from "../lib/api";
  import { panel, heading, choice } from "../lib/page";
  import ApplyBar from "../components/ApplyBar.svelte";
  import StateNotices from "../components/StateNotices.svelte";
  import Notice from "../components/Notice.svelte";
  import Modal from "../components/Modal.svelte";

  interface Settings {
    launcherAnchor: string; launcherWidth: number; launcherLines: number; launcherRadius: number;
    noticeAnchor: string; noticeWidth: number; noticeSeconds: number; noticeRadius: number;
  }
  interface State { settings: Settings; canApply: boolean }
  const NOTICE_ANCHORS = ["top-left", "top-right", "bottom-left", "bottom-right"];

  let state: State | null = null;
  let saved: Settings | null = null;
  let draft: Settings | null = null;
  let message: string | null = null;
  let failed = "";
  let busy = false;
  let confirmReset = false;

  function take(next: State) {
    state = next;
    saved = { ...next.settings };
    draft = { ...next.settings };
  }
  onMount(async () => {
    try { take(await api.invoke<State>("read_launcher")); } catch (e) { failed = String(e); }
  });
  $: edited = !!draft && !!saved && JSON.stringify(draft) !== JSON.stringify(saved);

  async function run(command: string, args: Record<string, unknown>, done: string) {
    if (busy) return;
    busy = true; failed = ""; message = null;
    try { take(await api.invoke<State>(command, args)); message = done; }
    catch (e) { failed = $_("common.failed", { values: { reason: String(e) } }); }
    finally { busy = false; }
  }
  const apply = () => draft && run("apply_launcher", { settings: draft }, $_("launcher.applied"));
  const reset = () => { confirmReset = false; void run("reset_launcher", {}, $_("launcher.reset.done")); };
  const discard = () => saved && (draft = { ...saved });
  const slider = "w-full accent-primary";
</script>

<div class="flex flex-col gap-5 w-full">
  <StateNotices canApply={state?.canApply} {failed} />
  <Notice bind:message />
  {#if draft && state}
    <section class={panel}>
      <h3 class={heading}>{$_("launcher.launcher.title")}</h3>
      <p class="text-[0.78rem] text-text-muted">{$_("launcher.launcher.help")}</p>
      <div class="flex gap-3">
        <button class={choice(draft.launcherAnchor === "center")} on:click={() => draft && (draft.launcherAnchor = "center")}>{$_("launcher.launcher.center")}</button>
        <button class={choice(draft.launcherAnchor === "top")} on:click={() => draft && (draft.launcherAnchor = "top")}>{$_("launcher.launcher.top")}</button>
      </div>
      <div class="grid grid-cols-3 gap-6">
        <label class="flex flex-col gap-1.5">
          <span class="flex items-baseline justify-between"><span class={heading}>{$_("launcher.launcher.width")}</span><span class="font-mono text-[0.82rem] text-text-bright">{draft.launcherWidth}</span></span>
          <input type="range" class={slider} min="20" max="80" bind:value={draft.launcherWidth} />
        </label>
        <label class="flex flex-col gap-1.5">
          <span class="flex items-baseline justify-between"><span class={heading}>{$_("launcher.launcher.lines")}</span><span class="font-mono text-[0.82rem] text-text-bright">{draft.launcherLines}</span></span>
          <input type="range" class={slider} min="4" max="20" bind:value={draft.launcherLines} />
        </label>
        <label class="flex flex-col gap-1.5">
          <span class="flex items-baseline justify-between"><span class={heading}>{$_("launcher.launcher.radius")}</span><span class="font-mono text-[0.82rem] text-text-bright">{draft.launcherRadius}</span></span>
          <input type="range" class={slider} min="0" max="50" bind:value={draft.launcherRadius} />
        </label>
      </div>
    </section>

    <section class={panel}>
      <h3 class={heading}>{$_("launcher.notices.title")}</h3>
      <p class="text-[0.78rem] text-text-muted">{$_("launcher.notices.help")}</p>
      <div class="grid grid-cols-4 gap-3">
        {#each NOTICE_ANCHORS as a (a)}
          <button class={choice(draft.noticeAnchor === a)} on:click={() => draft && (draft.noticeAnchor = a)}>{$_(`launcher.notices.${a}`)}</button>
        {/each}
      </div>
      <div class="grid grid-cols-3 gap-6">
        <label class="flex flex-col gap-1.5">
          <span class="flex items-baseline justify-between"><span class={heading}>{$_("launcher.notices.width")}</span><span class="font-mono text-[0.82rem] text-text-bright">{draft.noticeWidth} px</span></span>
          <input type="range" class={slider} min="240" max="640" step="10" bind:value={draft.noticeWidth} />
        </label>
        <label class="flex flex-col gap-1.5">
          <span class="flex items-baseline justify-between"><span class={heading}>{$_("launcher.notices.seconds")}</span><span class="font-mono text-[0.82rem] text-text-bright">{draft.noticeSeconds === 0 ? "∞" : `${draft.noticeSeconds} s`}</span></span>
          <input type="range" class={slider} min="0" max="30" bind:value={draft.noticeSeconds} />
          <span class="text-[0.78rem] text-text-muted">{$_("launcher.notices.secondsHelp")}</span>
        </label>
        <label class="flex flex-col gap-1.5">
          <span class="flex items-baseline justify-between"><span class={heading}>{$_("launcher.notices.radius")}</span><span class="font-mono text-[0.82rem] text-text-bright">{draft.noticeRadius}</span></span>
          <input type="range" class={slider} min="0" max="30" bind:value={draft.noticeRadius} />
        </label>
      </div>
    </section>
    <ApplyBar {edited} {busy} writable={state.canApply} onApply={apply} onDiscard={discard} onReset={() => (confirmReset = true)} resetLabel={$_("launcher.reset.button")} />
  {/if}
</div>

{#if confirmReset}
  <Modal variant="warning" title={$_("launcher.reset.title")} confirmLabel={$_("launcher.reset.confirm")} onClose={() => (confirmReset = false)} onConfirm={reset}>
    {$_("launcher.reset.text")}
  </Modal>
{/if}
