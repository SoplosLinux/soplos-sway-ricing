<script lang="ts">
  import { onMount } from "svelte";
  import { _ } from "svelte-i18n";
  import { Info } from "lucide-svelte";
  import { api } from "../lib/api";
  import { panel, heading } from "../lib/page";
  import ImageFolder from "../components/ImageFolder.svelte";
  import ApplyBar from "../components/ApplyBar.svelte";
  import StateNotices from "../components/StateNotices.svelte";
  import Notice from "../components/Notice.svelte";
  import Modal from "../components/Modal.svelte";

  interface State { picture: string | null }

  let state: State | null = null;
  let picture: string | null = null;
  let message: string | null = null;
  let failed = "";
  let busy = false;
  let confirmReset = false;

  const take = (next: State) => { state = next; picture = next.picture; };
  onMount(async () => {
    try { take(await api.invoke<State>("read_lock")); } catch (e) { failed = String(e); }
  });

  $: edited = !!state && picture !== state.picture && !!picture;

  async function run(command: string, args: Record<string, unknown>, done: string) {
    if (busy) return;
    busy = true; failed = ""; message = null;
    try { take(await api.invoke<State>(command, args)); message = done; }
    catch (e) { failed = $_("common.failed", { values: { reason: String(e) } }); }
    finally { busy = false; }
  }
  const apply = () => picture && run("apply_lock", { path: picture }, $_("login.applied"));
  const reset = () => { confirmReset = false; void run("reset_lock", {}, $_("login.reset.done")); };
  const discard = () => state && (picture = state.picture);
</script>

<div class="flex flex-col gap-5 w-full">
  <StateNotices canApply={true} {failed} />
  <Notice bind:message />
  <p class="flex items-start gap-2 rounded border border-border bg-surface px-4 py-2.5 text-[0.82rem] text-text">
    <Info size={16} class="shrink-0 mt-0.5 text-primary" />
    {$_("login.systemNote")}
  </p>
  {#if state}
    <section class={panel}>
      <div class="flex flex-col gap-1">
        <h3 class={heading}>{$_("login.lock.title")}</h3>
        <p class="text-[0.78rem] text-text-muted">{state.picture ? $_("login.lock.own") : $_("login.lock.default")}</p>
      </div>
      <ImageFolder storageKey="sway-ricing-folder-lock" value={picture} onPick={(p) => (picture = p)} />
    </section>
    <ApplyBar {edited} {busy} writable={true} onApply={apply} onDiscard={discard} onReset={() => (confirmReset = true)} resetLabel={$_("login.reset.button")} />
  {/if}
</div>

{#if confirmReset}
  <Modal variant="warning" title={$_("login.reset.title")} confirmLabel={$_("login.reset.confirm")} onClose={() => (confirmReset = false)} onConfirm={reset}>
    {$_("login.reset.text")}
  </Modal>
{/if}
