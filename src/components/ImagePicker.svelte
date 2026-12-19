<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { Check } from "lucide-svelte";
  import { api } from "../lib/api";

  // A grid of pictures to choose from; the one chosen has a mark. Each card shows a small copy
  // that the program makes once and keeps in the cache (a wallpaper can be several megabytes).
  export let images: string[];
  export let value: string | null;
  export let onPick: (path: string) => void;

  const name = (path: string) => path.split("/").pop() ?? path;

  let thumbs: Record<string, string | null> = {};
  let token = 0;

  // The copies are made one after the other, in the order of the cards, so the first ones appear
  // at once. A new list starts again and the old one stops.
  $: void fill(images);
  async function fill(list: string[]) {
    const mine = ++token;
    for (const path of list) {
      if (mine !== token) return;
      if (path in thumbs) continue;
      let copy: string | null = null;
      try {
        copy = await api.invoke<string | null>("make_thumbnail", { path });
      } catch {
        copy = null;
      }
      if (mine !== token) return;
      thumbs = { ...thumbs, [path]: copy ? convertFileSrc(copy) : null };
    }
  }
</script>

<div class="grid grid-cols-[repeat(auto-fill,minmax(190px,1fr))] auto-rows-max gap-3">
  {#each images as path (path)}
    <button
      class="relative rounded-lg overflow-hidden border-2 transition-colors text-left {value === path ? 'border-primary' : 'border-border hover:border-primary/60'}"
      title={path}
      on:click={() => onPick(path)}
    >
      <div class="w-full aspect-video bg-dark/40">
        {#if thumbs[path]}
          <img src={thumbs[path]} alt={name(path)} decoding="async" class="w-full h-full object-cover" />
        {/if}
      </div>
      <span class="block truncate px-2 py-1 text-[0.7rem] text-text-muted">{name(path)}</span>
      {#if value === path}
        <span class="absolute top-1.5 right-1.5 grid place-items-center w-5 h-5 rounded-full bg-primary text-text-bright"><Check size={12} /></span>
      {/if}
    </button>
  {/each}
</div>
