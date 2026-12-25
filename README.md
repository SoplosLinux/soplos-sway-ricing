# Soplos Sway Ricing 3.0

The appearance program of Soplos Linux Sway. Change how the desktop looks without editing files: the wallpaper, the windows, the panel, the launcher and the notices, the icons, the lock screen, the keyboard shortcuts and the workspaces. Built on Tauri 2, Svelte 4 and Tailwind 3, in the style of the other Soplos 3.0 programs.

> `3.0.0-5`: the space between windows and the space to the edge are independent, and change at once. `3.0.0-4`: the keyboard shortcuts can be changed again, with the keyboard of any country. `3.0.0-3`: light themes reach every program, and the window no longer freezes. `3.0.0-2`: an accent color page, and panels at the left and the right. `3.0.0-1`: several panels and a dock, and fixes to the workspaces. `3.0.0` was the first stable release, written for Sway 1.x and Waybar.

| ![Wallpapers](src-tauri/resources/screenshots/screenshot01.png) Wallpapers | ![Windows](src-tauri/resources/screenshots/screenshot02.png) Windows |
|:---:|:---:|
| ![Panel](src-tauri/resources/screenshots/screenshot03.png) Panel | ![Panel pieces](src-tauri/resources/screenshots/screenshot04.png) Panel pieces |
| ![Launcher and notices](src-tauri/resources/screenshots/screenshot05.png) Launcher and notices | ![Appearance](src-tauri/resources/screenshots/screenshot06.png) Appearance |
| ![Login and lock](src-tauri/resources/screenshots/screenshot07.png) Login and lock | ![Shortcuts](src-tauri/resources/screenshots/screenshot08.png) Shortcuts |
| ![Workspaces](src-tauri/resources/screenshots/screenshot09.png) Workspaces |  |

## Pages

| Page | What it does | What it writes |
|------|--------------|----------------|
| Wallpapers | Shows the pictures of a folder (the wallpapers of the system by default, or the one you choose) with small copies kept in the cache, and sets one with the way it fits the screen | `~/.config/sway/wallpaper.conf` |
| Windows | Border of the windows, space between them and to the edge of the screen, and whether the focus follows the mouse, with a preview | `~/.config/sway/config` |
| Panel | Position (top, bottom, left or right; also by clicking an edge of the preview), style (bar or islands), height (width at the sides) and distance from the edge of the Waybar panel; puts the pieces (menu, workspaces, hidden windows, title, system, clock, power, mode, keyboard layout, Bluetooth, brightness, temperature, disk, keep awake) where you want, and chooses what the System block holds | `~/.config/waybar/config`, `ricing.css` |
| Launcher and notices | Position, width, lines and rounded corners of Fuzzel; position, width, time on screen and rounded corners of the notices of Mako | `~/.config/fuzzel/fuzzel.ini`, `~/.config/mako/config` |
| Appearance | Icon theme, window (GTK) theme, mouse cursor and its size, font and its size | dconf (`org.gnome.desktop.interface`) and the cursor line of `~/.config/sway/config` |
| Colors | An accent color for the whole desktop, from eight colors or any hexadecimal color: the border of the window with the focus, the launcher, the notices, the orange touches of the panel and the lock screen; back to the orange of Soplos | `~/.config/sway/config`, `~/.config/fuzzel/fuzzel.ini`, `~/.config/mako/config`, `~/.config/waybar/accent.css`, `~/.config/soplos-sway/lock.css` |
| Login and lock | The picture of the lock screen. The login screen belongs to the whole system and is changed by the administrator | `~/.config/soplos-sway/lock.css` |
| Shortcuts | Lists the shortcuts of Sway with a name for each one; changes the keys of one (choose the modifiers and press the last key), refuses keys already in use and goes back to the keys of Soplos | `~/.config/sway/config` |
| Workspaces | How many there are (1 to 20, with Super+number and Super+Shift+number; from the eleventh, with Ctrl); the panel shows as many | `~/.config/sway/config`, `~/.config/waybar/config` |

## How it treats your files

- Only the lines the page is about are changed; the rest of the file stays as it is.
- The first time a file is changed, the one that was there is kept next to it as `<name>.sway-ricing-bak`. That copy is never replaced.
- A file is written whole or not at all (a temporary file, then a rename).
- The changes are applied at once: Sway reloads its file (`swaymsg reload`), Waybar and Mako read theirs again.
- Nothing is written outside a session of Sway. The pages can still be seen and tried.
- Every page that writes can go back to the look of Soplos.
- Sway cannot draw rounded windows, blur or animations (that is SwayFX); the program does not offer them.

To try the program on another folder, without touching your files:

```bash
SWAY_RICING_CONFIG_DIR=/tmp/try SWAY_RICING_FORCE=1 npm run tauri dev
```

`SWAY_RICING_CONFIG_DIR` replaces `~/.config`, and with it dconf is not touched either. `SWAY_RICING_FORCE=1` allows writing outside Sway.

Shortcuts: F1 About, Ctrl+1 to Ctrl+9 the pages, Ctrl+Tab the next page, Ctrl+Shift+Tab the previous page, Ctrl+Q quit.

## Development

```bash
npm install
npm run tauri dev
```

The development server uses port 1436.

## License

GPL-3.0-or-later. Copyright © 2026 Sergi Perich.
