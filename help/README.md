# Handsfree

User Help.

## Run handsfree

Start it with `cargo run -p handsfree` (or the `handsfree` executable). There are no command-line options; behaviour comes from the settings file.

- **What starts:** MCP over stdio (on the terminal that launched it), MCP over HTTP at `http://127.0.0.1:54321/`, and the handsfree window (menu `handsfree`, item Quit). With no display, or `gui.enabled = false`, there is no window and MCP runs alone.
- **Local only:** HTTP accepts connections from this computer only.
- **Logs:** on standard error, each line with a run id. Standard output carries MCP messages only.
- **Stopping:** choose Quit or close the window, close stdin, or press Ctrl+C / send SIGTERM. Everything stops and the process exits with code 0. Keep stdin open until a reply arrives; closing it right after a request can drop the reply.
- **Failures:** a busy port exits with code 1 and names the address; any command-line argument exits with code 2 and names it.

## Settings

handsfree reads a TOML settings file (saved and loaded with confy). Location: `handsfree/settings.toml` in your platform config directory, or the path in the `HANDSFREE_CONFIG` environment variable. On first run the file is created with the defaults. A missing key uses its default; an unknown key or invalid value stops the start with exit code 1 and a message naming the file and the key.

| Group | Settings (default) |
|---|---|
| `mcp` | `stdio` (true); `http.enabled` (true); `http.port` (54321). HTTP is always loopback only. |
| `logs` | `folder` (config dir `logs`) |
| `screenshots` | `enabled` (true); `folder` (config dir `recordings`); `interval_secs` (5) |
| `permissions` | `expire` (`never`, `each_session`, `instantly`, `after_time`; default `never`); `expire_after` (seconds, needed for `after_time`) |
| `run` | `remember_permissions_across_sessions` (false); `pause_on_user_activity` (true); `default_op_delay_ms` (100) |
| `gui` | `enabled` (true): open the handsfree window. Set it to false on a server without a display. |
| `llm`, `jev` | `enabled`, `endpoint`, `model`, `api_key_env` (the NAME of an environment variable holding the key, never the key) |

When an operation needs your decision, an Approval needed dialog shows what is asked with Approve and Deny. Only you can approve, nothing else can answer it, and anything unanswered is denied (closing handsfree denies pending requests). The menu has Record, Pause and Stop (they drive the upcoming run engine; Pause and Stop are disabled until recording), Help (opens this documentation) and About handsfree (name, version, licence, project link). You can also edit every setting from the window: menu `handsfree` > Settings…, then Save. Changes apply the next time handsfree starts. Only the `mcp` and `gui` groups change behaviour today; the others are stored for upcoming features.

## Known limits

- **System tray:** the tray icon is optional and built only on request: `RUSTFLAGS="--cfg hf_tray" cargo build -p handsfree`. It shows the same menu as the window (Record, Pause, Stop, Settings, About, Help, Quit); items that do not fit the run state are greyed out. It uses the StatusNotifierItem D-Bus interface, so it needs no GTK libraries. GNOME shows it only with an AppIndicator/StatusNotifier extension (on Ubuntu: `ubuntu-appindicators`, enabled by default). If the tray cannot start, handsfree logs one warning and works with its window only. Closing the window quits handsfree.

## Reading the desktop (accessibility driver)

The accessibility driver library can list windows and read their elements by id or by selector, such as `button[name='OK']`. It only reads; it never clicks or types. Results are limited in size and say when they were cut. Password fields show `[redacted]`. Selectors are exactly the accessibility library's (xa11y) selectors; the driver adds no syntax of its own. These reads become available as MCP tools in a later release; see [accessibility driver](../docs/drivers/a11y/README.md).

The driver library can also act: focus, invoke, click through accessibility actions, set values, type text, launch apps and open files. Every action asks you first by default (the approval dialog), password fields always ask, and each result says what was sent and what was confirmed. Mouse, key and scroll, and the MCP tools for actions, come later.
