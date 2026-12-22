<script lang="ts">
  import { onMount } from "svelte";
  import { _ } from "svelte-i18n";
  import { Save, RotateCcw, Info, Check } from "lucide-svelte";
  import { api } from "../lib/api";
  import Modal from "../components/Modal.svelte";
  import Notice from "../components/Notice.svelte";

  interface ColorSettings { accent: string }
  interface ColorState { settings: ColorSettings; canApply: boolean }

  // The accent color of the desktop. What is on the screen is the draft; nothing is written until
  // it is applied. The first color is the orange of Soplos.
  const SOPLOS = "#ff7d2e";
  const PRESETS = ["#ff7d2e", "#fec431", "#e5484d", "#f15bb5", "#9b5de5", "#3a86ff", "#1fb5ad", "#2fbf71"];

  let state: ColorState | null = null;
  let saved = SOPLOS;
  let accent = SOPLOS;
  // What the field holds while it is typed in; the accent only follows it when it is a color.
  let typed = SOPLOS;
  let message: string | null = null;
  let failed = "";
  let busy = false;
  let confirmReset = false;

  /** `#rrggbb` from what was typed, or null. */
  const normalize = (text: string): string | null => {
    const t = text.trim().replace(/^#/, "").toLowerCase();
    return /^[0-9a-f]{6}$/.test(t) ? `#${t}` : null;
  };

  function take(next: ColorState) {
    state = next;
    saved = next.settings.accent;
    accent = saved;
    typed = saved;
  }

  onMount(async () => {
    try {
      take(await api.invoke<ColorState>("read_colors"));
    } catch (error) {
      failed = String(error);
    }
  });

  function choose(color: string) {
    accent = color;
    typed = color;
  }

  function type(text: string) {
    typed = text;
    const color = normalize(text);
    if (color) accent = color;
  }

  $: valid = normalize(typed) !== null;
  $: edited = accent !== saved;
  $: writable = !!state && state.canApply;

  async function run(command: string, args: Record<string, unknown> = {}, done = "") {
    if (busy) return;
    busy = true;
    failed = "";
    message = null;
    try {
      take(await api.invoke<ColorState>(command, args));
      if (done) message = done;
    } catch (error) {
      failed = $_("colors.failed", { values: { reason: String(error) } });
    } finally {
      busy = false;
    }
  }

  const apply = () => run("apply_colors", { settings: { accent } }, $_("colors.applied"));
  const reset = () => {
    confirmReset = false;
    void run("reset_colors", {}, $_("colors.reset.done"));
  };
  const discard = () => choose(saved);

  const panel = "rounded-lg border border-border bg-surface px-5 py-4 flex flex-col gap-3";
  const heading = "text-[0.72rem] font-semibold tracking-[0.08em] uppercase text-text-muted/80";
</script>

<div class="flex flex-col gap-5 w-full">
  {#if state && !state.canApply}
    <p class="flex items-start gap-2 rounded border border-warning/40 bg-warning/10 px-4 py-2.5 text-[0.82rem] text-warning">
      <Info size={16} class="shrink-0 mt-0.5" />
      {$_("colors.notSway")}
    </p>
  {/if}
  {#if failed}
    <p class="rounded border border-danger/50 bg-danger/10 px-4 py-2.5 text-[0.82rem] text-danger whitespace-pre-wrap">{failed}</p>
  {/if}
  <Notice bind:message />

  {#if state}
    <!-- The places where the accent shows, drawn small: the window with the focus, the panel and the launcher. -->
    <section class={panel}>
      <h3 class={heading}>{$_("colors.preview")}</h3>
      <div
        class="relative w-full max-w-[760px] mx-auto overflow-hidden rounded-lg border border-border"
        style="aspect-ratio:16/9;background-image:url('/assets/preview/wallpaper.jpg');background-size:cover;background-position:center;"
      >
        <div class="absolute left-[6%] top-[10%] w-[42%] h-[52%] bg-surface-2/95" style="border:2px solid #4a4a4a;"></div>
        <div class="absolute left-[30%] top-[22%] w-[42%] h-[52%] bg-surface-2/95" style="border:2px solid {accent};"></div>
        <div class="absolute left-[2%] right-[2%] bottom-[3%] h-[9%] rounded-lg flex items-center gap-[1.5%] px-[1.5%]" style="background:rgba(26,26,26,0.95);">
          <span class="h-[55%] aspect-square rounded-full" style="background:{accent};"></span>
          <span class="h-[30%] w-[7%] rounded" style="background:{accent};"></span>
          <span class="h-[30%] w-[5%] rounded bg-white/25"></span>
          <span class="h-[30%] w-[5%] rounded bg-white/25"></span>
          <span class="ml-auto h-[40%] aspect-square rounded-full" style="border:2px solid {accent};"></span>
        </div>
        <div class="absolute right-[4%] top-[8%] w-[26%] rounded-md px-[2%] py-[1.2%] flex flex-col gap-[6px]" style="background:rgba(26,26,26,0.95);border:2px solid {accent};">
          <span class="h-[7px] w-[70%] rounded bg-white/70"></span>
          <span class="h-[7px] w-[45%] rounded bg-white/30"></span>
        </div>
      </div>
      <p class="text-[0.78rem] text-text-muted">{$_("colors.where")}</p>
    </section>

    <section class={panel}>
      <div class="flex flex-col gap-1">
        <h3 class={heading}>{$_("colors.accent.title")}</h3>
        <p class="text-[0.78rem] text-text-muted">{$_("colors.accent.help")}</p>
      </div>
      <div class="flex flex-wrap gap-2.5">
        {#each PRESETS as color (color)}
          <button
            class="relative w-9 h-9 rounded-full border-2 transition-transform hover:scale-110 {accent === color ? 'border-text-bright' : 'border-transparent'}"
            style="background:{color};"
            aria-label={color}
            aria-pressed={accent === color}
            title={color === SOPLOS ? `${color} · ${$_("colors.soplos")}` : color}
            on:click={() => choose(color)}
          >
            {#if accent === color}<Check size={16} class="absolute inset-0 m-auto text-[#1a1a1a]" />{/if}
          </button>
        {/each}
      </div>
      <div class="flex items-center gap-3">
        <label class="flex items-center gap-3">
          <span class="text-[0.82rem] text-text">{$_("colors.custom")}</span>
          <input
            type="color"
            class="w-10 h-9 rounded border border-border bg-transparent cursor-pointer"
            value={accent}
            on:input={(e) => choose(e.currentTarget.value)}
          />
        </label>
        <input
          type="text"
          spellcheck="false"
          maxlength="7"
          class="w-28 px-3 py-2 rounded border bg-surface-2 text-text-bright font-mono text-[0.85rem] focus:outline-none {valid ? 'border-border focus:border-primary' : 'border-danger'}"
          value={typed}
          on:input={(e) => type(e.currentTarget.value)}
          aria-label={$_("colors.custom")}
        />
        {#if !valid}<span class="text-[0.78rem] text-danger">{$_("colors.invalid")}</span>{/if}
      </div>
    </section>

    <section class={panel}>
      <div class="flex flex-col gap-1">
        <h3 class={heading}>{$_("colors.scope.title")}</h3>
        <p class="text-[0.78rem] text-text-muted">{$_("colors.scope.help")}</p>
      </div>
      <ul class="list-disc pl-5 text-[0.82rem] text-text flex flex-col gap-1">
        <li>{$_("colors.scope.windows")}</li>
        <li>{$_("colors.scope.panel")}</li>
        <li>{$_("colors.scope.launcher")}</li>
        <li>{$_("colors.scope.notices")}</li>
        <li>{$_("colors.scope.lock")}</li>
      </ul>
      <p class="text-[0.78rem] text-text-muted">{$_("colors.scope.not")}</p>
    </section>

    <div class="sticky -bottom-6 z-10 flex flex-wrap items-center gap-3 rounded-lg border border-border bg-panel px-5 py-3">
      <button
        class="flex items-center gap-2 px-3 py-2 rounded border border-border text-text hover:bg-surface-2 text-[0.82rem] disabled:opacity-40"
        disabled={busy || !writable}
        on:click={() => (confirmReset = true)}
      >
        <RotateCcw size={14} />
        {$_("colors.reset.button")}
      </button>
      <span class="flex-1 text-[0.78rem] {edited ? 'text-warning' : 'text-text-muted'}">{edited ? $_("colors.unsaved") : ""}</span>
      {#if edited}
        <button class="px-3 py-2 rounded border border-border text-text hover:bg-surface-2 text-[0.82rem]" disabled={busy} on:click={discard}>{$_("colors.discard")}</button>
      {/if}
      <button
        class="flex items-center gap-2 px-4 py-2 rounded bg-primary hover:bg-primary-hover text-text-bright font-semibold text-[0.85rem] disabled:opacity-40"
        disabled={!edited || !valid || busy || !writable}
        on:click={apply}
      >
        <Save size={14} />
        {$_("colors.apply")}
      </button>
    </div>
  {/if}
</div>

{#if confirmReset}
  <Modal
    variant="warning"
    title={$_("colors.reset.title")}
    confirmLabel={$_("colors.reset.confirm")}
    onClose={() => (confirmReset = false)}
    onConfirm={reset}
  >
    {$_("colors.reset.text")}
  </Modal>
{/if}
