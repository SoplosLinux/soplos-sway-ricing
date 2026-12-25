# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [3.0.0-5] - 2026-12-25

### Fixed

- Windows: the space between windows and the space to the edge did not change in the workspaces that were already open, only in the ones created later. Now they change at once, in all of them, also with "Back to the look of Soplos".
- Windows: the two spaces are independent. Sway adds the space between windows to the one of the edge, so moving one control changed both and the same number in the two did not give the same space. The control of the edge now shows the pixels that are seen on the screen, as the preview does.
- Windows: the spaces are read as Sway reads them: none when the file does not set them, and the last line when they are repeated.

### Changed

- Windows: the desktop looks the same after updating, but the number of the space to the edge is another: the one of Soplos is shown as 8 instead of 4. Its control goes up to 80.

## [3.0.0-4] - 2026-12-25

### Fixed

- Shortcuts: the keys of a shortcut could not be changed. The dialog did not show the key that was pressed and "Apply" stayed off, with any keyboard, since 3.0.0.
- Shortcuts: the key is saved with the name it has in the keyboard layout of the user, and not with the one of its place in an American keyboard. The ñ, the accents, the `+` or the `<` of a Spanish keyboard, the letters and numbers of a French one or the letters of a Russian one work now.
- Ctrl+1 to Ctrl+9 change the page with a French keyboard too.

### Changed

- Shortcuts: the keys are shown as they are printed on the keyboard: `Ñ` and `+` instead of `ntilde` and `plus`.

## [3.0.0-3] - 2026-12-24

### Fixed

- With a light GTK theme, the programs that follow the desktop stayed dark: Soplos Sway starts with the preference `prefer-dark` and this program never changed it. A new GTK theme now also sets `color-scheme`, judged by the name of the theme. Changing only the icons, the cursor or the font leaves it as it is.
- A shortcut is only changed when its keys and its command are still at the line the page read. If another program, such as Soplos Sway Settings, changed the file of Sway meanwhile, nothing is written and the list is read again.

### Optimized

- The window no longer freezes: the commands that read, write and apply the settings work apart from it. The changes to the files are made one at a time, so two in a row do not undo each other.
- The light or dark theme of the desktop is no longer asked every 4 seconds. The app asks when it opens, when the desktop says that its theme changed and when the window gets the focus again, so the change is seen at once.

## [3.0.0-2] - 2026-12-22

### Added

- Colors: a new page with an accent color for the whole desktop, chosen from eight colors or any hexadecimal color. It is written in the border of the window with the focus (Sway), the selection and the border of the launcher (Fuzzel), the border of the notices (Mako), the orange touches of the panel (Waybar, in `accent.css`) and the lock screen. Urgent notices stay red. Back to the orange of Soplos in one button; the first time, each file is kept as `<name>.sway-ricing-bak`.
- Panel: a panel can go to the left or the right, as in Soplos Look Manager: four buttons for the place, and a click on an edge of the preview moves the selected panel there. A top panel with islands and a dock at the left work together.
- Panel: a panel at the left or the right has a width (24 to 96 px) instead of a height, and its pieces and the system block are laid in a column.

### Changed

- The pages are nine: Ctrl+1 to Ctrl+9.
- The active button of the dock is painted with the accent color.
- The launchers of the dock (terminal, files and browser) show the icon of the icon theme instead of a glyph, and all of them are squares of the same size, calculated from the thickness of their panel; in a panel at the left or the right they fill its width.
- Login and lock keeps the accent block of the lock screen when the picture is changed or taken away.

## [3.0.0-1] - 2026-12-20

### Added

- Panel: several bars (up to four), for instance a top bar and a dock with launchers and the open windows.
- Workspaces: the ones in use are framed.

### Fixed

- Workspaces shows the number the panel shows, not the number of keys in Sway's file; the panel preview draws that many.
- A Waybar configuration with several bars is no longer refused.
- "Back to Soplos" keeps the number of workspaces.
- A `config.jsonc` of Waybar is read and written instead of being hidden by a new `config`.
- Shortcuts: Ctrl+Q and F1 pressed in the change dialog no longer close the program or open About.

## [3.0.0] - 2026-12-19

First stable release: the appearance program of Soplos Linux Sway, in the style of Soplos Theme Manager, Soplos Look Manager and Soplos Layout Switcher.

### Added

- Eight pages: Wallpapers, Windows, Panel, Launcher and notices, Appearance, Login and lock, Shortcuts and Workspaces.
- Wallpapers: the pictures of a folder (`/usr/share/backgrounds` by default, or the one the user chooses and the page remembers), shown with small copies made once and kept in `~/.cache/soplos-sway-ricing/thumbs`; the way the picture fits the screen.
- Windows: border, space between windows, space to the edge of the screen and focus that follows the mouse, with a preview.
- Panel: position, style (bar or islands), height and distance from the edge; pieces placed in the left, center and right zones, with fourteen pieces to choose from and the modules of the System block; preview of the result.
- Launcher and notices: Fuzzel (position, width, lines, rounded corners) and Mako (position, width, time on screen, rounded corners).
- Appearance: icon theme, GTK theme, mouse cursor and size, font and size.
- Login and lock: the picture of the lock screen. `soplos-lock` adds the user's `~/.config/soplos-sway/lock.css` to the style of Soplos when it exists.
- Shortcuts: the shortcuts of Sway with a name for each, search, change of keys (modifiers chosen, last key pressed, so Sway does not take the keys of the program), refusal of keys already in use, and back to the keys of Soplos. The lines are changed in place, so Soplos Shortcuts keeps reading them.
- Workspaces: from 1 to 20, with their keys; the panel shows as many workspaces as there are.
- The interface in English, Spanish, German, French, Italian, Portuguese, Romanian and Russian; it starts in the system language and falls back to English. Light or dark theme from the system.
- Window in the style of the other Soplos 3.0 programs: frameless card with a fixed header, single instance, shortcuts F1, Ctrl+1 to Ctrl+8, Ctrl+Tab, Ctrl+Shift+Tab and Ctrl+Q.
- Nine screenshots of the program, in English, in `src-tauri/resources/screenshots/`, in the README and in the metainfo, with their captions in the eight languages. The package installs them, so the software centers can show them.
- Manual page (`soplos-sway-ricing.1`), metainfo in eight languages and the copyright file, installed by the package.

### Notes

- Only the changed lines are written; the first time, the original of every file is kept as `<name>.sway-ricing-bak`; every file is written whole or not at all.
- Nothing is written outside a session of Sway. `SWAY_RICING_CONFIG_DIR` and `SWAY_RICING_FORCE=1` let the program be tried on another folder.
