# Changelog

**English** | [Português](CHANGELOG.pt-PT.md)

Versions follow MAJOR.MINOR.PATCH:
- **MINOR** goes up with new features;
- **PATCH** goes up with fixes;
- **MAJOR** goes up with big changes (1.0.0 is the Rust rewrite).

## [1.6.1] — 2026-12-19
### Changed
- The language setting now only offers **System** and **English**. Portuguese works like French, German and
  Spanish: it is used when Plasma is in Portuguese. If Portuguese was selected, the setting becomes **System**.

## [1.6.0] — 2026-12-19
### Added
- Interface in French, German and Spanish. They are used when the language is set to **System** and Plasma is
  in one of them; with any other system language the interface is in English. Portuguese and English can
  still be chosen in the settings.
- Typing "paramètres", "Einstellungen" or "ajustes" also finds the settings when the interface is in that language.

## [1.5.0] — 2026-12-19
### Added
- Open and close effects, chosen in the settings: **None**, **Fade** (default), **Scale** and **Slide**, with
  three speeds (fast, normal, slow). The background, the box and the blur move and fade together.
  The Plasma animation speed also counts: with animations turned off in Plasma there is no effect.
- The settings panel is now at most as tall as the results list, and scrolls (mouse wheel or scroll bar).
### Changed
- Searchlight draws its own closing effect, so KWin's closing effect is no longer visible on it.
- When reopening right after closing, a late loss of focus no longer closes the window straight away.

## [1.4.4] — 2026-12-18
### Fixed
- With a window open, opening still showed a black frame and then the blur on its own before the box
  and the dimmed background. The window now starts fully transparent to KWin (`_NET_WM_WINDOW_OPACITY` 0)
  while it is placed and drawn, and only becomes opaque once the contents are on screen, so the
  background, the box and the blur appear together.
### Changed
- KWin's opening effect (Fade, Scale…) is no longer visible, since the window starts invisible; the
  closing effect still works.

## [1.4.3] — 2026-12-18
### Fixed
- With the KWin Rounded Corners effect active, rounded corners and an outline appeared around the whole
  screen (since 1.4.2 the window is a normal window, which the effect rounds). Searchlight now adds itself
  to the effect's exclusion list (`[Round-Corners] Exclusions` in `kwinrc`) and reloads the effect;
  the box keeps the same corners as before.
- The blur appeared again before the box outline: it is now requested two frames after the contents
  become visible.

