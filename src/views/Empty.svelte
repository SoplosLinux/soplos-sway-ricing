<script lang="ts">
  import { _ } from "svelte-i18n";
  import { Hammer } from "lucide-svelte";

  // A page that is not written yet: it says so, in the language of the window.
</script>

<div class="flex flex-col items-center gap-3 py-16 text-center max-w-[420px] mx-auto">
  <div class="w-14 h-14 rounded-xl grid place-items-center bg-primary/15 text-primary">
    <Hammer size={26} />
  </div>
  <p class="text-[0.9rem] text-text">{$_("empty.text")}</p>
</div>
