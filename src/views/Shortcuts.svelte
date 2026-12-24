<script lang="ts">
  import { onMount } from "svelte";
  import { _ } from "svelte-i18n";
  import { Pencil, RotateCcw } from "lucide-svelte";
  import { api } from "../lib/api";
  import { panel, heading } from "../lib/page";
  import { describe, readable, swayKey, type Shortcut } from "../lib/shortcuts";
  import StateNotices from "../components/StateNotices.svelte";
  import Notice from "../components/Notice.svelte";
  import Modal from "../components/Modal.svelte";

  interface State { shortcuts: Shortcut[]; canApply: boolean }

  let state: State | null = null;
  let filter = "";
  let message: string | null = null;
  let failed = "";
  let busy = false;

  // The shortcut that is being changed: Sway keeps the keys with Super for itself, so the
  // modifiers are chosen here and only the last key is pressed.
  let editing: Shortcut | null = null;
  let mods = { mod: true, shift: false, ctrl: false, alt: false };
  let pressed: string | null = null;
  let problem = "";

  onMount(async () => {
    try { state = await api.invoke<State>("read_shortcuts"); } catch (e) { failed = String(e); }
  });

  const name = (s: Shortcut, t: (k: string, o?: any) => string) => {
    const d = describe(s.command);
    if (!d) return s.command;
    const values = d.values ? { ...d.values, dir: d.values.dir ? t(`shortcuts.dir.${d.values.dir}`) : "" } : undefined;
    return t(`shortcuts.cmd.${d.key}`, values ? { values } : undefined);
  };

  $: shown = (state?.shortcuts ?? []).filter((s) => {
    const q = filter.trim().toLowerCase();
    return !q || name(s, $_).toLowerCase().includes(q) || s.keys.toLowerCase().includes(q) || s.command.toLowerCase().includes(q);
  });

  const TOGGLES = [
    { id: "mod", label: "Super" },
    { id: "ctrl", label: "Ctrl" },
    { id: "alt", label: "Alt" },
    { id: "shift", label: "Shift" },
  ] as const;
  const flip = (id: (typeof TOGGLES)[number]["id"]) => (mods = { ...mods, [id]: !mods[id] });

  const compose = () => {
    if (!pressed) return "";
    const parts = [mods.mod && "$mod", mods.ctrl && "Ctrl", mods.alt && "Alt", mods.shift && "Shift"].filter(Boolean) as string[];
    return [...parts, pressed].join("+");
  };
  $: candidate = compose();

  function start(s: Shortcut) {
    editing = s;
    const parts = s.keys.split("+");
    const has = (m: string) => parts.slice(0, -1).some((p) => p.toLowerCase() === m);
    mods = { mod: has("$mod") || has("mod4"), shift: has("shift"), ctrl: has("ctrl") || has("control"), alt: has("alt") || has("mod1") };
    pressed = null;
    problem = "";
  }

  function onKey(event: KeyboardEvent) {
    if (!editing) return;
    const key = swayKey(event.code);
    if (!key) return;
    event.preventDefault();
    // The key belongs to the shortcut: the program's own (Ctrl+Q, F1...) must not see it.
    if (key !== "Escape") event.stopPropagation();
    pressed = key;
    problem = "";
  }

  async function change(s: Shortcut, keys: string) {
    if (busy) return;
    busy = true; failed = ""; message = null;
    try {
      state = await api.invoke<State>("change_shortcut", { line: s.line, was: s.keys, command: s.command, keys });
      editing = null;
      message = $_("shortcuts.changed");
    } catch (e) {
      const text = String(e);
      if (text === "moved") {
        // Another program changed the file: the list on screen is old.
        editing = null;
        failed = $_("shortcuts.moved");
        try { state = await api.invoke<State>("read_shortcuts"); } catch (err) { failed = String(err); }
        return;
      }
      const taken = text.startsWith("taken:") ? text.slice(6) : null;
      const reason = taken ? $_("shortcuts.taken", { values: { name: name({ line: -1, keys: "", command: taken, defaultKeys: null }, $_) } }) : $_("common.failed", { values: { reason: text } });
      if (editing) problem = reason; else failed = reason;
    } finally { busy = false; }
  }
</script>

<svelte:window on:keydown|capture={onKey} />

<div class="flex flex-col gap-5 w-full">
  <StateNotices canApply={state?.canApply} {failed} />
  <Notice bind:message />
  {#if state}
    <section class={panel}>
      <input
        class="w-full rounded border border-border bg-surface-2 px-3 py-2 text-[0.85rem] text-text-bright outline-none focus-visible:ring-2 focus-visible:ring-primary/60"
        placeholder={$_("shortcuts.search")}
        bind:value={filter}
      />
      <p class="text-[0.78rem] text-text-muted">{$_("shortcuts.help")}</p>
      <div class="flex flex-col divide-y divide-border">
        {#each shown as s (s.line)}
          <div class="flex items-center gap-3 py-2">
            <span class="flex-1 min-w-0 truncate text-[0.85rem] text-text-bright" title={s.command}>{name(s, $_)}</span>
            <span class="flex items-center gap-1">
              {#each readable(s.keys) as k}
                <kbd class="px-2 py-0.5 rounded border border-border bg-surface-2 text-[0.74rem] text-text-bright">{k}</kbd>
              {/each}
            </span>
            {#if s.defaultKeys}
              <button class="grid place-items-center w-7 h-7 rounded text-text-muted hover:bg-primary/15 hover:text-primary" title={$_("shortcuts.restore", { values: { keys: readable(s.defaultKeys).join(" + ") } })} disabled={busy || !state.canApply} on:click={() => s.defaultKeys && change(s, s.defaultKeys)}><RotateCcw size={13} /></button>
            {/if}
            <button class="grid place-items-center w-7 h-7 rounded text-text-muted hover:bg-primary/15 hover:text-primary disabled:opacity-30" title={$_("shortcuts.change")} disabled={!state.canApply} on:click={() => start(s)}><Pencil size={13} /></button>
          </div>
        {/each}
        {#if shown.length === 0}<p class="py-3 text-[0.82rem] text-text-muted">{$_("shortcuts.none")}</p>{/if}
      </div>
    </section>
  {/if}
</div>

{#if editing}
  <Modal variant="confirm" showIcon={false} confirmDisabled={!candidate} title={$_("shortcuts.modal.title", { values: { name: name(editing, $_) } })} confirmLabel={$_("common.apply")} onClose={() => (editing = null)} onConfirm={() => editing && candidate && change(editing, candidate)}>
    <div class="flex flex-col gap-3">
      <p class="text-[0.82rem]">{$_("shortcuts.modal.mods")}</p>
      <div class="flex gap-2">
        {#each TOGGLES as t (t.id)}
          <button
            class="px-3 py-1.5 rounded border text-[0.82rem] {mods[t.id] ? 'border-primary bg-primary/10 text-text-bright font-semibold' : 'border-border text-text'}"
            on:click={() => flip(t.id)}>{t.label}</button>
        {/each}
      </div>
      <p class="text-[0.82rem]">{$_("shortcuts.modal.press")}</p>
      <div class="rounded border border-border bg-surface-2 px-3 py-3 text-center text-[1rem] text-text-bright min-h-12">
        {candidate ? readable(candidate).join(" + ") : "…"}
      </div>
      {#if problem}<p class="text-[0.82rem] text-danger">{problem}</p>{/if}
    </div>
  </Modal>
{/if}
