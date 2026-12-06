# Handsfree

User Help.

## Run handsfree

Start it with `cargo run -p handsfree` (or the `handsfree` executable). There are no command-line options; behaviour comes from the settings file.

- **What starts:** MCP over stdio (on the terminal that launched it), MCP over HTTP at `http://127.0.0.1:54321/`, and the handsfree tray icon. With no display, or `gui.enabled = false`, there is no tray and MCP runs alone.
- **Local only:** HTTP accepts connections from this computer only.
- **Logs:** on standard error, each line with a run id. Standard output carries MCP messages only.
- **Stopping:** choose Quit in the tray menu, close stdin, or press Ctrl+C / send SIGTERM. Everything stops and the process exits with code 0. Keep stdin open until a reply arrives; closing it right after a request can drop the reply.
- **Failures:** a busy port exits with code 1 and names the address; any command-line argument other than `highlight`, `doctor` and `test` (see below) exits with code 2 and names it.

## Settings

handsfree reads a TOML settings file (saved and loaded with confy). Location: `handsfree/settings.toml` in your platform config directory, or the path in the `HANDSFREE_CONFIG` environment variable. On first run the file is created with the defaults. A missing key uses its default; an unknown key or invalid value stops the start with exit code 1 and a message naming the file and the key.

| Group | Settings (default) |
|---|---|
| `mcp` | `stdio` (true); `http.enabled` (true); `http.port` (54321). HTTP is always loopback only. |
| `logs` | `folder` (config dir `logs`) |
| `screenshots` | `enabled` (true); `folder` (config dir `recordings`); `interval_secs` (5) |
| `permissions` | `expire` (`never`, `each_session`, `instantly`, `after_time`; default `never`); `expire_after` (seconds, needed for `after_time`) |
| `run` | `remember_permissions_across_sessions` (false); `pause_on_user_activity` (true); `default_step_delay_ms` (100; the old name `default_op_delay_ms` still loads) |
| `gui` | `enabled` (true): show the tray icon. Set it to false on a server without a display. |
| `highlight` | `border_color`, `fill_color`, `label_text_color`, `label_background_color` (`#RRGGBB` or `#RRGGBBAA`; empty is the brand orange); `border_thickness` (pixels, 3); `default_duration_ms` (3000). See [Highlight overlay](#highlight-overlay). |
| `llm`, `jev` | `enabled`, `endpoint`, `model`, `api_key_env` (the NAME of an environment variable holding the key, never the key) |

The tray menu has, top to bottom: Status (a window with handsfree's recent log: time, level, message, the run id on top); the run controls (Record, Pause, Stop, Reset; not available yet); Settings… and Highlight test; Help (opens this documentation in your browser) and About handsfree (name, version, licence, project link); and Quit last. **Rule: dialogs (Settings, About, Status) always run inside handsfree itself, never in another process.** There is no fallback that starts another program for a dialog; if a window cannot be shown, handsfree logs why and the dialogs are unavailable while the tray and the server keep running. Status, Settings and About are windows of the running handsfree (a second click brings the open one to the front; closing one does not stop handsfree). On Wayland the Status window is open from the start and hosts Settings and About: its Copy button copies the log and Clear empties it. Closing it on Wayland only minimizes it, and Wayland cannot restore a window for the application, so bring it back from your desktop's window list (the Status entry only asks for attention and may not show it). The commands `handsfree test settings` and `handsfree test about` (each may be followed by `minimized`) are **test-only**: they open one of those windows in a process of its own, to try the windows without the tray. They are not a way to run the app's dialogs and the tray never uses them. The old `handsfree settings` and `handsfree about` no longer exist and exit with code 2 like any unknown argument. If a window does not appear, handsfree logs a warning with the reason. Settings edits every setting: Save writes and closes, Apply writes and stays open, Reset goes back to what is saved, Cancel closes. Changes apply the next time handsfree starts. Only the `mcp` and `gui` groups change behaviour today; the others are stored for upcoming features. Record, Pause and Stop are not available yet.

## Approval dialog

When a plan that acts on the desktop starts, handsfree shows one message box that lists the steps (names only, never what they type) and asks Yes or No. Yes lets the plan run. No, closing the box, or running without the tray (`gui.enabled = false`, or no display) means the plan does not run: anything that is not a Yes is a No. The box has no default button, so you must choose. A plan can also ask you a question or tell you something with its own steps; a question that times out counts as No, but the box stays on screen until you close it and a late answer is ignored. Plans cannot be started from MCP yet, so you will not see this box in everyday use for now.

## Known limits

- **System tray:** the tray shows the handsfree icon and the menu above. On GNOME it needs an AppIndicator extension (on Ubuntu: `ubuntu-appindicators`, enabled by default). If the tray cannot start, handsfree logs one warning and keeps running without it.

## Highlight overlay on GNOME

On GNOME, handsfree shows click-through highlight rectangles, each with an optional title and description, through a small GNOME Shell extension. Run `handsfree doctor` once: it copies the extension to `~/.local/share/gnome-shell/extensions/handsfree-highlight@melnaquib.github.io` and asks GNOME to enable it. On Wayland, log out and in once so GNOME finds the extension; then, if the doctor says it could not enable it, run `gnome-extensions enable handsfree-highlight@melnaquib.github.io` (or switch it on in the Extensions app). Running the doctor again is safe, and needed after updating handsfree. Without the extension no highlight is drawn and handsfree logs one warning. The extension works on GNOME 45 to 50, Wayland and X11.

## Reading the desktop (accessibility driver)

The accessibility driver library can list windows and read their elements by id or by selector, such as `button[name='OK']`. It only reads; it never clicks or types. Results are limited in size and say when they were cut. Password fields show `[redacted]`. Selectors are exactly the accessibility library's (xa11y) selectors; the driver adds no syntax of its own. These reads become available as MCP tools in a later release; see [accessibility driver](../docs/drivers/a11y/README.md).

The driver library can also act: focus, invoke, click through accessibility actions, set values, type text, launch apps and open files. Each result says what was sent and what was confirmed. Asking before each single step is not built yet; see [Approval dialog](#approval-dialog) for the one question a whole plan gets. Mouse, key and scroll, and the MCP tools for actions, come later.

## Highlight overlay
A highlight is a list of rectangles, each with an optional title and description, drawn above all windows; clicks go through to the window below. Everything shown is hidden after a duration (3 seconds by default) or when hidden explicitly.

- **GNOME:** drawn by the extension above (Wayland and X11). Try it from a terminal: `handsfree highlight X Y WIDTH HEIGHT [SECONDS] [--title TEXT] [--descr TEXT]` (pixels). It prints why and exits with code 1 when the extension is missing.
- **X11, Windows, macOS:** drawn by the tray app in one transparent window; there is no command-line way to reach it from another process. "Highlight test" in the tray menu shows a test rectangle (title "handsfree", description "highlight test") the same way the real highlight is shown: through the GNOME extension on GNOME, and through the tray's window on X11; if it cannot be shown, handsfree logs a warning with the reason. On Wayland and XWayland it is unsupported and nothing is drawn.
- **Settings** (Settings, General, Highlight): border colour, fill colour, border thickness, default duration, and the label text and background colours. A colour is `#RRGGBB` or `#RRGGBBAA`; empty uses the handsfree orange. Changes apply the next time handsfree starts.
- Neither the GNOME extension nor the tray window has been seen on a real screen yet.

