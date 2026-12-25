<script lang="ts">
  import { setContext, onMount, type ComponentType } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { getVersion } from "@tauri-apps/api/app";
  import { _ } from "svelte-i18n";
  import { Image, LayoutGrid, PanelBottom, Search, Palette, Droplet, Lock, Keyboard, LayoutDashboard } from "lucide-svelte";
  import { api } from "./lib/api";
  import Sidebar from "./components/Sidebar.svelte";
  import WindowControls from "./components/WindowControls.svelte";
  import AboutDialog from "./components/AboutDialog.svelte";
  import PageHero from "./components/PageHero.svelte";
  import Bar from "./views/Bar.svelte";
  import Windows from "./views/Windows.svelte";
  import Wallpapers from "./views/Wallpapers.svelte";
  import Launcher from "./views/Launcher.svelte";
  import Appearance from "./views/Appearance.svelte";
  import Colors from "./views/Colors.svelte";
  import Login from "./views/Login.svelte";
  import Shortcuts from "./views/Shortcuts.svelte";
  import Workspaces from "./views/Workspaces.svelte";
  import Empty from "./views/Empty.svelte";

  // The pages, in the order of the sidebar. All the pages are written.
  const views: Record<string, ComponentType> = { wallpapers: Wallpapers, windows: Windows, bar: Bar, launcher: Launcher, appearance: Appearance, colors: Colors, login: Login, shortcuts: Shortcuts, workspaces: Workspaces };
  const ICONS: Record<string, ComponentType> = {
    wallpapers: Image,
    windows: LayoutGrid,
    bar: PanelBottom,
    launcher: Search,
    appearance: Palette,
    colors: Droplet,
    login: Lock,
    shortcuts: Keyboard,
    workspaces: LayoutDashboard,
  };
  const IDS = ["wallpapers", "windows", "bar", "launcher", "appearance", "colors", "login", "shortcuts", "workspaces"];

  $: tabs = IDS.map((id) => ({ id, icon: ICONS[id], label: $_(`tabs.${id}.label`), title: $_(`tabs.${id}.title`) }));

  let active = "wallpapers";
  $: activeTab = tabs.find((t) => t.id === active) ?? tabs[0];
  $: ActiveView = views[activeTab.id] ?? Empty;

  let appVersion = "";
  let envInfo: { desktopEnvironment: string; displayProtocol: string } | null = null;

  // With `decorations` off in tauri.conf.json (and `transparent` on) the system
  // draws no frame: the window is one card with rounded corners and the buttons
  // of the window float at its top right.
  let frameless = false;
  let maximized = false;

  onMount(() => {
    let unlisten: (() => void) | undefined;
    (async () => {
      try {
        appVersion = await getVersion();
      } catch {
        appVersion = "";
      }
      try {
        envInfo = await api.invoke("get_environment_info");
      } catch {
        envInfo = null;
      }
      try {
        const win = getCurrentWindow();
        frameless = !(await win.isDecorated());
        if (frameless) {
          maximized = await win.isMaximized();
          unlisten = await win.onResized(async () => {
            maximized = await win.isMaximized();
          });
        }
      } catch {
        frameless = false;
      }
    })();
    return () => unlisten?.();
  });

  function select(id: string) {
    active = id;
    document.getElementById("main-scroll")?.scrollTo({ top: 0 });
  }

  let aboutOpen = false;
  setContext("openAbout", () => (aboutOpen = true));

  // F1 -> About, Ctrl+Q -> quit, Ctrl+1..9 -> pages, Ctrl+Tab -> next page.
  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "F1") {
      e.preventDefault();
      aboutOpen = true;
      return;
    }
    if (e.ctrlKey && (e.key === "q" || e.key === "Q")) {
      e.preventDefault();
      getCurrentWindow().close();
      return;
    }
    if (aboutOpen) return;
    // WebKitGTK names Shift+Tab "ISO_Left_Tab"; the physical key is always "Tab".
    if (e.ctrlKey && !e.altKey && (e.key === "Tab" || e.key === "ISO_Left_Tab" || e.code === "Tab")) {
      e.preventDefault();
      const i = tabs.findIndex((t) => t.id === active);
      select(tabs[(i + (e.shiftKey ? -1 : 1) + tabs.length) % tabs.length].id);
      return;
    }
    // In a French keyboard the keys of the numbers write "&", "é"... without Shift.
    const number = /^[1-9]$/.test(e.key) ? e.key : /^Digit[1-9]$/.test(e.code) ? e.code.slice(5) : "";
    if (e.ctrlKey && !e.shiftKey && !e.altKey && number) {
      const tab = tabs[Number(number) - 1];
      if (tab) {
        e.preventDefault();
        select(tab.id);
      }
    }
  }
</script>

<svelte:window on:keydown={handleKeydown} />

<div class="relative flex h-screen overflow-hidden bg-dark {frameless && !maximized ? 'window-card' : ''}">
  <Sidebar {tabs} {active} onSelect={select} {appVersion} {envInfo} />

  {#if frameless}
    <div class="absolute right-2 top-[5px] z-40"><WindowControls {maximized} /></div>
  {/if}

  <div class="flex-1 flex flex-col overflow-hidden min-w-0">
    <!-- The banner of the page stays where it is while the page scrolls under it. -->
    <PageHero title={activeTab.title} icon={activeTab.icon} />
    <div id="main-scroll" class="content-scroll flex-1 overflow-y-auto px-7 py-6">
      {#key activeTab.id}
        <svelte:component this={ActiveView} />
      {/key}
    </div>
  </div>

  {#if aboutOpen}
    <AboutDialog onClose={() => (aboutOpen = false)} />
  {/if}
</div>
