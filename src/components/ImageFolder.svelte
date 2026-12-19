<script lang="ts">
  import { onMount } from "svelte";
  import { _ } from "svelte-i18n";
  import { open } from "@tauri-apps/plugin-dialog";
  import { FolderOpen } from "lucide-svelte";
  import { api } from "../lib/api";
  import ImagePicker from "./ImagePicker.svelte";

  // The folder the pictures are taken from (the one of the system, or the one the user chooses and
  // the page remembers) and its pictures.
  export let storageKey: string;
  export let value: string | null;
  export let onPick: (path: string) => void;

  let folder: string | null = null;
  let images: string[] = [];
  let failed = "";
  let loading = true;

  async function scan(path: string | null) {
    loading = true;
    failed = "";
    images = [];
    folder = path;
    if (path) {
      try {
        images = await api.invoke<string[]>("scan_images", { folder: path });
      } catch (e) {
        failed = String(e);
      }
    }
    loading = false;
  }

  onMount(async () => {
    const saved = localStorage.getItem(storageKey);
    await scan(saved || (await api.invoke<string | null>("default_image_folder")));
  });

  async function choose() {
    const chosen = await open({ multiple: false, directory: true, title: $_("common.pickFolderTitle"), defaultPath: folder ?? undefined });
    if (typeof chosen !== "string") return;
    localStorage.setItem(storageKey, chosen);
    await scan(chosen);
  }
</script>

<div class="flex items-center gap-3">
  <span class="text-[0.85rem] text-text-muted shrink-0">{$_("common.folder")}</span>
  <div class="flex-1 min-w-0 truncate bg-surface-2 border border-border rounded px-3 py-2 text-[0.82rem] text-text" title={folder ?? ""}>{folder ?? "—"}</div>
  <button class="flex items-center gap-2 px-3 py-2 rounded border border-border text-text hover:bg-surface-2 text-[0.82rem]" on:click={choose}>
    <FolderOpen size={14} />
    {$_("common.chooseFolder")}
  </button>
</div>
{#if failed}
  <p class="text-[0.82rem] text-danger">{failed}</p>
{:else if !loading && images.length === 0}
  <p class="text-[0.82rem] text-text-muted">{$_("common.noPictures")}</p>
{:else}
  <ImagePicker {images} {value} {onPick} />
{/if}
