<script lang="ts">
  import { onMount } from "svelte";
  import { _ } from "svelte-i18n";
  import { api } from "../lib/api";
  import { panel, heading, choice } from "../lib/page";
  import ImageFolder from "../components/ImageFolder.svelte";
  import ApplyBar from "../components/ApplyBar.svelte";
  import StateNotices from "../components/StateNotices.svelte";
  import Notice from "../components/Notice.svelte";

  interface State { current: { path: string | null; mode: string }; canApply: boolean }
  const MODES = ["fill", "fit", "stretch", "center", "tile"];

  let state: State | null = null;
  let path: string | null = null;
  let mode = "fill";
  let message: string | null = null;
  let failed = "";
  let busy = false;

  function take(next: State) {
    state = next;
    path = next.current.path;
    mode = next.current.mode;
  }
  onMount(async () => {
    try { take(await api.invoke<State>("read_wallpapers")); } catch (e) { failed = String(e); }
  });

  $: edited = !!state && (path !== state.current.path || mode !== state.current.mode);

  async function apply() {
    if (!path || busy) return;
    busy = true; failed = ""; message = null;
    try {
      take(await api.invoke<State>("apply_wallpaper", { path, mode }));
      message = $_("wallpapers.applied");
    } catch (e) {
      failed = $_("common.failed", { values: { reason: String(e) } });
    } finally { busy = false; }
  }
  const discard = () => state && ((path = state.current.path), (mode = state.current.mode));
</script>

<div class="flex flex-col gap-5 w-full">
  <StateNotices canApply={state?.canApply} {failed} />
  <Notice bind:message />
  {#if state}
    <section class={panel}>
      <div class="flex flex-col gap-1">
        <h3 class={heading}>{$_("wallpapers.pictures.title")}</h3>
        <p class="text-[0.78rem] text-text-muted">{$_("wallpapers.pictures.help")}</p>
      </div>
      <ImageFolder storageKey="sway-ricing-folder-wallpapers" value={path} onPick={(p) => (path = p)} />
    </section>
    <section class={panel}>
      <h3 class={heading}>{$_("wallpapers.mode.title")}</h3>
      <div class="flex gap-3">
        {#each MODES as m (m)}
          <button class={choice(mode === m)} title={$_(`wallpapers.mode.${m}Help`)} on:click={() => (mode = m)}>{$_(`wallpapers.mode.${m}`)}</button>
        {/each}
      </div>
    </section>
    <ApplyBar {edited} {busy} writable={state.canApply && !!path} onApply={apply} onDiscard={discard} />
  {/if}
</div>
