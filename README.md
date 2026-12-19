# Searchlight for KDE Plasma

**English** | [Português](README.pt-PT.md)

Version: see `VERSION` or `searchlight --version`. Release history in `CHANGELOG.md`.

A centred, translucent, blurred launcher in the style of the GNOME Search Light extension.
Written in Rust (logic) and QML (interface), using [CXX-Qt](https://github.com/KDAB/cxx-qt).
By default it uses the colours and icons of your Plasma theme, and updates by itself when you switch themes.
If the [KDE Rounded Corners](https://github.com/matinlotfali/KDE-Rounded-Corners) effect is active,
the search box uses the same corner radius as your windows (Searchlight adds itself to the effect's
exclusion list, so the effect doesn't draw corners around the full-screen window).

The interface follows the Plasma language: English, Portuguese, French, German or Spanish (English for any other).
You can also set it to English or Portuguese in the settings.

## Install
```
cd searchlight-kde
sh install.sh
```
Requires `rust`, `qt6-base`, `qt6-declarative` and `kirigami` (`install.sh` installs any that are missing).
The build goes to `~/.cache/searchlight-build`; the first one takes a few minutes.
Then go to **System Settings → Keyboard → Shortcuts → Add New → Command**, use the command
`~/.local/bin/searchlight`, and assign a shortcut (e.g. Meta+Space). To use the Meta key on its own,
first remove it from the Application Launcher / Overview.

## What it searches
- **Apps**: ranked by relevance and by the ones you use most. A newly installed app shows up straight away,
  and is suggested the first time you open Searchlight with an empty search box
- **Files**: through Baloo (from 3 letters)
- **Maths**: `2*(3+4)`, `sqrt(2)`, `15%4`; Enter copies the result
- **Commands**: `>command` runs it in the shell
- **Web**: the last row, opens in the browser

Results are grouped by type (this can be turned off in the settings). When they don't fit in the box,
a scroll bar appears and the list scrolls with the mouse wheel.

Keys: ↑/↓ or Tab to choose, Enter to open, Esc to close. Clicking outside the box also closes it.

## Typing on the desktop (replacing KRunner)
When no window has focus and you start typing, Plasma sends the text to KRunner over D-Bus.
With this option, Searchlight answers instead.

1. Stop and mask KRunner (so it doesn't take the service before Searchlight does):
   ```
   systemctl --user list-unit-files | grep -i krunner   # check the name (usually plasma-krunner.service)
   systemctl --user mask --now plasma-krunner.service
   pkill krunner
   ```
2. Keep the Plasma option that sends what you type on the desktop turned on:
   ```
   kwriteconfig6 --file krunnerrc --group General --key ActivateWhenTypingOnDesktop true
   ```
3. In Searchlight: gear → **Replace KRunner**. The status shows below the switch.
4. In System Settings → Shortcuts → KRunner, remove the Alt+Space / Alt+F2 shortcuts (or give them to Searchlight).

To go back to KRunner: turn the option off in Searchlight and run
`systemctl --user unmask plasma-krunner.service`.

## Settings
Click the **gear** on the right of the box (or type "settings") to change the language, the opacity,
the background dimming, the width, the position, the corners, the open/close effect and the theme (Plasma colours or manual light/dark).
Changes apply immediately and are saved. Esc closes the settings panel.

Everything is stored in `~/.config/searchlight.json`; you can also edit it by hand (then restart the app with
`searchlight --quit; searchlight --daemon &`):

| option | what it does |
|---|---|
| `width` | width of the box |
| `top` | distance from the top (0.22 = 22% of the screen) |
| `follow_theme` | `true` uses the Plasma colour scheme; `false` uses `dark` |
| `dark` | `true` dark, `false` light (only when `follow_theme` is off) |
| `opacity` | opacity of the box (lower = more glass) |
| `dim` | how much the screen behind is darkened (0 = none, 0.8 = almost black) |
| `max_visible_rows` | results visible at once |
| `radius` | rounded corners (when not following KWin) |
| `follow_corners` | `true` uses the radius of KWin's Rounded Corners effect, if it is active |
| `blur` | KWin blur behind the box |
| `animation` | open and close effect: `"none"`, `"fade"`, `"scale"` or `"slide"` |
| `animation_speed` | effect speed: `"fast"`, `"normal"` or `"slow"` (multiplied by the Plasma animation speed) |
| `max_results` | maximum number of apps |
| `file_search` | search files with Baloo |
| `suggest_new_apps` | suggest newly installed apps when opening |
| `group_results` | group results by type, with headers |
| `web_search` | search engine URL (`{}` = the text) |
| `replace_krunner` | answer in place of KRunner (typing on the desktop) |
| `language` | interface language: `"system"` (the Plasma one; the only way to get French, German or Spanish), `"pt"` or `"en"` |

The look lives entirely in `qml/Searchlight.qml`. It is embedded in the executable, so after
changing it you need to run `install.sh` again.

## Code layout
- `src/main.rs`: startup, single instance, `--quit`/`--version`
- `src/backend.rs`: the `Backend` object used by the QML (search, activate, settings, blur)
- `src/apps.rs`: reading `.desktop` files and scoring
- `src/newapps.rs`: new apps waiting to be suggested (`~/.local/share/searchlight/apps.json`)
- `src/calc.rs`: calculator (with tests: `cargo test`)
- `src/krunner.rs`: replacing KRunner over D-Bus (zbus)
- `src/corners.rs`: radius of KWin's Rounded Corners effect
- `src/x11.rs`: KWin blur, and keeping the window out of the taskbar/Alt+Tab (XWayland, x11rb)
- `src/launch.rs`: launching apps, files and commands
- `src/i18n.rs`: interface language; the translations are in `i18n/*.json` (the English text is the key)
- `qml/Searchlight.qml`: interface

## Notes
- It runs through XWayland on purpose: that is how it can centre the window and ask KWin for blur
  without extra libraries. The apps it launches use Wayland as usual.
- Blur needs the "Blur" effect turned on (System Settings → Window Management → Desktop Effects).
- The open and close effects are Searchlight's own (see the settings), not KWin's: the window starts and ends
  invisible to KWin, so the blur never shows before the box and the effects don't add up.
- While Searchlight is open, the global menu of the previous window disappears from the top panel
  (Plasma shows the menu of the active window); it comes back when Searchlight closes.
- If the window opens without keyboard focus, set "Focus stealing prevention" to "Low" in
  System Settings → Window Management → Window Behavior.
- Uninstall: `rm -r ~/.local/share/searchlight ~/.cache/searchlight-build ~/.local/bin/searchlight ~/.config/searchlight.json
  ~/.local/share/applications/searchlight.desktop ~/.config/autostart/searchlight.desktop`