## [1.4.2] — 2026-12-18
### Fixed
- The box still jumped when opening with a maximised window and a smaller active window, sometimes with a
  black frame: KWin first put the window in the free area below the top panel (and, as it was the size of
  the screen, maximised it), and only then moved it to the whole screen. Now the window has a fixed size
  (so it can't be maximised), it asks for the whole screen right after being shown, and its contents only
  appear once the window really covers the screen (at most 300 ms later).
- The blur no longer stays on the hidden window between openings.
### Changed
- The window is now a normal window instead of a dialog (KWin's open/close effects still apply).

## [1.4.1] — 2026-12-18
### Fixed
- The box moved down when a window was in full screen and another, smaller window was active: KWin then
  kept Searchlight's window below the top panel. The box is now placed relative to the screen (it stays
  in the same spot whatever the window's geometry), and Searchlight asks again for the whole screen if
  KWin changes the window's geometry after it appears.

## [1.4.0] — 2026-12-18
### Added
- English interface. New "Language" option in the settings: "System" (default) follows the Plasma
  language, or choose Português or English. Any language other than Portuguese shows English. The
  Plasma language is checked again every time Searchlight opens, so changing it doesn't need a restart.
- In English, calculator results use a decimal point (a decimal comma is still accepted when typing).

## [1.3.1] — 2026-12-18
### Fixed
- The dimmed screen didn't reach the top: KWin placed the window below the top panel, so the strip around
  a floating panel stayed undimmed. The window now covers the whole screen again once it appears.
- Plasma panels stay above the dimming, just as they were before opening Searchlight
  (the window no longer asks to be kept above all others).

## [1.3.0] — 2026-12-18
### Changed
- The window is now a "dialog", so KWin's window open/close effects (Fade, Scale, Glide…) apply to
  Searchlight. Choose the effect in System Settings → Window Management → Desktop Effects.
### Fixed
- A floating panel stopped floating when Searchlight opened (as with a maximised window): the window
  wasn't marked to stay out of the taskbar, so the panel counted it as a window touching it.
  It now stays out of the taskbar, the pager and Alt+Tab.
### Known limitation
- The global menu (for example Dolphin's, in the top panel) disappears while Searchlight is open:
  Plasma shows the menu of the active window, and Searchlight has to be active to receive keyboard input.

## [1.2.2] — 2026-12-18
### Fixed
- On opening, the blur appeared before the box and the dimmed background: the blur is drawn by KWin and
  doesn't follow QML animations. The opening animation was removed; background, box and blur appear in the
  same frame (with KWin's "Fade" effect on, it animates the whole window).

## [1.2.1] — 2026-12-18
### Fixed
- On opening, the dimmed background sometimes appeared after the box: only the background was animated,
  and the animation started before the window was on screen. The background and the box now appear
  together (120 ms), from the first drawn frame, and the blur is requested at the same moment.

## [1.2.0] — 2026-12-18
### Added
- Vertical scroll bar when there are more results than fit in the box; the list scrolls with the mouse
  wheel and follows the arrow keys.
- Results grouped by type, as in KRunner: "Applications", "Files", "Calculator", "Web search"… headers.
  Option "Separar os resultados por tipo" (`group_results`), on by default.
### Fixed
- `searchlight --quit` didn't close Searchlight once the window had been opened (in Qt 6 the quit request
  was cancelled because the window refuses to close, so it can hide instead). `install.sh` was hiding this.

## [1.1.1] — 2026-12-18
### Fixed
- The selection jumped back to the top and didn't follow the mouse: watching the application folders (1.1.0)
  also reacted to the `.desktop` files being read, and every reload of the list caused new reads. The result
  list was constantly being rebuilt (the last row switched between a file and the web search) and Searchlight
  kept using CPU. Now only `.desktop` files that are created, deleted, renamed or written count, and results
  are only rebuilt if the app list really changed.
- When results change without typing (Baloo files arriving, apps being installed), the selection stays on
  the row it was on instead of going back to the top.

## [1.1.0] — 2026-12-18
### Added
- Apps show up in Searchlight right after being installed (and disappear right after being removed):
  the application folders are watched and the list is reloaded as soon as the installation finishes,
  instead of waiting up to 5 minutes.
- New app suggestions: the first time you open Searchlight after installing an app, it is suggested
  ("Nova aplicação") with the search box empty. Also works with apps installed while Searchlight wasn't
  running. Option "Sugerir aplicações novas" (`suggest_new_apps`), on by default.

## [1.0.0] — 2026-12-18
### Changed
- Rewritten in Rust (CXX-Qt + QML) instead of Python/PySide6: faster startup (without the ~230 ms
  of loading PySide6) and a single executable with the interface embedded.
- Baloo file search runs on a separate thread, so typing never stalls.
- Icons now come from Kirigami (theme icons; monochrome ones follow the text colour).
### Added
- Plasma theme colours: the box, the text and the highlight follow the system colour scheme and
  change immediately when the theme changes. Option "Usar as cores do tema do Plasma" (`follow_theme`),
  on by default; when off, the manual light/dark mode comes back.
- KWin corners: if the Rounded Corners effect (`kwin4_effect_shapecorners`) is active, the box and the
  blur use the same radius as windows (`[Round-Corners] Size` in `kwinrc`). Option "Usar os cantos do
  KWin" (`follow_corners`), on by default; the radius is read again every time Searchlight opens.
- File icons by type (PDF, documents, folders…).
### Removed
- `searchlight.py` and the PySide6 dependency.

## [0.4.2] — 2026-12-05
### Fixed
- When opening with the mouse resting over the results area, the row under the mouse was selected
  instead of the first one. The mouse now only changes the selection when it moves.

## [0.4.1] — 2026-11-04
### Fixed
- Typing on the desktop didn't open Searchlight on Plasma 6.8: Plasma now sends the text through
  `org.freedesktop.Application.ActivateAction("Query", …)` on `/org/kde/krunner`, which is now
  answered too.

## [0.4.0] — 2026-11-04
### Added
- "Substituir o KRunner" (Replace KRunner) option: Searchlight takes the `org.kde.krunner` D-Bus service,
  so typing on the desktop (with no window focused) opens Searchlight with the text already in it.
- Replacement status shown in the settings panel.

## [0.3.1] — 2026-11-03
### Fixed
- Updating left the old version running: `install.sh` now restarts Searchlight by itself.
### Added
- `searchlight --quit` to close the running instance.

## [0.3.0] — 2026-11-03
### Added
- Settings panel (gear in the box, or type "definições"): opacity, background dimming, width,
  distance from the top, corners, dark theme, blur and file search. Applies immediately.
- Dimmed background behind the box (`dim` option), animated on opening.
- Clicking outside the box closes Searchlight.
- Version shown in the settings panel and in `searchlight --version`.
### Changed
- The window covers the screen; the blur is only behind the box.
- Icons with fallbacks, so they work with the Adwaita and Breeze themes.

## [0.2.0] — 2026-11-03
### Fixed
- The window no longer jumps up and down while typing (fixed height).
### Added
- `max_visible_rows` option.

## [0.1.0] — 2026-11-02
### Added
- First version: centred, translucent box with KWin blur.
- Search for apps (ranked by usage), files (Baloo), calculator, `>command` and web search.
- Single instance toggled by a shortcut; starts automatically with the Plasma session.
